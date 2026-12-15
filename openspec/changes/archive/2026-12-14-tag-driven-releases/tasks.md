## 1. The composite actions and the expanded audits

- [x] 1.1 (the two actions are built from the `steps::*` constructors,
      and the sweep, the drift check, and a `runs:`-scoped suppression
      placement cover `.github/actions`; the `$/` reference constructor
      lands with task 1.2, whose jobs are its only callers, so this step
      leaves no unused code; `a_renamed_action_leaves_no_orphan` holds
      the orphan scenario over a temporary root and
      `no_action_checks_out` the action's half of the checkout scenario;
      every workflow regenerates byte-identical) Add
      `tooling/xtask/src/workflows/_actions.rs` with a `CompositeAction`
      (name, description, an ordered map of inputs with description,
      required, and default, and `runs: { using: composite, steps }`
      built from the existing `steps::*` constructors), the two actions
      — `setup-mise` with inputs `mise-version`, `cache`, `free-disk`
      (`none`/`all`/`keep-android`), `rust-cache`, and `setup-nix` with
      inputs `packages` and `extra-nix-config`, the package list read
      from an environment variable — an `ActionFile` beside
      `WorkflowFile` in `workflows.rs` rendering
      `.github/actions/<name>/action.yaml` with the generator's
      disclaimer, `generated_files` and `check` covering that directory,
      `_suppressions::place` placing a step directive under `runs:`, and
      a `$/` reference constructor beside `Action::new` in `_steps.rs`
      (a path form of `uses` in `tooling/gh-workflow/src/step.rs`)
      (design.md D5); verify tests cover scenarios _A job's setup is one
      generated step_, _A renamed action leaves no orphan_, and _A
      checkout precedes the setup_, and
      `the_audited_workflows_are_the_shipped_ones` holds with the two
      actions listed
- [x] 1.2 (the jobs reach the actions through `actions::setup_mise` and
      `actions::setup_nix`, passing only what differs from the defaults;
      `expanded` in `workflows.rs`'s tests splices each action's steps
      in place of its reference, so every per-step audit reads effective
      steps, and `a_job_under_an_environment_asks_for_no_rust_cache`
      holds the cache invariant with a synthetic refusal; the ledger's
      workflows entry owns `.github/actions/**`, the weekly update
      commits it, Renovate's rule covers it, and the audit step runs
      `zizmor .github`; every workflow's diff is its prefix hunks and
      that audit path, `var.github` is byte-identical, and the generated
      tree is in sync; noted and left alone: Renovate's custom manager
      still names `tooling/xtask/src/tasks/workflows/_steps.rs`, a path
      that moved, so the action pins have gone untracked since) Make
      every job use the actions after its checkout — `jobs::test` (Linux
      `free-disk: all`, `cache` on for the changed suite,
      `rust-cache: true`), `zizmor` and `license` (`rust-cache` on the
      license job alone), `prepare`, `build` (`free-disk` `all` on Linux
      and `keep-android` on Android, `cache: true`), the release-plan
      and version-integrity jobs, and the nix jobs `publish`,
      `withdraw_release`, `release_index`, `check_generated`
      (`packages: devenv just`), `devenv_update` — and drop the bare
      prefix steps; expand `$/.github/actions/<name>` steps in
      `workflows.rs`'s test helper so every per-step audit runs over
      effective steps, and add the invariant that a job declaring an
      environment asks for no `rust-cache` (design.md D5, D6); add
      `.github/actions/**` to the generated outputs
      (`single-source-constants`' ledger, which lands before this
      change), `.github/actions` to `devenv_update.rs`'s committed
      paths, disable Renovate's `github-actions` manager under
      `.github/actions/**` beside the workflows rule, and point the
      pull-request audit step at `.github`; regenerate; verify a new
      test refuses a synthetic environment-declaring job asking
      `rust-cache: true`, every job's step after `checkout` is a
      `$/.github/actions/…` reference and no job carries a bare
      disk-free, mise, Rust-cache, Nix-install, cachix, or
      profile-install step,
      `the_committed_tfvars_are_the_generated_ones` passes with no edit
      to `tooling/infra/github.auto.tfvars.json`, `diff` of each
      workflow against its committed form is confined to the prefix
      hunks, `just check-generated` is clean, and `zizmor .github`
      reports nothing

