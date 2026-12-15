// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Shared expressions, secret handles, and concurrency groups.
//! Trigger plumbing shared by workflow modules.

use crate::{
    Platform,
    constants::{RELEASE_BOT, RELEASE_BOT_EMAIL},
    releases::version::NIGHTLY,
};
use gh_workflow::{
    Concurrency, Environment as WorkflowEnvironment, Expression, JobOutput, Permissions, Run, Step,
    Workflow,
};

macro_rules! secret {
    ($name:ident) => {
        pub const $name: &str = concat!("${{ secrets.", stringify!($name), " }}");
    };
}
macro_rules! env {
    ($name:ident) => {
        pub const $name: &str = concat!("${{ env.", stringify!($name), " }}");
    };
}

secret!(GITHUB_TOKEN);
secret!(OP_SERVICE_ACCOUNT_TOKEN);
env!(ANDROID_HOME);
env!(WP_BOTSWAIN_APP_ID);
env!(WP_BOTSWAIN_PRIVATE_KEY);

/// The R2 bucket every CI cache lives in — sccache's objects under `sccache/`,
/// directory snapshots under `dirs/`. Named for its one writer class rather
/// than its contents: only a job holding an environment's vault credential can
/// write to it, which is what lets a publishing job restore from it.
pub const CI_CACHE_BUCKET: &str = "ci-cache";

/// A secretspec profile CI resolves. Neither is ever resolved whole — see
/// [`Resolution`] for the scope that always narrows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    /// Signing material, one scope per platform.
    Release,
    /// Every non-signing credential CI uses, one scope per consumer.
    Ci,
}

impl Profile {
    /// The `--profile` secretspec is given.
    pub fn name(self) -> &'static str {
        match self {
            Profile::Release => "release",
            Profile::Ci => "ci",
        }
    }
}

/// One consumer's slice of the `ci` profile — the `[scopes.<name>]` in
/// `secretspec.toml` it resolves under.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CiScope {
    /// The build-cache store's endpoint and S3 key pair.
    Cache,
    /// The wp-botswain GitHub App a run authenticates as.
    Botswain,
    /// The token that writes the Nix binary cache.
    Cachix,
}

impl CiScope {
    pub fn name(self) -> &'static str {
        match self {
            CiScope::Cache => "cache",
            CiScope::Botswain => "botswain",
            CiScope::Cachix => "cachix",
        }
    }
}

/// What a step resolves: a CI-facing profile narrowed to one consumer's scope.
///
/// There is no unscoped variant on purpose. A resolution is the unit a job
/// receives, and the manifest's guarantee — one consumer, one set of secrets —
/// holds only while every resolution names its scope. Making the pair one value
/// is what keeps the generator from emitting `--profile ci` on its own.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Resolution {
    /// The release profile under one platform's signing scope.
    Release(Platform),
    /// The ci profile under one consumer's scope.
    Ci(CiScope),
}

impl Resolution {
    pub fn profile(self) -> Profile {
        match self {
            Resolution::Release(_) => Profile::Release,
            Resolution::Ci(_) => Profile::Ci,
        }
    }

    /// The `--scope` secretspec is given.
    pub fn scope(self) -> String {
        match self {
            Resolution::Release(platform) => platform.slug(),
            Resolution::Ci(scope) => scope.name().to_owned(),
        }
    }
}

/// A GitHub environment a job declares for the work it does. The vault
/// credential is read from it, so the environment is the reach boundary: a job
/// declares one, reads `OP_SERVICE_ACCOUNT_TOKEN` from it, and nothing at
/// repository scope answers to that name.
///
/// Declared by the job, not derived from what it resolves — the same `ci`
/// profile is resolved by builds under `App Release` and by automation under
/// `CI`. Both environments carry the same service account today; when they
/// diverge, nothing here changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Environment {
    /// Builds, signs, and publishes application artifacts.
    AppRelease,
    /// Authenticates as the automation identity.
    Ci,
}

impl Environment {
    pub fn name(self) -> &'static str {
        match self {
            Environment::AppRelease => "App Release",
            Environment::Ci => "CI",
        }
    }
}

impl From<Environment> for WorkflowEnvironment {
    fn from(environment: Environment) -> Self {
        WorkflowEnvironment {
            name: environment.name().to_owned(),
            url: None,
        }
    }
}

