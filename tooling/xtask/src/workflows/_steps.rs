// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Step constructors shared across workflows. Each returns a labelled step
//! ready to drop into a job.

use super::helpers::{
    self, CI_CACHE_BUCKET, CiScope, GITHUB_TOKEN, Resolution, WP_BOTSWAIN_APP_ID,
    WP_BOTSWAIN_PRIVATE_KEY,
};
use super::{Artifact, TestSuite};
use crate::{
    Platform,
    constants::{ACTIONS_DIR, GITHUB_DIR, LOCKFILE, STAGE_DIR},
};
use gh_workflow::{Expression, FluentBuilder, JobOutput, Run, Step, StepOutput, Use};
use indoc::{formatdoc, indoc};

/// A `uses:` reference — `{owner}/{repo}@{sha}`. Pinning to the hash rather
/// than a tag means a retagged (compromised) release cannot reach CI on its
/// own. Each call site carries a `// {version}` comment beside the sha naming
/// the release it was resolved from; the custom manager in
/// `.github/renovate.json5` matches the pair and moves them together.
pub struct Action {
    owner: &'static str,
    repo: &'static str,
    sha: &'static str,
}

impl Action {
    pub const fn new(owner: &'static str, repo: &'static str, sha: &'static str) -> Self {
        Self { owner, repo, sha }
    }

    /// A `Step<Use>` invoking this action, labelled `name`.
    pub fn step(&self, name: impl ToString) -> Step<Use> {
        Step::new(name).uses(self.owner, self.repo, self.sha)
    }
}

impl From<Action> for Step<Use> {
    fn from(a: Action) -> Self {
        Step::new(a.repo).uses(a.owner, a.repo, a.sha)
    }
}

/// A `uses:` reference to a generated action under [`ACTIONS_DIR`], in the
/// self-repository form: it resolves to the running commit, so no checkout
/// has to precede it and no ref can point it elsewhere.
pub fn local_action(name: &str, label: impl ToString) -> Step<Use> {
    Step::new(label)
        .uses_path(format!("$/{ACTIONS_DIR}/{name}"))
        .id(name)
}

pub fn checkout() -> Step<Use> {
    Action::new(
        "actions",
        "checkout",
        "d23441a48e516b6c34aea4fa41551a30e30af803", // v6
    )
    .step("Checkout")
    .with(("persist-credentials", false))
    .id("checkout")
}

pub fn install_nix() -> Step<Use> {
    Action::new(
        "cachix",
        "install-nix-action",
        "13d8dd58da0234aa297dedd986986ccb8e7f3e24", // v31
    )
    .step("Install Nix")
    .id("setup-nix")
}

/// Reads (and, given a token, writes) the named Cachix binary cache.
pub fn cachix(cache: &str) -> Step<Use> {
    Action::new(
        "cachix",
        "cachix-action",
        "5f2d7c5294214f71b873db4b969586b980625e71", // v17
    )
    .step(format!("Use the {cache} binary cache"))
    .id(format!("setup-{cache}-cachix"))
    .add_with(("name", cache))
}