## 2. The workflows

- [x] 2.1 (the builder's gates and builds are the channel workflows' own
      jobs, generalized: `jobs::build_with` takes `BuildInputs` — whom
      to wait on, the gate, the ref, the flavor, the channel, the tag,
      and the three identity outputs — which `BuildInputs::planned`
      fills from a planner and `BuildInputs::described` from `describe`,
      so the flavor now reaches the recipe through `FLAVOR` in every
      workflow, and `jobs::test` takes the ref to check out; the call's
      outputs are `describe`'s four and one slug per platform, read as
      `jobs.<id>.outputs`; the four tests in `build.rs` hold the call's
      shape, the ref on every checkout, the identity read from
      `describe` alone, and the absence of every publishing step and
      credential, and `every_suite_runs_under_the_tree_s_flavor` counts
      the builder's gates; the old channel workflows keep running, their
      one diff the flavor's route) Add
      `tooling/xtask/src/workflows/build.rs` rendering
      `build-distributables.yaml`: `on: workflow_call` with inputs `ref`
      and `platforms` and outputs `tag`, `version`, `channel`, `flavor`,
      and one per platform slug; a `describe` job (checkout `ref` with
      full history and tags, the mise action, the registry snapshot and
      compiler cache, `release describe --ref "$REF"`); the three test
      gates from `jobs::test` needing it; the five builds from
      `jobs::build` needing the gates, gated on `platforms` alone,
      checking out `ref`, injecting `WAYPOINTS_VERSION` and
      `WAYPOINTS_BUILD_CODE` from `describe`'s outputs, running
      `distributables rename --platform <p> --tag "$TAG"`, uploading
      `waypoints-{platform}-{channel}`, and recording their target
      (design.md D1); verify tests hold that no builder job declares a
      store scope, mints an App token, or names the store, the forge, or
      a submission, that the build jobs read the two env values from
      `describe` and nothing else, and that
      `every_suite_runs_under_the_tree_s_flavor` holds over the builder
- [x] 2.2 (revised 2026-12-09: the cut half of the withdrawal below —
      deleting the series and its library tags and reverting `main` —
      and the dropped `deletion` rule are withdrawn by D8 and reversed
      by 5.1–5.3, and the scenario _A failed first preview undoes the
      cut_ is now _A failed first preview leaves the cut to resume_. The
      guard job reads the rehearsal flag off the event once and
      publishes it, so every later gate reads
      `needs.guard.outputs.dry_run` and the three refusals sit on its
      steps; the calling job gained `Job::lint_ignores`, and the
      suppression lands on its `secrets: inherit` line; the
      publication's tag, channel, and flavor are the builder's outputs,
      while the withdrawal's tag is the run's own, since the builder may
      be what failed; the record and the withdrawal wait on the guard
      whose flag they read; the revert's merge stands on the pull
      request's number, which the push-only step before it leaves empty
      on a dispatch; `Plan` kept `tag`, `version`, and the two build
      codes, `plan_nightly` moved into `bump.rs` returning a plan only
      where one is minted or would be, and the nightly refusal tests run
      through `bump --channel nightly`;
      `every_bot_pull_request_is_opened_by_the_app_and_signed` counts
      five openers — devenv-update, a cut's two, the record, and the one
      revert, since undo's one landing targets `main` for a cut; the
      dispatch's inputs are read where the event is a dispatch, so a
      caller's are read on the same terms and the first caller settles
      its own event) Rewrite `tooling/xtask/src/workflows/release.rs` as
      the tag-driven `release.yaml`: `on: push: tags: v*`,
      `workflow_dispatch(tag, dry_run, build, platforms)`,
      `workflow_call` with the same; a `guard` job refusing by
      expression a real dispatch with no tag, a real dispatch pairing a
      tag with a platforms subset, and `build` off without `dry_run`; a
      `build` job calling
      `$/.github/workflows/build-distributables.yaml` with `ref` as the
      pushed tag, the dispatched tag, or `github.sha`, `platforms`
      through, `secrets: inherit` under a job-scoped `secrets-inherit`
      suppression (give `gh_workflow::Job` the `lint_ignores` a step has
      and `_suppressions` a job directive placed on the `secrets` line),
      `if: inputs.build` on a dispatch, needing `guard`;
      `create-release` needing `build`; `publish` needing both, gated on
      the completeness count over the builder's outputs and
      `github.event_name == 'workflow_dispatch' && inputs.dry_run` as
      the rehearsal flag, in today's order with `distributables commit`
      then the dry renders; a `record` job needing `publish` on a real
      run, declaring `CI`, checking out `main` with tags, entering the
      devenv shell, running `release record --tag "$TAG"`, the botswain
      credentials, a token, the pull request, and
      `release merge --no-wait`; `withdraw-release` in order — discard
      the draft, `distributables withdraw`, delete the tag,
      `release undo` (which for a `-pre.1` tag deletes the series and
      its library tags and reverts `main` in place of the series), the
      botswain credentials and a token, the revert pull request, and
      `release merge` — with the tag and undo steps conditioned on
      `github.event_name == 'push'`; drop the `deletion` rule from
      `protected-versions` in `tooling/infra/github.tf` so the job may
      delete a series; `serialize("release-cycle")`; list `build`,
      `release`, and `bump` in `workflows()` and `every_workflow`;
      delete `release_file`, `release_index.rs`, the three channel
      entries, `tasks/release/prepare.rs` and its `Release::Prepare`
      variant, and `Plan::tag_minted`, `Plan::SKIP`, and the
      `should_build`/`dry_run` fields of `planners/nightly.rs`, which
      the workflow's inputs replace (`release-commands` left them for
      this task); regenerate (design.md D1, D2, D3, D6, D7); verify
      tests cover scenarios _A pushed tag starts its release_, _A
      rehearsal without a tag describes the day's nightly_, _The caller
      counts the builder's targets_, _The entry follows the manifest_,
      _A withdrawn tag is not recorded_, _A pushed tag is withdrawn_,
      _The write is reverted_, _A failed first preview undoes the cut_,
      and _A re-published tag survives_,
      `the_publish_steps_run_in_order_of_retractability` holds with
      `record` after `commit`, the calling job carries only `uses`,
      `with`, `secrets`, `permissions`, `needs`, and `if`, the rendered
      `release.yaml` carries the suppression comment on its
      `secrets: inherit` line, `release-nightly.yaml`,
      `release-preview.yaml`, `release-stable.yaml`, and
      `release-index.yaml` are absent and `check` reports no orphan, and
      `zizmor .github` reports nothing
