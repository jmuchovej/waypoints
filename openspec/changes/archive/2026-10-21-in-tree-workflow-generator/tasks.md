## 1. Bring the library in-tree

- [x] 1.1 Add `gh-workflow-macros = "0.9.0"`, `noyalib = "0.0.58"`,
      `derive_setters`, `merge`, and `insta` to `workspace.dependencies`
      at the versions `Cargo.lock` already resolves (`noyalib` excepted
      — it is a deliberate move off the pinned `0.0.5`); verify
      `cargo metadata` shows no version change for any existing
      dependency and `syn` 2 remains the workspace's. Do not add
      `async-trait` or `strum_macros`: the fork pins both and the source
      uses neither (1.4 proves it)
- [x] 1.2 Confirm the published macros crate matches the fork's:
      `cargo fetch`, then `diff -r` the fork's
      `crates/gh-workflow-macros/src` against the unpacked
      `gh-workflow-macros-0.9.0/src` under `~/.cargo/registry/src`;
      verify the diff is empty (or record any difference in the README
      before proceeding)
- [x] 1.3 Copy `crates/gh-workflow` from the fork at `e4f0289` into
      `tooling/gh-workflow/` (source, manifest, snapshot fixtures);
      verify `diff -r` against the fork's crate directory is empty
      before any edits
- [x] 1.4 Rewrite the manifest per design.md D2: every dependency
      `workspace = true` including `gh-workflow-macros`, `derive_more`
      as `{ workspace = true, features = ["from"] }`,
      `[lints] workspace = true`, package metadata trimmed to what a
      workspace member carries, and no `async-trait` or `strum_macros`
      entry; verify `cargo metadata` resolves each dependency to the
      workspace version and `gh-workflow-macros` to the registry, and
      that `cargo test -p gh-workflow` on its own (not via
      `--workspace`) compiles — that is what catches a `derive_more`
      feature supplied only by another member
- [x] 1.5 In `Cargo.toml`, replace the git `gh-workflow` entry with
      `{ path = "tooling/gh-workflow" }` and add the crate to `members`;
      verify `Cargo.lock` no longer contains the
      `waypoints-hq/gh-workflow` git source and
      `cargo check --workspace` passes
- [x] 1.6 Swap the YAML backend to `noyalib` per design.md D7:
      `Workflow::to_string`, `Workflow::parse`, `Error::Yaml`, and the
      two `from_str::<Value>` calls in `tests/test-workflow.rs`; verify
      `serde_yml` appears nowhere in the tree,
      `cargo test -p gh-workflow` passes including the five
      `tests/fixtures/*.yml` round-trips, and `Cargo.lock` holds
      `noyalib` 0.0.58 with no `serde_yml` and no `noyalib` 0.0.5
- [x] 1.7 Delete the dead `generate.rs` module per design.md Risks — the
      module, `Workflow::generate`, and the `Error::OutdatedWorkflow` /
      `Error::MissingWorkflowFile` variants it alone uses — together
      with the two orphaned `src/snapshots/*.snap` files; verify
      `rg "Generate|OutdatedWorkflow|MissingWorkflowFile" tooling` finds
      only xtask's unrelated "Generate release notes" step name, and
      that clippy raises no `disallowed_macros` finding. If `insta` is
      then referenced by nothing, drop it from 1.1 and from the manifest
- [x] 1.8 Delete the `RUSTSEC-2026-0333` entry from `.config/deny.toml`,
      and prune `sources.allow-org.github` of entries left unmatched by
      the retired git dependency; verify `just deny` exits zero with
      `advisories ok, bans ok, licenses ok, sources ok` and no
      `unmatched-organization` warning
- [x] 1.9 Write `tooling/gh-workflow/README.md` naming upstream
      (`tailcallhq/gh-workflow`), the upstream revision brought in, the
      macros version the source was taken alongside, each local change
      against upstream, and `noyalib`'s `0.0.x` semver hazard per
      design.md D7; verify it lists the `FluentBuilder` / `NamedJob` /
      outputs delta and the backend swap with the files they touch
- [x] 1.10 Add `just gh-workflow-sync <rev>` that fetches upstream at
      `<rev>` into the scratch directory and copies `crates/gh-workflow`
      over the in-tree one; verify by running it against the current
      upstream revision and confirming `jj diff` shows exactly the local
      delta from 1.9 plus the manifest rewrite from 1.4 and the backend
      swap from 1.6
- [x] 1.11 Run `jj fix -s @` and `prek run`; verify clippy, cargo-test,
      and treefmt are green across the imported crate