/// Installs flake outputs into the ambient profile, for tools needed *before*
/// the devenv shell can be entered. The package list is the setup action's
/// input: it reaches the install through the environment, space-separated,
/// so no name is spliced into the command line.
pub fn nix_profile_install(packages: &str) -> Step<Run> {
    let script = indoc! {r#"
        refs=()
        for package in ${PACKAGES}; do refs+=("nixpkgs#${package}"); done
        nix profile install "${refs[@]}"
    "#}
    .trim_end();

    Step::new("Install the profile packages")
        .run(script)
        .shell("bash")
        .add_env(("PACKAGES", packages))
        .id("setup-nix-profile")
}

/// Runs a `just` recipe, the way it runs locally: inside the devenv shell.
///
/// The wrapper is not a convenience. `just` resolves every `mod` file at *parse*
/// time, and `src/justfile` opens with `env("TAURI_APP_PATH")`, so a bare
/// `just <recipe>` dies before any recipe body executes — however carefully that
/// body shells into devenv itself. The failure names the module, not the recipe,
/// which is what hid it: `check-generated` was red from 2026-09-25 on this
/// alone, so the check that would have caught stale generated files was itself
/// the stale one.
pub fn just(recipe: &str) -> Step<Run> {
    Step::new(format!("just {recipe}"))
        .run(format!("devenv shell -- just {recipe}"))
        .shell("bash")
        .id(recipe)
}

/// Audits every workflow and every generated action with zizmor, the check
/// `hk` runs locally. The token lets its online audits (impostor commits,
/// known-vulnerable actions) query GitHub.
pub fn zizmor() -> Step<Run> {
    Step::new("Audit the workflows")
        .run(format!("zizmor {GITHUB_DIR}"))
        .shell("bash")
        .id("zizmor")
        .add_env(("GH_TOKEN", "${{ github.token }}"))
}

pub fn cargo_deny_licenses() -> Step<Run> {
    Step::new("Check dependency licenses")
        .run("cargo deny check licenses")
        .shell("bash")
        .id("cargo-deny-licenses")
}

/// How a workflow step invokes an `xtask` subcommand: the `cargo ci-task`
/// alias in `.cargo/config.toml`, the same binary as `cargo ci-task` without
/// the `local-dev` feature, so no job compiles the dev server or the icon
/// renderer.
pub const CI_TASK: &str = "cargo ci-task";

/// Runs an `xtask` subcommand via [`CI_TASK`].
///
/// Values are quoted: several carry a `${{ }}` expression, which is substituted
/// before the shell sees the line.
pub fn cargo_xtask(subcommand: &str, args: &[(&str, Option<&str>)]) -> Step<Run> {
    let command = args.iter().fold(
        format!("{CI_TASK} {subcommand}"),
        |command, (flag, value)| {
            if let Some(arg) = value {
                format!("{command} {flag} \"{arg}\"")
            } else {
                format!("{command} {flag}")
            }
        },
    );

    Step::new(format!("{CI_TASK} {subcommand}"))
        .run(command)
        .shell("bash")
}

/// Refreshes the pinned Nix inputs, then rebuilds everything downstream of
/// them.
///
/// `devenv update` moves `devenv.lock`, which moves tool versions, which moves
/// devenv's own generated files — and, because `WorkflowContext` reads the
/// Android NDK and JDK versions back out of devenv, the workflows too. Entering
/// the shell is what regenerates devenv's outputs, so the `cargo ci-task` call
/// covers both halves. Committing the lockfile alone would open a pull request
/// that fails its own `check-generated`.
pub fn devenv_update() -> Step<Run> {
    let cmd = indoc! {r#"
        devenv update
        devenv shell cargo ci-task generate workflows
    "#}
    .trim_end();

    Step::new("Update devenv inputs")
        .run(cmd)
        .shell("bash")
        .add_env(("SECRETSPEC_REASON", "devenv update refreshes locked inputs and regenerates devenv- and xtask-managed files; no secret values are read"))
        .id("devenv-update")
}

/// Mints a short-lived installation token for the `wp-botswain` GitHub App,
/// narrowed to `permissions` — pairs of a `permission-<name>` suffix and the
/// level to grant it.
///
/// Automation authenticates as the App rather than through `GITHUB_TOKEN`
/// because a pull request opened by `GITHUB_TOKEN` deliberately raises no
/// `pull_request` event — the checks that justify the pull request would never
/// run on it. Scoping is not optional: an unnarrowed token inherits the whole
/// installation's grant, which `zizmor` fails the workflow over.
pub fn app_token(permissions: &[(&str, &str)]) -> Step<Use> {
    permissions.iter().fold(
        Action::new(
            "actions",
            "create-github-app-token",
            "bcd2ba49218906704ab6c1aa796996da409d3eb1", // v3.2.0
        )
        .step("Mint a wp-botswain token")
        .id("app-token")
        .add_with(("app-id", WP_BOTSWAIN_APP_ID))
        .add_with(("private-key", WP_BOTSWAIN_PRIVATE_KEY)),
        |step, (scope, level)| step.add_with((format!("permission-{scope}"), *level)),
    )
}

/// Publishes the wp-botswain App credentials into the job environment, for
/// [`app_token`] to read. Resolves the `ci` profile's `botswain` scope and
/// nothing else.
pub(crate) fn botswain_credentials(tools: Tools) -> Step<Run> {
    let spec = SecretSpec::export()
        .resolving(Resolution::Ci(CiScope::Botswain))
        .with_reason(
            "CI resolves the ci profile's botswain scope to authenticate as the App it names",
        );
    match tools {
        Tools::Mise => spec,
        Tools::Devenv => spec.inside_devenv(),
    }
    .into()
}

/// The artifact that carries `devenv.lock` from the job that moved it to the
/// jobs that build from it.
const DEVENV_LOCK_ARTIFACT: &str = "devenv-lock";

/// Saves the updated `devenv.lock` for the prebake jobs, which run on other
/// runners and check out the unmoved tree.
pub fn upload_lock() -> Step<Use> {
    upload_artifact_action()
        .step("Upload devenv.lock")
        .add_with(("name", DEVENV_LOCK_ARTIFACT))
        .add_with(("path", "devenv.lock"))
        .add_with(("if-no-files-found", "error"))
        .id("upload-lock")
}

/// Puts the updated `devenv.lock` over the checkout's, so what gets built and
/// pushed is what the pull request proposes.
pub fn download_lock() -> Step<Use> {
    download_artifact_action()
        .step("Download devenv.lock")
        .add_with(("name", DEVENV_LOCK_ARTIFACT))
        .add_with(("path", "."))
        .id("download-lock")
}

/// Builds `attributes` of `devenv.nix` for the runner's own system and pushes
/// their closures to `cache`. The token reaches `cachix` through the wrap and
/// nothing else; `devenv build` itself resolves no secret, so it runs in the
/// substitution, before the wrap. The store paths are picked out of devenv's
/// JSON by shape, which keeps the step free of a JSON tool on the bare runner.
pub(crate) fn prebake(cache: &str, attributes: &[&str]) -> Step<Run> {
    let step: Step<Run> = SecretSpec::run(format!(
        r#"cachix push "${{CACHE}}" $(devenv build ${{ATTRIBUTES}} | grep -o '/nix/store/[^"]*')"#
    ))
    .resolving(Resolution::Ci(CiScope::Cachix))
    .inside_devenv()
    .with_reason("the prebake pushes the shell's rebuilt derivations to the binary cache; cachix alone holds the token")
    .into();
    step.name("Build and push to the binary cache")
        .add_env(("CACHE", cache))
        .add_env(("ATTRIBUTES", attributes.join(" ")))
        .id("prebake")
}

/// Opens a pull request from whatever the preceding steps left in the tree,
/// restricted to `paths`.
///
/// `branch` is reused across runs, so a still-unmerged update is refreshed in
/// place instead of stacking a second pull request behind the first. Commits go
/// through the API (`sign-commits`), which is what makes them show up verified
/// rather than as an unsigned push from a bot.
pub fn create_pull_request(
    token: &StepOutput,
    branch: &str,
    title: &str,
    body: &str,
    paths: &[String],
) -> Step<Use> {
    pull_request(token, branch, title, ("body", body), paths)
}

/// [`create_pull_request`] with its body read from a file at `body_path`: a
/// summary's per-group headers span lines, which a step output cannot carry.
pub fn create_pull_request_from_file(
    token: &StepOutput,
    branch: &str,
    title: &str,
    body_path: &str,
    paths: &[String],
) -> Step<Use> {
    pull_request(token, branch, title, ("body-path", body_path), paths)
}

fn pull_request(
    token: &StepOutput,
    branch: &str,
    title: &str,
    body: (&str, &str),
    paths: &[String],
) -> Step<Use> {
    Action::new(
        "peter-evans",
        "create-pull-request",
        "5f6978faf089d4d20b00c7766989d076bb2fc7f1", // v8.1.1
    )
    .step("Open a pull request")
    .id("create-pull-request")
    .add_with(("token", token.to_string()))
    .add_with(("branch", branch))
    .add_with(("delete-branch", true))
    .add_with(("sign-commits", true))
    .add_with(("title", title))
    .add_with(body)
    .add_with(("commit-message", title))
    .add_with(("add-paths", paths.join("\n")))
}

/// The pull request a bot write left for [`create_pull_request`], as the outputs
/// `xtask` publishes for it: `head`, `title`, and `paths`.
pub(crate) fn land_write<T>(
    writer: &Step<T>,
    token: &StepOutput,
    id: &str,
    body: &str,
) -> Step<Use> {
    let output = |name| StepOutput::new_trusted(writer, name).to_string();
    create_pull_request(
        token,
        &output("head"),
        &output("title"),
        body,
        &[output("paths")],
    )
    .id(id)
}

/// [`land_write`] with the body read from the file `writer` published as
/// `body_path`.
pub(crate) fn land_write_from_file<T>(writer: &Step<T>, token: &StepOutput, id: &str) -> Step<Use> {
    let output = |name| StepOutput::new_trusted(writer, name).to_string();
    create_pull_request_from_file(
        token,
        &output("head"),
        &output("title"),
        &output("body_path"),
        &[output("paths")],
    )
    .id(id)
}

/// One landing command. Its values travel through the environment rather
/// than the command line.
fn release_command(command: &str, flags: &str, tools: Tools) -> Step<Run> {
    let step = Step::new(format!("{CI_TASK} release {command}"))
        .run(tools.command(&format!("{CI_TASK} release {command} {flags}")))
        .shell("bash");
    match tools {
        Tools::Mise => step,
        Tools::Devenv => step.add_env((
            "SECRETSPEC_REASON",
            format!(
                "release {command} drives a pull request through the GitHub API; no secret values are read"
            ),
        )),
    }
}

/// Lands the pull request: has GitHub merge it once its required checks pass,
/// under the App token, then waits for the merge under the runner's own
/// token — the checks can outlast an App token, and looking needs no more —
/// and publishes the merge commit. Stands down when the number is empty: the
/// pull-request step had nothing to commit, or did not run.
pub(crate) fn merge(pull_request: &StepOutput, token: &StepOutput, tools: Tools) -> Step<Run> {
    release_command("merge", r#"--pull-request "${PULL_REQUEST}""#, tools)
        .if_condition(Expression::new(format!("{} != ''", pull_request.expr())))
        .add_env(("PULL_REQUEST", pull_request.to_string()))
        .add_env(("GH_TOKEN", token.to_string()))
        .add_env(("GITHUB_TOKEN", GITHUB_TOKEN))
}

/// [`merge`] without the wait: the entry is landed and left.
pub(crate) fn merge_without_waiting(
    pull_request: &StepOutput,
    token: &StepOutput,
    tools: Tools,
) -> Step<Run> {
    release_command(
        "merge",
        r#"--pull-request "${PULL_REQUEST}" --no-wait"#,
        tools,
    )
    .if_condition(Expression::new(format!("{} != ''", pull_request.expr())))
    .add_env(("PULL_REQUEST", pull_request.to_string()))
    .add_env(("GH_TOKEN", token.to_string()))
}

/// Tags the merge commit [`merge`] found: one tag, or every library tag a cut
/// minted, comma-separated as the planner publishes them. The App token is
/// what raises each tag's `push` event, and it must be one minted after the
/// wait.
pub(crate) fn tag(tags: &StepOutput, commit: &StepOutput, token: &StepOutput) -> Step<Run> {
    release_command(
        "tag",
        r#"--tags "${TAGS}" --commit "${COMMIT}""#,
        Tools::Mise,
    )
    .add_env(("TAGS", tags.to_string()))
    .add_env(("COMMIT", commit.to_string()))
    .add_env(("GH_TOKEN", token.to_string()))
}

/// Opens a cut's series at the merge commit its main pull request landed as,
/// with the app's version written on it, and publishes the series' landing
/// for the pull-request step.
pub(crate) fn open_series(
    version: &StepOutput,
    commit: &StepOutput,
    token: &StepOutput,
) -> Step<Run> {
    release_command(
        "open-series",
        r#"--version "${VERSION}" --commit "${COMMIT}""#,
        Tools::Mise,
    )
    .id("open-series")
    .add_env(("VERSION", version.to_string()))
    .add_env(("COMMIT", commit.to_string()))
    .add_env(("GH_TOKEN", token.to_string()))
}

/// Installs the whole toolchain — node, pnpm, just, sops, age, yq, nu, and
/// rust with every cross-compilation target, read from `rust-toolchain.toml`.
///
/// Pinned to the mise devenv provides — the one that writes
/// `.config/mise/mise.lock`. Unpinned, the action installs whatever released most
/// recently, so a committed lockfile is only as reproducible as an upstream
/// release schedule. The version and the cache switch are the setup action's
/// inputs; the cache is an expression here, so the suppression it may need
/// is always carried.
pub fn setup_mise(version: &str, cache: &str) -> Step<Use> {
    Action::new(
        "jdx",
        "mise-action",
        "7e2b3c3d1450331892809a84e22e30e3f52c1e92", // v5.5.0
    )
    .step("Setup mise")
    .id("setup-mise")
    .add_with(("version", version))
    .add_with(("cache", cache))
    .zizmor_ignore(
        "cache-poisoning",
        "mise's install cache under GitHub's default write rules, tools pinned by mise.lock",
    )
}

/// Persists mise-action's trust of the workspace config in mise's state under
/// `HOME`, where a launcher that clears the environment cannot drop it: Tauri
/// runs xcodebuild with `HOME` and `PATH` alone. mise keys trust by config
/// root, so this is the surface `MISE_TRUSTED_CONFIG_PATHS` already grants.
/// The config is named: under that variable a bare `mise trust` finds the
/// workspace already trusted and records the home directory instead.
pub(crate) fn trust_mise_config() -> Step<Run> {
    Step::new("Trust the workspace's mise config")
        .run("mise trust --quiet .config/mise.toml")
        .shell("bash")
        .id("trust-mise-config")
}

/// Restores compiled registry dependencies between runs.
///
/// Written only from `main`: caches are branch-scoped with fallback to the
/// default branch, so one warm entry there serves every branch.
pub(crate) fn rust_cache() -> Step<Use> {
    Action::new(
        "Swatinem",
        "rust-cache",
        "6323deb102c322ba6fcbdcafc7e3dddab59af2b6", // v2
    )
    .step("Cache Rust dependencies")
    .id("rust-cache")
    .add_with(("save-if", "${{ github.ref == 'refs/heads/main' }}"))
    .zizmor_ignore(
        "cache-poisoning",
        "written only from main (save-if), restored by test jobs that publish nothing",
    )
}

pub fn pnpm_install() -> Step<Run> {
    Step::new("Install JS deps")
        .run("pnpm install --frozen-lockfile")
        .shell("bash")
        .id("pnpm-install")
}

/// Where a build job keeps the pnpm store: one expression on every platform,
/// so the snapshot restores to the place it was saved from.
pub(crate) const PNPM_STORE: &str = "${RUNNER_TEMP}/pnpm-store";

/// Pins the pnpm store for every pnpm invocation in the job — the install
/// step's and the ones the build spawns (`nuxi generate` runs one) — by
/// writing `storeDir` into pnpm's global `config.yaml` at its per-OS path.
/// That file is the one place pnpm 11 reads machine-level settings from:
/// `.npmrc` carries auth and registry only, `pnpm-workspace.yaml` refuses
/// `storeDir`, `npm_config_*` is not read, and `pnpm config set --global`
/// refuses to run until `pnpm setup` has put its bin directory on `PATH`.
/// Pinned by flag on the install step alone, the build's own install saw a
/// different store, asked to purge `node_modules`, and in the clean room —
/// where `CI` does not cross — had no TTY to ask on (third rollout run).
pub(crate) fn pin_pnpm_store() -> Step<Run> {
    let script = indoc! {r#"
        case "${RUNNER_OS}" in
          macOS) dir="${HOME}/Library/Preferences/pnpm" ;;
          Linux) dir="${XDG_CONFIG_HOME:-${HOME}/.config}/pnpm" ;;
          Windows) dir="${LOCALAPPDATA}/pnpm/config" ;;
          *) echo "::error::no pnpm config path for ${RUNNER_OS}"; exit 1 ;;
        esac
        mkdir -p "${dir}"
        printf 'storeDir: %s\n' "{store}" >> "${dir}/config.yaml"
        echo "pnpm store pinned to {store} in ${dir}/config.yaml"
    "#}
    .trim_end()
    .replace("{store}", PNPM_STORE);

    Step::new("Pin the pnpm store")
        .run(script)
        .shell("bash")
        .id("pnpm-store-dir")
}

