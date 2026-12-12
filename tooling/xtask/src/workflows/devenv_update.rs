// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Weekly refresh of the Nix inputs pinned in `devenv.lock`, and of everything
//! generated downstream of them.
//!
//! Renovate covers the language ecosystems on the same Monday cadence but has
//! no manager for `devenv.lock`, so nothing else moves these inputs.

use super::{
    WorkflowContext, actions, helpers, helpers::Environment, runners, steps, steps::Tools,
};
use crate::constants::{ACTIONS_DIR, DEVENV_UPDATE_BRANCH, WORKFLOWS_DIR};
use gh_workflow::{
    Environment as GhEnvironment, Event, Job, Level, Permissions, Schedule, StepOutput, Workflow,
    WorkflowDispatch,
};

/// 04:00 UTC on Mondays. `schedule` only fires on the default branch, which is
/// the only branch whose lockfile we want to move.
const CRON: &str = "0 4 * * 1";

const TITLE: &str = "chore(devenv): update locked inputs";

const BODY: &str = concat!(
    "Ran `devenv update`, then regenerated everything that derives from the ",
    "lockfile — devenv's `files.\"...\"` outputs, the mise config fragments, ",
    "and the workflows under `.github/workflows`.\n\n",
    "Opened by the weekly schedule in `xtask::workflows::devenv_update`. ",
    "Review the toolchain moves before merging; `check-generated` proves only ",
    "that the tree is self-consistent, not that the new versions work.\n\n",
    "If Gradle, Kotlin, or the Android Gradle Plugin moved, the Android build ",
    "fails dependency verification until `just android::verification-metadata` ",
    "has been run and its output committed on this branch.",
);

/// Sources and outputs the update is allowed to touch. Anything else the run
/// happens to dirty stays out of the commit.
fn paths(context: &WorkflowContext) -> Vec<String> {
    ["devenv.lock", WORKFLOWS_DIR, ACTIONS_DIR]
        .iter()
        .map(|path| (*path).to_owned())
        .chain(context.devenv_files.iter().cloned())
        .collect()
}

/// What the App token is allowed to do: push the branch, open the pull request,
/// and write workflow files. That last one is its own GitHub permission — an
/// update that moves the Android NDK or JDK regenerates `.github/workflows`,
/// and a token without it fails the push rather than the pull request.
const TOKEN_SCOPES: &[(&str, &str)] = &[
    ("contents", "write"),
    ("pull-requests", "write"),
    ("workflows", "write"),
];

pub fn workflow(context: &WorkflowContext) -> Workflow {
    let app_token = steps::app_token(TOKEN_SCOPES);
    let token = StepOutput::new_trusted(&app_token, "token");

    let update = Job::new("refresh devenv.lock and everything generated from it")
        // Only what `checkout` needs. The branch and the pull request are
        // pushed with the App token, which carries its own write scopes.
        .permissions(Permissions::default().contents(Level::Read))
        // Authenticates as the App, so the vault credential comes from the
        // automation environment.
        .environment(GhEnvironment::from(Environment::Ci))
        .runs_on(runners::LINUX)
        .add_step(steps::checkout())
        // devenv provides us with secretspec already.
        .add_step(actions::setup_nix(&["devenv"]))
        .add_step(steps::devenv_update())
        .add_step(steps::upload_lock())
        // Through the shell: `secretspec` and `op` are both devenv's here, and
        // nothing installs them any other way.
        .add_step(steps::botswain_credentials(Tools::Devenv))
        .add_step(app_token)
        .add_step(steps::create_pull_request(
            &token,
            DEVENV_UPDATE_BRANCH,
            TITLE,
            BODY,
            &paths(context),
        ));

    helpers::named_workflow("update devenv inputs")
        .on(Event::default()
            .schedule(vec![Schedule::new(CRON)])
            .workflow_dispatch(WorkflowDispatch::default()))
        // Queued rather than cancelled — a run killed between the push and the
        // pull request leaves the branch stranded.
        .concurrency(helpers::serialize("devenv-update"))
        .add_job(UPDATE_JOB, update)
        .add_job("prebake-linux", prebake("Linux", runners::LINUX))
        .add_job("prebake-macos", prebake("macOS", runners::MACOS))
}

const UPDATE_JOB: &str = "devenv-update";

/// What the prebake builds: the shell's derivations no public cache carries.
/// `mbx` is built from its own flake with the overrides in `devenv.nix`, so
/// every lock move changes its store path.
const PREBAKED: &[&str] = &["waypoints.mise.tools.mbx.package"];

/// Builds [`PREBAKED`] for one runner's system from the updated lock and pushes
/// it to the dev binary cache, so the first shell entered after the update
/// substitutes instead of compiling.
fn prebake(system: &str, runner: runners::Runner) -> Job {
    Job::new(format!("prebake the devenv closure for {system}"))
        .permissions(Permissions::default().contents(Level::Read))
        // The cachix token is resolved from the vault, whose credential comes
        // from the automation environment.
        .environment(GhEnvironment::from(Environment::Ci))
        .runs_on(runner)
        .add_needs(UPDATE_JOB)
        .add_step(steps::checkout())
        .add_step(actions::setup_nix(&["devenv"]))
        // after the setup, which installs devenv without entering the shell.
        .add_step(steps::download_lock())
        .add_step(steps::prebake(DEV_CACHE, PREBAKED))
}

/// The binary cache `devenv.nix` pulls from and the prebake writes to.
const DEV_CACHE: &str = "waypoints-dev";