- [x] 2.3 (the planner step reads its target through the environment and
      its kind — `--channel` for the three channels and the schedule,
      `--group` otherwise — from one expression over the choice; the
      rehearsal expression is the dispatch's `dry_run` or a nightly
      target, read in one place and negated for every landing step;
      `WorkflowContext` gained the library groups the file names, so the
      target's choices follow a new group on regeneration; `carry_out`
      moved from the deleted `plan.rs` into `bump.rs`, which also
      renders a nightly rehearsal's `refs.md` and writes a job summary
      for every path, so the dispatch's artifact and summary exist for a
      nightly too; `transitions()` and the test that held the retired
      dispatch input to clap went with it; the version-write integration
      tests run through `bump --channel preview`, their fixture now
      tagging its series and landing counted work on it so the inference
      advances, and the planner refusal tests through `bump` for both
      channels; the four `release plan` spellings in templates, the
      planner's tests, and `docs/CONTRIBUTING.md` now say
      `release bump`;
      `every_bot_pull_request_is_opened_by_the_app_and_signed` still
      counts five) Rewrite `tooling/xtask/src/workflows/release_plan.rs`
      as `bump.rs` rendering `bump.yaml`: `on: schedule: 0 7 * * *` and
      `workflow_dispatch` with `target` (choice of `nightly`, `preview`,
      `stable`, then every library group `release_groups::load` names,
      default `nightly`), `major`, `floor` (choice: none, `patch`,
      `minor`, `major`), and `dry_run` (true); one `bump` job whose
      planner step runs `release bump`, mapping `target` to `--channel`
      or `--group` by membership in the channel list, passing `--major`
      and `--floor` as today, and passing `--dry-run` on a dispatch when
      `dry_run` is set or the target is nightly; the botswain
      credentials and token, the main landing, `release merge`, the
      series token, `release tag` for the groups, `release open-series`,
      the series landing, `release merge`, the tag token, and
      `release tag`, each gated on the inferred transition the planner
      publishes; `serialize("release-cycle")`, the group `release.yaml`
      shares; drop `NIGHTLY_CRON` and `serialize("nightly")` from the
      release workflow; delete `tasks/release/plan.rs` and its
      `Release::Plan` variant (design.md D1, D4, D7); regenerate; verify
      `each_workflow_offers_its_dispatch_inputs` holds on `bump.yaml`, a
      scheduled run's planner step carries `--channel nightly` with no
      `--dry-run` and a dispatched nightly carries it,
      `release-plan.yaml` is absent and `check` reports no orphan,
      `every_bot_pull_request_is_opened_by_the_app_and_signed` counts
      five openers (bump's two landings, the record, and the undo's two
      reverts), `just check-generated` is clean, and `zizmor .github`
      reports nothing

