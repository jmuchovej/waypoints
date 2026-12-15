## 1. The app group by name

- [x] 1.1 Add `release_groups::APP_GROUP = "waypoints"` to
      `tooling/xtask/src/release_groups.rs`, documented beside
      `workspace::APP` as the group's name where that is the crate's;
      make `load_unprojected` refuse a file with no `[group.waypoints]`
      naming the group before the enumeration rule runs; make
      `app_group()` return the constant and `app_version()` read
      `version_of(APP_GROUP)`; delete `Group.owns`, `Group.counts`,
      `Owns`, `Counts`, `remainder_group`, and `closure_groups`; make
      `planners/release.rs::app_group` and its call sites,
      `semver_check::library_members`, and
      `src/bin/xtask/tasks/semver_check.rs` compute the app by the
      constant (design.md D1); verify a fixture without
      `[group.waypoints]` is refused naming the group (scenario _A file
      without the app's group_), a fixture carrying `owns` or `counts`
      does not parse, `a_version_that_is_not_semver_is_refused` no
      longer needs to add `owns` to reach `app_group`,
      `the_readable_members_are_the_library_targets` still omits
      `src-tauri` and measures `crates/cartograph`, and
      `the_app_manifest_projects_the_declared_version` and
      `the_group_file_describes_this_workspace` pass
- [x] 1.2 Make the readers outside Rust tell the app from a library by
      name: `src-tauri/build.rs` skips the group named `waypoints` in
      place of `group.get("owns")`, `distribution/nix/channel.nix` reads
      `groups.waypoints.version` in place of the `owns` filter, and
      `distribution/nix/packages/waypoints/package.nix`'s
      `group-versions` filters `name != "waypoints"` (design.md D1);
      verify `nix eval` of `channel.nix` on this tree answers `nightly`
      and `v0.1.x` as before and fails on a fixture file without
      `waypoints`, the overlay's three packages evaluate on `main`, and
      a development build's `--version` prints `bedrock`, `domain`,
      `outpost`, and `transload` and not the app (scenario _The app is
      told from a library by name_)

## 2. Explicit ownership

- [x] 2.1 Add `Group.paths: Vec<String>` (default empty, "directories
      the group owns beyond its crates and fixtures") and chain it into
      `owned_paths` after `fixtures` with the trailing slash trimmed, so
      `owner_of`, `touched`, and `problems` read it; make `owner_of`
      answer `None` where it answered the remainder; hold a listed path
      in `problems` to what `fixtures` is held to — it exists, it is not
      under `tooling/`, it is named once and nested in no other owned
      path (design.md D2); verify `problems` refuses a listed path that
      does not exist, one under `tooling/`, and one nested in a member,
      naming the path and the group (scenarios _Listed path that does
      not exist_, _Listed path under tooling_, _Overlapping listed
      path_), `a_path_resolves_to_the_group_owning_it` resolves
      `src/app/a.vue` to `waypoints` and still leaves
      `docs/CONTRIBUTING.md` unowned, and `only_members_carry_a_version`
      is unchanged
- [x] 2.2 List `paths = [ "src/" ]` under `[group.waypoints]` in
      `tooling/release-groups.toml` — the file's only `paths` listing;
      `deploy/` is listed by no group — and add one sentence to
      `docs/CONTRIBUTING.md`'s _Landing a pull request_ saying a path
      the file lists for no group counts for no release (design.md D2);
      verify `the_group_file_describes_this_workspace` passes,
      `cargo xtask check version-integrity` on the tree reports
      agreement, `the_accepted_types_are_the_ones_contributing_lists`
      still passes, and on a fixture pull request `version-integrity`
      demands a summary for `src/app/a.vue` beside
      `crates/bedrock/src/lib.rs` naming `waypoints` and `bedrock`
      (scenario _Frontend and library in one pull request_) and demands
      none for `website/a.md` beside the same (scenario _An unlisted
      path beside a library_)

## 3. The closure goes

- [x] 3.1 Drop the closure step from `attribute` in
      `tooling/xtask/src/releases/history.rs` so `Commit.groups` is
      exactly the owners of the commit's paths, and rewrite the module
      doc and `attribute`'s doc to say so; turn
      `a_library_change_counts_for_its_group_and_the_app` into
      `a_library_change_counts_for_its_group_alone`; make
      `a_summary_reads_one_header_per_group` and
      `a_single_group_commit_keeps_its_free_form_scope` assert the app's
      header is absent, `an_ignored_revision_counts_for_no_group` and
      `the_release_bot_s_commits_count_for_no_group` assert the library
      alone, and `a_pull_request_lands_as_one_commit` keep `waypoints`
      because its summary changes `src-tauri/`; make
      `planners/release.rs`'s `library_commit` helper count for the
      library alone (design.md D3); verify tests on `fixture::Repo`
      cover scenarios _Library-only change_, _Frontend change_,
      _Unlisted path_ (a commit under `website/` counts for no group and
      `product_commits` is empty, so a nightly would skip), and _Summary
      across two libraries_, the fixture-floor tests still floor the app
      on a changed `bedrock` fixture, and
      `an_undeclared_api_break_raises_a_cut_to_breaking` and its
      neighbors pass with the helper's new shape

## 4. The app-unmoved refusal

- [x] 4.1 Make `plan` in `tooling/xtask/src/planners/release.rs` refuse
      a cut when no commit in the cycle counts for `APP_GROUP`, after
      the group plans and before `cut_target` and before `--major` is
      read, rendering `refusal.app-unmoved` from
      `tooling/xtask/src/templates.toml` in the `--group` refusal's
      style:
      `nothing to cut for `waypoints`: no counted commit since `<last stable tag>``
      or `in its history`, then the groups that would mint and
      `release-plan cut --group <name>`, or `; no library moved either`
      (design.md D4); verify a cycle of library commits alone refuses
      naming the last stable tag, the moved groups, and `--group`
      (scenario _Library-only cycle_), the same before any stable tag
      names `in its history` (scenario _Before the first stable_),
      `--major` does not bypass it, one app commit beside them plans as
      before, `cut --group bedrock` on the same cycle mints (scenario _A
      group-scoped cut still mints_), and
      `every_message_the_planner_writes_is_conventional_and_skipped` is
      unaffected

## 5. The retired keys

- [x] 5.1 Delete `minted`, `floors`, `features_always_increment_minor`,
      `channels`, `flavors`, and `breaking` from `Group`, `enforce` from
      `GroupFile`, and the enums `Breaking`, `Floor`, `Enforce`,
      `Commits`, `SummaryType`, `VersionWrites`, `Fixtures`, and
      `SchemaRule` with the `Channel`, `Flavor`, and `Transition`
      imports they needed; make `history::Commit::header_for` take the
      rule from `group == APP_GROUP`; regenerate
      `tooling/schemas/release-groups.schema.json` with
      `cargo xtask generate schemas`; drop the keys and `[enforce]` from
      `tooling/release-groups.toml` and rewrite its header comment to
      say what the file says now; drop them from the fixtures in
      `release_groups.rs`, `version_integrity.rs`, `releases/index.rs`'s
      `GROUPS`, `planners/release.rs`'s `SERIES_GROUPS`,
      `tests/version_write.rs`'s `group_file`, and
      `tests/planners_refuse.rs` (design.md D5); verify a fixture
      carrying any retired key or `[enforce]` fails to parse naming it
      (scenario _A retired key does not parse_),
      `the_app_ignores_the_bang_and_reads_the_trailer`,
      `a_library_right_shifts_before_one`, and
      `a_misspelled_key_does_not_parse` hold,
      `the_committed_schema_is_the_generated_one` passes and the schema
      lists `paths` and none of the retired keys,
      `tombi lint tooling/release-groups.toml` passes,
      `nix eval --expr 'builtins.fromTOML (builtins.readFile ./tooling/release-groups.toml)'`
      reads five groups, and `treefmt --fail-on-change` leaves the file
      as written

## 6. Validation

- [x] 6.1 Run
      `openspec validate explicit-group-ownership --strict --no-interactive`
      and `prek run` (or every `.config/hk.pkl` step by hand in a jj
      workspace) and verify clippy, cargo-check, cargo-test, and treefmt
      are green across the change, `just check-generated` is clean (the
      schema regenerated, the workflows and bindings unchanged),
      `cargo xtask check version-integrity` on the tree reports
      agreement, `cargo xtask check semver` skips every group by name,
      and `cargo xtask release plan cut --dry-run` either prints an app
      target with per-group lines or the D4 refusal and leaves
      `git status` clean

## 7. The first dry cut

- [x] 7.1 Run `cargo xtask release plan cut --dry-run` on `main` after
      this change lands and read the app's target, `main`'s next
      version, and each library's counted commits against
      `git log --first-parent`; today the run prints `0.1.0-pre.1` with
      `main` moving to `0.2.0-nightly`, measured over every commit
      (design.md D6). **AUDIT:** John signs off that the app's target is
      what `src-tauri/`, `crates/cartograph/`, `crates/store/`, `src/`,
      and the app's fixtures justify, and no `version` value in the file
      was touched by this change. Read 2026-11-23 and 2026-11-24 from
      the worktree at this change's tip, since `main` takes pull
      requests only: the app plans `0.1.0-pre.1` on `v0.1.x` with `main`
      moving to `0.2.0-nightly`, measured over the app's own paths;
      `bedrock` 35 commits → `0.1.1`, `domain` 45 → `0.1.1` once D7 set
      `11798f95d` aside, `outpost` 49 → `0.2.0` on
      `feat(outpost)!: deployable Station`, `transload` 7 → `0.1.1`;
      every count matched
      `git log --first-parent --diff-merges=first-parent` by hand, and
      no `version` value moved. John signed off 2026-11-24

## 8. Listed revisions

- [x] 8.1 Turn `Bookkeeping.ignore_revs` in
      `tooling/xtask/src/release_groups.rs` from the blame file's path
      into `Vec<String>` — `#[serde(default)]`, full commit ids that
      count for nothing, with the reason beside each in the file — name
      the blame file in `release_groups::BLAME_IGNORE_FILE` for
      `problems` and `history::ignored_revisions` to read, and refuse in
      `parse` an entry that is not forty lowercase hex digits, naming
      it; make `history::ignored_revisions` return the blame file's
      revisions and the list together; regenerate
      `tooling/schemas/release-groups.schema.json` with
      `cargo xtask generate schemas`; list
      `11798f95d76489e4aa1268828b28233e231cb87c` under
      `[bookkeeping].ignore-revs` in `tooling/release-groups.toml` with
      its reason, and drop the path line from every fixture (design.md
      D7); verify a `fixture::Repo` commit under `crates/domain/` whose
      id the fixture's group file lists counts for no group and is
      absent from `product_commits` (scenario _A listed revision counts
      for nothing_), `parse` refuses a short id naming it (scenario _A
      short id is refused_), `the_committed_schema_is_the_generated_one`
      and `the_group_file_describes_this_workspace` pass,
      `tombi lint tooling/release-groups.toml` passes,
      `nix eval --impure --expr 'builtins.fromTOML (builtins.readFile ./tooling/release-groups.toml)'`
      still reads five groups, and
      `cargo xtask release plan cut --dry-run` plans `domain` at `0.1.1`
      over 45 commits with the other groups unchanged
