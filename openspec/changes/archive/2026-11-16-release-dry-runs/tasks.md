# Tasks

Lands after `protected-branches` archives and before `library-minting`.
Group 1 is landable alone, with its rename done the same morning; groups
2 and 3 land together, because a workflow whose inputs changed before
its planner did would reject its own dispatch.

## 1. The date-named nightly

- [x] 1.1 Replace `first_nightly`, `next_nightly`, and `stamped` in
      `tooling/xtask/src/releases/version.rs` with one constructor
      taking the target and the UTC date, yielding
      `{target}-nightly.{YYYYMMDD}` with no build metadata; make a
      nightly parse only in that shape, refusing build metadata or an
      identifier that is not eight digits; make `build_numbers` read the
      date identifier (Android the identifier itself, iOS `YYYY.MM.DD`
      rebuilt from it, zero-padded as today); verify
      `cargo nextest run -p xtask` passes with tests covering the
      scenarios _A date-named version_, _Dates order without a tie_, _An
      earlier-grammar tag is refused_ (`v0.1.0-nightly.2+2026.11.08`
      does not parse as a nightly), and _Build numbers come from the
      identifier_, and that `channels_stay_ordered` holds under the new
      grammar
- [x] 1.2 Make the planner in `tooling/xtask/src/planners/nightly.rs`
      decide from the UTC date (`Version::nightly` formats it;
      `date_stamp` goes), give `Decision` the _Taken_ outcome (work
      landed but today's version equals the latest tag), stop restamping
      _Current_, and fail the planner naming any `v*-nightly.*` tag that
      does not parse (design.md D1); verify unit tests cover all three
      outcomes, including _A second run on a taken day_ on a
      `fixture::Repo` with a product commit after today's tag, and that
      a tag list holding `v0.1.0-nightly.2+2026.11.08` fails naming it
- [x] 1.3 Rename the entry in `nix/releases/nightly.json` to
      `v0.1.0-nightly.20261108` with its rev and hash unchanged; update
      the comments that spell the old grammar in
      `nix/packages/waypoints/package.nix` (`app-version`),
      `nix/releases/default.nix`, and the module docs of
      `planners/nightly.rs` and `releases/version.rs`; move the version
      comparison in `website/shared/utils/releases.ts` and the fixtures
      in `releases.test.ts` to the new grammar, with no case for the old
      shape; verify `rg 'nightly\.[0-9]+\+'` over the tree finds only
      openspec artifacts and the tests that refuse the old shape, the
      website tests pass, and `nix eval` of the nightly package resolves
      the renamed entry
- [x] 1.4 **AUDIT:** done 2026-11-15 — the tags and the release record
      renamed by hand, both old-grammar tags deleted, the bucket's
      objects renamed through the 11-08 build, and the first scheduled
      nightly minted `v0.1.0-nightly.20261115` and recorded it through a
      pull request that merged itself; the release records were then
      removed on purpose, since no notes should publish yet, and the
      index repaired to the 11-08 entry through the index workflow's
      dispatch. Original wording: right after group 1 merges and before
      that day's scheduled nightly, John renames the two published
      nightlies — under a temporary bypass on `protected-releases` (a
      `bypass_actors` entry in `tooling/infra/github.tf`, applied and
      then reverted), create `v0.1.0-nightly.20261025` at `48f4fef5c`
      and `v0.1.0-nightly.20261108` at `4444c8a59` and delete the two
      old tags;
      `gh release edit v0.1.0-nightly.2+2026.11.08 --tag v0.1.0-nightly.20261108`;
      move the objects under `nightly/v0.1.x/` in R2 to the new file
      names; rewrite the channel manifest with
      `cargo xtask release-manifest --tag v0.1.0-nightly.20261108`;
      verify `git ls-remote --tags origin 'v*'` lists only new-grammar
      tags, the release record opens under its new tag, the website
      lists the renamed objects, and the next scheduled nightly mints
      `v0.1.0-nightly.{date}` and records it in the index through a pull
      request that merged itself

## 2. Two flags, one planner on every channel

- [x] 2.1 Replace `tooling/xtask/src/bin/xtask/tasks/nightly_plan.rs`
      with `publish_plan.rs`:
      `cargo xtask publish-plan <channel> [--tag <tag>] [--dry-run] [--build|--no-build]`
      (`--build` default on), refusing `--no-build` without `--dry-run`
      before anything is read, refusing `--tag` on nightly, requiring
      `--tag` on a real preview or stable run and defaulting it to
      `v{manifest version}` on a dry one, refusing a tree whose manifest
      classifies as another channel, building the day's version on a dry
      run whatever the decision when `--build` is on, and writing the
      decision, would-be tag, and version to `$GITHUB_STEP_SUMMARY`;
      `Plan` gains `dry_run`, loses `build_only`, and `SKIP` serves a
      real run's _Current_ and _Taken_ (design.md D2, D3); update
      `tooling/xtask/tests/planners_refuse.rs` to the new name; verify
      CLI tests cover every row of D2's table and the scenarios _A dry
      run reports the would-be tag_, _A dry run builds when asked,
      whatever the decision_, _No-build without dry-run is refused_, and
      _A real run without a tag is refused_, and
      `the_prepare_job_republishes_exactly_the_plans_fields` passes with
      `dry_run` among the outputs
- [x] 2.2 Make `jobs::prepare` in `tooling/xtask/src/workflows/_jobs.rs`
      take the channel and wire it on every channel in
      `workflows/release.rs`, dropping `BUILD_ONLY_ON_DISPATCH`, the
      `Option<PrepareJob>` arms of `build`, `publish`,
      `withdraw_release`, and `create_release`, and the planner-less
      arms of `helpers::tag`, `tag_condition`, and `guard`; the App
      token and `botswain_credentials` steps stay nightly-only; shape
      the dispatch inputs per design.md D4 — nightly `build` and
      `platforms`; preview and stable `tag`, `dry_run` (default true),
      `build` (default true), `platforms`; `release_index.rs`'s
      `dry_run` default flipped to true — with the planner flags
      rendered as
      `${{ github.event_name == 'workflow_dispatch' && inputs.dry_run && '--dry-run' || '' }}`
      and
      `${{ github.event_name == 'workflow_dispatch' && !inputs.build && '--no-build' || '' }}`,
      nightly's `--dry-run` from the event name alone; narrow
      `guard_dispatch` to `!inputs.dry_run` and drop the build-only
      wording from `reject_tag_with_platforms_subset`; verify generator
      tests hold every channel to a `prepare` job in every `needs`, each
      workflow to its inputs and defaults, the planner step to the two
      expressions with the event guard first, and the guard to the
      dry-run conjunct; `cargo xtask workflows` regenerates
      `release-{nightly,preview,stable,index}.yaml` and
      `just check-generated` is clean

## 3. The dry counterparts

- [x] 3.1 Add `--dry-run --into <dir>` to
      `tooling/xtask/src/bin/xtask/tasks/release_manifest.rs`, rendering
      the body to `manifest.json` under the directory and building no
      store client, and `--rev <sha>` to `tasks/release_index.rs`,
      rendering the entry for a tag that does not yet exist from that
      commit's manifest and source hash under the same channel-agreement
      check (`classify`, whose mismatch tests cover _The channel check
      still applies_), writing to `nix/releases/{channel}.json` under
      `--into` on a dry run; verify the CLI tests hold `--rev` and
      `--into` to dry runs, a dry `release-manifest` writes the manifest
      the store would have received, and neither path reaches R2 or the
      index
- [x] 3.2 Add the dry counterparts to
      `tooling/xtask/src/workflows/_steps.rs` and `_jobs.rs` per
      design.md D5: the publish job renders the notes
      (`git-cliff --unreleased --tag "$TAG"` for a tag that does not
      exist, `--latest` for one that does), the manifest, and the index
      entry for `github.sha` into `${RUNNER_TEMP}/dry-run/` and uploads
      it as `dry-run-<channel>` with `retention-days: 7` — all three in
      the one job, since the draft job runs on another runner;
      `release_notes`, `create_release`, `upload_to_store`,
      `publish_release`, `mark_submitted`, both `submit` steps, and
      `write_manifest` gain `if: dry_run != 'true'`;
      `withdraw_release`'s condition gains `&& dry_run != 'true'`;
      verify a new generator test holds every real write step to
      `dry_run != 'true'` and every counterpart to `== 'true'`,
      `the_publish_steps_run_in_order_of_retractability` holds the real
      steps' order with the counterparts after them,
      `every_publish_step_resolves_only_its_own_scope` extends to the
      counterparts resolving nothing,
      `a_withdraw_deletes_only_a_tag_its_run_minted` and
      `withdraw_gates_on_failure_or_shortfall` carry the dry-run
      conjunct, and `cargo xtask workflows --check` is in sync after
      regenerating

## 4. The cut's dry run

- [x] 4.1 Make `release-plan <transition> --dry-run --into <dir>` in
      `tooling/xtask/src/bin/xtask/tasks/release_plan.rs` and
      `planners/release.rs` write `series.patch` and `main.patch` (the
      version writes as `git diff` renders them, computed from
      `git show` of the trees they would land on, so the checkout is
      never touched — _The tree is clean afterwards_ by construction),
      `refs.md` (series branch, tag, and both pull requests' heads,
      titles, and bodies), and `notes.md`
      (`git-cliff --unreleased --tag`) under the directory, still
      printing what it prints today; verify the rendering tests cover _A
      dry cut_'s patch, refs, and both pull requests, and
      `the_cli_takes_a_transition_and_a_dry_run_flag` holds `--into` to
      a dry run
- [x] 4.2 Add the `dry_run` input (default true) to
      `tooling/xtask/src/workflows/release_plan.rs`, pass `--dry-run`
      through to the planner, gate `land_write`, `auto_merge`,
      `bump_main`, `wait_for_merge`, the tag token, and
      `tag_merge_commit` on `!inputs.dry_run`, and upload the directory
      as `dry-run-release-plan` with `retention-days: 7` on
      `inputs.dry_run`; verify generator tests hold every landing step
      to the gate and the upload to its inverse,
      `a_cut_opens_both_pull_requests_before_the_wait` and
      `the_tag_waits_for_the_merge_commit` still pass, and
      `just check-generated` is clean

## 5. Tags from the remote

- [x] 5.1 Make `nightly_tags` in `planners/nightly.rs` and `stable_tags`
      in `planners/release.rs` read
      `git ls-remote --tags --refs origin 'v*'` instead of
      `git tag --list`, failing when `origin` cannot be reached
      (design.md D7); verify `latest_nightly` and `last_stable` tests
      still pass over tag lists, and a local
      `cargo xtask publish-plan nightly --dry-run --no-build` with a
      stale local-only `v0.1.0-nightly.20261201` tag decides from the
      remote's tags alone — on 2026-11-12 refusing the remote's
      earlier-grammar `v0.1.0-nightly.1+2026.10.25` by name, the local
      tag never seen (scenario _Stale local tags do not vote_)

## 6. Validation and the first dry runs

- [x] 6.1 Run `openspec validate release-dry-runs --strict` and
      `prek run` (or every `.config/hk.pkl` step by hand in a jj
      workspace) and verify clippy, cargo-check, cargo-test, and treefmt
      are green across the change, `just check-generated` is clean, and
      `tooling/infra/github.auto.tfvars.json` is unchanged (no required
      check renamed) — run by hand on 2026-11-12: the strict validation,
      `cargo check`/`clippy`/`nextest` for xtask (334 tests) and the
      workspace clippy under the nightly flavor, rustfmt/nixfmt/oxfmt on
      the touched files, typos, zizmor, `cargo xtask license check`, and
      `cargo xtask workflows --check`; `just check-generated`'s notices
      regeneration differed only by this workstation's wider
      `website/node_modules`, which CI's own run decides; the tfvars are
      unchanged
- [x] 6.2 Done 2026-11-15 — all three dispatched: the dry cut rendered
      its four files; the nightly and preview rehearsals ran every
      build, skipped every real write, rendered the three counterparts,
      and uploaded them; the step summaries named the would-be tag and
      the decision; nothing was minted. The first runs found two bugs,
      fixed before the reruns: the upload step's path was not
      shell-expanded by the action, and the dispatch guard's job-level
      condition skipped every build that needed the job. John read the
      dry cut's refs and patches and confirmed them. Original wording:
      dispatch a nightly dry run from `main`, a preview dry run from a
      scratch series branch, and a dry cut from `main`; verify each
      run's `dry-run-*` artifact holds the files design.md D5 names, the
      step summary names the would-be tag and the decision, R2 and the
      forge hold no new object, record, or tag, no pull request opened,
      and the next scheduled nightly after landing mints
      `v0.1.0-nightly.{date}` and records it in the index through a pull
      request that merged itself. **AUDIT:** John reads the dry cut's
      `refs.md` and patches and confirms they are what the first real
      cut should do