## 3. Validation

- [x] 3.1 (revised 2026-12-09: the `tofu plan` clause below is
      superseded by 5.3's, under which `protected-versions` keeps its
      deletion rule and the plan shows no change there. Strict
      validation reports only the pre-existing long-requirement
      warnings; clippy, cargo-check, cargo-test, rustfmt, and the
      gh-workflow tests are green under both `cargo xtask` and
      `cargo ci-task`; typos flagged one doc comment and tombi the
      `[commit]` alignment the undo templates left, both fixed;
      `just check-generated` reports the workflows, the two actions, and
      the tfvars in sync and fails only on the third-party notices, the
      known shared-store leak; `zizmor .github` and oxfmt report
      nothing; the tfvars differ from `main` only by the `semver` check
      `release-commands` added, which the generator reproduces;
      `tofu plan` cannot run from an agent session — 1Password times out
      — and is John's to run with `just plan` before the first release;
      outside the archive the retired spellings survive only in the
      other open changes' first-run tasks, now rewritten to dispatch
      `bump`) Run
      `openspec validate tag-driven-releases --strict --no-interactive`
      and `prek run` (or every `.config/hk.pkl` step by hand in a jj
      workspace) and verify clippy, cargo-check, cargo-test, and treefmt
      are green across the change under both `cargo xtask` and
      `cargo ci-task`, `just check-generated` is clean with `bump.yaml`,
      `release.yaml`, `build-distributables.yaml`, the four other
      workflows, the two actions, and the tfvars as committed,
      `zizmor .github` reports nothing,
      `tooling/infra/github.auto.tfvars.json` is byte-identical to
      `main`'s, `tofu plan` over `tooling/infra` shows only
      `protected-versions` losing its deletion rule, and `rg` over the
      tree outside `openspec/changes/archive` finds no `release prepare`
      or `release plan`

## 4. The first runs

- [x] 4.1 (partly seen: the scheduled bump 47910347169 minted
      `v0.2.0-nightly.20261207` on 2026-12-07, and the nightly
      withdrawals 46039348272 and 47911003675 each deleted their tag and
      then ended red at `release undo`'s nightly refusal, which 5.2
      removes. Seen 2026-12-14: the dispatched rehearsal 49293343101
      judged that nothing had landed since `v0.2.0-nightly.20261213` and
      skipped, created no ref, and left `refs.md` saying no tag would be
      minted. The chain, read from the 2026-12-13 nightly: the scheduled
      bump 49172297032 tagged `v0.2.0-nightly.20261213` at `5939dc0c`;
      the tag's push started release run 49172660006, whose `describe`
      set `tag`, `version`, `channel`, `flavor`, `version_code`, and
      `bundle_version` and described `0.2.0-nightly.20261213` on
      nightly; the builder built Linux, Windows, macOS, Android, and
      iOS; publishing ran the upload, the release, the point of no
      return, Play, the App Store, and last the channel manifest's
      commit; the `record` job's #218 landed by `wp-botswain` as
      `729f274d`; and no `release-index` workflow exists to run. Not
      seen: a would-be tag, since no counted work has landed on `main`
      since that nightly. John signed off on 2026-12-14) Dispatch
      `bump.yaml` with `nightly` as its target and read the run: the
      planner's verdict and the would-be tag, no ref created, the
      dry-run artifact; then let the next scheduled nightly run and read
      the chain: the bump's mint, the release run started by the tag
      with its `describe` outputs, the builder's five targets, the
      publish order ending at `commit`, the `record` job's pull request
      landing, and no `release-index` run anywhere (design.md D1, D2,
      D4). **AUDIT:** John signs off that one nightly came out of two
      workflows as it came out of one, or names the step that did not