/// Reclaims preinstalled toolchains the Ubuntu runner image ships and this
/// workspace never uses. A debug test build of the whole workspace is large
/// enough to exhaust a stock image part-way through linking, which surfaces as
/// `No space left on device` from whichever crate happened to be writing.
///
/// `drop_android` is a parameter rather than an assumption: the Android build
/// job also runs on Linux, and the runtime this removes is exactly what it
/// needs. Callers that build for Android pass `false`; the setup action
/// passes the expression over its input.
///
/// Every input is set explicitly rather than left to the action's defaults, so
/// bumping the pin cannot change what gets deleted without the diff saying so.
/// The two that are off:
///
/// - `preinstalled-runtimes` removes Node, Go, Python and Ruby, which would
///   strand any `setup-*` action on a re-download and possibly a version that
///   is no longer published.
/// - `swap-storage` removes the swapfile; upstream warns that jobs needing swap
///   are then killed under memory pressure with no error naming the cause,
///   which is a poor trade against Rust link steps.
///
/// `large-packages` costs a couple of minutes of apt removals. Worth it while
/// the alternative is a job that cannot finish.
pub fn free_disk_space(drop_android: impl ToString) -> Step<Use> {
    Action::new(
        "jlumbroso",
        "free-disk-space",
        "ceedf095f4ec1a097402bc6bd80831f2e1a6fde6", // v2.0.0
    )
    .step("Free runner disk space")
    .add_with(("android", drop_android.to_string()))
    .add_with(("dotnet", "true"))
    .add_with(("haskell", "true"))
    .add_with(("large-packages", "true"))
    .add_with(("docker-images", "true"))
    .add_with(("preinstalled-runtimes", "false"))
    .add_with(("swap-storage", "false"))
    .id("free-disk")
}

/// Tauri's Linux backend is WebKitGTK, which the runner image does not carry.
pub fn install_linux_deps() -> Step<Run> {
    Step::new("Install system deps (Linux)")
        .run(
            indoc! {"
            sudo apt-get update
            sudo apt-get install -y libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf
        "}
            .trim_end(),
        )
        .shell("bash")
        .id("linux-deps")
}

pub fn setup_java(major: &str) -> Step<Use> {
    Action::new(
        "actions",
        "setup-java",
        "b6effb05e454b25005698d916606bdc6ffcbf961", // v5
    )
    .step("Setup Java")
    .add_with(("distribution", "zulu"))
    .add_with(("java-version", major))
    .id("setup-java")
}

pub fn setup_android_sdk() -> Step<Use> {
    Action::new(
        "android-actions",
        "setup-android",
        "40fd30fb8d7440372e1316f5d1809ec01dcd3699", // v4
    )
    .step("Setup Android SDK")
    .add_with(("accept-android-sdk-licenses", "true"))
    .add_with(("log-accepted-android-sdk-licenses", "true"))
    .add_with(("packages", "platform-tools"))
    .id("setup-android-sdk")
}

pub fn install_ndk(version: &str) -> Step<Run> {
    Step::new("Install Android NDK")
        .run(format!("sdkmanager \"ndk;{version}\""))
        .id("setup-android-ndk")
}

/// Builds via the same `just` recipe used locally.
///
/// That recipe wraps the build in `secretspec run`, so signing material reaches
/// only the build process and never `$GITHUB_ENV`, which later steps inherit.
/// CI supplies just the credential that unlocks the vault, through the
/// environment — the only channel that reaches a `secretspec` call inside a
/// justfile.
///
/// `flavor` is a channel's name, or an expression over the describing job's
/// outputs; either way it reaches the recipe through the environment.
pub fn build(platform: Platform, flavor: &str) -> Step<Run> {
    let step = Step::new(format!("Build {platform}"))
        .run(format!(
            r#"just tauri::build {slug} "${{FLAVOR}}""#,
            slug = platform.slug(),
        ))
        .shell("bash")
        .add_env(("FLAVOR", flavor))
        .id("build-recipe");
    helpers::resolving(step)
}

/// Where a job's tools come from — `sccache`, `rclone`, `xcache`, and the
/// `secretspec` and `op` that wrap them. The build and planner jobs install
/// theirs through mise and run commands bare; a job entered through the devenv
/// shell (the release index, like `check-generated`) runs every command as
/// `devenv shell -- …`, and its provider travels on the command line rather
/// than the step environment — see [`helpers::credentialed`] for why.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tools {
    Mise,
    Devenv,
}

impl Tools {
    /// `command`, run where the tools are.
    pub(crate) fn command(self, command: &str) -> String {
        match self {
            Tools::Mise => command.to_owned(),
            Tools::Devenv => format!("devenv shell -- {command}"),
        }
    }

    /// The provider and credential a resolving step carries, as the toolchain
    /// allows: both on the step under mise, the credential alone under devenv.
    fn resolving(self, step: Step<Run>) -> Step<Run> {
        match self {
            Tools::Mise => helpers::resolving(step),
            Tools::Devenv => helpers::credentialed(step),
        }
    }
}

/// Starts the sccache server for the job, holding the store credential.
///
/// The server is what reads and writes the bucket; the client cargo invokes as
/// its rustc wrapper only talks to it over a local port. Starting it here, under
/// a `secretspec run` of the cache scope, is what lets the build itself run
/// with no credential at all — see [`with_sccache`]. The store coordinates are
/// configuration and sit on the step where a reader can see them; the endpoint
/// and key pair arrive through the wrap and are visible to nothing else.
///
/// A failed start is tolerated: sccache 0.17 refuses to start when its storage
/// check fails, and a cache outage must cost time, not the release. With no
/// server listening, the first `rustc` auto-starts one from the build's
/// credential-free environment, which caches to local disk — the stats step
/// shows `Cache location  Local disk` instead of the bucket, which is how a
/// degraded run is told from a healthy one. `SCCACHE_IDLE_TIMEOUT=0` keeps the
/// server alive through the steps between here and the first compile; the
/// stats step stops it. The server detaches from the shell that started it,
/// so one started inside `devenv shell` outlives that shell's exit.
pub(crate) fn sccache_start(tools: Tools) -> Step<Run> {
    // Single quotes: an escaped double quote inside a YAML scalar is rewritten
    // by the formatter, which would leave the generated file never in sync.
    let spec = SecretSpec::run(concat!(
        "sccache --start-server || echo ",
        "'::warning::sccache server failed to start; this build compiles without the remote cache'",
    ))
    .resolving(Resolution::Ci(CiScope::Cache))
    .with_reason(concat!(
        "the compiler cache server reads and writes the ci-cache bucket for the length ",
        "of the job; it alone holds the credential",
    ));
    let spec = match tools {
        Tools::Mise => spec,
        Tools::Devenv => spec.inside_devenv(),
    };

    Into::<Step<Run>>::into(spec)
        .name("Start the compiler cache")
        .id("sccache-start")
        .add_env(("SCCACHE_BUCKET", CI_CACHE_BUCKET))
        .add_env(("SCCACHE_S3_KEY_PREFIX", "sccache/"))
        .add_env(("SCCACHE_REGION", "auto"))
        .add_env(("SCCACHE_IDLE_TIMEOUT", "0"))
}