/// The vault's manifest alias, read from the job's declared environment. Set
/// on the resolving step and nowhere wider — a workflow-level value is what
/// used to force every shell entry, secret or not, onto a store the runner
/// could not read.
const PROVIDER: (&str, &str) = ("SECRETSPEC_PROVIDER", "${{ vars.SECRETSPEC_PROVIDER }}");

/// The vault credential, read from the job's declared environment.
const TOKEN: (&str, &str) = ("OP_SERVICE_ACCOUNT_TOKEN", OP_SERVICE_ACCOUNT_TOKEN);

/// Gives a step what it needs to resolve secrets from the vault. Every step
/// that runs `secretspec` against a CI-facing profile goes through here, so
/// the provider and the credential cannot be set one without the other.
pub fn resolving(step: Step<Run>) -> Step<Run> {
    step.add_env(PROVIDER).add_env(TOKEN)
}

/// The vault provider under a name devenv does not read, for a command that
/// passes it with `--provider`. The shell expands it, never the template: an
/// expression inside `run:` is what the workflow audit refuses.
const PROVIDER_ARG: (&str, &str) = ("VAULT_PROVIDER", PROVIDER.1);

/// The `--provider` value for a step [`naming_provider`] has prepared.
pub const PROVIDER_NAME: &str = "\"${VAULT_PROVIDER}\"";

/// Gives a step whose command carries [`PROVIDER_NAME`] the value it expands.
pub fn naming_provider(step: Step<Run>) -> Step<Run> {
    step.add_env(PROVIDER_ARG)
}

/// The credential alone, for a step whose command carries [`PROVIDER_NAME`]
/// itself. Needed under `devenv shell`: devenv resolves the shell's own
/// profile before the shell exists and honours `SECRETSPEC_PROVIDER` while
/// doing so, which would send it looking for `op` on a runner that only has
/// it inside the shell. The credential is inert to that resolution — the
/// shell's profile reads the environment — so it can stay on the step.
pub fn credentialed(step: Step<Run>) -> Step<Run> {
    step.add_env(TOKEN)
}

/// Pins JavaScript actions to Node 24; the runner otherwise falls back to its
/// own default, which they fail to start under.
pub const FORCE_NODE24: (&str, &str) = ("FORCE_JAVASCRIPT_ACTIONS_TO_NODE24", "true");

/// One run per ref, cancelling any already in flight. For checks only — a
/// cancelled release leaves published artifacts half-written.
pub fn one_run_per_ref(prefix: &str) -> Concurrency {
    Concurrency::default()
        .group(format!("{prefix}-${{{{ github.ref }}}}"))
        .cancel_in_progress(true)
}

/// One run at a time, queued rather than cancelled.
pub fn serialize(group: &str) -> Concurrency {
    Concurrency::default()
        .group(group.to_owned())
        .cancel_in_progress(false)
}

pub fn named_workflow(name: impl ToString) -> Workflow {
    Workflow::new(name)
        // Blank, so nothing inherits by accident: every job states its own.
        .permissions(Permissions::default())
        .add_env(FORCE_NODE24)
}

// ── Release-run expressions ─────────────────────────────────────────────────

/// The tag the run was triggered with — the pushed ref, or the dispatch's
/// `tag` input — unwrapped for `if:`, which is already an expression context.
/// What preview's and stable's planner is handed, and what the index records.
pub fn triggering_tag_expr() -> String {
    "github.event_name == 'push' && github.ref_name || inputs.tag".to_owned()
}

/// [`triggering_tag_expr`], wrapped for use as a `with:` or `env:` value.
pub fn triggering_tag() -> String {
    format!("${{{{ {} }}}}", triggering_tag_expr())
}

/// The planner's tag, wrapped for use as a `with:` or `env:` value.
pub fn tag(tag: &JobOutput) -> String {
    format!("${{{{ {} }}}}", tag.expr())
}

/// True when this run has a tag to publish, or to rehearse publishing: a
/// quiet or taken nightly has none.
pub fn tag_condition(tag: &JobOutput) -> Expression {
    Expression::new(format!("{} != ''", tag.expr()))
}

