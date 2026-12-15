## 1. Attribution and severity

- [x] 1.1 (done 2026-11-16 as `releases/history.rs`, with
      `product_commits` kept as the subjects view; attribution lives on
      `GroupFile`) Make the planners' walk group-aware and first-parent
      in `tooling/xtask/src/releases/index.rs` (or a sibling the group
      parser owns):
      `git log --first-parent --diff-merges=first-parent --name-only`
      with a format carrying subject, body, and
      `%(trailers:key=Covenant,valueonly)`, each commit attributed to
      the groups whose own paths it changed (libraries) or to the app
      for its own paths and every group's, with
      `distribution/nix/releases/`, revisions in
      `.git-blame-ignore-revs`, and the bot's `chore(release):` commits
      excluded; keep a subjects-only view for the nightly planner
      (`planners/nightly.rs`); extend `fixture::Repo` to make merges,
      bodies, and trailers; verify tests cover every scenario of _Groups
      own disjoint paths, and the app counts what it ships_ and _A
      planner reads first-parent history_, and the existing
      `index_commits_do_not_move_a_cut_target` and
      `an_index_commit_does_not_wake_a_quiet_repository` still pass
- [x] 1.2 (done 2026-11-16: `Commit::header_for` in
      `releases/history.rs`, `Version::next_library` sharing `cut`'s
      bumper) Parse summaries and feed each group its own header through
      `next_version::VersionUpdater` — library groups with the crate's
      defaults (0.x right-shift), the app with
      `features_always_increment_minor(true)` and `!` ignored, building
      on `Version::cut` in `releases/version.rs` rather than beside it —
      the app's declared type being the highest among a commit's
      headers; verify tests cover both scenarios of _A multi-group
      commit is a summary_ on a `1.x` base
- [x] 1.3 (done 2026-11-16: `cut_target` and `CutOptions` in
      `planners/release.rs`, `Version::cut_major`, the `--major` flag
      refused off a cut) Implement the app's trailer rule in
      `tooling/xtask/src/planners/release.rs` and
      `release-plan cut --major` in
      `src/bin/xtask/tasks/release_plan.rs`: a `Covenant: break` since
      the last stable floors the app and makes a cut without `--major`
      refuse naming the commits; `--major` targets the next major with
      or without a trailer; verify tests cover all three `1.2.0`-base
      scenarios of _The app breaks only on a covenant trailer_ and
      `the_cli_takes_a_transition_and_a_dry_run_flag` grows to cover the
      flag

## 2. Pin checks

- [x] 2.1 (done 2026-11-16: `Pin`, `pins_in`, `pins`, and
      `pin_violations` in `version_integrity.rs`, appended by `run`; a
      pin is read from a git dependency's tag against the group's
      template) Extend `cargo xtask check version-integrity` (the task
      `release-groups-guards` lands) with the pin checks (design.md D8):
      on a series branch whose root `[workspace.dependencies]` declares
      a library group as `git` + `tag`, any change under that group's
      own paths is refused naming the path and the pin, unless the
      author is `wp-botswain[bot]` moving the pin; every crate that
      depends on a group pins the same tag, or the check names both
      manifests; a series whose groups are still `path` dependencies
      passes its library paths; verify unit tests cover all four
      scenarios of _A series branch takes library changes only by pin_,
      including that a fixture of `main`'s root manifest — what a series
      cut before minting inherits — passes a `crates/bedrock` change

## 3. Minting at cut, and per-channel library builds

- [x] 3.1 (done 2026-11-16: `GroupPlan`, `Floor`, `CutOptions::group`,
      `Plan::library`/`with_groups`/`summary_headers`,
      `git::remote_tags_like`; the walk also treats every commit the bot
      authored as bookkeeping, so the summary stays out of the next
      cycle) Extend `plan` in `planners/release.rs` for a cut with a
      per-group plan — current version from the anchor manifest, last
      tag from `git tag --list '<prefix>*'`, counted commits over
      `<tag>..HEAD` or, with no tag, the whole first-parent history as
      `log_range` already does for the app, next version under
      right-shift — and make the dry run print every group's current and
      next version alongside the app's; add `--group <name>` and
      `--floor major|minor|patch` to
      `src/bin/xtask/tasks/release_plan.rs` for a group-scoped cut that
      mints one library, creates no branch, moves nothing else, and
      refuses with no counted commits; verify tests cover _Cut with
      library work_, _Cut without library work_, _First cut of a group
      with no tag_, _Group-only cut_, _A floor raises a group's bump_,
      and _Nothing to cut_, that `release-plan cut --dry-run` on the
      tree prints five groups, and that with `--into` the rehearsal
      `release-dry-runs` added renders each group's current and next
      version and the tag it would mint into `refs.md` beside the app's
      refs, and every changed library manifest's write into
      `main.patch`, where the summary commit lands them (scenario _A dry
      cut names every group it would mint_)