- [x] 1.12 Verify the regeneration is semantically empty per design.md
      D7, not byte-identical: run `cargo xtask workflows`, then for each
      of the eight `.github/workflows/*.yaml` normalise the committed
      version and the regenerated version through a strict YAML parser
      to canonical JSON (`yq -p yaml -o json`) and require the pair to
      be identical; verify all eight match, every `on.schedule[].cron`
      is still a JSON string, and the textual diff is confined to scalar
      quoting. Commit the restyled YAML as part of this step

## 2. Step-scoped suppressions

- [x] 2.1 Add `LintIgnore { rule, reason }` and
      `#[serde(skip)] lint_ignores: Vec<LintIgnore>` to `StepValue`,
      with `Step<A>::zizmor_ignore(rule, reason)`; verify a unit test
      that a step with a directive serializes to the same YAML as one
      without
- [x] 2.2 In `WorkflowSource::render`, collect
      `(job, step id, directives)` from the typed workflow before
      `to_string`, then append ` # zizmor: ignore[rules] reason` to the
      matching `id:` line within that job's block after the disclaimer
      is prefixed; verify unit tests cover: one directive placed; two
      rules comma-joined; directive on a step without an id fails naming
      the job; id not found fails; id appearing in two jobs is placed in
      each correctly
- [x] 2.3 Give `rust_cache()` `.id("rust-cache")` and the
      `cache-poisoning` suppression per design.md D4; verify
      `cargo xtask workflows` changes only `release-preview.yaml` and
      `release-stable.yaml` (and `pull-request.yaml` /
      `release-nightly.yaml` only by the added `id:` and comment on
      their test jobs), one line per test job, and that
      `check-generated` is byte-exact from this step onward
- [x] 2.4 Run `zizmor .github/workflows` with `.github/zizmor.yml`
      temporarily emptied; verify the suppressions are honoured (no
      `cache-poisoning` findings on the test jobs) and no other finding
      appears

## 3. zizmor in CI

- [x] 3.1 If the `hk check` job has landed in `pull_request.rs`, verify
      its hook list includes `zizmor` over `.github/workflows/*.yaml`
      and skip 3.2; otherwise add a `zizmor` job to `pull_request.rs`
      running `zizmor .github/workflows` from the `devtools` mise lane;
      verify the regenerated `pull-request.yaml` runs it and a
      deliberately injected unsuppressed `actions/cache` step in a build
      job fails the job locally with `act` or by reading zizmor's exit
      code
- [x] 3.2 Remove the `cache-poisoning` block from `.github/zizmor.yml`,
      deleting the file if nothing remains; verify
      `zizmor .github/workflows` is clean and the `hk` `zizmor` hook
      passes

## 4. Retire the name-based guard

- [x] 4.1 Delete the `uses` / `with.cache` clause and its comment from
      `environments_follow_the_vault_credential`, leaving the
      credential-and-environment pairing and (once
      `r2-release-build-cache` has landed) the positive assertions that
      a `RUSTC_WRAPPER` step follows a server start resolving the `ci`
      profile's `cache` scope, that every `cache-restore-*` /
      `cache-save-*` step resolves that scope itself, that no step `env`
      names the store credential, and that no `ci` resolution is
      unscoped; update the remaining comment to point at zizmor for
      third-party actions; verify `cargo nextest run -p xtask` passes
      and `rg "contains\(\"cache\"\)" tooling/xtask` finds nothing
- [x] 4.2 Update `.github/zizmor.yml`-referencing comments elsewhere
      (`_steps.rs`, `workflows.rs`) so none describes the deleted file
      or the deleted clause; verify `rg "zizmor.yml" tooling .github`
      finds nothing

## 5. Lockstep and hooks

- [x] 5.1 Run `just check-generated`; verify the committed workflows
      match regeneration byte-for-byte — the quoting restyle was
      absorbed in 1.12, so any diff here is a real one
- [x] 5.2 Run `prek run`; verify clippy, cargo-check, cargo-test, and
      treefmt are green across the change
- [x] 5.3 Set Renovate's expectations for the two coupled dependencies:
      `gh-workflow-macros` bumps past 0.9.x and every `noyalib` `0.0.x`
      bump are review-gated rather than merge-on-green; verify
      `.github/renovate.json5` reflects that and the README names both
- [x] 5.4 Retire the fork as a working checkout: note in
      `tooling/gh-workflow/README.md` that `waypoints-hq/gh-workflow` is
      an archive and upstream is what `gh-workflow-sync` fetches; verify
      the memory file `gh-workflow-local-checkout.md` is updated or
      removed so it no longer points at the old path