- [x] 4.2 (first half seen 2026-12-08: the preview rehearsal, bump run
      48119807428, inferred `resume`, not the cut this task expected,
      since `library-minting`'s first cut opened `v0.1.x` on 2026-11-26;
      its `refs.md` named the `v0.1.x` series pull request with the tag
      on its merge commit and nothing on `main`, and its `series.patch`
      changed only the app's version, `0.2.0-nightly` to `0.1.0-pre.1`,
      in the group file, both app manifests, and the lockfile. Seen
      2026-12-14: the `release.yaml` rehearsal 49293349487, dispatched
      from `main` with `v0.2.0-nightly.20261213` and `dry_run` on,
      passed its guard, checked out the tag in every job, described it
      as `0.2.0-nightly.20261213` on nightly, built all five platforms,
      and skipped every write: the upload, the release, both store
      submissions, and the manifest's commit. Its `dry-run-nightly`
      artifact held `notes.md`, `manifest.json`, the index entry,
      `upload.txt`, and the rendered listing, and the withdraw and
      record jobs were skipped. The rendered index entry pairs the tag
      with `c744f113`, `main`'s head, rather than the tag's `5939dc0c`,
      because its `REV` is `github.sha`, the dispatched ref; a tag's
      push and `record` resolve the tag itself, so #218 recorded
      `5939dc0c`. Fixed 2026-12-14: the dry index's `REV` resolves the
      run's release ref, and the branch rehearsal 49361213596 recorded
      its own commit and built all five platforms, the desktop
      installers named `0.2.0-nightly.20261214`. John signed off on
      2026-12-14) Dispatch `bump.yaml` with `preview` as its target as
      the rehearsal it defaults to and read the inferred transition in
      the summary and `refs.md` (a cut, since no series exists); then
      dispatch `release.yaml` with the latest nightly tag and `dry_run`
      on and read the guard passing, the builder stamping the tag's
      version, the `dry-run-nightly` artifact holding the notes, the
      manifest, and the index entry, and the withdraw job skipped
      (design.md D1, D3). **AUDIT:** John signs off that the inferred
      transition is the one they would have chosen, and that the
      rehearsal wrote nothing to the store, the forge, or the index
