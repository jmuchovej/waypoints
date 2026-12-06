// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `undo.yaml`: reverts, by dispatch, the version write a withdrawn release
//! declared on its series, when the withdrawal's own revert never landed.
//! The withdraw job undoes a write only on its tag's push, and a resume's
//! `-pre.1` reads there as the cut an earlier run made; until a revert lands,
//! the series declares a version no tag names and every bump refuses. The
//! revert is written by `release undo --series-only` and landed under the
//! wp-botswain token, since only the bot writes a version. One queued
//! concurrency group, shared with `bump` and the release.

use super::{MiseEnv, WorkflowContext, WorkflowInput, actions, actions::MiseSetup};
use super::{helpers, helpers::Environment, runners, steps, steps::Tools};
use gh_workflow::{
    Environment as GhEnvironment, Event, Job, Level, Permissions, StepOutput, Workflow,
    WorkflowDispatch,
};

pub fn workflow(context: &WorkflowContext) -> Workflow {
    let tag = WorkflowInput::string("tag", None)
        .description("The withdrawn release's tag; the withdrawal may already have deleted it");
    let commit = WorkflowInput::string("commit", None)
        .description("The merge commit of the series write that declared the tag's version");

    let undo = steps::undo_on_series();
    let app_token = steps::app_token(&[("contents", "write"), ("pull-requests", "write")]);
    let token = StepOutput::new_trusted(&app_token, "token");
    let revert = steps::land_write_from_file(&undo, &token, "revert-pull-request");
    let merge = steps::merge(
        &StepOutput::new_trusted(&revert, "pull-request-number"),
        &token,
        Tools::Mise,
    )
    .id("merge-revert");

    let job = Job::new("revert a series write")
        .add_env(MiseEnv::select(&[MiseEnv::Xtask]))
        // Every write goes through the App token, which carries its own scope.
        .permissions(
            Permissions::default()
                .contents(Level::Read)
                .pull_requests(Level::Read),
        )
        // Authenticates as the App, so the vault credential comes from the
        // automation environment.
        .environment(GhEnvironment::from(Environment::Ci))
        .runs_on(runners::LINUX)
        // The revert reads the write's merge and its first parent.
        .add_step(
            steps::checkout()
                .add_with(("fetch-depth", 0))
                .add_with(("fetch-tags", true)),
        )
        .add_step(actions::setup_mise(
            MiseSetup::default(),
            &context.mise_version,
        ))
        .add_step(undo)
        .add_step(steps::botswain_credentials(Tools::Mise))
        .add_step(app_token)
        .add_step(revert)
        .add_step(merge);

    helpers::named_workflow("undo a series write")
        .on(
            Event::default().workflow_dispatch(WorkflowDispatch::default().inputs([
                (tag.name.into(), tag.input()),
                (commit.name.into(), commit.input()),
            ])),
        )
        .concurrency(helpers::serialize(helpers::RELEASE_CYCLE))
        .add_job("undo", job)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn rendered() -> Value {
        serde_json::to_value(workflow(&WorkflowContext::fixture())).unwrap()
    }

    fn steps() -> Vec<Value> {
        rendered()["jobs"]["undo"]["steps"]
            .as_array()
            .unwrap()
            .clone()
    }

    fn position(steps: &[Value], id: &str) -> usize {
        steps
            .iter()
            .position(|step| step["id"] == id)
            .unwrap_or_else(|| panic!("no step `{id}`"))
    }

    /// A dispatch alone starts it, naming both the tag and the write, and it
    /// queues behind any bump or release in flight.
    #[test]
    fn a_dispatch_names_the_tag_and_the_write() {
        let value = rendered();
        let on = value["on"].as_object().unwrap();
        assert_eq!(on.keys().collect::<Vec<_>>(), ["workflow_dispatch"]);
        let inputs = &value["on"]["workflow_dispatch"]["inputs"];
        for name in ["tag", "commit"] {
            assert_eq!(inputs[name]["required"], true, "{name}");
            assert_eq!(inputs[name]["type"], "string", "{name}");
        }
        assert_eq!(value["concurrency"]["group"], helpers::RELEASE_CYCLE);
        assert_eq!(value["concurrency"]["cancel-in-progress"], false);
    }

    /// The revert stays on its series and needs no token to be written; the
    /// bot lands it, under a token minted after the write, and merges it.
    #[test]
    fn the_revert_stays_on_its_series_and_lands_as_the_bot() {
        let steps = steps();
        let undo = &steps[position(&steps, "undo")];
        let run = undo["run"].as_str().unwrap();
        assert!(run.contains("release undo"), "{run}");
        assert!(run.contains("--series-only"), "{run}");
        assert!(!run.contains("inputs."), "{run}");
        assert_eq!(undo["env"]["TAG"], "${{ inputs.tag }}");
        assert_eq!(undo["env"]["COMMIT"], "${{ inputs.commit }}");
        assert!(undo["env"].get("GH_TOKEN").is_none(), "{undo}");

        let token = position(&steps, "app-token");
        assert!(position(&steps, "undo") < token);
        let revert = &steps[position(&steps, "revert-pull-request")];
        assert_eq!(
            revert["with"]["token"],
            "${{ steps.app-token.outputs.token }}"
        );
        assert_eq!(revert["with"]["branch"], "${{ steps.undo.outputs.head }}");
        assert_eq!(
            revert["with"]["body-path"],
            "${{ steps.undo.outputs.body_path }}"
        );
        let merge = &steps[position(&steps, "merge-revert")];
        assert_eq!(
            merge["env"]["PULL_REQUEST"],
            "${{ steps.revert-pull-request.outputs.pull-request-number }}"
        );

        let permissions = &rendered()["jobs"]["undo"]["permissions"];
        assert_eq!(permissions["contents"], "read");
        assert_eq!(permissions["pull-requests"], "read");
    }
}