/// Routes the build's compilation through the sccache server [`sccache_start`]
/// left running. The only place the wrapper is enabled, so a job cannot wrap
/// the compiler without the server start the guard looks for.
///
/// The wrapper name is all the client needs: it carries no store configuration.
/// Cargo reads it as `RUSTC_WRAPPER` or `CARGO_BUILD_RUSTC_WRAPPER`; the
/// `CARGO_` spelling is the one the Tauri CLI forwards into the cargo Xcode
/// runs for iOS, which inherits nothing else of this step's environment. The
/// client's other setting — compile directly if the server goes away, rather
/// than fail — is `SCCACHE_IGNORE_SERVER_IO_ERROR` in `.config/cargo.toml`'s
/// `[env]`, which reaches every rustc and build-script process on that path
/// too.
pub(crate) fn with_sccache(step: Step<Run>) -> Step<Run> {
    step.add_env(("CARGO_BUILD_RUSTC_WRAPPER", "sccache"))
}

/// Prints what the compiler cache did — hits, misses, errors, and the store it
/// used — then stops the server so the credential it held is gone before the
/// upload steps run. Unconditional: a build that failed because of the store is
/// exactly the one whose report is wanted. Needs no credential; both commands
/// talk to the local port.
pub(crate) fn sccache_stats(tools: Tools) -> Step<Run> {
    let commands = ["sccache --show-stats", "sccache --stop-server"]
        .map(|command| tools.command(command))
        .join("\n");

    Step::new("Report the compiler cache")
        .run(commands)
        .shell("bash")
        .if_condition(Expression::new("always()"))
        .id("sccache-stats")
}

/// What a directory snapshot's key hashes.
pub(crate) enum CacheKey {
    /// Committed files that pin the directory's contents, hashed by the runner
    /// with `hashFiles()` so the key is computed identically on every platform
    /// and never baked into the YAML.
    Files(&'static [&'static str]),
    /// A version string, for a directory pinned by a declared version rather
    /// than a manifest.
    Literal(String),
}

/// A directory the build would otherwise fetch, snapshotted into the store as
/// `dirs/<key>.tar.gz` under a key derived from what pins its contents. An
/// entry is written once and never overwritten, so a key names one immutable
/// snapshot — a faithful stand-in for the fetch only because every manifest
/// here carries content hashes (pnpm's integrity fields, `Cargo.lock`'s
/// checksums, Gradle's verification metadata, `sdkmanager`'s package digests).
pub(crate) struct CachedDir {
    /// Names the step ids (`cache-restore-<name>`, `cache-save-<name>`) and
    /// leads the key.
    pub name: &'static str,
    /// Where the directory lives on the runner, as a bash expression.
    pub path: String,
    pub key: CacheKey,
}

impl CachedDir {
    /// `<name>-<os>-<arch>-<hash or version>`: an object name in the bucket.
    fn key(&self) -> String {
        let pin = match &self.key {
            CacheKey::Files(files) => {
                let quoted = files
                    .iter()
                    .map(|file| format!("'{file}'"))
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("${{{{ hashFiles({quoted}) }}}}")
            }
            CacheKey::Literal(version) => version.clone(),
        };
        format!(
            "{name}-${{{{ runner.os }}}}-${{{{ runner.arch }}}}-{pin}",
            name = self.name
        )
    }

    fn restore_id(&self) -> String {
        format!("cache-restore-{}", self.name)
    }
}

/// Where cargo keeps its home on a mise job, as a bash expression. Set in
/// every such job's environment, so no `:-` default: a `:` in the command
/// makes the YAML serializer quote the scalar, and the formatter then rewrites
/// its escapes, leaving the generated file never in sync. A job entered through
/// the devenv shell has it unset and cargo on its default, `${HOME}/.cargo`.
pub(crate) const CARGO_HOME: &str = "${CARGO_HOME}";

/// The crate registry under `cargo_home` — index and downloaded sources — keyed
/// by the lockfile, so every job compiling the workspace at one `Cargo.lock`
/// shares one snapshot whatever it compiles.
pub(crate) fn cargo_registry(cargo_home: &str) -> CachedDir {
    CachedDir {
        name: "cargo-registry",
        path: format!("{cargo_home}/registry"),
        key: CacheKey::Files(&[LOCKFILE]),
    }
}

/// The directories a `platform` build caches, keyed by the manifests that pin
/// them. The pnpm store is pinned to `$RUNNER_TEMP` by the install step (see
/// `jobs::build`) so its location is one expression on every platform.
pub(crate) fn cached_dirs(platform: Platform, ndk_version: &str) -> Vec<CachedDir> {
    let mut dirs = vec![
        CachedDir {
            name: "pnpm-store",
            path: PNPM_STORE.to_owned(),
            key: CacheKey::Files(&["pnpm-lock.yaml"]),
        },
        cargo_registry(CARGO_HOME),
    ];
    if platform.is_android() {
        dirs.push(CachedDir {
            name: "gradle",
            path: "${HOME}/.gradle/caches/modules-2".to_owned(),
            key: CacheKey::Files(&[
                "src-tauri/gen/android/gradle/verification-metadata.xml",
                "src-tauri/gen/android/gradle/libs.versions.toml",
                "src-tauri/gen/android/gradle/wrapper/gradle-wrapper.properties",
                "src-tauri/gen/android/settings.gradle",
                "src-tauri/gen/android/build.gradle.kts",
                "src-tauri/gen/android/app/build.gradle.kts",
            ]),
        });
        dirs.push(CachedDir {
            name: "android-ndk",
            path: format!("${{ANDROID_HOME}}/ndk/{ndk_version}"),
            key: CacheKey::Literal(ndk_version.to_owned()),
        });
    }
    dirs
}

/// The command every snapshot step runs: `tooling/bin/xcache`, on `PATH`
/// through mise's config, holds the store protocol — the one wrapped `rclone`
/// call, the archive streamed through a pipeline so tar never sees a Windows
/// path, the miss-is-not-a-failure exit codes. The step supplies the key, the
/// path, and the resolver's provider and credential. The path is spliced into
/// the command rather than carried on the step `env`: it is a shell expression
/// (`${RUNNER_TEMP}/pnpm-store`, `${CARGO_HOME}/registry`), and an `env` value
/// reaches the shell as a literal, never expanded.
fn xcache(verb: &str, dir: &CachedDir) -> String {
    format!("xcache {verb} \"${{CACHE_KEY}}\" \"{}\"", dir.path)
}

/// Restores `dir` from the store. `xcache restore` publishes `hit` for the
/// save step and treats a miss or a store failure as a miss, exit 0 — the
/// consumer then fetches as it would without a cache.
pub(crate) fn cache_restore(dir: &CachedDir, tools: Tools) -> Step<Run> {
    let step = Step::new(format!("Restore {}", dir.name))
        .run(tools.command(&xcache("restore", dir)))
        .shell("bash")
        .add_env(("CACHE_KEY", dir.key()))
        .add_env((
            "SECRETSPEC_REASON",
            format!(
                "restoring the {} snapshot from the ci-cache bucket; the store client alone holds the credential",
                dir.name
            ),
        ))
        .id(dir.restore_id());
    tools.resolving(step)
}

/// Saves `dir` to the store under its key when the restore missed. Write-once:
/// `--ignore-existing` leaves an entry that appeared in the meantime alone, so
/// a key always names the first snapshot written under it. Runs after the
/// consumer even if the build failed — what was fetched is still what the
/// manifest pins — but never on a cancelled job, and never fails the job.
pub(crate) fn cache_save(dir: &CachedDir, tools: Tools) -> Step<Run> {
    let step = Step::new(format!("Save {}", dir.name))
        .run(tools.command(&xcache("save", dir)))
        .shell("bash")
        .if_condition(Expression::new(format!(
            "!cancelled() && steps.{restore}.outputs.hit != 'true'",
            restore = dir.restore_id()
        )))
        .add_env(("CACHE_KEY", dir.key()))
        .add_env((
            "SECRETSPEC_REASON",
            format!(
                "saving the {} snapshot to the ci-cache bucket; the store client alone holds the credential",
                dir.name
            ),
        ))
        .id(format!("cache-save-{}", dir.name));
    tools.resolving(step)
}

fn upload_artifact_action() -> Action {
    Action::new(
        "actions",
        "upload-artifact",
        "ea165f8d65b6e75b540449e92b4886f43607fa02", // v4
    )
}

fn download_artifact_action() -> Action {
    Action::new(
        "actions",
        "download-artifact",
        "d3f86a106a0bac45b974a628896c90dbdf5c8093", // v4
    )
}

/// Renames the platform's published and updater files out of the bundler's
/// nested output into the flat [`STAGE_DIR`], as `waypoints-{tag}.{ext}`.
/// Every run renames, dry runs included, so a change in what Tauri exports
/// fails the build that produced it. `tag` is the tag the files are named
/// for — on a dry run, the one it would have published; when it is empty,
/// `release distributables rename` takes the app's own version. Needs no
/// credential.
pub fn stage_release(platform: Platform, tag: String) -> Step<Run> {
    Step::new("Rename the distributables")
        .run(format!(
            r#"cargo ci-task release distributables rename --platform {slug} ${{TAG:+--tag "${{TAG}}"}}"#,
            slug = platform.slug(),
        ))
        .shell("bash")
        .add_env(("TAG", tag))
        .id("stage-release")
}

/// Uploads the flat staged directory, under a name naming both the platform
/// and the channel — a name, or an expression over the describing job's
/// outputs. A directory path, so the artifact holds the files alone and every
/// platform's merges into one directory.
pub fn upload_staged(channel: &str, platform: Platform) -> Step<Use> {
    upload_artifact_action()
        .step("Upload artifacts")
        .add_with(("name", Artifact(channel.to_owned(), platform).to_string()))
        .add_with(("path", STAGE_DIR))
        .add_with(("if-no-files-found", "error"))
        .id("upload-artifacts")
}

