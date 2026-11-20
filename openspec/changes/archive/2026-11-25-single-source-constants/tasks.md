## 1. The constants

- [x] 1.1 Add `tooling/xtask/src/constants.rs`, declared
      `pub mod constants` in `lib.rs` with no `cfg`, holding the groups
      design.md D1 names — the app (`APP`, `APP_GROUP`, `APP_MANIFEST`,
      `ROOT_MANIFEST`, `LOCKFILE`), the group file (`GROUP_FILE`,
      `SCHEMA_FILE`, `BLAME_IGNORE_FILE`), the repository and its bot
      (`REPOSITORY`, `RELEASE_BOT`, `RELEASE_BOT_EMAIL`, `MAIN`,
      `RELEASE_PLAN_HEAD_PREFIX`, `RELEASE_INDEX_HEAD_PREFIX`,
      `DEVENV_UPDATE_BRANCH`), the generated tree (`WORKFLOWS_DIR`,
      `TFVARS`, `BINDINGS`, `ICON_ROOTS`, `NOTICES`), the licensing
      inputs (`THIRD_PARTY_REGISTRY`, `ABOUT_CONFIG`, `ABOUT_TEMPLATE`),
      the release store (`INDEX_DIR`, `STAGE_DIR`, `APP_STORE_INFO`),
      and `SEMVER_SCRATCH` — each with a one-line doc; move every
      definition out of `workspace.rs`, `release_groups.rs`,
      `planners/release.rs`, `releases/{version,index,artifacts}.rs`,
      `workflows.rs`, `workflows/{_helpers,devenv_update}.rs`,
      `license/headers.rs`, `semver_check.rs`, and `lib.rs`'s `license`
      block, delete the old names, and make every reader — including
      `pull_request.rs`, `check_generated.rs`, `release_index.rs`,
      `_steps.rs`'s zizmor step and cache key, `planners/test.rs`'s
      list, `notices.rs`, and the bin's `release/{plan,index,groups}.rs`
      and `generate/notices.rs` — import from `constants` (design.md D1,
      D6); verify clippy, check, and the suites are green under both
      `cargo xtask` and `cargo ci-task`,
      `cargo xtask generate workflows --check` reports in sync, and `rg`
      over `tooling/xtask/src` outside `constants.rs` finds no second
      `const` for a moved name and, outside `#[cfg(test)]` fixtures, no
      literal `wp-botswain[bot]`, `.github/workflows`, `"main"`,
      `"Cargo.lock"`, `.config/about.`, `.config/third-party.toml`, or
      `THIRD-PARTY-NOTICES.md`

## 2. The ledger and its readers

- [x] 2.1 Add `Generated { name, sources, outputs }` and `GENERATED` to
      `constants.rs` with the six entries in design.md D2's order —
      workflows, bindings, icons, notices, schema, devenv — and make
      `workflows/check_generated.rs` fold every entry's sources, then
      every entry's outputs, then `context.devenv_files`, deduplicated
      in first-seen order, into the trigger's `paths:`, deleting
      `SOURCES` and `OUTPUTS`; make `devenv_update.rs` read
      `WORKFLOWS_DIR`; regenerate (design.md D2); verify a new generator
      test holds that every ledger source and output appears in the
      rendered trigger and that nothing appears there which the ledger
      or the context does not name,
      `the_committed_tfvars_are_the_generated_ones` still passes, and
      `jj diff` of `.github/workflows/check-generated.yaml` is confined
      to `on.pull_request.paths` and `on.push.paths`
- [x] 2.2 (the recipe's one local failure is the notices, which the
      shared pnpm store regenerates differently on this machine while CI
      is clean; every other listed path diffs clean, and a hand-edited
      binding, icon, and schema are each named) Make
      `bin/xtask/tasks/ls/managed.rs` print every ledger entry's outputs
      in ledger order and then devenv's files — `copied_files` under
      `--copied`, else `managed_files` — and rewrite the `justfile`'s
      `check-generated` to take its file list from
      `cargo xtask ls managed --copied`, regenerate bindings, icons,
      notices, and the schema (`cargo xtask release groups schema`),
      diff that list, and run `generate workflows --check`, deleting its
      `bindings=` and `icons=` lines and the notices path (design.md
      D5); verify `just check-generated` passes on a clean tree, fails
      naming the file for a hand-edited binding, a hand-edited icon, a
      hand-edited notices line, and a hand-edited schema, and
      `cargo xtask ls managed --copied` prints the ledger's outputs
      followed by devenv's copied files and nothing else

## 3. The generators hold to the ledger

- [x] 3.1 In `icongen::generate`, after the manifest is read and before
      anything is placed, require every output and every path `prune`
      would remove, prefixed with `src-tauri/`, to match one of
      `ICON_ROOTS` under `MATCH`, failing with the path and the roots
      otherwise; set `ICON_ROOTS` to the recipe's four pathspecs from
      design.md D3; add a unit test that a synthetic manifest placing
      `assets/icons/other.png` is refused naming the path, and a unit
      test that expands `src-tauri/res/sizes.toml`'s `file` and `dir`
      templates for every flavor in `short` and asserts each falls under
      a root (design.md D3); verify both tests pass under `cargo xtask`
      and `cargo xtask generate icons` on the tree changes nothing
- [x] 3.2 Make `bin/xtask/tasks/generate/bindings.rs` write `Exports`'s
      three fields to `workspace_root.join(path)` for the three
      `BINDINGS` paths and stop asking `cargo metadata` for crate
      directories; point `typegen::Exports`'s field docs at the
      constants (design.md D4); verify `cargo xtask generate bindings`
      changes nothing on the tree and writes exactly the three ledger
      paths

## 4. Validation

- [x] 4.1 (2026-11-24: the change validates strictly; clippy, check,
      rustfmt, and the suites are green under `cargo xtask` and
      `cargo ci-task`; `just --fmt --check`, zizmor, typos, and
      `just license` are clean; `just check-generated` fails locally
      only on the notices, which the shared pnpm store regenerates
      differently while every other listed path diffs clean; the tfvars
      file is byte-identical to the tree before this change — `main`'s
      lacks the `semver` check this stack adds, so that is the
      comparison that holds) Run
      `openspec validate single-source-constants --strict --no-interactive`
      and `prek run` (or every `.config/hk.pkl` step by hand in a jj
      workspace) and verify clippy, cargo-check, cargo-test, and treefmt
      are green across the change under both feature shapes,
      `just check-generated` is clean with the regenerated
      `check-generated.yaml` committed, and
      `tooling/infra/github.auto.tfvars.json` is byte-identical to
      `main`'s