- [x] 3.2 (implemented 2026-11-16 — `execute` writes the main-side
      manifests, `release-land tag-groups` and `open-series` replace
      `bump-main`, the main pull request reads a body file, and the
      `major`/`group`/`floor` inputs are in; the scratch-repository
      AUDIT was folded into the first real cut of 2026-11-26 at John's
      call, which showed one landed summary merge — #183, `5c50d3a9` —
      its four tags on the merge commit, and `v0.1.x` cut from it, with
      no release run started) Make the cut mint the groups it planned,
      inside the one run that already opens the pull request, waits for
      its merge, and tags the merge commit: phase one writes every
      changed manifest into the tree and opens its pull request through
      `land_write`, titled `summary: cut <version>` with one
      `chore(release): <group> <version>` body header per changed group
      and one for `main`'s own bump; once `wait_for_merge` returns the
      merge commit, the run tags each named group at it with
      `tools::github::create_tag` (one `release-land tag` per group,
      reading the plan's outputs back), cuts `v{minor}.x` from it with
      `create_branch`, and opens the series' first pull request; a
      group-scoped cut stops after its tag; add `group`, `floor`, and
      `major` dispatch inputs to `workflows/release_plan.rs` beside
      `dry_run`, rendered into the planner's flags; verify a unit test
      parses the body back into the tags it mints, the scenario _Tags
      land on the merge commit_, that every tagging and landing step
      stands down on a dry run, and that a group tag matches neither the
      release workflows' `v[0-9]+…` patterns nor the index workflow's
      `v*` (a test over the generated triggers). **AUDIT:** a
      scratch-repository run shows one landed summary merge, its tags on
      the merge commit, and the branch cut from it, with no release or
      index run started
- [x] 3.3 (revised 2026-11-26: the pin rewrite below is withdrawn by D7
      and removed by 7.1; the series' first write is the app's
      projection alone. Done 2026-11-16: `open_series` pins each library
      group at its newest tag on the remote through `pin_workspace` —
      toml_edit over the root manifest alone, so the series pull request
      stays one group — drops the pinned crates from the members under a
      comment, and runs `cargo update --workspace`; the overlay reads
      the lockfile's `outpost` pin and builds the Station from that
      tag's tree with the tag's own recipe; the dry cut renders the
      pinned manifest into `series.patch`, and tombi keeps it as
      written. The series-side gates — `cargo metadata` resolving every
      group from its tag, a build ignoring an in-tree `crates/bedrock`
      edit, `nix build .#outpost` from the pin — need minted tags, and
      are read at 6.2's rehearsal) Make the series' first pull request
      pin what the cut minted (design.md D7): rewrite every library
      group's entry in the series' root `[workspace.dependencies]` from
      `path` to `git = <this repository>, tag = <group>-v<version>`,
      remove the library crates from the series' `[workspace].members`
      while leaving them on disk with a manifest comment saying why,
      regenerate `Cargo.lock`, write the app version in the same commit,
      and make `distribution/nix/packages/outpost/package.nix` (through
      `distribution/nix/overlay.nix`) build the Station from the
      `outpost` tag the lockfile pins on a series ref and from the tree
      on `main`; verify `cargo metadata` on the series resolves every
      group from the tag with one copy per group, a build on the series
      ignores an edit to its in-tree `crates/bedrock`,
      `nix build .#outpost` on the series ref resolves `outpost` from
      the pin and reports the pinned manifest's version while an edit to
      the series' in-tree `crates/outpost` changes nothing, and the
      scenarios _A cut starts pinned to what it minted_, _Two series on
      different library versions_, _One copy of each group per binary_,
      _Main builds in-tree_, and _A series builds the Station from its
      pin_
- [x] 3.4 (done 2026-11-16: crane, a flake input whose locked revision
      the recipes read from the tree's own `flake.lock` through
      `distribution/nix/packages/crane.nix`; the Station and the
      development-flavor app both build from this tree under it, the app
      through nixpkgs' tauri hook with the flavor features passed to
      tauri itself, which is what picks the flavor's `[[bin]]`; both
      recipes also lose the stale `vendor/` fileset entry that had
      failed their evaluation since the patches moved to
      `tooling/patches`; the generator test
      `a_build_fetches_a_series_pin_with_nothing_configured` holds every
      build job free of git credentials, and
      `environments_follow_the_vault_credential` still passes; the
      offline build of a series package waits on the first minted tags,
      at 6.2) Make `distribution/nix/packages/waypoints/package.nix`
      vendor the git sources a series' `Cargo.lock` pins, so the sandbox
      build is offline: choose between `cargoLock.outputHashes` (one
      hash per pinned tag, moving with every pin, which `nix-pins`
      declined to carry) and crane, record the choice in design.md D7,
      and settle the `outpost` recipe's dangling
      `pins.cargoOutputHashes` read with it; no credential plumbing,
      since the repository is public; verify a series build job in
      `tooling/xtask/src/workflows/_jobs.rs` fetches its pins with
      nothing configured, `nix build` of a series package evaluates and
      builds offline after vendoring, and the generator's
      `environments_follow_the_vault_credential` still passes
- [x] 3.5 (revised 2026-11-26: the pin moves and the broken-line
      diagnosis below are withdrawn by D7 and removed by 7.1; `patch` is
      the app's patch bump. Done 2026-11-16: `plan(Patch)` reads the
      series' pins from its root manifest as the remote has it, moves
      each along its line to the newest tag the remote holds — a line as
      cargo reads a caret — and walks `main` since that tag for a
      breaking header; a group with nothing newer and a break since its
      pin holds, naming the commit and pointing at a new cut, while the
      patch still moves the app; a move is written by `pin_workspace`
      beside the app's bump and `cargo update --workspace`, and renders
      into `series.patch` and `refs.md`. The group file now loads on a
      pinned series, where the pinned crates are not members. The API
      check's half of the detection joins with 4.1) Make `patch`
      library-aware (design.md D1): for each library group whose pin on
      the series lags a newer tag on `main` of the same line, move the
      pin; where `main`'s group has taken a break since the pin —
      detected by the stable-flavor API check against the pinned tag, or
      by a breaking header in the counted commits — refuse for that
      group, name the breaking commit, and print that a new cut is the
      way to ship the fix; verify tests cover _A fix reaches a series by
      pin_, _A line broken on main cannot be patched into a series_, and
      _Backport to a series branch_
- [x] 3.6 (done 2026-11-16:
      `transitions_on_a_series_touch_no_library_manifest_pin_or_tag` —
      no moves, no pins, no library tag, nothing landing on `main`, and
      the app's manifests and lockfile alone, for advance, promote, and
      a pin-free patch) Confirm advance and promote never touch a
      library manifest, pin, or tag; verify a test over a fixture branch
      covers each transition
- [x] 3.7 (done 2026-11-16: the section _A series branch takes library
      code only by pin_ under _Landing a pull request_, quoting the
      series-pin refusal as `pin_violations` prints it) Amend
      `docs/CONTRIBUTING.md` with the rule that a series branch never
      takes library code directly — a library change reaches a series by
      a pin moved by `patch`, and a cherry-pick summary touching library
      paths is split; verify the wording names the refusal the check in
      2.1 prints

## 4. Evidence floors

- [x] 4.1 (done 2026-11-16: `cargo-semver-checks` 0.51 joins the xtask
      lane through ubi, since the aqua registry lacks it, and the
      lockfile carries it — and loses a stale `tauri-cli` 2.11.4 entry
      that had kept `just mise-lock-check` red;
      `cargo xtask check semver` and the `semver` job, which the
      generator lists among the required checks for John to apply; the
      measurement does not use `--baseline-rev`: the tool's own build is
      a throwaway project depending on the crate, which resolves afresh
      and fails on what the lockfile pins — derive_more's `display`
      grammar, here — so each side is documented as rustdoc JSON in its
      own workspace, the baseline tag as a worktree under
      `target/semver-checks/`, and the tool compares the two JSONs.
      Measured on this tree: `domain` documents in 51 s current and 36 s
      baseline, the comparison in 0.08 s. The scenarios are
      `semver_check`'s tests; `just mise-lock-check` is green) Add
      `cargo-semver-checks` to `waypoints.mise.tools` in `devenv.nix`
      for the `xtask` lane and regenerate the lockfiles with
      `just mise-lock`; add a `semver` job to the `version-integrity`
      workflow that runs
      `cargo semver-checks --baseline-rev <group's last tag> --features stable`
      for each library-target member of every library group the pull
      request touches, Linux only, fails on a detected break the group's
      header does not declare, and skips a group with no `<prefix>*` tag
      with a message naming it (design.md D5, D8); verify tests cover
      all four scenarios of _An undeclared API break fails the pull
      request_ and _A nightly-gated break is not evidence_, and
      `just mise-lock-check` is green. **AUDIT:** `--baseline-rev`
      builds `publish = false` crates on the pinned toolchain, including
      the turso pre-release, in acceptable time
- [x] 4.2 (done 2026-11-16: `group_plan` measures a group against its
      last tag where something counted since it, and `GroupPlan::decide`
      raises the bump to breaking on a detected break under `Raise`; a
      group with no tag is not measured and its dry-run line says the
      cut mints its baseline; the procedural macro is left out by
      `library_members`) Apply the API floor at cut, raising a library
      group's bump to breaking when the stable-flavor check reports a
      break its commits did not declare, and skipping a group with no
      tag with the same message; verify the scenarios _Undeclared API
      break reaches a cut_, _Declared break with no evidence_,
      _Procedural macro member_, and _Group with no tag yet_
- [x] 4.3 (done 2026-11-16: `fixture_breaks` reads the name-status diff
      from the last stable tag — a modified or deleted fixture by its
      owning group, a group's own README and an added fixture aside —
      raising the group through `Raise::fixtures` and refusing the app's
      cut without `--major`, naming the fixture; before a stable tag
      exists there is nothing to diff from) Apply the fixture floor at
      cut, to the owning group and the app, from the paths changed under
      `covenant/fixtures/<group>/` (the directories
      `release-groups-guards` creates) since the last stable tag,
      skipping each group's own `README.md`; verify the scenarios
      _Domain fixture modified_ and _A group's README is edited_

## 5. Build data

- [x] 5.1 (done 2026-11-16: `GroupVersion` beside `BuildInfo`, carried
      in its `groups`; `src-tauri/src/group_versions.rs` holds the
      resolution — injected `WAYPOINTS_GROUP_VERSIONS`, the lockfile's
      tag pin, `git describe --tags --match '<prefix>*'`, the anchor's
      declared version — shared by path with `build.rs`, which reads the
      group file and bakes `group=version` pairs; `--version` prints
      every group and `build_info` returns them; the three scenarios are
      the module's tests; the bindings regenerated with
      `cargo xtask generate bindings`,
      `cartograph/typescript/types.g.ts` alone changing) Add a
      group-version structure alongside `BuildInfo` in
      `crates/cartograph/src/build_info.rs`, baked by
      `src-tauri/build.rs` per group as injected value first, then the
      pinned tag read from `Cargo.lock` when the group is a git
      dependency, then `git describe --tags --match '<prefix>*'` on
      `main`, then the anchor manifest's declared version; register it
      in `tooling/xtask/src/typegen.rs`; print it from `--version` in
      `src-tauri/src/bin/waypoints.rs` and return it from the
      `build_info` command in `src-tauri/src/commands/meta.rs`; verify
      tests cover all three scenarios of _Builds embed every group's
      version_ and `just check-generated` is clean after regenerating
      the bindings
- [x] 5.2 (done 2026-11-16: every build job checks out full history with
      tags, which is the whole of the generated workflows' diff; the
      three manifests carry the directive and tombi reformatted
      `domain`'s one multi-line inline table into 1.0;
      `distribution/nix/lockfile.nix` is the one reader of the
      lockfile's git pins, for the overlay's Station and for the recipe,
      which injects `WAYPOINTS_GROUP_VERSIONS` from the pin or the
      anchor manifest; a nix build of the development app from this tree
      carries `bedrock=0.1.0,domain=0.1.0,outpost=0.1.0,transload=0.1.0`
      in its derivation and its `--version` prints every group. The
      AUDIT — a nightly build's `--version` naming tags — waits on the
      first cut) Make the release build jobs' checkout in
      `workflows/_jobs.rs` fetch tags; add
      `#:tombi toml-version = "v1.0.0"` to `crates/bedrock/Cargo.toml`,
      `crates/domain/Cargo.toml`, and `crates/transload/Cargo.toml`
      (`crates/outpost` and the root already carry it), since
      `builtins.fromTOML` reads strict TOML 1.0; and make
      `distribution/nix/packages/waypoints/package.nix` inject each
      group's version — from the lockfile's pin on a series, from the
      anchor manifest on `main`, as `distribution/nix/channel.nix`
      already reads the app's; verify `cargo xtask generate workflows`
      changes only the build jobs' checkout step, `tombi lint` passes on
      the pinned manifests, and `nix build` of the nightly package logs
      the injected values. **AUDIT:** a nightly build and a Nix build
      both report group versions in `--version`

## 6. Validation and the first cut

- [x] 6.1 (done 2026-11-16: the change validates strictly; clippy,
      check, and the suites are green for `xtask` and the app crate;
      rustfmt, tombi, nixfmt, deadnix, and zizmor are clean on every
      touched file — a tree-wide `treefmt` in this jj workspace rewrote
      69 unrelated files, icons and archived specs among them, which
      were restored; against this tree with a single-group payload,
      `cargo xtask check version-integrity` corrects nothing and
      `cargo xtask check semver` skips every group by name for want of a
      tag) Run
      `openspec validate library-minting --strict --no-interactive` and
      `prek run` (or every `.config/hk.pkl` step by hand in a jj
      workspace) and verify clippy, cargo-check, cargo-test, and treefmt
      are green across the change, and that
      `cargo xtask check version-integrity` run against the tree as it
      stands refuses nothing: no pin, no tag, so every check this change
      adds reports inert
- [x] 6.2 (the first cut ran 2026-11-26: the rehearsal's per-group
      targets were what the first-parent history justifies — `bedrock`
      0.1.1, `domain` 0.1.1, `outpost` 0.2.0 on its declared breaks,
      `transload` 0.1.1 — the summary #183 merged itself as `5c50d3a9`,
      the four tags sit on it, `v0.1.x` was cut from it, and no release
      run started; the series pull request #184 failed to compile on its
      pins and was closed, which is what revised D7 and added D9; seen
      by 2026-12-14: the rehearsal 48119807428 named the resume of
      `v0.1.x`, and its `series.patch` changed only the app's version in
      the group file, both app manifests, and the lockfile; the resume's
      final landing, #211, touched only `tooling/release-groups.toml`,
      the two app manifests, and `Cargo.lock`; `v0.1.0-pre.1` sits on
      its merge commit `4f1f7724`, and its run 49012204928 built every
      platform and published but failed at recording, the empty-tag
      fault #212 fixed on `main` and #213 on the series, so the index's
      `preview.json` is still empty; the series' file names `bedrock`
      0.1.1, `domain` 0.1.1, `outpost` 0.2.0, and `transload` 0.1.1, the
      versions the cut minted; the `v0.2.0-nightly.20261213` macOS
      build's `--version` names every group by its tag:
      `bedrock-v0.1.2`, `domain-v0.1.1-68-g5939dc0c`,
      `outpost-v0.2.0-68-g5939dc0c`, `transload-v0.1.1-68-g5939dc0c`.
      John signed off on 2026-12-14, accepting that the first recorded
      preview will be `0.1.0-pre.3`) Finish the first cut with the
      resume: dispatch `bump` with `target=preview` and `dry_run=true`
      and read `refs.md` naming the resume of `v0.1.x` and
      `series.patch` carrying the app's projection alone, then dispatch
      it for real; verify the series pull request lands the group file's
      app version, the app's manifests, and the lockfile's app entries
      and nothing else, `v0.1.0-pre.1` is tagged on its merge commit and
      runs the release workflow — which builds every platform from the
      series' tree, publishes, and records it — and the next nightly's
      `--version` names every group tag. **AUDIT:** John signs off on
      the first library bill of materials, as `v0.1.x`'s group file
      states it
- [x] 6.3 (seen 2026-12-13: #214 landed the `bedrock-derive` fix on
      `main`; the group bump's rehearsal 49138708624 named `bedrock`
      `0.1.1` → `0.1.2` and nothing else, and #215 minted
      `bedrock-v0.1.2` on its merge commit `5939dc0c`, touching only the
      group file, `bedrock`'s three manifests, and `Cargo.lock`, with no
      branch, no app movement, and no release run for the tag; #216
      carried the fix to `v0.1.x` and passed version-integrity; the
      preview rehearsal 49150702582 named an advance to `0.1.0-pre.2`,
      which landed as #217 writing the app's paths alone while the
      series' file kept `bedrock` at `0.1.1`; the pre.2 macOS build's
      `--version` reads `bedrock-v0.1.1-36-g841cfe08`. Every group reads
      `-36` there, since `git describe` counts the series' commits since
      the cut rather than those touching a group, so the drift shows
      `bedrock` past its tag without singling out the cherry-pick. John
      signed off on 2026-12-14) Run one group-scoped cut and one series
      `patch` on the real repository at low stakes: land a `bedrock` fix
      on `main`, run `bump --group bedrock`, and verify `bedrock-v0.1.2`
      lands on `main` with the group file and `bedrock`'s manifests
      written together, no branch, no app movement, and no release run;
      cherry-pick that fix onto `v0.1.x` through a pull request and
      verify version-integrity passes it; run `bump --channel preview`
      and verify the app patch-bumps to `0.1.0-pre.2` while `bedrock`
      stays `0.1.1` in the series' group file, and the series build's
      `--version` describes `bedrock` as commits past `bedrock-v0.1.1`.
      **AUDIT:** the described drift reads as the cherry-pick

## 7. In-tree series and the resume

Revised D7 and D8, and D9, after the first cut (2026-11-26). 6.2 and 6.3
run once this section lands on `main`.

- [x] 7.1 (done 2026-11-26: `open_series` and `execute` write the app's
      projection alone; `PinMove`, `pin_workspace`, `update_lockfile`,
      `remote_pins`, `Plan.moves`, and the `pinned` and `pin-*`
      templates are gone, and `written_paths` no longer names the root
      manifest;
      `every_transition_writes_the_whole_group_and_its_lockfile` holds
      every transition to the group file, the app's manifests, and the
      lockfile,
      `transitions_on_a_series_touch_no_library_manifest_pin_or_tag`
      still holds, and `tests/version_write.rs` lands a series write of
      the app's paths alone) Make a series build in-tree in
      `tooling/xtask/src/planners/release.rs`: `open_series` writes the
      app's projection alone — delete `pin_workspace`, the members
      rewrite, the `[manifest] pinned` template in `templates.toml`, and
      the `cargo update --workspace` it ran; `plan(Patch)` loses the pin
      moves and the broken-line diagnosis and is the app's patch bump;
      the rehearsal's `series.patch` carries the app's writes alone
      (design.md D7); verify
      `transitions_on_a_series_touch_no_library_manifest_pin_or_tag`
      still holds, the pin-rendering tests are replaced by the scenario
      _The series' first write is the app's alone_, and
      `cargo xtask release bump --channel preview --dry-run` against a
      fixture series renders no dependency hunk
- [x] 7.2 (done 2026-11-26: `Pin`, `pins_in`, `pins`, and
      `pin_violations` are gone, `problems` takes no pinned set, and
      `load_unprojected` reads no pins;
      `library_code_on_a_series_is_an_ordinary_change` passes a fixture
      cherry-pick, the lockstep tests still refuse a disagreeing member,
      and the check run against this branch with a hand-written
      `pull_request` event corrects nothing) Remove the series-pin and
      single-pin checks from `tooling/xtask/src/version_integrity.rs` —
      `Pin`, `pins_in`, `pins`, `pin_violations`, and their call in
      `run` — and the lockstep clause holding a pinned group's `version`
      to its pin (design.md D8); verify a library cherry-pick against a
      fixture series passes, lockstep still refuses a member disagreeing
      with the file, and `cargo xtask check version-integrity` on this
      tree reports agreement
- [x] 7.3 (done 2026-11-26: `group_versions::resolve` is injected →
      described → declared and `build.rs` reads no lockfile;
      `distribution/nix/lockfile.nix` is deleted, the overlay builds
      `outpost` from `tree` on every ref, and the recipe's
      `group-versions` reads the group file alone; `nix eval` of
      `outpost` and the development recipe on this tree succeeds,
      `preview` and `stable` refuse with the index message as before,
      and `nightly` fails here as it does on `main` — the recorded
      `v0.1.0-nightly.20261125` tree predates `packages/waypoints/`; the
      development build's `--version` prints every group as
      `git describe` reads it, `bedrock-v0.1.1-1-g…` and its three
      siblings) Make build data and Nix read no pin:
      `src-tauri/src/group_versions.rs` resolves injected →
      `git describe --tags --match '<prefix>*'` → declared, with its
      tests covering _Built on a series_ as a described tag;
      `distribution/nix/lockfile.nix` loses `pinOf` and `pinWithTag`
      (the file goes if nothing else reads it),
      `distribution/nix/overlay.nix` builds the Station in-tree on every
      ref and drops the fetch under `station`, and
      `distribution/nix/packages/waypoints/package.nix`'s
      `group-versions` reads the group file alone (design.md D6, D7);
      verify `nix eval` of the overlay's three app packages and
      `outpost` on this tree, and a development build's `--version`
      prints every group
- [x] 7.4 (done 2026-11-26: `Transition::Resume` and
      `Version::from_series_branch`; `infer` reads a newest series whose
      group file declares a nightly version as a resume under preview
      and refuses it under stable or `--major`, `plan_on_series` plans
      the `-pre.1` from the branch's name with no `main` landing,
      `withdrawal_in_flight` reads such a series by its name, and
      `landing_in_flight` refuses any write whose release-plan head is
      still on the remote, the bump naming the open pull request;
      `a_series_declaring_a_nightly_version_resumes`,
      `a_landing_still_on_the_remote_is_in_flight`,
      `a_resume_takes_its_version_from_the_series_name`,
      `a_resume_lands_on_its_series_and_cuts_nothing`, and
      `a_preview_bump_resumes_a_half_finished_cut` cover the planner,
      the version, the generator, and the fixture repository) Add the
      resume to `planners/release.rs` and
      `src/bin/xtask/tasks/release/bump.rs`: a newest series whose group
      file declares a nightly version plans `Transition::Resume` — the
      app at `{major}.{minor}.0-pre.1` from the branch's name, written
      and landed as an advance is, publishing `transition=resume`,
      `tag`, `head`, `title`, and `paths` and no `main` landing — and
      the dry run names it (design.md D9); verify planner tests cover _A
      preview bump resumes a half-finished cut_ and _A resume is refused
      while its landing is in flight_, a generator test in
      `workflows/bump.rs` holds the series steps to run and the cut-only
      steps to stand down on `transition=resume`, and
      `tests/version_write.rs` resumes a fixture series declaring
      `0.3.0-nightly` to `v0.3.0-pre.1` writing the app alone
- [x] 7.5 (done 2026-11-26: the section is _A series takes library code
      by cherry-pick_; `group-file-versions`' delta specs and 6.x tasks
      dropped their pin clauses with the artifact revision;
      `the_accepted_types_are_the_ones_contributing_lists` passes and
      `rg -i pin docs/CONTRIBUTING.md` finds only the example
      `chore(deps): pin turso…` subject) Rewrite
      `docs/CONTRIBUTING.md`'s _A series branch takes library code only
      by pin_ as _A series takes library code by cherry-pick_: its
      library versions stay what the cut minted, the build data
      describes the drift, and a library fix lands on the series through
      a pull request like any fix; revise `group-file-versions`' delta
      specs and 6.x tasks to match (design.md D7); verify
      `the_accepted_types_are_the_ones_contributing_lists` still passes
      and `rg -i pin docs/CONTRIBUTING.md` finds only the Nix sense
- [x] 7.6 (done 2026-11-26: both changes validate strictly; the hook
      steps run by hand in this jj workspace — rustfmt, nixfmt, tombi,
      oxfmt, typos, zizmor, `just check-generated`, clippy and the
      suites under both `cargo xtask` and `cargo ci-task` — are green;
      the remaining `pin` matches under `tooling/xtask/src`,
      `src-tauri`, and `distribution/nix` are `nix-pins`, the action and
      store pins, and the Nix sense) Run
      `openspec validate library-minting --strict --no-interactive` and
      the same for `group-file-versions`, `prek run` (or every
      `.config/hk.pkl` step by hand in a jj workspace), clippy and the
      suites under both `cargo xtask` and `cargo ci-task`,
      `just check-generated`, and `zizmor .github`; verify everything is
      green and
      `rg -i "\bpin" tooling/xtask/src src-tauri distribution/nix` finds
      only `nix-pins` and the Nix sense