/// Merges every platform's staged files into one flat [`STAGE_DIR`]: the
/// channel's, by the name the builder read.
pub fn download_staged(channel: &str) -> Step<Use> {
    download_artifact_action()
        .step("Download the staged release")
        .add_with(("pattern", format!("waypoints-*-{channel}")))
        .add_with(("merge-multiple", true))
        .add_with(("path", STAGE_DIR))
        .id("download-staged")
}

/// Renders the store assets and listing copy, and on Linux fetches
/// Transporter: everything both submissions need that touches nothing
/// outside the runner. Resolves no credential. The flavor reaches the
/// command through the environment, as every expression does.
pub fn prepare_listing(flavor: &str) -> Step<Run> {
    Step::new("Prepare the store listings")
        .run(Tools::Devenv.command(r#"xfastlane prepare "${FLAVOR}""#))
        .shell("bash")
        .add_env(("FLAVOR", flavor))
        .add_env((
            "SECRETSPEC_REASON",
            "xfastlane prepare renders store assets; no secret values are read",
        ))
        .id("prepare-listing")
}

/// Fetches the frames and captures the listing's render reads, under a
/// read-only grant on the asset prefixes, on every run, dry or real. Its own
/// step, so the vault token is held for as long as the fetch takes and never
/// by the render.
pub fn fetch_assets() -> Step<Run> {
    let step = Step::new("Fetch the listing assets")
        .run(Tools::Devenv.command("cargo ci-task release assets fetch"))
        .shell("bash")
        .add_env((
            "SECRETSPEC_REASON",
            "release assets fetch derives a short-lived, read-only credential on the listing's inputs",
        ))
        .id("fetch-assets");
    Tools::Devenv.resolving(step)
}

/// Stages the rendered listing beside the builds, for the upload to key under
/// the release's listing prefix. Resolves nothing.
pub fn stage_listing() -> Step<Run> {
    Step::new("Stage the listing")
        .run(Tools::Devenv.command("cargo ci-task release distributables rename --listing"))
        .shell("bash")
        .add_env((
            "SECRETSPEC_REASON",
            "release distributables rename stages the rendered listing; no secret values are read",
        ))
        .id("stage-listing")
}

/// Uploads the staged tree to the `releases` bucket; `release distributables
/// upload` derives its own store credential. Stands down on a dry run.
pub fn upload_to_store(tag: &JobOutput, dry_run: &JobOutput) -> Step<Run> {
    let step = Step::new("Upload the distributables")
        .run(Tools::Devenv.command(&format!(
            r#"cargo ci-task release distributables upload --from {STAGE_DIR} --tag "${{TAG}}""#
        )))
        .shell("bash")
        .if_condition(helpers::not_rehearsing(dry_run))
        .add_env(("TAG", helpers::tag(tag)))
        .add_env((
            "SECRETSPEC_REASON",
            "release distributables upload derives a short-lived, channel-scoped store credential",
        ))
        .id("upload-to-store");
    Tools::Devenv.resolving(step)
}

/// Marks the point of no return: everything after this submits to a store,
/// which cannot be withdrawn. Immediately before the first submission, so
/// one that fails partway still counts as past it. A dry run never marks
/// it, having nothing to submit.
pub fn mark_submitted(dry_run: &JobOutput) -> Step<Run> {
    Step::new("Mark the point of no return")
        .run(r#"echo "submitted=true" >> "$GITHUB_OUTPUT""#)
        .shell("bash")
        .if_condition(helpers::not_rehearsing(dry_run))
        .id("mark-submitted")
}

/// Submits the staged package to the platform's store, with the platform's
/// release scope resolved for that one command. Every fastlane concern —
/// the lane, Transporter, where the package and its plist sit — stays
/// inside `xfastlane`; the flavor reaches it through the environment. Stands
/// down on a dry run: neither store offers a rehearsal that consumes no
/// build number.
pub fn submit(platform: Platform, flavor: &str, dry_run: &JobOutput) -> Step<Run> {
    let command = format!(
        r#"xfastlane publish {lane} "${{FLAVOR}}" --from {STAGE_DIR}"#,
        lane = platform.slug(),
    );
    let spec = SecretSpec::run(command)
        .resolving(Resolution::Release(platform))
        .inside_devenv()
        .with_reason(format!(
            "fastlane submits the {platform} build to its store with the {platform} release scope"
        ));

    Into::<Step<Run>>::into(spec)
        .if_condition(helpers::not_rehearsing(dry_run))
        .add_env(("FLAVOR", flavor))
        .when(platform.is_android(), |step| {
            step.name("Submit to the Play Store")
        })
        .when(platform.is_ios(), |step| {
            step.name("Submit to the App Store")
        })
        .id(format!("submit-{}", platform.slug()))
}

/// Fails the run with `message`, for a job to gate on the contradiction it
/// names: the condition sits on the step, since a job skipped by its own
/// `if` skips everything that needs it. Single quotes around the message:
/// an escaped double quote inside a YAML scalar is rewritten by the
/// formatter, which would leave the generated file never in sync.
pub fn refuse(id: &str, name: &str, message: &str) -> Step<Run> {
    Step::new(name)
        .run(format!("echo '::error::{message}' && exit 1"))
        .shell("bash")
        .id(id)
}

/// Publishes whether the run rehearses, as `dry_run`, from the expression
/// `rehearsing` — read off the event once, so every later gate reads one
/// output rather than restating the event logic.
pub fn read_rehearsal_flag(rehearsing: &str) -> Step<Run> {
    Step::new("Read the rehearsal flag")
        .run(r#"echo "dry_run=${DRY_RUN}" >> "$GITHUB_OUTPUT""#)
        .shell("bash")
        .add_env(("DRY_RUN", rehearsing))
        .id("rehearsal")
}

/// Records this platform's slug as a job output, so the publish gate can
/// count it against the channel's required set instead of inferring
/// completeness from the absence of failure — see the design's
/// "Completeness is counted, not inferred" decision. Runs only if everything
/// earlier in the job succeeded, which is what makes the output's presence
/// mean something: a step's default `if:` is `success()`, so a failed or
/// skipped build simply never writes it.
pub fn record_target(platform: Platform) -> Step<Run> {
    Step::new("Record the completed target")
        .run(format!(
            r#"echo "target={slug}" >> "$GITHUB_OUTPUT""#,
            slug = platform.slug(),
        ))
        .shell("bash")
        .id("record-target")
}

/// Renders the notes for `tag` with git-cliff: everything since the previous
/// tag, grouped straight from the Conventional Commit history. Stands down on
/// a dry run, whose notes [`dry_notes`] renders into the run's artifact.
///
/// The token is for the template's first-time-contributor section, which
/// asks the GitHub API who opened each pull request; without it git-cliff
/// gets a 404 from the private repository and renders nothing.
pub fn release_notes(tag: &JobOutput, dry_run: &JobOutput) -> Step<Run> {
    Step::new("Generate release notes")
        .run(r#"git-cliff --latest --output "${RUNNER_TEMP}/notes.md""#)
        .shell("bash")
        .if_condition(helpers::publishing(tag, dry_run))
        .add_env(("GITHUB_TOKEN", GITHUB_TOKEN))
        .id("gen-release-notes")
}

/// Drafts the release for `tag`, carrying the notes from [`release_notes`].
///
/// A draft: the platform builds upload into it, and it goes public only when
/// [`publish_release`] flips it — so a failed build never leaves a
/// half-populated release visible. The `view` guard makes a re-run reuse the
/// draft it left behind; `gh` resolves drafts by tag name. Stands down on a
/// dry run, which creates and edits no record. `prerelease` is the
/// `--prerelease` flag or nothing, as an expression over the channel the
/// builder read; it reaches the command through the environment.
pub fn create_release(tag: &JobOutput, dry_run: &JobOutput, prerelease: &str) -> Step<Run> {
    let view = r#"gh release view "${TAG}" >/dev/null 2>&1"#;
    let create =
        r#"gh release create "${TAG}" --draft --verify-tag --notes-file "${RUNNER_TEMP}/notes.md""#;
    let create = format!("{view} \\\n|| {create} ${{PRERELEASE}}");

    Step::new("Create the draft")
        .run(create)
        .shell("bash")
        .if_condition(helpers::publishing(tag, dry_run))
        .add_env(("GH_TOKEN", GITHUB_TOKEN))
        .add_env(("TAG", helpers::tag(tag)))
        .add_env(("PRERELEASE", prerelease))
        .id("draft-release")
}

/// Flips the draft public. When this runs is the publish job's decision;
/// never on a dry run.
///
/// `GH_REPO` because this is the one `gh` call in a job that checks nothing
/// out, and `gh` otherwise reads the repository from the checkout's git
/// remote. The job only runs when every build succeeded, so the gap survived
/// until the first release where that happened.
pub fn publish_release(tag: &JobOutput, dry_run: &JobOutput) -> Step<Run> {
    Step::new("Publish the release")
        .run(r#"gh release edit "${TAG}" --draft=false"#)
        .shell("bash")
        .if_condition(helpers::not_rehearsing(dry_run))
        .add_env(("GH_TOKEN", GITHUB_TOKEN))
        .add_env(("GH_REPO", "${{ github.repository }}"))
        .add_env(("TAG", helpers::tag(tag)))
        .id("publish-release")
}

/// Commits the channel's manifest — the single commit point a channel
/// advertises through. Ordered after [`publish_release`] in the same job,
/// so it is the run's true last write: the reverse (a published record
/// naming artifacts the manifest has not yet confirmed) cannot happen. One
/// line dispatching to `xtask`, like every other store-touching step. Stands
/// down on a dry run, whose manifest [`dry_manifest`] renders instead.
pub fn write_manifest(tag: &JobOutput, dry_run: &JobOutput) -> Step<Run> {
    let step = Step::new("Commit the channel manifest")
        .run(Tools::Devenv.command(&format!(
            r#"cargo ci-task release distributables commit --from {STAGE_DIR} --tag "${{TAG}}""#
        )))
        .shell("bash")
        .if_condition(helpers::publishing(tag, dry_run))
        .add_env(("TAG", helpers::tag(tag)))
        .add_env((
            "SECRETSPEC_REASON",
            "release distributables commit derives a short-lived, channel-scoped store credential",
        ))
        .id("write-manifest");
    Tools::Devenv.resolving(step)
}

/// Where a dry run renders what the real run would have written: one
/// directory, one upload.
pub const DRY_RUN_DIR: &str = "${RUNNER_TEMP}/dry-run";

/// A dry run's upload: `upload.txt`, naming every key the real upload would
/// write, and a copy of the staged listing, the one staged tree no build
/// already handed on as an artifact. Builds no store client, so the step
/// resolves nothing.
pub fn dry_upload(tag: &JobOutput, dry_run: &JobOutput) -> Step<Run> {
    Step::new("Name what the upload writes (dry run)")
        .run(Tools::Devenv.command(&format!(
            r#"cargo ci-task release distributables upload --from {STAGE_DIR} --tag "${{TAG}}" --dry-run --into "{DRY_RUN_DIR}""#
        )))
        .shell("bash")
        .if_condition(helpers::rehearsing(dry_run))
        .add_env(("TAG", helpers::tag(tag)))
        .add_env((
            "SECRETSPEC_REASON",
            "release distributables upload names the keys a dry run would have written; no secret values are read",
        ))
        .id("dry-upload")
}

/// A dry run's release notes. For a tag that does not exist yet, everything
/// since the latest tag under the would-be tag's name; for one that does — a
/// preview or stable rehearsed against its tag — `--latest`, as the real
/// draft renders. Rendered here rather than in the draft job, so the run's
/// dry artifact is one upload from one runner.
pub fn dry_notes(tag: &JobOutput, dry_run: &JobOutput) -> Step<Run> {
    let latest = Tools::Devenv.command(&format!(
        r#"git-cliff --latest --output "{DRY_RUN_DIR}/notes.md""#
    ));
    let unreleased = Tools::Devenv.command(&format!(
        r#"git-cliff --unreleased --tag "${{TAG}}" --output "{DRY_RUN_DIR}/notes.md""#
    ));
    let run = formatdoc! { r#"
        mkdir -p "{DRY_RUN_DIR}"
        if git rev-parse -q --verify "refs/tags/${{TAG}}" >/dev/null; then
          {latest}
        else
          {unreleased}
        fi"#
    };

    Step::new("Render the release notes (dry run)")
        .run(run)
        .shell("bash")
        .if_condition(helpers::rehearsing(dry_run))
        .add_env(("TAG", helpers::tag(tag)))
        .add_env(("GITHUB_TOKEN", GITHUB_TOKEN))
        .add_env((
            "SECRETSPEC_REASON",
            "git-cliff renders the notes a dry run would have published; no secret values are read",
        ))
        .id("dry-notes")
}

/// A dry run's manifest, rendered into the dry directory. `release
/// distributables commit` builds no store client for it, so the step
/// resolves nothing.
pub fn dry_manifest(tag: &JobOutput, dry_run: &JobOutput) -> Step<Run> {
    Step::new("Render the channel manifest (dry run)")
        .run(Tools::Devenv.command(&format!(
            r#"cargo ci-task release distributables commit --from {STAGE_DIR} --tag "${{TAG}}" --dry-run --into "{DRY_RUN_DIR}""#
        )))
        .shell("bash")
        .if_condition(helpers::rehearsing(dry_run))
        .add_env(("TAG", helpers::tag(tag)))
        .add_env((
            "SECRETSPEC_REASON",
            "release distributables commit renders the manifest a dry run would have written; no secret values are read",
        ))
        .id("dry-manifest")
}

/// A dry run's index entry for the tag it would have, at the ref the run
/// rehearses — a dispatched tag's own commit, or the commit a rehearsal without
/// one is on, where a real tag would point. The channel-agreement check runs as
/// for a real write; the index itself is untouched, and no pull request opens.
pub fn dry_index(tag: &JobOutput, dry_run: &JobOutput) -> Step<Run> {
    Step::new("Render the index entry (dry run)")
        .run(Tools::Devenv.command(&format!(
            r#"cargo ci-task release record --tag "${{TAG}}" --rev "${{REV}}" --dry-run --into "{DRY_RUN_DIR}""#
        )))
        .shell("bash")
        .if_condition(helpers::rehearsing(dry_run))
        .add_env(("TAG", helpers::tag(tag)))
        .add_env(("REV", helpers::release_ref()))
        .add_env((
            "SECRETSPEC_REASON",
            "release record renders the entry a dry run would have recorded; no secret values are read",
        ))
        .id("dry-index")
}

/// The one artifact a dry run leaves — everything it rendered — named for
/// the channel the builder read and kept a week.
pub fn upload_dry_run(channel: &str, dry_run: &JobOutput) -> Step<Use> {
    upload_rendering(format!("dry-run-{channel}"), helpers::rehearsing(dry_run))
}

/// [`DRY_RUN_DIR`] as the upload action reads it: `with` values are not
/// shell-expanded, so `${RUNNER_TEMP}` there is a literal path.
pub const DRY_RUN_ARTIFACT_PATH: &str = "${{ runner.temp }}/dry-run";

/// Uploads [`DRY_RUN_DIR`] as `name` when `rehearsing` holds, kept a week.
pub fn upload_rendering(name: String, rehearsing: Expression) -> Step<Use> {
    upload_artifact_action()
        .step("Upload the dry run")
        .add_with(("name", name))
        .add_with(("path", DRY_RUN_ARTIFACT_PATH))
        .add_with(("if-no-files-found", "error"))
        .add_with(("retention-days", 7))
        .if_condition(rehearsing)
        .id("upload-dry-run")
}

/// Discards the drafted release. Tolerant of there being none to discard —
/// `|| true` rather than a step-level `if:` — because a run whose own
/// `create-release` job never succeeded has no draft, and a cleanup step
/// with nothing to clean up is not a failure. Letting the command itself
/// absorb that case, rather than gating the step, keeps the withdraw job's
/// later steps on their ordinary default `if: success()` instead of each
/// needing `always()` to survive this one's absence.
pub fn discard_release(tag: &str) -> Step<Run> {
    Step::new("Discard the drafted release")
        .run(r#"gh release delete "${TAG}" --yes || true"#)
        .shell("bash")
        .add_env(("GH_TOKEN", GITHUB_TOKEN))
        .add_env(("GH_REPO", "${{ github.repository }}"))
        .add_env(("TAG", tag))
        .id("discard-release")
}

/// Best-effort deletes the objects this run uploaded. One line dispatching
/// to `xtask`, like every other store-touching step — see the design's "The
/// store is reached through opendal in-process, from one client
/// constructor" decision. A failed delete is caught and warned on inside
/// `release distributables withdraw` itself rather than propagated, so this
/// step's exit code carries no information about whether every object was
/// removed.
pub fn withdraw_from_store(tag: &str) -> Step<Run> {
    let step = Step::new("Withdraw the distributables")
        .run(Tools::Devenv.command(
            r#"cargo ci-task release distributables withdraw --tag "${TAG}""#,
        ))
        .shell("bash")
        .add_env(("TAG", tag))
        .add_env((
            "SECRETSPEC_REASON",
            "release distributables withdraw derives a short-lived, channel-scoped store credential",
        ))
        .id("withdraw-from-store");
    Tools::Devenv.resolving(step)
}

/// Deletes the tag that started the run, via the refs API: it was minted for
/// this publication minutes before, nothing has recorded it, and the tag
/// ruleset lets a run delete one. The caller gates it on the run being the
/// tag's own push; a dispatched re-publication leaves its tag.
pub fn delete_tag(tag: &str) -> Step<Run> {
    Step::new("Delete the tag")
        .run(r#"gh api -X DELETE "repos/${GH_REPO}/git/refs/tags/${TAG}""#)
        .shell("bash")
        .add_env(("GH_TOKEN", GITHUB_TOKEN))
        .add_env(("GH_REPO", "${{ github.repository }}"))
        .add_env(("TAG", tag))
        .id("delete-tag")
}

/// Undoes the bump that minted `tag`: reverts the write's merge — the commit
/// the push was for — on its series, into the working tree, and publishes the
/// landing for the pull-request step. Inside the devenv shell, as the
/// withdraw job's other `xtask` runs.
pub fn undo(tag: &str) -> Step<Run> {
    release_command(
        "undo",
        r#"--tag "${TAG}" --commit "${COMMIT}""#,
        Tools::Devenv,
    )
    .id("undo")
    .add_env(("TAG", tag))
    .add_env(("COMMIT", "${{ github.sha }}"))
}

/// [`undo`] by dispatch, for a withdrawal whose revert never landed: the tag
/// and the write's merge commit are the dispatch's inputs.
pub fn undo_on_series() -> Step<Run> {
    release_command(
        "undo",
        r#"--tag "${TAG}" --commit "${COMMIT}""#,
        Tools::Mise,
    )
    .id("undo")
    .add_env(("TAG", "${{ inputs.tag }}"))
    .add_env(("COMMIT", "${{ inputs.commit }}"))
}

pub(crate) struct Nextest(Step<Run>);

/// The suite, under `flavor`: the channel flavor `test-plan` reads from the
/// tree, so what is tested is what the tree ships as.
pub(crate) fn cargo_nextest(suite: TestSuite, flavor: &str) -> Nextest {
    let step = Step::new(format!("Run {} tests", suite.describe()))
        .run(r#"cargo nextest run --workspace --no-fail-fast --features "${FLAVOR}""#)
        .shell("bash")
        .add_env(("FLAVOR", flavor))
        // The release suite compiles the whole workspace cold, and the hosted
        // Linux runner has run out of disk doing it. Debuginfo and incremental
        // artifacts are most of `target/`, and neither is worth anything here.
        .add_env(("CARGO_INCREMENTAL", "0"))
        .add_env(("CARGO_PROFILE_DEV_DEBUG", "0"))
        .id("nextest");
    Nextest(step)
}

impl Nextest {
    /// Adds the filterset, and the guard that turns an empty one into a skip
    /// rather than a failure.
    ///
    /// `cargo nextest -E ""` exits 94 with `failed to parse filterset`, while an
    /// empty plan is the *documented* answer for a change touching no Rust crate
    /// — so the step has to not run, rather than run with nothing. Any push of
    /// only docs, configs or manifests hits this. Bound here rather than at the
    /// call site so a filterset cannot be added without its guard.
    pub(crate) fn with_filter_expr(mut self, filter_expr: &str) -> Self {
        if let Some(command) = self.0.value.run.as_mut() {
            command.push_str(r#" -E "${FILTER_EXPR}""#);
        }
        // `if:` is already an expression context, so the `${{ }}` wrapper the
        // env value needs is a syntax error there.
        let unwrapped = filter_expr
            .trim()
            .trim_start_matches("${{")
            .trim_end_matches("}}")
            .trim();
        self.0 = self
            .0
            .add_env(("FILTER_EXPR", filter_expr))
            .if_condition(Expression::new(format!("{unwrapped} != ''")));
        self
    }
}

impl From<Nextest> for Step<Run> {
    fn from(value: Nextest) -> Self {
        value.0
    }
}

/// How a step hands the secrets it resolves to whatever consumes them.
#[derive(Clone)]
enum Delivery {
    /// `secretspec run -- <cmd>`. The values exist only for that child process,
    /// which is what keeps signing material out of `$GITHUB_ENV` and so out of
    /// every later step in the job.
    Wrap(String),
    /// `secretspec export --format gha`. The values land in `$GITHUB_ENV`, so
    /// later steps read them as `${{ env.NAME }}` — the only route that reaches
    /// an action's `with:` block, which cannot run a command of its own.
    ///
    /// Multi-line values survive intact: the CLI writes them under a random
    /// heredoc delimiter and emits one `::add-mask::` per line, a single mask
    /// over a multi-line value redacting nothing.
    Export,
}

#[derive(Clone)]
pub(crate) struct SecretSpec {
    resolution: Option<Resolution>,
    reason: Option<String>,
    delivery: Delivery,
    inside_devenv: bool,
}

impl SecretSpec {
    /// Wraps `cmd`, so the secrets never outlive it. Prefer this wherever the
    /// consumer is a command; [`SecretSpec::export`] widens the blast radius to
    /// the rest of the job.
    pub(crate) fn run(cmd: impl ToString) -> Self {
        Self::deliver(Delivery::Wrap(cmd.to_string()))
    }

    /// Publishes the resolved secrets into the job environment.
    pub(crate) fn export() -> Self {
        Self::deliver(Delivery::Export)
    }

    fn deliver(delivery: Delivery) -> Self {
        Self {
            resolution: None,
            reason: None,
            delivery,
            inside_devenv: false,
        }
    }

    /// What to resolve: a profile and the scope within it, as one value. A
    /// CI-facing profile is never resolved whole, and this is the only way to
    /// name one, so the generator cannot emit `--profile` without `--scope`.
    pub(crate) fn resolving(mut self, resolution: Resolution) -> Self {
        self.resolution = Some(resolution);
        self
    }

    /// Runs through `devenv shell`, for a job whose `secretspec` and `op` come
    /// from the shell rather than from mise. The provider then travels on the
    /// command line rather than in the step environment: devenv resolves the
    /// shell's own profile before entering the shell and would otherwise pick
    /// the override up and look for `op` on the bare runner.
    pub(crate) fn inside_devenv(mut self) -> Self {
        self.inside_devenv = true;
        self
    }

    /// Recorded by providers that keep an audit log, and demanded outright by
    /// secretspec's `require_reason` policy.
    pub(crate) fn with_reason(mut self, reason: impl ToString) -> Self {
        self.reason = Some(reason.to_string());
        self
    }

    #[allow(dead_code)]
    pub(crate) fn with_cmd(mut self, cmd: impl ToString) -> Self {
        self.delivery = Delivery::Wrap(cmd.to_string());
        self
    }
}

impl From<SecretSpec> for Step<Run> {
    fn from(spec: SecretSpec) -> Self {
        let mut command = String::from(match spec.delivery {
            Delivery::Wrap(_) => "secretspec run",
            Delivery::Export => "secretspec export",
        });
        if let Some(resolution) = spec.resolution {
            command.push_str(&format!(" --profile {}", resolution.profile().name()));
        }
        if spec.inside_devenv {
            command.push_str(&format!(" --provider {}", helpers::PROVIDER_NAME));
        }
        if let Some(resolution) = spec.resolution {
            command.push_str(&format!(" --scope {}", resolution.scope()));
        }
        // Last, so `--` stays at the end of the line where it belongs.
        match &spec.delivery {
            Delivery::Wrap(cmd) => command.push_str(&format!(" -- {cmd}")),
            Delivery::Export => command.push_str(" --format gha"),
        }

        if spec.inside_devenv {
            command = format!("devenv shell -- {command}");
        }

        let name = match spec.delivery {
            Delivery::Wrap(_) => "secretspec".to_owned(),
            Delivery::Export => format!(
                "Resolve the {scope} secrets",
                scope = spec
                    .resolution
                    .map(Resolution::scope)
                    .unwrap_or_else(|| "default".to_owned()),
            ),
        };

        let step = Step::new(name)
            .run(command)
            .shell("bash")
            .when_some(spec.reason, |step, reason| {
                step.add_env(("SECRETSPEC_REASON", reason))
            });
        if spec.inside_devenv {
            helpers::naming_provider(helpers::credentialed(step))
        } else {
            helpers::resolving(step)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn rendered(step: impl Into<Step<Run>>) -> Value {
        serde_json::to_value(step.into()).expect("step serializes")
    }

    const STORE_CREDENTIAL: [&str; 3] = [
        "AWS_ACCESS_KEY_ID",
        "AWS_SECRET_ACCESS_KEY",
        "SCCACHE_ENDPOINT",
    ];

    /// This runs under `GITHUB_TOKEN`, which is no bypass actor on the tag
    /// ruleset, so the flag is what stops `gh` trying to create a missing tag;
    /// the prerelease flag reaches it through the environment.
    #[test]
    fn the_draft_never_creates_its_tag() {
        let tag = JobOutput::new("build".to_owned(), "tag");
        let dry_run = JobOutput::new("guard".to_owned(), "dry_run");
        let step = rendered(create_release(
            &tag,
            &dry_run,
            "${{ true && '--prerelease' }}",
        ));
        let run = step["run"].as_str().expect("run");
        assert!(run.contains("gh release create"), "{run}");
        assert!(run.contains("--verify-tag"), "{run}");
        assert!(run.ends_with("${PRERELEASE}"), "{run}");
        assert!(!run.contains("--prerelease"), "{run}");
        assert_eq!(step["env"]["GH_TOKEN"], GITHUB_TOKEN);
        assert_eq!(step["env"]["PRERELEASE"], "${{ true && '--prerelease' }}");
    }

    /// Profile and scope travel as one value, so every rendering carries both.
    #[test]
    fn a_resolution_renders_its_profile_and_scope_together() {
        let wrapped = rendered(SecretSpec::run("true").resolving(Resolution::Ci(CiScope::Cache)));
        assert_eq!(
            wrapped["run"],
            "secretspec run --profile ci --scope cache -- true"
        );

        let exported = rendered(
            SecretSpec::export()
                .resolving(Resolution::Ci(CiScope::Botswain))
                .inside_devenv(),
        );
        assert_eq!(
            exported["run"],
            "devenv shell -- secretspec export --profile ci --provider \"${VAULT_PROVIDER}\" --scope botswain --format gha"
        );
        assert_eq!(
            exported["env"]["VAULT_PROVIDER"],
            "${{ vars.SECRETSPEC_PROVIDER }}"
        );
        assert_eq!(exported["name"], "Resolve the botswain secrets");

        let release =
            rendered(SecretSpec::run("fastlane").resolving(Resolution::Release(Platform::iOS)));
        assert_eq!(
            release["run"],
            "secretspec run --profile release --scope ios -- fastlane"
        );
    }

    /// The server step is where the store is configured and where the
    /// credential arrives; a failed start must not fail the job.
    #[test]
    fn the_server_start_carries_the_store_configuration_and_tolerates_failure() {
        let step = rendered(sccache_start(Tools::Mise));
        let run = step["run"].as_str().expect("run");
        assert!(
            run.starts_with(
                "secretspec run --profile ci --scope cache -- sccache --start-server || echo "
            ),
            "{run}"
        );
        for (key, value) in [
            ("SCCACHE_BUCKET", "ci-cache"),
            ("SCCACHE_S3_KEY_PREFIX", "sccache/"),
            ("SCCACHE_REGION", "auto"),
            ("SCCACHE_IDLE_TIMEOUT", "0"),
            ("SECRETSPEC_PROVIDER", "${{ vars.SECRETSPEC_PROVIDER }}"),
        ] {
            assert_eq!(step["env"][key], value, "{key}");
        }
        assert!(step["env"].get("OP_SERVICE_ACCOUNT_TOKEN").is_some());
        assert!(step["env"].get("SECRETSPEC_REASON").is_some());
        for secret in STORE_CREDENTIAL {
            assert!(
                step["env"].get(secret).is_none(),
                "{secret} is configuration"
            );
        }
        assert_eq!(step["id"], "sccache-start");
    }

    /// The client needs the wrapper name and nothing of the store; its
    /// failure mode travels through cargo's config, not the step.
    #[test]
    fn the_wrapper_adds_exactly_the_client_variables() {
        let step = rendered(with_sccache(Step::new("x").run("true").shell("bash")));
        let env = step["env"].as_object().expect("env");
        assert_eq!(env.len(), 1, "{env:?}");
        assert_eq!(env["CARGO_BUILD_RUSTC_WRAPPER"], "sccache");
    }

    /// One constructor enables the wrapper, so the guard in `workflows.rs`
    /// that looks for a preceding server start cannot be sidestepped.
    #[test]
    fn only_the_wrapper_constructor_names_rustc_wrapper() {
        let source = include_str!("_steps.rs");
        assert_eq!(source.matches("(\"CARGO_BUILD_RUSTC_WRAPPER\"").count(), 1);
        assert_eq!(source.matches("(\"RUSTC_WRAPPER\"").count(), 0);
    }

    #[test]
    fn the_stats_step_always_runs_and_stops_the_server() {
        let step = rendered(sccache_stats(Tools::Mise));
        assert_eq!(step["if"], "always()");
        let run = step["run"].as_str().expect("run");
        assert!(run.contains("sccache --show-stats") && run.contains("sccache --stop-server"));
        assert!(step.get("env").is_none(), "needs no credential: {step}");
    }

    /// A job entered through the devenv shell runs the same commands inside
    /// it, with the provider on the command line rather than the step — devenv
    /// resolves its own profile before the shell exists and would otherwise
    /// look for `op` on the bare runner. The snapshot key does not change with
    /// where the registry sits, so such a job shares the build jobs' entry.
    #[test]
    fn the_devenv_variant_enters_the_shell_for_every_store_call() {
        let start = rendered(sccache_start(Tools::Devenv));
        let run = start["run"].as_str().expect("run");
        assert!(
            run.starts_with(
                "devenv shell -- secretspec run --profile ci --provider \"${VAULT_PROVIDER}\" --scope cache -- sccache --start-server"
            ),
            "{run}"
        );
        assert!(start["env"].get("SECRETSPEC_PROVIDER").is_none());
        assert_eq!(
            start["env"]["VAULT_PROVIDER"],
            "${{ vars.SECRETSPEC_PROVIDER }}"
        );
        assert!(start["env"].get("OP_SERVICE_ACCOUNT_TOKEN").is_some());

        let stats = rendered(sccache_stats(Tools::Devenv));
        assert_eq!(
            stats["run"],
            "devenv shell -- sccache --show-stats\ndevenv shell -- sccache --stop-server"
        );

        let registry = cargo_registry("${HOME}/.cargo");
        let restore = rendered(cache_restore(&registry, Tools::Devenv));
        assert_eq!(
            restore["run"],
            "devenv shell -- xcache restore \"${CACHE_KEY}\" \"${HOME}/.cargo/registry\""
        );
        assert!(restore["env"].get("SECRETSPEC_PROVIDER").is_none());
        assert!(restore["env"].get("OP_SERVICE_ACCOUNT_TOKEN").is_some());
        assert_eq!(
            restore["env"]["CACHE_KEY"],
            cargo_registry(CARGO_HOME).key()
        );
    }

    /// Each snapshot is keyed by what pins it, every store call is wrapped, the
    /// save waits on its own restore, and the credential is never on the step.
    #[test]
    fn cache_steps_key_on_the_manifest_and_wrap_every_store_call() {
        let android = cached_dirs(Platform::Android, "30.0.1");
        let names: Vec<_> = android.iter().map(|dir| dir.name).collect();
        assert_eq!(
            names,
            ["pnpm-store", "cargo-registry", "gradle", "android-ndk"]
        );
        assert_eq!(cached_dirs(Platform::macOS, "30.0.1").len(), 2);

        assert_eq!(
            android[0].key(),
            "pnpm-store-${{ runner.os }}-${{ runner.arch }}-${{ hashFiles('pnpm-lock.yaml') }}"
        );
        assert_eq!(
            android[3].key(),
            "android-ndk-${{ runner.os }}-${{ runner.arch }}-30.0.1"
        );
        assert!(android[2].key().contains("verification-metadata.xml"));

        for dir in &android {
            for (step, verb) in [
                (cache_restore(dir, Tools::Mise), "restore"),
                (cache_save(dir, Tools::Mise), "save"),
            ] {
                let step = rendered(step);
                let run = step["run"].as_str().expect("run");
                // The whole step: the script does the rest. The path is a
                // shell expression and must be expanded by bash on the
                // command line, never carried as an env literal.
                assert_eq!(
                    run,
                    format!("xcache {verb} \"${{CACHE_KEY}}\" \"{}\"", dir.path),
                    "{verb} {}",
                    dir.name
                );
                assert_eq!(step["env"]["CACHE_KEY"], dir.key());
                assert!(step["env"].get("CACHE_PATH").is_none());
                assert!(step["env"].get("OP_SERVICE_ACCOUNT_TOKEN").is_some());
                assert_eq!(
                    step["env"]["SECRETSPEC_PROVIDER"],
                    "${{ vars.SECRETSPEC_PROVIDER }}"
                );
                assert!(step["env"].get("SECRETSPEC_REASON").is_some());
                for secret in STORE_CREDENTIAL {
                    assert!(
                        step["env"].get(secret).is_none(),
                        "{verb} {}: {secret}",
                        dir.name
                    );
                }
            }

            let save = rendered(cache_save(dir, Tools::Mise));
            assert_eq!(
                save["if"],
                format!(
                    "!cancelled() && steps.cache-restore-{}.outputs.hit != 'true'",
                    dir.name
                )
            );
        }
    }

    /// The store is pinned where pnpm 11 actually reads it from, on every OS
    /// the build jobs run on, to the same path the snapshot names.
    #[test]
    fn the_pnpm_store_is_pinned_in_the_global_config_on_every_os() {
        let step = rendered(pin_pnpm_store());
        let run = step["run"].as_str().expect("run");
        for os in ["macOS", "Linux", "Windows"] {
            assert!(run.contains(&format!("{os}) dir=")), "{os}: {run}");
        }
        assert!(run.contains("config.yaml"));
        assert!(
            run.contains(&format!("'storeDir: %s\\n' \"{PNPM_STORE}\"")),
            "{run}"
        );
        assert_eq!(
            cached_dirs(Platform::Linux, "30.0.1")[0].path,
            PNPM_STORE,
            "the snapshot and the pin must name one path"
        );
        assert!(step.get("env").is_none(), "needs no credential: {step}");
    }

    /// What the generated steps delegate to `tooling/bin/xcache` is held here,
    /// on the script's source: one `rclone` invocation, under a resolution of
    /// the cache scope, past rclone's bucket check, writing only when absent,
    /// and never handing tar the archive path (GNU tar on Windows reads
    /// `D:\a\_temp\…` as a remote host).
    #[test]
    fn xcache_wraps_its_one_store_call_and_streams_the_archive() {
        let source = include_str!("../../../bin/xcache");
        // Comments and log lines may name rclone; a store call runs it.
        let store_calls: Vec<&str> = source
            .lines()
            .map(str::trim_start)
            .filter(|line| {
                line.contains("rclone") && !line.starts_with('#') && !line.starts_with("print")
            })
            .collect();
        assert_eq!(store_calls.len(), 1, "{store_calls:?}");
        let call = store_calls[0];
        assert!(
            call.contains(
                "^secretspec run --profile ci --scope cache -- rclone copyto --s3-no-check-bucket"
            ),
            "{call}"
        );
        assert!(source.contains("\"--ignore-existing\""));
        assert!(source.contains("^tar -czf - ") && source.contains("^tar -xzf -"));
        assert!(!source.contains("tar -czf $") && !source.contains("tar -xzf $"));
    }
}
