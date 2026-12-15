# Tasks

## 1. The generator is deterministic and writes the gitignored path

- [ ] 1.1 Add `--offline --fail` to the cargo-about invocation in
      `tooling/xtask/src/license/notices.rs`; verify
      `cargo xtask generate notices` still succeeds on the current
      lockfile, and for each crate it now refuses (if any) add the
      clarification to `.config/about.toml`, naming the crate in the
      commit.
- [ ] 1.2 Point `constants::NOTICES` at
      `src-tauri/assets/licenses/THIRD-PARTY-NOTICES.md`, ignore
      `assets/licenses/` in `src-tauri/.gitignore`, and have the
      generator create the directory; verify the command writes the file
      there and `jj status` shows nothing.
- [ ] 1.3 Verify determinism: generate on macOS and on a Linux runner
      (or the Nix sandbox from group 3) from the same commit and `cmp`
      the two files.

## 2. `xtauri` generates and maps the resource

- [ ] 2.1 Add `[bundle.resources]` with
      `"assets/licenses/THIRD-PARTY-NOTICES.md" = "licenses/THIRD-PARTY-NOTICES.md"`
      to each of the four files under `src-tauri/res/configs/flavors/`,
      and in `tooling/bin/xtauri` run `cargo xtask generate notices` at
      the start of `run-tauri` for `dev` and `build` on every target;
      verify with the stub-secretspec dry run that the file exists
      before either verb's command is composed, and that
      `cargo tauri build --config res/configs/flavors/stable.toml` with
      the file deleted fails naming the resource.
- [ ] 2.2 Set `cargo-about`'s `envs` in `devenv.nix` to
      `[ "build-desktop" "build-mobile" "devtools" ]`; verify the
      regenerated mise fragments list it and `just check-generated`
      passes.
- [ ] 2.3 Build the desktop app
      (`just tauri::build desktop development`) and verify the bundle's
      resources hold `licenses/THIRD-PARTY-NOTICES.md`,
      `licenses/LICENSE` and `licenses/COPYING.exceptions`; then delete
      the generated file, run `cargo build -p Waypoints` and
      `cargo test -p Waypoints`, and verify both pass.
- [ ] 2.4 Start `just tauri::dev desktop` and verify the Licenses
      settings page renders the notices instead of "ships with the
      installed application".

## 3. The Nix recipe generates inside the sandbox

- [ ] 3.1 Give `distribution/nix/packages/waypoints/_frontend.nix` a
      `modules` output holding the installed `node_modules`; verify
      `nix build` of that output yields a tree the generator's walk
      reads (the package names and texts match a local run's frontend
      section).
- [ ] 3.2 In `package.nix`, add `cargo-about` to `nativeBuildInputs`,
      stage `modules` at `src/node_modules`, run
      `cargo xtask generate notices` in `preBuild`, and drop
      `docs/licensing/THIRD-PARTY-NOTICES.md` from the fileset; verify
      the built package's resources hold the three files and the
      notices' Rust section names a crate from the vendored registry.
- [ ] 3.3 Run the overlay's package check (`just dist::nix::check`) on
      macOS and, through a remote builder, on x86_64-linux; verify both
      succeed.

## 4. The pull-request licensing check locates every Rust license text

- [ ] 4.1 Add a resolvability pass to `cargo xtask check licenses` that
      runs cargo-about `--offline --fail` over the workspace and reports
      an unresolved text as a finding; verify a unit test over a fixture
      workspace with one resolvable and one unresolvable crate reports
      exactly the latter, and `cargo ci-task check licenses` passes on
      the tree.
- [ ] 4.2 Verify the licensing job's mise lane (`devtools`) now carries
      `cargo-about` (from 2.2) and that
      `cargo xtask generate workflows --check` passes; add a
      workflow-generator test asserting the job runs under that lane.

## 5. Remove the committed file and its mentions

- [ ] 5.1 Remove the `notices` entry from the `Generated` ledger in
      `tooling/xtask/src/constants.rs` and the `generate notices` line
      from `just check-generated`; verify `cargo xtask ls managed` no
      longer lists the file and `cargo xtask generate workflows`
      regenerates `check-generated.yaml`'s path filters without it.
- [ ] 5.2 Delete `docs/licensing/THIRD-PARTY-NOTICES.md` and its
      exclusions in `.config/treefmt.toml`, `.config/typos.toml` and
      `.config/hk.pkl`; verify `treefmt --fail-on-change` and
      `prek run --all-files` pass.
- [ ] 5.3 Update `docs/licensing/README.md` (the two lines naming the
      committed file) and the module docs in
      `tooling/xtask/src/license/notices.rs` and
      `tooling/xtask/src/bin/xtask/tasks/generate/notices.rs` so none
      says "committed"; verify `cargo test -p xtask --lib license`
      passes and `rg THIRD-PARTY-NOTICES --glob '!openspec/**'` names
      only the generator, `xtauri`, `package.nix`, the Licenses page and
      the README.

## 6. Integration

- [ ] 6.1 Run the release workflow's dry run for the development flavor
      and verify every platform's staged bundle carries
      `licenses/THIRD-PARTY-NOTICES.md`.
- [ ] 6.2 On a scratch branch, remove one clarification from
      `.config/about.toml`, open a pull request, and verify the
      licensing job fails naming the crate; then revert.

## Workflow follow-up

- Archive the change after the release dry run and the Nix check are
  green; the archive syncs the requirement deltas into
  `openspec/specs/licensing/third-party-code/spec.md`.
- Append design.md D7's 2026-12-15 decision to that spec's
  `## Decisions` log by hand; archive does not carry a delta's
  decisions.