/// True on a rehearsal: the gate on every dry counterpart.
pub fn rehearsing(dry_run: &JobOutput) -> Expression {
    Expression::new(format!("{} == 'true'", dry_run.expr()))
}

/// True on a real run: the gate on every write that reaches past the run's
/// own artifacts.
pub fn not_rehearsing(dry_run: &JobOutput) -> Expression {
    Expression::new(format!("{} != 'true'", dry_run.expr()))
}

/// True when the run has a tag and is not a rehearsal: a real write that
/// also needs something to publish.
pub fn publishing(tag: &JobOutput, dry_run: &JobOutput) -> Expression {
    Expression::new(format!(
        "{} != '' && {} != 'true'",
        tag.expr(),
        dry_run.expr()
    ))
}

/// The full set of choices offered by the `platforms` dispatch input.
pub fn dispatch_platforms() -> Vec<&'static str> {
    vec![
        "All", "Desktop", "macOS", "Linux", "Windows", "Mobile", "Android", "iOS",
    ]
}

/// Whether the `platforms` input selects `platform`: a job answers to `All`,
/// its group (`Desktop`/`Mobile`), and its own label. The builder's whole
/// gate, since it builds whatever its caller asks for.
pub fn selected(platform: Platform) -> String {
    let group = match &platform {
        Platform::Android | Platform::iOS => "Mobile",
        Platform::Linux | Platform::macOS | Platform::Windows => "Desktop",
    };
    let labels = ["All", group, &platform.dispatch_label()];
    let choices = labels
        .iter()
        .map(|label| format!("\"{label}\""))
        .collect::<Vec<_>>()
        .join(",");
    format!("contains(fromJson('[{choices}]'), inputs.platforms)")
}

/// The ref a release run works on: the pushed tag, the dispatched tag, or
/// the commit a rehearsal without a tag runs on. Wrapped for a `with:` value.
pub fn release_ref() -> String {
    format!("${{{{ {} || github.sha }}}}", triggering_tag_expr())
}

/// True when the run is a tag's own push: the one case a withdrawal deletes
/// the tag.
pub fn pushed() -> Expression {
    Expression::new("github.event_name == 'push'")
}

/// True when the run is the push of a tag a version write declared — any
/// tag but a nightly's: the case a withdrawal reverts that write on its
/// series. Read from the pushed tag rather than the builder's outputs, since
/// the builder may be what failed.
pub fn pushed_with_a_write() -> Expression {
    Expression::new(format!(
        "github.event_name == 'push' && !contains(github.ref_name, '-{NIGHTLY}')"
    ))
}

/// The concurrency group the bump, the release, and the undo dispatch share:
/// one release cycle runs at a time, queued rather than cancelled, so no bump
/// lands a write over one a running release may yet revert.
pub const RELEASE_CYCLE: &str = "release-cycle";

pub(crate) trait BotswainGitIdentity {
    fn with_botswain_git_identity(self) -> Self;
}

impl BotswainGitIdentity for Step<Run> {
    fn with_botswain_git_identity(self) -> Self {
        self.add_env(("GIT_AUTHOR_NAME", RELEASE_BOT))
            .add_env(("GIT_COMMITTER_NAME", RELEASE_BOT))
            .add_env(("GIT_AUTHOR_EMAIL", RELEASE_BOT_EMAIL))
            .add_env(("GIT_COMMITTER_EMAIL", RELEASE_BOT_EMAIL))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use strum::IntoEnumIterator;

    /// The scope names are what `secretspec.toml` declares under `[scopes]`;
    /// a rename on either side has to show up here.
    #[test]
    fn every_resolution_names_a_declared_scope() {
        let manifest = std::fs::read_to_string(
            std::path::Path::new(std::env!("CARGO_MANIFEST_DIR")).join("../../secretspec.toml"),
        )
        .expect("secretspec.toml");
        let resolutions = Platform::iter().map(Resolution::Release).chain([
            Resolution::Ci(CiScope::Cache),
            Resolution::Ci(CiScope::Botswain),
        ]);
        for resolution in resolutions {
            let header = format!("[scopes.{}]", resolution.scope());
            assert!(manifest.contains(&header), "no {header}");
            let profile = format!("[profiles.{}]", resolution.profile().name());
            assert!(manifest.contains(&profile), "no {profile}");
        }
    }
}
