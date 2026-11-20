## 1. Flavors in every group crate

- [x] 1.1 Declare `nightly`, `preview`, `stable`, and `development` in
      every group crate that lacks them (`bedrock`, `bedrock-core`,
      `bedrock-derive`, `outpost`, `outpost-fabric`, `outpost-hold`,
      `outpost-protocol`, `transload`; `domain` lacks `nightly`;
      `cartograph` lacks three) and forward each flavor to every
      workspace dependency that declares it along the edges design.md D4
      lists — weakly (`dep?/flavor`) for `store → transload`,
      `outpost → outpost-fabric`, and `outpost → outpost-hold` — so
      `src-tauri` forwards to `cartograph`, `domain`, and `store` and
      the flavor propagates from there; verify
      `cargo tree -p Waypoints --features <flavor> -e features` lists
      `feature "<flavor>"` under every group crate for each of the four,
      and `cargo check --workspace --features nightly`,
      `--features preview`, and `--features stable` each succeed
- [x] 1.2 Add one `compile_error!` per pair of shipped flavors
      (`nightly`+`preview`, `nightly`+`stable`, `preview`+`stable`) at
      the root of every crate that declares them, `src-tauri` included,
      each naming the crate and the two flavors (design.md D2); verify
      `cargo check -p <crate> --features preview,stable` fails naming
      the conflict on every group crate and on `Waypoints`, and the same
      for the other two pairs on at least `bedrock` and `Waypoints`
      (scenario _Two flavors refused_)

## 2. The channel-agreement guard

- [x] 2.1 Add the guard to `src-tauri/build.rs` (design.md D2): read
      `CARGO_FEATURE_NIGHTLY`, `CARGO_FEATURE_PREVIEW`,
      `CARGO_FEATURE_STABLE`, and `CARGO_FEATURE_DEVELOPMENT`, classify
      `CARGO_PKG_VERSION_PRE` three-way (empty → stable, first
      identifier `nightly` → nightly, else preview), and refuse with a
      message naming both sides when more than one shipped flavor is
      enabled, when the one enabled disagrees with the manifest's
      channel and `development` is not enabled, or when
      `WAYPOINTS_BUILD` is set and no shipped flavor is enabled — naming
      the flavors it accepts (`rerun-if-env-changed=WAYPOINTS_BUILD` is
      already declared, and Cargo tracks the feature variables itself);
      verify on `main` that `cargo check -p Waypoints --features stable`
      fails naming nightly, `--features nightly` passes,
      `--features development,stable` passes,
      `--features nightly,stable` fails, no flavor at all passes, and
      `WAYPOINTS_BUILD=1 cargo check -p Waypoints` with no flavor fails
      (scenarios _The wrong flavor for the tree_, _Development beside a
      shipped flavor_, _A release build without a shipped flavor_, _A
      test build without a shipped flavor_)
- [x] 2.2 Confirm the hooks and the dev server still compile without a
      flavor under the guard: run
      `cargo clippy --workspace --all-targets` and
      `cargo nextest run --workspace -E 'rdeps(Waypoints)'` as
      `.config/hk.pkl` does, and `just tauri::dev desktop` to the first
      frame; verify all three succeed on `main` with no flavor named,
      and record in design.md D2 if any invocation turned out to set
      `WAYPOINTS_BUILD`
- [x] 2.3 Drop `desktop` as a build method: remove both defaults from
      `src-tauri/justfile`'s `build` recipe so `just tauri::build`
      requires an explicit platform and flavor, and make
      `xtauri build desktop` refuse, naming the real targets, while
      `xtauri dev desktop` keeps resolving to the host (design.md D2,
      resolved question); verify `just tauri::build` with no arguments
      fails with just's missing-argument error,
      `just tauri::build desktop nightly` fails naming the targets,
      `just tauri::dev desktop` still starts, and
      `cargo xtask workflows --check` reports no drift, since CI already
      names both arguments

## 3. The suites under the flavor they gate

- [x] 3.1 Make `cargo xtask test-plan` emit a `flavor` output beside
      `filterset` — the app manifest's version read from `APP_MANIFEST`,
      classified by `Version::channel`, rendered with `Channel::flavor`
      — for both the change-scoped and the `--release` plans (design.md
      D5); verify unit tests cover a `0.3.0-nightly` manifest planning
      `nightly`, `0.3.0-pre.2` planning `preview`, and `0.3.0` planning
      `stable`, and `cargo xtask test-plan` on the tree prints `nightly`
- [x] 3.2 Make `steps::cargo_nextest` append `--features "${FLAVOR}"`
      bound to `steps.test-plan.outputs.flavor`, the way
      `-E "${FILTER_EXPR}"` is bound, and add a generator test in
      `workflows.rs` asserting every nextest step in `pull-request.yaml`
      and the three `release-*.yaml` carries that binding; regenerate
      with `cargo xtask workflows`; verify the test fails if the binding
      is removed from the constructor, passes on the real workflows, and
      `just check-generated` is clean (scenarios _The suite runs under
      the shipped flavor_, _A pull request is tested under its branch's
      channel_)
- [x] 3.3 Add a generator test asserting that for each channel the build
      step's `just tauri::build <slug> <flavor>` names that channel's
      own flavor on every platform and that the publish job's
      `download-staged` pattern is `waypoints-*-<channel>` — the proof
      that a promotion rebuilds under `stable` rather than reusing
      preview artifacts (design.md D3); verify the test fails if a build
      step is handed another channel's flavor and passes on the real
      workflows (scenario _Promotion rebuilds_)
- [x] 3.4 Add one nightly-only test — a `#[cfg(feature = "nightly")]`
      test in a group crate, `store` or `cartograph`, exercising a code
      path gated the same way — and one preview-level test gated on
      `any(feature = "preview", feature = "nightly")`; verify
      `cargo nextest run -p <crate> --features nightly --list` lists
      both, `--features preview` lists the second alone, and
      `--features stable` lists neither (scenarios _The suite runs under
      the shipped flavor_, _Gates form a staircase_)
- [x] 3.5 Give the pre-commit hooks the tree's flavor (design.md D5,
      revised 2026-11-03): add `cargo xtask test-plan --flavor`,
      printing only the flavor and refusing `--release`, `--base`, and
      `--files` beside it, and make `.config/hk.pkl`'s `clippy`,
      `nextest`, and `nextest-release` steps pass
      `--features "$(cargo xtask test-plan --flavor)"`; verify a parse
      test refuses `--flavor` with `--files`,
      `cargo xtask test-plan --flavor` prints `nightly` on the tree, and
      `hk check` over the change runs clippy and nextest green under it

## 4. Validation against the specs

- [x] 4.1 Run
      `openspec validate channel-flavors --strict --no-interactive` and
      `prek run` (or every `.config/hk.pkl` step by hand in a jj
      workspace) and verify clippy, cargo-check, cargo-test, and treefmt
      are green across the change; verify the next nightly's test jobs
      log `--features nightly` and its build jobs still run
      `just tauri::build <slug> nightly`. **AUDIT:** John signs off on
      D2's scoping of the no-flavor refusal to `WAYPOINTS_BUILD` and on
      D5's flavored pull-request suite
