## 1. The file declares

- [x] 1.1 Add `version` to every `[group.<name>]` in
      `tooling/release-groups.toml` — `0.1.0` for the four library
      groups, `0.1.0-nightly` for `waypoints`, each equal to what its
      members' manifests declare today — remove every `anchor` line, and
      change the directive to `#:tombi toml-version = "v1.0.0"`; in
      `tooling/xtask/src/release_groups.rs` make `Group.version` a
      required semantic version, remove `Group.anchor` and
      `members_anchored_at`, add `GroupFile::version_of(group)` and
      `GroupFile::app_group()` (the group with `owns = "remainder"`),
      and drop the anchor check from `problems`; regenerate
      `tooling/schemas/release-groups.schema.json` with
      `cargo xtask generate schemas`; update the group-file fixtures in
      `release_groups.rs`, `version_integrity.rs`, `releases/index.rs`,
      `tests/version_write.rs`, and `tests/planners_refuse.rs`
      (design.md D1, D2); verify the parser refuses a file carrying
      `anchor` and a group with no or a non-semver `version` naming the
      group (scenario _Group without a version_),
      `the_committed_schema_is_the_generated_one` and
      `the_group_file_describes_this_workspace` pass,
      `tombi lint tooling/release-groups.toml` passes,
      `nix eval --expr 'builtins.fromTOML (builtins.readFile ./tooling/release-groups.toml)'`
      reads five groups, and `treefmt --fail-on-change` leaves the file
      as written
- [x] 1.2 Make `semver_check::library_members` leave the app's own crate
      out by name — the `Waypoints` package `workspace.rs` names as
      `APP` — rather than by the app group's anchor (design.md D2);
      verify `library_members` on this tree still omits `src-tauri` and
      measures `crates/cartograph`, and `cargo xtask check semver` skips
      every group by name as before

## 2. Readers

- [x] 2.1 Make the planners read the file: `group_plan` takes a
      library's current version from `version_of` in place of
      `anchor_version`, `plan` takes the app's from it for advance,
      promote, and patch in place of `workspace::version()`, as do
      `src/bin/xtask/tasks/publish_plan.rs` and `release_stage.rs`'s
      default tag; `app_group` and `app_members` resolve through
      `GroupFile::app_group`; remove `workspace::version()` and replace
      `the_app_declares_its_own_version` with a test that the file's app
      version equals `src-tauri/Cargo.toml`'s on this tree (design.md
      D3, D4); verify tests cover _A cut reads the current version from
      the file_ and _A series transition reads the app's version from
      the file_, a fixture series whose file declares `0.2.0-pre.1`
      plans as preview, `cargo xtask release plan cut --dry-run` prints
      the five groups at the file's versions, and
      `cargo xtask release prepare --dry-run` prints the target it
      printed before
- [x] 2.2 Make `src-tauri/build.rs` take each library group's declared
      fallback from the file's `version` and stop opening the anchor
      manifest, and make `src-tauri/src/group_versions.rs` read the pin
      by tag prefix — `pinned(lockfile, prefix)` matching
      `?tag=<prefix>` in an entry's source — with
      `Group { name, prefix, declared }` (design.md D2, D3); verify the
      module's three scenario tests still hold in the same order, a new
      test finds a group's pin among several members' entries and
      ignores a registry crate of a member's name (scenario _A shallow
      build falls back to the declaration_ covers the last step), and a
      development build's `--version` prints every group