- [x] 4.3 (revised 2026-12-09: the first-preview clause below — the
      series branch and the library tags gone and `main`'s revert
      landing — is withdrawn by D8: a first preview's withdrawal reverts
      its series write on the series and leaves the cut for the next
      preview bump to resume, and a nightly's withdrawal ends green at
      its tag. Seen so far: `v0.1.0-pre.1`'s release failed twice — run
      46092981302 on 2026-11-28 failed to build, and run 48128585727 on
      2026-12-08 built every platform and failed at publishing — and
      both withdrawals deleted the tag and then misread the `-pre.1` as
      a cut, as D8 records, so neither landed its own revert;
      `undo.yaml` dispatches landed the reverts as #194 and #200, after
      which `v0.1.x` declared `0.2.0-nightly` again; for the nine days
      before #194, every bump, nightlies included, refused as a
      withdrawal in flight, with no revert open to name; after #194 the
      preview bump resumed the cut, wrote `0.1.0-pre.1` again, and its
      tag started run 48128585727. Not recorded here: those two
      withdrawals' discard of the draft and withdrawal of the objects.
      Seen 2026-12-12, after 5.5: `v0.1.0-pre.1`'s third run,
      48990482241, failed at Test Windows' "Set up mise" before any
      build, and its withdrawal discarded the draft, withdrew the
      distributables, deleted the tag, and landed its own revert as
      #209, so `v0.1.x` declared `0.2.0-nightly` again with no index
      entry; #210 then landed the fix on the series, the preview bump
      49010234815 wrote `0.1.0-pre.1` again as #211, and its tag started
      run 49012204928, which published. Not seen: a `bump.yaml` dispatch
      refusing during a revert's window, since none was dispatched while
      #209 was open. Seen 2026-12-13: `v0.1.0-pre.2`'s run 49153137803
      uploaded, published, marked the point of no return, and then
      failed at Play's submission, which refused the reused version code
      that `preview-build-codes` fixes; its withdraw job was skipped, so
      pre.2 stays published on GitHub and unrecorded. The revert-window
      refusal rests on `a_withdrawal_in_flight_is_read_off_the_refs` and
      the bump's refusal on what it reads rather than a live dispatch,
      at John's call. John signed off on 2026-12-14) When the first
      release run of any channel fails or falls short, read the
      `withdraw-release` job: the draft discarded, the objects
      withdrawn, the tag deleted because the run was the tag's push, the
      revert pull request opened and landing, the series declaring its
      previous version again, and no index entry — and for a first
      preview, the series branch and the library tags gone and `main`'s
      revert landing; read a `bump.yaml` dispatch during the window
      refusing and naming the open revert; then land the fix, dispatch
      `bump.yaml` for the channel for real, and read it write the same
      version again and the release run its tag starts (design.md D3).
      **AUDIT:** John signs off that a failed release left the tree as
      it was before the bump, and that the retry was one bump

## 5. The withdrawal reverts the write alone

Design D8, after the first preview's two withdrawals (2026-11-28,
2026-12-08). A tag's push runs the withdrawal of the tree the tag names,
so this lands on `main` and reaches `v0.1.x` by cherry-pick (5.5) before
the next preview bump; 4.3 is read against it.

- [x] 5.1 Make `release undo` revert a series write and nothing else
      (design.md D8): in `tooling/xtask/src/releases/undo.rs`, `plan`
      keeps its two refusals — a nightly tag, and a commit whose tree
      does not declare the tag's version or whose first parent already
      does — reads no tags, and returns the version, the commit, and the
      series the version names; `Kind`, `is_cut`, `is_library_tag`,
      `restored_headers`, `Undo::series_only`, the `headers` argument of
      `Undo::landing`, and the `commit.undo-summary` template in
      `templates.toml` go; in
      `tooling/xtask/src/bin/xtask/tasks/release/undo.rs`, the
      `Kind::Cut` arm with its library-tag and branch deletions, the
      `--series-only` flag, and the `remote_tags_at` read go; both
      module docs say a `-pre.1` is reverted on its series like any
      preview; verify `undo.rs`'s tests revert a `-pre.1` whose first
      parent is a cut's summary merge on `main`, and one whose first
      parent is a cherry-pick's merge on the series, each on the series
      alone, with the app back at the nightly version the series was cut
      with and no tag or branch named, in place of
      `a_cut_names_its_library_tags_and_series_and_reverts_main` and
      `a_resume_is_reverted_on_its_series_alone`, and
      `a_nightly_tag_is_refused` and
      `a_commit_that_is_not_the_write_s_merge_is_refused` still hold