- [x] 2.3 Make the Nix readers read the file:
      `distribution/nix/lockfile.nix` gains a by-prefix lookup beside
      `pinOf` (the overlay's Station keeps `pinOf "outpost"`);
      `distribution/nix/packages/waypoints/package.nix` reads
      `group-versions` from each group's `version` and its prefix pin,
      and takes the app's declared version from
      `distribution/nix/channel.nix`, which reads the group carrying
      `owns` from `tooling/release-groups.toml` instead of
      `src-tauri/Cargo.toml` (design.md D3, D4); verify `nix eval` of
      `channel.nix` on this tree answers `nightly` and `v0.1.x` as
      before, a fixture file declaring `0.2.0-pre.1` answers `preview`,
      `nix eval` of the by-prefix lookup on a fixture lockfile answers
      the pin, the overlay's three packages evaluate on `main`, and
      `nix build` of the development app logs
      `bedrock=0.1.0,domain=0.1.0,outpost=0.1.0,transload=0.1.0` in its
      derivation as before

## 3. Writers

- [x] 3.1 Fold `write_members` into one projection routine in
      `planners/release.rs` — `project(group, version)` writes the
      group's `version` line in the file (a line edit keeping tombi's
      alignment, as `set_package_version` does), every member manifest,
      and every member's lockfile entry — and route every planner write
      through it: a cut's minted groups and `main`'s bump in `execute`,
      the app's version in `execute` on a series and in `open_series`
      (which also holds each pinned group's `version` to its pin), and a
      patch's moved pins; add `GROUP_FILE` to `written_paths` and
      `Plan::main_landing` so the pull-request step commits it
      (design.md D1, D5); verify `tests/version_write.rs` grows to show
      a cut leaving the file, every minted member manifest, and the
      lockfile written together and an advance leaving the file and the
      app's manifests, the scenarios _A cut writes the file with the
      manifests_, _An advance writes the app alone_, _A patch writes a
      moved pin's version_, and _A held pin leaves the file alone_ are
      covered,
      `transitions_on_a_series_touch_no_library_manifest_pin_or_tag`
      still passes with the file among the app's writes, and
      `treefmt --fail-on-change` is clean after a write
- [x] 3.2 Add `cargo xtask generate versions` to
      `src/bin/xtask/tasks/release_groups.rs`, running the projection
      for every group from the file as it stands (design.md D1); verify
      tests cover _A hand-edited file is projected_, _A new member takes
      its group's version_, and _An agreeing tree is untouched_, and the
      command on this tree changes nothing
- [x] 3.3 Make `rehearse` render the group file's write: its hunk in
      `main.patch` for each minted group and `main`'s next version, and
      in `series.patch` for the app and, on a patch, each moved pin,
      read at the same `git show` reference as the manifests (design.md
      D6); verify tests cover _A dry cut renders the file_ and _A dry
      patch renders the moved pin's version_, and _The tree is clean
      afterwards_ still holds

## 4. Checks

- [x] 4.1 Hold the projections to the file in
      `tooling/xtask/src/version_integrity.rs`: `lockstep_violations`
      compares every workspace member's declared version with its
      group's `version` in the file, naming the manifest and the file,
      and holds a pinned group's `version` to the version its pin's tag
      names; `differing_versions` reads a changed `version` value in the
      file as a version write reserved to the bot, a key's introduction
      aside; `release_groups::load` applies the lockstep rule so both
      planners refuse a disagreeing tree (design.md D5); verify tests
      cover every scenario of _Group members declare their group's
      version_ and _Only the release bot writes versions_, a fixture of
      `main`'s root manifest still passes as in-tree,
      `this_workspace_is_in_lockstep` holds against the file, and
      `cargo xtask check version-integrity` on this tree reports
      agreement
- [x] 4.2 Amend the version-writes sentence in `docs/CONTRIBUTING.md`'s
      _Landing a pull request_ to name a group's `version` in
      `tooling/release-groups.toml` beside `[package].version`, and say
      that a crate joining a group runs `cargo xtask generate versions`
      so its manifest takes the group's version; verify
      `the_accepted_types_are_the_ones_contributing_lists` still passes
      and the wording names the file

## 5. Validation

- [x] 5.1 Run
      `openspec validate group-file-versions --strict --no-interactive`
      and `prek run` (or every `.config/hk.pkl` step by hand in a jj
      workspace) and verify clippy, cargo-check, cargo-test, and treefmt
      are green across the change, `just check-generated` is clean (the
      schema regenerated, the workflows and bindings unchanged), and
      `cargo xtask check version-integrity` and
      `cargo xtask check semver` run against the tree as it stands
      report agreement and skip every group by name

## 6. The first cut

Folds in the three audits `library-minting` left open, which this change
now stands in front of; `library-minting` stays open until they run.

- [x] 6.1 (folded into the first real cut of 2026-11-26 at John's call:
      the summary merge #183, `5c50d3a9`, carried the group file, every
      minted member manifest, and the lockfile together, the four group
      tags sit on it, `v0.1.x` was cut from it, and no release run
      started; the series' file is read at 6.2, since the series write
      is still to land) Run a real cut in a scratch repository with this
      change's `xtask`, and verify one landed summary merge carries the
      group file, every minted member manifest, and the lockfile written
      together, its group tags sit on the merge commit, the series
      branch is cut from it, and no release or index run started
      (`library-minting` 3.2). **AUDIT:** the merge, tags, and series
      branch read as above
- [x] 6.2 (the first cut ran 2026-11-26; its series pull request #184
      failed on the pins it wrote and was closed, and `library-minting`
      D7 and D9 revise the series to build in-tree and the planner to
      resume a half-finished cut; seen by 2026-12-14, as
      `library-minting` 6.2 records: #211 landed the file's app version
      with both app manifests and the lockfile in one pull request, and
      `v0.1.0-pre.1` ran the release workflow from its tag, which
      published and failed only at recording, fixed since; the series'
      file states the cut's versions, `bedrock` 0.1.1, `domain` 0.1.1,
      `outpost` 0.2.0, and `transload` 0.1.1. John signed off on
      2026-12-14, accepting that the first recorded preview will be
      `0.1.0-pre.3`) Finish the first cut with the resume: dispatch
      `bump` with `target=preview` and `dry_run=true` and read `refs.md`
      naming the resume of `v0.1.x` and `series.patch` carrying the
      file's app hunk beside the app's manifests and nothing else, then
      dispatch it for real; verify the series pull request lands the
      file's app version with the app's manifests and lockfile entries
      in one commit, `v0.1.0-pre.1` runs the release workflow — which
      records it — as a tag push always has, and the series' file states
      the library versions the cut minted (`library-minting` 6.2).
      **AUDIT:** John signs off on the first library bill of materials,
      as `v0.1.x`'s file states it
- [x] 6.3 (seen 2026-12-13, as `library-minting` 6.3 records: #215 wrote
      the file and `bedrock`'s manifests together on `main` with no
      branch and no app movement; after #216's cherry-pick, #217's
      preview write touched the file's app version and the app's
      manifests alone, leaving `bedrock` at `0.1.1` in the series' file,
      and the pre.2 build describes it as `bedrock-v0.1.1-36-g841cfe08`.
      John signed off on 2026-12-14) Run one group-scoped cut and one
      series `patch` on the real repository at low stakes: verify
      `bedrock-v0.1.2` lands on `main` with the file and `bedrock`'s
      manifests written together, no branch, and no app movement;
      cherry-pick that fix onto `v0.1.x` and verify the series' `patch`
      writes the file's app version and the app's manifests alone,
      leaving `bedrock` at `0.1.1` in the series' file while the build
      describes the drift (`library-minting` 6.3). **AUDIT:** the
      series' file still names the cut's bill of materials