- [x] 5.2 Make the withdrawal stop at a nightly's tag and land a series
      revert alone (design.md D3, D8): in
      `tooling/xtask/src/workflows/_jobs.rs`, `withdraw_release`
      conditions the undo, credential, token, and revert steps on the
      push of a tag that is not a nightly's, read by expression from the
      pushed tag rather than the builder's outputs, and its doc comment
      loses the cut; in `_steps.rs`, `undo` loses `GH_TOKEN` and the ref
      deletions in its doc comment, and `undo_on_series` loses
      `--series-only`; the doc comments of `_helpers.rs`'s `pushed` and
      `RELEASE_CYCLE` and of `workflows/undo.rs` lose the cut and the
      `main` revert; `tasks/release/bump.rs`'s in-flight refusal for
      `main` names no `release undo` revert, which nothing now opens
      there; regenerate; verify `workflows/release.rs`'s
      `the_withdrawal_hands_the_cut_to_undo` is replaced by a test that
      the undo, credential, token, and revert steps run only on the push
      of a non-nightly tag, the delete-tag step still runs on any push,
      the undo step carries no `GH_TOKEN`, and no withdraw step names
      `main` or deletes a ref but the run's own tag;
      `workflows/undo.rs`'s
      `the_revert_stays_on_its_series_and_lands_as_the_bot` asserts no
      `--series-only` where it asserted one;
      `every_bot_pull_request_is_opened_by_the_app_and_signed` still
      counts six; tests cover scenarios _The write is reverted_, _A
      failed first preview leaves the cut to resume_, _A nightly's
      withdrawal ends at its tag_, _A re-published tag's write stays_,
      _A stranded revert is finished by dispatch_, and _A dispatch
      naming the wrong write is refused_; `just check-generated` is
      clean and `zizmor .github` reports nothing
- [x] 5.3 (planned 2026-12-14 from this branch's tree: no change to
      either ruleset's deletion rule, so the live `protected-versions`
      kept it. The plan's only changes added `semver` to the required
      checks of `protected-main` and `protected-versions`, a pending
      apply: `library-minting`'s 683c7f9a listed the job in
      `github.auto.tfvars.json` on 2026-11-16 for John to apply, and it
      has reported on every pull request to `main` and `v0.1.x` since.
      After John's apply, the next plan reported no changes) Restore
      `deletion = true` to `protected-versions` in
      `tooling/infra/github.tf`, its comment saying no withdrawal
      deletes a series (design.md D8); verify `tofu plan` over
      `tooling/infra` shows no change to `protected-versions`, since the
      live ruleset kept the rule, as 2026-12-08's refused deletion
      showed — John's to run with `just plan`, as in 3.1
- [x] 5.4 (run on `main` at #212's merge, 2026-12-13: strict validation
      reports only the five long-requirement warnings 3.1 recorded,
      which `--strict` counts against it, and no other issue; clippy
      with `-D warnings`, cargo-check, and cargo-test are green under
      both `cargo xtask` (469) and `cargo ci-task` (458); treefmt and
      typos change nothing in the files 5.1 and 5.2 touched;
      `just check-generated` reports the workflows, the actions, and
      `var.github` in sync and fails only on the third-party notices'
      npm section, the known shared-store leak, while CI's
      `check-generated` passes on the same commit; `zizmor .github`
      reports nothing; `rg` finds only `workflows/undo.rs`'s assertion
      that the revert carries no `--series-only`, which 5.2 asked for)
      Run
      `openspec validate tag-driven-releases --strict --no-interactive`
      and `prek run` (or every `.config/hk.pkl` step by hand in a jj
      workspace), and verify clippy, cargo-check, cargo-test, and
      treefmt are green under both `cargo xtask` and `cargo ci-task`,
      `just check-generated` is clean, `zizmor .github` reports nothing,
      and `rg` over `tooling/xtask/src` finds no `series_only`,
      `series-only`, `Kind::Cut`, or `undo-summary`
- [x] 5.5 (#204 carried both commits to `v0.1.x` on 2026-12-11, before
      the next preview bump, and passed version-integrity, every
      required check, and `check-generated` on the series' tree; the
      series' `release.yaml` gates the undo, the token, and the revert
      on the push of a tag not containing `-nightly`, and the undo step
      has no `GH_TOKEN`) Cherry-pick 5.1 and 5.2's commits onto `v0.1.x`
      through a pull request before `bump.yaml` is next dispatched with
      `preview`, since a withdrawal on the series runs the series' own
      `release.yaml` and `undo` (design.md D8); verify the pull request
      passes version-integrity and its required checks as an ordinary
      cherry-pick, `just check-generated` is clean on the series, and
      `v0.1.x`'s `release.yaml` conditions its undo steps on a
      non-nightly tag and gives the undo step no `GH_TOKEN`
