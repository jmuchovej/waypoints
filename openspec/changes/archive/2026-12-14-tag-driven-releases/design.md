## Context

See proposal.md — Why. Verified 2026-11-21 against the tree the xtask
restructuring commits left — the last of them spells out `Platform`'s
variants, and no later commit in this stack touches a source file — with
John's `.env` and `tooling/devenv/default.nix` the only uncommitted
files. Each paragraph below names where a fact lives and, where it
matters, which change put it there. GitHub's rules were read from
docs.github.com on 2026-11-20. This change is the third of three:
`single-source-constants` gives `xtask` a `constants` module and a
ledger of generated outputs, `release-commands` gives it the command
line this change dispatches, and this change turns the workflows over.

**The five release workflows.** `workflows.rs` lists them (119–138):
`release_file` boxes `release::workflow(channel, context)` once per
channel (121–126), and `release_plan` and `release_index` are modules of
their own. `workflows/release.rs::workflow` (20–147) builds `prepare`
(22), three desktop test gates needing it and gated on `should_build`
(25–36), `create-release` behind the gates (43–47), the `platforms`,
`build`, `tag`, and `dry_run` dispatch inputs (49–65), `guard-dispatch`
only off nightly (69), five builds needing the gates, the draft, and the
guard (73–86), `publish` and `withdraw-release` (90–106), a dispatch
carrying `tag` and `dry_run` only off nightly (108–117), a push trigger
on `channel.tag_pattern()` and nightly's schedule (121–128), and
`serialize("nightly")` on nightly alone (131–133). `channel.rs` gives
stable `v[0-9]+.[0-9]+.[0-9]+` and preview the `-pre.[0-9]+` form and
nightly none, with the comment that a push trigger "would re-enter the
workflow on the tag it had just created" (52–62); every channel requires
the same five targets (47–50). The rendered files are 1,319 to 1,326
lines with twelve or thirteen jobs; `release-plan.yaml` is 235 lines and
one job; `release-index.yaml` 146 lines and one job, on `push: tags: v*`
and a dispatch.

**What `prepare` publishes, and what reads it.** `_jobs.rs::prepare`
(84–179) runs `release prepare <flavor>` with `--tag "$TAG"` off nightly
(94–99) and the rehearsal and no-build flags as event expressions
(50–63, 100), mints an App token and reads the botswain credentials on
nightly alone (85–86, 103–105, 151–154), and publishes seven outputs
(158–166) the downstream jobs read as a `PrepareJob` (`_types.rs`
52–101). `planners::nightly::Plan` (32–53) carries `tag_minted`, "true
only on nightly's publish path", which the withdraw job reads "to decide
whether it may delete the tag" (37–41). `_jobs.rs::build` (509–634)
gates on `helpers::guard` (553), which reads `should_build` and the
`platforms` input behind `github.event_name != 'workflow_dispatch'`
(`_helpers.rs` 257–275); checks out with full history and tags because
the build stamps each library group's version with `git describe`
(554–561); injects `WAYPOINTS_BUILD_CODE` for Android and iOS and
`WAYPOINTS_VERSION` for the mobile platforms from the planner's outputs
(33–46, 601–608); stages as `v{version}` (518–520, 626), uploads the
staged directory as `waypoints-{platform}-{channel}` (627; `_steps.rs`
882–889), and records its target (628–629). `xtauri` reads
`WAYPOINTS_VERSION` into Tauri's `--config version`, stripping the
suffix for iOS (73–78), and `WAYPOINTS_BUILD_CODE` into iOS's bundle
version (236–239); Gradle reads both (`build.gradle.kts` 44, 51). The
build codes are a nightly's date in two spellings,
`Version::build_numbers` (`releases/version.rs` 301–307), empty off
nightly (`planners/nightly.rs` 79–82). `publish` (361–430) is gated on
the completeness count joined with a non-empty tag (364–368), runs in
order: download, listing, store upload, publish the record, mark the
point of no return, both store submissions, the manifest, then the dry
counterparts — notes, manifest, index entry — and one artifact upload
(409–424). `withdraw_release` (448–476) is gated on a tag, a real run,
failure or incompleteness, and no submission (451–456), and discards the
draft, deletes the store objects, and deletes the tag only when
`tag_minted` (470–472; `_steps.rs` 1225–1237, whose comment names the
design decision "A run deletes only a tag it minted"). `create_release`
(268–306) is gated on `should_build` and runs `git-cliff` over full
history. `guard_dispatch` (488–507) refuses a real dispatch pairing a
tag with a platforms subset. The archived `release-dry-runs` put one
planner on every channel (D3) so the flags had one grammar, and made
every dispatch default to dry (D4).

**What `release-plan` is.** `workflows/release_plan.rs` (4–36) says it:
dispatch-only, one branch per minor, `transition` chosen by the
dispatcher (63–68), a cut landing twice with the series opened at the
main pull request's merge commit, refs minted with the App token because
a `GITHUB_TOKEN` tag raises no push event, and every wait outlasting a
token so a fresh one is minted after it. The job (192–239) mints a token
(89–91), runs the planner with the transition, `--major`, the group and
floor through the environment, and the dry flags (94–106), opens the
main pull request from the planner's body file (118–120), enables
auto-merge and waits (121–126), mints a series token (130–134), tags the
groups (144–145), opens the series (159–160), opens the series pull
request (164–172), enables auto-merge and waits (174–178), mints a tag
token (179–182), and tags (183–188); `serialize("release-plan")` (252).
The archived `protected-branches` D1 chose the wait inside the run over
a merge-triggered second phase, polling under `GITHUB_TOKEN` and minting
a second token for the tag (its design, 56), and left two open
questions: how the index entry is gated on the build, and whether the
cut's tagging moves to a merge-triggered handler (162–163).

**What `release-index` is.** `workflows/release_index.rs` (4–18) runs on
a tag's push "so an entry can never precede the tag it names", checks
`main` out with tags (101–105), runs the index task inside the devenv
shell (55–65), and when the task wrote, reads the botswain credentials,
mints a token, opens the pull request, and enables auto-merge without
waiting (74–84); `serialize("release-index")` (136). The task classifies
the channel from the version against the tagged tree's manifest
(`releases/index.rs` 85–95), prefetches the tree's hash (123–137), and
writes `distribution/nix/releases/{channel}.json` (40–49) for the
landing on `botswain/release-index/{channel}` (70–76). Its push trigger
fires when `prepare` mints a nightly's tag, before that run's builds
have started.

**What `release-commands` provides.** By the time this change lands, the
`release` line is `bump`, `describe`,
`distributables {rename, upload, commit, withdraw}`, `merge`,
`open-series`, `plan`, `prepare`, `record`, `tag`, and `undo`, and
`generate` has `schemas` and `versions`. `bump (--channel | --group)`
infers the transition from the open series read from the remote, moves
no tag over bookkeeping alone, refuses while a withdrawal's revert is in
flight, and publishes the inferred transition as an output (its D1);
`merge --no-wait`, `tag`, and `open-series` are the landing steps (its
D2); `describe --ref` reads a tag, or a tree with today's date on a
nightly, into `tag`, `version`, `channel`, `flavor`, `version_code`, and
`bundle_version`, refusing a tag whose tree names another channel (its
D4); `record --tag` is the index task under its new name;
`undo --tag --commit` reverts a bump's write into the working tree for
the pull-request action and, for a `-pre.1` tag, deletes the cut's
library tags and the series branch and reverts `main`'s write instead,
for a landing on `main` (its D4); `version-integrity` admits a bot
revert. `prepare` and `plan` are still there, unchanged, because the
committed workflows run them (its D6); this change is where they go. The
generator already spells `release distributables`, `release merge`,
`release tag`, `release open-series`, and `release record`, so the only
command strings this change changes are the planner steps, which become
`release bump` and `release describe`.

**The rulesets and the required checks.** `tooling/infra/github.tf`
protects `main` and `v*.x` (72–104, 110–142) with deletion and
non-fast-forward forbidden, required signatures, and a pull request with
the status checks `var.github.required-pr-checks` names;
`github.auto.tfvars.json` holds `Test Linux`, `Audit the workflows`,
`Check licensing`, `version-integrity`, and `semver`, which
`render_tfvars` (`workflows.rs` 146–165) reads from
`pull_request::workflow` and `version_integrity::workflow` alone.
Neither branch ruleset has a bypass actor, and the comment above them
says why: zero approvals rather than a bypass, "which would skip the
checks _before_ landing on `main`". The tag ruleset (149–171) covers
`refs/tags/v*` and `refs/tags/*-v*`, restricts creation, update, and
non-fast-forward, grants the botswain App bypass (162–166), and
deliberately has no deletion rule, "b/c a failed nightly deletes the tag
it minted" (148). So no person can create a release tag by hand, a run
can delete one, and no run can delete a series branch until
`protected-versions` drops its deletion rule (118).

**GitHub's rules, as read.** Events created with `GITHUB_TOKEN` "will
not create a new workflow run, with the following exceptions:
`workflow_dispatch` and `repository_dispatch`" (docs: Automatic token
authentication). A pull request a workflow opens with it raises
`pull_request` runs "that require approval" by a person with write
access; the docs' remedy is a GitHub App installation token.
`workflow_run` fires when a named workflow completes, "regardless of the
conclusion of the previous workflow", so a job filters on
`github.event.workflow_run.conclusion`; it runs the default branch's
copy of the file with secrets; it passes none of the triggering run's
outputs, the docs' way across being an artifact downloaded by run id;
and "you can't use `workflow_run` to chain together more than three
levels of workflows" (docs: Events that trigger workflows). A job that
calls a reusable workflow may carry only `name`, `uses`, `with`,
`secrets`, `strategy`, `needs`, `if`, `concurrency`, `permissions`, and
`cache-mode`; `$/.github/workflows/<file>` is "the recommended syntax
for referencing a reusable workflow in the same repository" and is
unavailable on GitHub Enterprise Server; an environment secret reaches a
called workflow only through `secrets: inherit` and the called job's own
`environment` (docs: Reusing workflows; read 2026-11-19 and re-confirmed
2026-11-20). A concurrency group holds one running and one pending run,
and a newly queued run cancels the pending one.

**The setup prefixes.** Two setup sequences open nearly every job:
checkout, free the disk, mise, the Rust cache, for the jobs on mise;
checkout, free the disk, Nix, cachix, profile install, for the jobs
entered through the devenv shell. `_steps.rs` states each step once as a
constructor — `checkout` (44–53), `free_disk_space` (497–512),
`setup_mise` (394–412), `rust_cache` (418–431), `install_nix` (55–63),
`cachix` (66–75), `nix_profile_install` (79–90) — and the committed YAML
spells the two prefixes some twenty-five times across its jobs, because
GitHub Actions has no step-level reuse other than a composite action and
the repository has none. An unlanded draft of 2026-11-19 first proposed
the composite actions, the audits that expand an action's steps in
place, and a job-scoped suppression for `secrets: inherit`; it also
proposed one channel-blind `release.yaml` body called by three thin
per-channel callers, which John's tag-driven model replaced, and it was
dropped unpushed. This change carries the actions, the audits, and the
suppression as its own decisions (D5, D6) and nothing of the rest.
`.config/hk.pkl` already globs `.github/actions/**` for zizmor (84–92);
the CI step runs `zizmor .github/workflows` (`_steps.rs` 111–117);
`.github/renovate.json5` disables the `github-actions` manager under
`.github/workflows/**` (41–46).

**The release test filterset.** `planners/test.rs::release_plan` (51–53)
is the union of `deps(Waypoints)` and `deps(cartograph)`
(`RELEASE_ROOTS`, 33); `jobs::test` (183–229) runs `test-plan --release`
and the suite under the flavor the tree declares.

## Goals / Non-Goals

**Goals:**

- One bump workflow, one release workflow, one builder.
- A release run builds the tree a tag names and nothing else, and every
  write that advertises a release follows every write it depends on, the
  index entry last.
- A failed release leaves the repository as it was before its version
  write, and the retry is the same bump a person would run anyway; a
  failed first preview leaves its cut standing, for that bump to resume
  (D8).
- The builder can be called by anything that has a ref, and holds no
  publishing credential.
- Nothing a job does, declares, or resolves changes beyond what the
  model requires; the required checks keep their names; zizmor stays
  clean with no configuration file.

**Non-Goals (design-level, beyond the proposal's):**

- No command the workflows run is defined here; `release-commands`
  defines them, and this change is their wiring.
- No nightly tag minted by the release workflow; the release workflow
  mints nothing.
- No second body: the builder is the only nested workflow.
- No rendering of the release index into the builder; the builder's
  outputs are the tree's identity and the targets it built.

## Decisions

### D1 (2026-11-20): One `release.yaml` on the tag, one `build-distributables.yaml` it calls, and a `describe` job that reads the tag

- **Why:** the three channel workflows differ only in strings the tag
  carries, and the tag carries them because a tag's version classifies
  its channel (`Version::channel`, `releases/version.rs` 107–113) and
  the index already refuses a tag whose tree disagrees
  (`releases/index.rs` 85–95). John's model puts the planning before the
  tag and the building after it, so the release run needs no planner: it
  needs to read the tag it was started by, which `release describe`
  does. The builder is separate because testing and building a tree is a
  thing other callers may want, and because a job that builds should
  hold no publishing credential (`release-publishing`, _The store's
  write credential is an integrity credential_).
- **Shape of the builder.** `build-distributables.yaml`,
  `on: workflow_call` with inputs `ref` (string, required) and
  `platforms` (string, default `All`), `secrets: inherit` expected from
  its caller, and outputs `tag`, `version`, `channel`, `flavor`, and one
  per platform slug. Its first job, `describe`, checks out `ref` with
  full history and tags and runs `release describe --ref "$REF"`,
  publishing the version, the channel, the flavor, and the two store
  build codes; a rehearsal from `main` with no tag describes the nightly
  it would be, since `describe` appends today's date to a nightly
  manifest's version. The three test gates follow, each
  `test-plan --release` and the suite under the tree's flavor, as
  `jobs::test` builds them today, needing `describe`. The five builds
  need the gates, are gated on `platforms` alone, check out `ref`,
  inject `WAYPOINTS_VERSION` and `WAYPOINTS_BUILD_CODE` from
  `describe`'s outputs, build under the flavor,
  `distributables rename --platform <p> --tag "$TAG"`, upload
  `waypoints-{platform}-{channel}`, and record their target. The
  builder's outputs are `describe`'s and each build's recorded slug. The
  builder's behavior varies on nothing but its two inputs: no election,
  no publishing, no knowledge of why it was called.
- **Shape of the release.** `release.yaml`, `on: push: tags: v*`,
  `workflow_dispatch` with `tag` (string, empty default), `dry_run`
  (boolean, true), `build` (boolean, true), and `platforms`, and
  `workflow_call` with the same four as inputs. A `guard` job refuses,
  as expressions over the inputs and the event: a real dispatch with no
  tag; a real dispatch pairing a tag with a platforms subset (today's
  `guard_dispatch`); `build` off without `dry_run`. The `build` job
  calls `$/.github/workflows/build-distributables.yaml` with `ref` as
  the pushed tag, the dispatched tag, or `github.sha` when a rehearsal
  names none, `platforms` passed through, `secrets: inherit` under the
  job-scoped suppression (D6), and `if: inputs.build` on a dispatch; it
  needs `guard`. `create-release` needs `build` and drafts the record
  from `git-cliff` over the tag. `publish` needs both, gated on the
  completeness count over the builder's outputs and a real-or-rehearsal
  flag the guard reads from the event once
  (`github.event_name == 'workflow_dispatch' && inputs.dry_run`; on a
  call, `github.event_name` is the caller's event and `inputs` the
  call's, so a caller's rehearsal counts when that caller was
  dispatched) and publishes for every later gate, and runs today's order
  with the counterparts: download, listing, `distributables upload`,
  publish the record, mark the point of no return, both submissions,
  `distributables commit`, then the dry renders and the one artifact.
  `record` is D2. `withdraw-release` is D3. Concurrency is one queued
  group, `release-cycle`, shared with `bump.yaml` (D4): one release
  cycle runs at a time, so no bump lands a write over one a running
  release may yet revert, and a scheduled nightly waits out a release
  run as any bump does (D3; revised 2026-12-09, since no release reverts
  `main` now, D8); the builder runs inside its caller's run, and a
  future caller of it sits outside the group. GitHub holds one running
  and one pending run per group and cancels the pending one when another
  queues, so a nightly waiting behind a release is cancelled by a bump
  dispatched meanwhile and retries on its next schedule.
- **Why not `workflow_run`.** It would start the release when `bump`
  completed, but the release would have to learn the tag from an
  artifact, skip failed bumps by hand, and sit one level into a
  three-level cap; the tag push carries the tag in `github.ref_name` and
  fires only for a tag that exists. Library tags (`bedrock-v…`,
  `release-groups.toml` 29, 42, 49, 55) do not match `v*`, so a group
  bump starts no release, as today's index workflow already relies on
  (`release_index.rs` 28–30).
- **Rejected:** a channel-blind body with three callers (the shape the
  unlanded 2026-11-19 draft took; the tag carries the channel, and the
  callers would carry triggers the tag already is); `describe` in the
  release workflow and a second read in the builder (one compile, one
  answer, and the builder has to stamp its own build anyway); passing
  the version into the builder as an input (the builder would then build
  whatever it was told, which is the thing John wanted it unable to do);
  dropping `build` from the dispatch (the published scenario _No build,
  no publish steps_ reads it, and a rehearsal that exercises the guard
  and the record render without a forty-minute build matrix is worth the
  input); a per-tag concurrency group (two tags of one channel would
  then race on the manifest).
- **Gate:** generator tests: `release.yaml`'s triggers are the push
  pattern, the dispatch inputs above, and the call; no job of the
  builder declares `App Release`'s store scope, mints an App token, or
  names the store, the forge, or a submission; the builder's build jobs
  read `WAYPOINTS_VERSION` and `WAYPOINTS_BUILD_CODE` from `describe`'s
  outputs and nothing else;
  `every_channel_builds_and_publishes_its_own_flavor` becomes
  `the_release_reads_its_channel_from_the_builder` — the build recipe,
  the listing, and the submissions read the flavor from `describe`
  through the builder's outputs — with
  `a_submission_under_a_flavor_of_its_own_is_refused` holding the
  refusal; `the_publish_steps_run_in_order_of_retractability` holds with
  `record` after `commit`; `the_committed_tfvars_are_the_generated_ones`
  is unchanged; `zizmor .github` reports nothing.

### D2 (2026-11-20): A `record` job writes the index entry after `publish`

- **Why:** the entry records a published release, and a tag-push trigger
  cannot know whether the publication succeeded; `protected-branches`
  left this as its first open question. Inside the release workflow,
  after `commit`, the answer is structural: the job runs only when the
  manifest was written, and a run that withdrew never reaches it.
- **Shape:** a `record` job, not a step of `publish`: the publish job
  checks out the tag's tree for `git-cliff`, and the pull-request action
  commits against the checked-out base, so the entry has to be written
  in a job that checks out `main` with tags, as `release-index.yaml`
  does today (101–105). The job needs `publish`, runs on a real run
  only, declares `CI`, enters the devenv shell for `nix flake prefetch`,
  runs `release record --tag "$TAG"`, reads the botswain credentials,
  mints a token, opens the pull request on
  `botswain/release-index/{channel}`, and runs
  `release merge --no-wait`. The dry render stays in `publish`'s
  counterparts. A backfill for a tag that predates this is
  `cargo xtask release record --tag <v>` on a workstation, which writes
  the entry and prints the landing for the person to open as a pull
  request; the `release-index.yaml` dispatch goes with the workflow.
- **Rejected:** a step in `publish` (the checkout problem above, and the
  App token would then sit in the job that holds the store credential);
  keeping `release-index.yaml` gated on the release run through
  `workflow_run` (passes no outputs, three-level cap, and a second
  workflow for one job); a `record` dispatch path on `release.yaml` (a
  dispatch that neither builds nor publishes but writes the index is a
  new grammar for a rare repair).
- **Gate:** the regenerated `release.yaml` has `record` needing
  `publish` with `if` on a real run;
  `the_index_entry_follows_the_commit_point` asserts the order;
  `release-index.yaml` is absent and `check` reports no orphan; a
  nightly dry run's `dry-run-nightly` artifact still holds
  `distribution/nix/releases/nightly.json`.

### D3 (2026-11-20, revised 2026-11-21 and 2026-12-09): A failed run withdraws its tag and reverts the write it was minted from, by a pull request

- **Why:** John asked that a withdrawal return the repository to the
  state it was in before the bump ran, on every channel, because a tag
  deleted over a write that stays is a split brain: the files say
  `0.2.0-pre.3` and no tag does. Today only nightly's tag is deleted,
  because preview and stable tags were pushed before the run and might
  be fetched elsewhere (`_steps.rs` 1220–1224); under the tag-driven
  model every tag that starts a release run was minted for that
  publication minutes earlier by `bump`, nothing has recorded it (D2),
  and the tag ruleset already permits a run to delete one (`github.tf`
  148). The write is undone the way it landed: a pull request the bot
  opens and auto-merges, which needs no bypass and keeps every write to
  a protected branch checked and signed. A rewind by force-push was
  weighed and declined: it needs the bot exempt from the branch
  rulesets, which exempts its direct pushes from the pull-request,
  check, and signature rules too, and it fails whenever the branch moved
  under it, which `main` does during a two-hour cut, so the revert path
  would have to exist anyway. _Narrowed 2026-12-09 (D8):_ for a cut,
  "before the bump" means before its series write; the cut itself stays,
  and the resume finishes it.
- **Shape:** `withdraw-release` keeps its gate — a tag, a real run,
  failure or a shortfall, no submission — and runs in order: discard the
  draft, `distributables withdraw`, delete the tag, then undo the bump;
  the tag and undo steps are conditioned on
  `github.event_name == 'push'`, in place of `tag_minted`, which goes
  from `Plan` (D7), so a dispatched re-publication of an existing tag
  leaves both the tag and its write, since that release may already be
  out. `release undo --tag "$TAG" --commit "$GITHUB_SHA"`
  (`release-commands` D4) refuses a nightly tag and a commit that is not
  the write's merge, and otherwise leaves the reverted write in the
  working tree with its landing published; the job mints an App token,
  the same pull-request action every write uses commits, signs, and
  opens the revert, and `release merge` waits for the merge, so the
  shared concurrency group (D1) holds the cycle until the tree is
  consistent again. _Revised 2026-12-09 (D8):_ a `-pre.1` is reverted on
  its series like any preview, and the cut it may follow stays —
  `main`'s write, its library tags, and the series — for the next
  preview bump to resume; a nightly's withdrawal ends at its tag, the
  undo steps conditioned on a non-nightly tag as well as on the push;
  and `protected-versions` keeps its `deletion` rule, so this design
  changes no ruleset. As first drafted, for a `-pre.1` tag `undo` also
  deleted the cut's library tags and the series branch through the API
  and reverted the cut's write on `main`, which needed
  `protected-versions` to drop that rule (`github.tf` 118). `main` keeps
  every rule. While a revert is open, every bump refuses
  (`release-commands` D1). A failed nightly leaves no tag, no write, and
  no entry, and retries on the next schedule, since a `Taken` decision
  cannot block a tag that is gone. The retry of a preview or stable is
  the same bump a person would run anyway: the revert restored `pre.2`,
  the counted work that motivated `pre.3` is still on the series, and
  the bump writes `pre.3` again.
- **Rejected:** keeping the write and re-tagging the branch head on the
  next bump (the split brain John named: a declared version no tag
  names, for as long as nobody bumps); a rewind by force-push (above); a
  bypass for the bot on `protected-versions` in place of dropping the
  deletion rule (a bypass is ruleset-wide for the actor; moot since D8,
  which deletes no series); keeping a cut's `main` write and library
  tags and re-opening only the series on the next bump (a recovery state
  of the kind this decision removes, with `main` declaring a target two
  minors above the newest series — taken on 2026-12-09 in a form that
  re-opens nothing, since the series stays and the resume finishes it,
  D8); the third shape, in which the series branch is created only after
  its first preview succeeds (the cleanest implementation, deferred for
  what it needs — Follow-ups).
- **Gate:** `nightlys_withdraw_deletes_the_tag_and_the_others_do_not`
  becomes
  `a_pushed_tag_is_withdrawn_with_its_write_and_a_dispatched_one_is_not`;
  the generator reads no `tag_minted`; the withdraw job's steps run in
  the order above with the undo steps conditioned on the push event and,
  since D8, on a non-nightly tag; `tofu plan` over `tooling/infra` shows
  no change to `protected-versions` (D8; as first drafted, the one
  deletion rule leaving it).

### D4 (2026-11-20): One `bump.yaml`, whose schedule means nightly

- **Why:** the three channels and the library groups are one planner's
  shapes, and John chose one workflow with the channels as dispatch
  choices and the cron as nightly.
- **Shape:** `bump.yaml`, `on: schedule: 0 7 * * *` (today's
  `NIGHTLY_CRON`) and `workflow_dispatch` with `target` (choice:
  `nightly`, `preview`, `stable`, then every library group the group
  file names at generation time, default `nightly`), `major` (boolean,
  false), `floor` (choice: none, `patch`, `minor`, `major`), and
  `dry_run` (boolean, true). One job, `bump`: the planner step runs
  `release bump`, mapping `target` to `--channel` or `--group` by
  membership in the channel list, passing `--major` and `--floor` as
  today's expressions, and passing `--dry-run` on a dispatch when
  `dry_run` is set or the target is nightly, so a nightly dispatch is
  always dry and the schedule alone mints one; the token, landing,
  merge, tag, and open-series steps are `release-plan.yaml`'s, gated as
  today on the inferred transition the planner publishes; nightly's path
  ends at the mint. `serialize("release-cycle")`, the group
  `release.yaml` shares (D1), so one release cycle runs at a time. The
  generator reads the group names from `release_groups::load`, which it
  already does for `WorkflowContext`-adjacent facts, so a new group is a
  dispatch choice on the next regeneration.
- **Rejected:** `bump-nightly.yaml` beside `bump.yaml` (one planner, one
  workflow; John chose this); `channel` and `group` as two inputs (a
  choice cannot be empty, and a nightly default beside a set group reads
  as a contradiction); groups as free text (the planner refuses an
  unknown name, but a choice is read before the run starts).
- **Gate:** `each_workflow_offers_its_dispatch_inputs` holds on
  `bump.yaml`; a test that a scheduled run's planner step carries
  `--channel nightly` with no `--dry-run` and a dispatched nightly
  carries it; `release-plan.yaml` and the three channel workflows are
  absent and `check` reports no orphan;
  `every_bot_pull_request_is_opened_by_the_app_and_signed` counts six
  openers (the weekly update, bump's two landings, the record, the
  withdrawal's revert, and the `undo` dispatch's, both reverts on a
  series since D8; five as first drafted, before `undo.yaml`, when a
  cut's undo landed on `main` alone).

### D5 (2026-11-20): The two setup prefixes are generated composite actions; checkout stays in the job; references use `$/`

First drafted on 2026-11-19 in the unlanded draft the Context names;
John accepted it there, and nothing in the tag-driven model changes it.

- **Why:** a composite action is the only step-level reuse GitHub
  offers, and the prefixes are steps.
- **Shape:** `.github/actions/setup-mise/action.yaml` with inputs
  `mise-version` (required), `cache` (`false`), `free-disk` (`none`,
  `all`, `keep-android`), and `rust-cache` (`false`);
  `.github/actions/setup-nix/action.yaml` with inputs `packages`
  (`devenv`) and `extra-nix-config` (empty), the package list read from
  an environment variable. Each job checks out as today — its depth,
  tags, and ref are its own — then `uses: $/.github/actions/<name>` with
  the values it passed the constructors before. What stays in the job:
  the R2 snapshot pair and the compiler-cache server, which bracket the
  compile and carry the environment credential; the Android SDK, NDK,
  and Java; the Linux build dependencies. A `CompositeAction` in
  `workflows/_actions.rs`, serialized through the same backend, rendered
  with the generator's disclaimer by an `ActionFile` beside
  `WorkflowFile`, swept by `generated_files` over
  `.github/actions/*/action.yaml`; the suppression pass places a step
  directive under `runs:`; `.github/actions/**` joins
  `single-source-constants`' ledger of generated outputs and
  `devenv_update.rs`'s committed paths; `.github/renovate.json5`
  disables the `github-actions` manager under `.github/actions/**`; the
  pull-request audit becomes `zizmor .github`. The `tests.yaml` probe
  John had weighed as a reusable test workflow is already gone from the
  working copy; nothing is deleted.
- **Rejected:** checkout inside the action; a reusable workflow per
  prefix; one action with a toolchain input; a reusable test workflow in
  place of the action, which would have renamed the one required check
  it served.
- **Gate:** every job's second step is a `$/.github/actions/…` reference
  after `checkout`, and no job carries a bare disk-free, mise,
  Rust-cache, Nix-install, cachix, or profile-install step; after
  regeneration the diff of `pull-request.yaml`,
  `version-integrity.yaml`, `check-generated.yaml`, and
  `devenv-update.yaml` is confined to the prefix hunks; `check` reports
  a renamed action's old file as an orphan.

### D6 (2026-11-20): The generator's audits read through the action boundary and the call boundary; `secrets: inherit` is suppressed on the calling job

First drafted alongside D5, re-pointed at the builder.

- **Why:** every trust invariant the generator holds is asserted per
  step over the rendered JSON; after this change the setup steps sit in
  actions and the builds sit in a called workflow. The vault credential
  the builds resolve is an environment secret, which reaches a called
  workflow only through `secrets: inherit` and the called job's own
  `environment`; zizmor's `secrets-inherit` flags the key regardless, so
  the calling job in `release.yaml` earns a job-scoped suppression with
  that reason.
- **Shape:** `every_workflow` enumerates `bump`, `release`,
  `build-distributables`, and the four others; a test helper expands
  each `$/.github/actions/<name>` step from the Rust value and each
  `$/.github/workflows/build-distributables.yaml` call into the
  builder's jobs, and every per-step audit iterates the expanded list.
  `environments_follow_the_vault_credential`,
  `the_ci_profile_is_never_resolved_unscoped`,
  `every_gh_call_knows_its_repository`,
  `provider_and_credential_are_set_together`,
  `planners_check_out_the_history_they_walk`,
  `no_minted_token_reaches_administration`, and
  `every_suite_runs_under_the_tree_s_flavor` run over effective steps.
  New: the calling job carries `uses`, `with`, `secrets: inherit`,
  `permissions`, and no `runs-on`, `steps`, or `environment`; its
  `permissions` are the union of the builder's jobs'; a job declaring an
  environment asks the prefix for no `rust-cache`, the one
  `cache-poisoning` invariant zizmor cannot see behind an action;
  `gh_workflow::Job` gains `lint_ignores` and the pass a job-level
  directive placed on the `secrets: inherit` line, failing generation
  when the line is absent.
- **Rejected:** auditing re-parsed YAML; dropping the cache invariant;
  explicit `secrets:` (empty under no environment); a linter
  configuration file.
- **Gate:** every named test passes over the regenerated tree; the
  synthetic refusals still fire; a synthetic environment-declaring job
  asking `rust-cache: true` is refused; the rendered `release.yaml`
  carries the suppression comment on its `secrets: inherit` line;
  `zizmor .github` reports nothing.

### D7 (2026-11-21): The old planners go with the workflows that read them

- **Why:** `release-commands` kept `release prepare` and `release plan`
  so the committed workflows ran under the new spellings; this change is
  where those workflows stop existing, so this is where the planners and
  the outputs only they published are deleted. Deleting them any earlier
  would have left a nightly calling a missing command; any later would
  leave dead code the gate `rg` in validation would name.
- **Shape:** in the task that rewrites `release.yaml`,
  `tasks/release/prepare.rs` and the `Release::Prepare` variant go, and
  `planners/nightly.rs` loses `Plan::tag_minted`, `Plan::SKIP`, and the
  `should_build` and `dry_run` fields, which the workflow's inputs and
  `describe`'s outputs replace; `plan_nightly` stays as
  `bump --channel nightly`'s path. In the task that rewrites
  `bump.yaml`, `tasks/release/plan.rs` and `Release::Plan` go; the
  planner's library — `plan`, `execute`, `open_series`, `cut_target`,
  the group-scoped cut — stays, since `bump` is its caller.
  `_jobs.rs::prepare` and its `PrepareJob` type go with the three
  channel workflows; `release_plan.rs`'s planner step becomes
  `bump.rs`'s.
- **Rejected:** deleting the planners in `release-commands` (the nightly
  would have called a missing command until this change landed); keeping
  `plan` as an escape hatch (a chosen transition is what `bump` exists
  to remove).
- **Gate:** `cargo xtask release --help` lists `bump`, `describe`,
  `distributables`, `merge`, `open-series`, `record`, `tag`, and `undo`
  and nothing else; `rg` over the tree outside
  `openspec/changes/archive` finds no `release prepare` or
  `release plan`; `Plan` has no `tag_minted` and the generator reads
  none.

### D8 (2026-12-09): A withdrawal reverts the write its tag was minted from, on its series, and never unwinds a cut

- **What the first withdrawals did.** `v0.1.0-pre.1` has been withdrawn
  twice, and both times `undo` read a cut where there was none. On
  2026-11-28 the first preview was a resume (`library-minting` D9): its
  series write merged as `4d8169bd`, whose first parent `5c50d3a9` is
  the cut's summary merge on `main`, and its release (run 46092981302)
  failed to build. The withdrawal deleted the tag; `undo` took the
  `-pre.1` for a cut, named the four library tags at `5c50d3a9` for
  deletion, and tried `git revert -m 1 5c50d3a9` on `main`, where a
  conflict stopped it before anything was deleted. `v0.1.x` was left
  declaring an untagged `0.1.0-pre.1`, and every bump, nightlies
  included, refused for nine days as a withdrawal in flight, until #193
  added `release undo --series-only` and the dispatchable `undo.yaml`,
  whose run landed the revert as bot pull request #194. On 2026-12-08
  the second preview's write `83939f8b` had as its first parent
  `fc4261e3`, the merge of cherry-pick pull request #198 on the series;
  its release (run 48128585727) built every platform and failed at
  publishing, a separate problem. The withdrawal ran the series' own
  `undo`, older than #193, which took #198's merge for the cut's `main`
  write: its revert applied cleanly on `main`, which already carried
  those changes, no library tag pointed there, and the deletion of
  `v0.1.x` was refused only by the `protected-versions` deletion rule,
  which the live ruleset still enforced although 2.2 had dropped it from
  `github.tf`. The tag ruleset has no deletion rule, so a different
  first parent could have cost the four library tags. Another `undo`
  dispatch landed the revert as #200. Meanwhile every nightly withdrawal
  ends red after deleting its tag (runs 46039348272, 47911003675): the
  undo step runs for a nightly, and `undo` refuses one.
- **Why:** `undo` told a cut from any other preview by the graph: a
  `-pre.1` was a cut, and its write's first parent the cut's `main`
  write. `library-minting` D9 broke both readings. A `-pre.1` is also
  what a resume writes, after a cut an earlier run made; and a series
  write's first parent is whatever the series' tip was when it merged —
  a cut's summary merge only if nothing landed on the series in between,
  which a cherry-pick or a reverted earlier attempt makes false. Nothing
  in the graph tells a cut's first preview from a resume's, and the
  price of misreading one is deleting tags and a branch that are true.
  So the withdrawal stops looking for a cut: John decided on 2026-12-09
  that it reverts only the version write's merge commit, on the series
  it landed on, deletes no library tag and no branch, and touches
  nothing on `main`. A cut whose first preview fails stays in place and
  needs nothing more: `main`'s write and the library tags record what
  `main` minted, which a failed build does not make false, and the
  series, its write reverted, again declares the nightly version it was
  cut with — the state D9 reads as a half-finished cut — so the next
  preview bump resumes it and writes the `-pre.1` again, the same retry
  D3 promises every other preview. A nightly's withdrawal ends at its
  tag: no write declared it, so the job has nothing to revert and
  succeeds. Unwinding a cut is a deliberate act a person takes, never a
  side effect of a failed build.
- **Shape:** `releases/undo.rs::plan` keeps both refusals — a nightly,
  and a commit whose tree does not declare the tag's version or whose
  first parent already does — reads no tags, and returns the version,
  the commit, and the series the version names. `Kind`, `is_cut`,
  `is_library_tag`, `restored_headers`, `Undo::series_only`, and the
  `commit.undo-summary` template go, and the CLI loses its `Kind::Cut`
  arm and `--series-only`, which named what is now the only behavior.
  `withdraw-release` keeps its order — discard,
  `distributables withdraw`, delete the tag on the push — and runs the
  undo, credential, token, and revert steps only when the pushed tag is
  not a nightly's, read by expression from the tag itself rather than
  from the builder's outputs, since the builder may be what failed; the
  merge already stands down without a pull request. The undo step loses
  `GH_TOKEN`, which only the deletions used and `undo_on_series` never
  had. `undo.yaml` (#193) keeps its shape but for the flag — a dispatch
  naming the tag and the write's merge, the same `undo`, landed under
  the bot's token in `release-cycle` — and is now specified (_A
  withdrawal's revert can be finished by dispatch_).
  `protected-versions` keeps its `deletion` rule: 2.2 dropped it for the
  cut's undo alone, and it is what refused the wrong deletion on
  2026-12-08, so `github.tf` restores it and `tofu plan` shows no change
  there. `withdrawal_in_flight` keeps reading `main` two minors past the
  newest series as in flight: no withdrawal leaves that state now, but a
  hand-made unwind left half-done would, and the refusal costs nothing;
  `bump`'s message for it stops pointing at a `release undo` revert on
  `main`, which nothing opens now.
- **The cut path is dropped, not kept behind an opt-in** (John,
  2026-12-10). A `--cut` flag would keep a second bot path that no
  failure exercises, with the same guess from the graph at its core, for
  a person who has already decided to unwind and can name the cut's
  `main` write and its tags better than the graph can. Dropping it
  deletes `Kind`, the deletions, the `main` checkout, the summary title,
  and their tests, and leaves `undo` one shape with two refusals. The
  cost falls on the rare person who wants a cut gone: the series and the
  library tags are deleted by hand, the series under a ruleset lifted
  for the purpose, and `main`'s revert is a version write, which
  version-integrity reserves to the bot, so that day would add a cut
  path to `undo.yaml`'s dispatch, named by the person rather than
  inferred. `library-minting` D9 rejected a dispatchable undo for a cut
  that never shipped on the same ground: the resume finishes a cut, and
  nothing has yet needed one unwound.
- **The fix reaches the series before the next preview.** A tag's push
  runs the `release.yaml` of the tree the tag names, and that tree's
  `undo`, so a withdrawal on `v0.1.x` runs whatever the series carries;
  on 2026-12-08 that was the `undo` from before #193. The revision lands
  on `main` and is cherry-picked onto `v0.1.x` through a pull request
  before the next preview bump; until it lands there, dispatching
  `main`'s `undo.yaml` finishes a revert the series' withdrawal could
  not land.
- **Rejected:** telling a cut from a resume by more of the graph — the
  summary's subject, the parent's author, library tags at the parent
  (each is a guess about a history the planner itself shapes, and
  2026-12-08 showed a guess that passes its own checks naming the wrong
  commit); recording the transition with the tag or the write for `undo`
  to read (a second record of what the series' group file already
  implies, and a cut would still be unwound by a failed build, which
  John ruled out); keeping the cut path behind an opt-in (above);
  deleting the series but keeping `main`'s write and the tags (leaves
  `main` two minors past the newest series, which every bump refuses,
  and nothing to resume).
- **Gate:** `undo.rs`'s tests: a `-pre.1` whose first parent is a cut's
  summary merge on `main`, and one whose first parent is a cherry-pick's
  merge on the series, each revert on the series alone, leave the app at
  the series' nightly version, and name no tag or branch; the nightly
  and wrong-commit refusals hold. `the_withdrawal_hands_the_cut_to_undo`
  becomes a test that the undo, credential, token, and revert steps run
  only on the push of a non-nightly tag, the undo step carries no
  `GH_TOKEN`, and no withdraw step names `main` or deletes a ref but the
  run's own tag; `undo.yaml`'s test reads no `--series-only`;
  `every_bot_pull_request_is_opened_by_the_app_and_signed` still counts
  six; `tofu plan` shows no change to `protected-versions`. On `v0.1.x`,
  the next withdrawn preview lands its own revert on the series and
  nothing else, and the next withdrawn nightly's job is green.

## Risks / Trade-offs

- [Two `xtask` compiles per release instead of one] → `bump` compiles
  the planner in its run and `describe` compiles again in the builder;
  both go through the registry snapshot and the compiler cache the build
  jobs fill, as `prepare` does today (`_jobs.rs` 145–149), so each is
  minutes, not the twenty a cold compile costs.
- [A nightly's quiet-skip and its build are now two workflows] → the
  skip costs one short `bump` run and no release run at all, where today
  a skipped nightly still starts twelve jobs that each skip.
- [Deleting a preview or stable tag that something fetched] → the tag
  existed for the minutes between the bump's mint and the run's failure,
  nothing recorded it, and the ruleset allows the delete; the website
  and the updater read the manifest, which was never written.
- [A `target` choice listing library groups goes stale] → the generator
  reads the group file, and `check-generated` refuses a tree where
  `bump.yaml` was not regenerated after a group was added.
- [`build-distributables.yaml` is one level of nesting] → GitHub allows
  ten; the draft's non-goal against nesting was about the
  body-and-callers shape, which is gone.
- [`workflow_call` on `release.yaml` has no caller today] → declared so
  a later consumer, the nix build-and-cache pipeline John is specifying
  elsewhere, can call it; one `on:` key.
- [A revert takes the checks' length to land] → the window is the split
  brain John named, shrunk from "until someone bumps" to under an hour;
  every bump refuses in it naming the open revert, and the withdraw job
  waits for the merge, so the shared concurrency group holds the cycle
  closed until the tree is consistent.
- [A revert conflicts with a commit that landed meanwhile] → the write's
  hunks are the `version` lines of the group file and the manifests and
  the lockfile's workspace entries; a dependency bump touching other
  lockfile lines merges clean. A real conflict fails `undo` naming the
  files, the tag is already gone, and every bump refuses until the
  revert lands; once the conflicting change is dealt with, the `undo`
  dispatch lands it as the bot (D8), since version-integrity refuses a
  version write by hand.
- [`protected-versions` loses its deletion rule] → withdrawn 2026-12-09
  (D8): nothing deletes a series, and the rule stays, the guard that
  refused the wrong deletion on 2026-12-08.
- [A withdrawal on a series runs the series' own `undo`] → a fix to the
  withdrawal reaches a series only by cherry-pick, as 2026-12-08 showed;
  task group 5 ends with that cherry-pick, and `main`'s `undo.yaml`
  finishes a revert an older series' withdrawal could not land (D8).
- [A cut whose first preview never releases stays cut] → by design (D8):
  `main` targets the next minor, the library tags stand, and the series
  waits at its nightly version for a resume; abandoning a series is a
  person's call.
- [This change lands with the old workflows calling commands
  `release-commands` renamed] → it does not: `release-commands`
  regenerated them, and this change's first task touches only prefixes;
  the planners are deleted in the same tasks that delete the workflows
  reading them (D7).

## Migration Plan

1. **The composite actions and the expanded audits** (D5, D6's action
   half): the action model, the `$/` reference, the sweep, the paths,
   the renovate rule, the zizmor step, every job's prefix; regenerate.
   The diff is prefix substitution in every workflow. Can land alone.
2. **The workflows** (D1, D2, D3, D4, D6's call half, D7):
   `build-distributables.yaml`, `release.yaml` with its record and undo
   jobs, `bump.yaml`; the three channel workflows, `release-plan.yaml`,
   and `release-index.yaml` go; `prepare`, `plan`, `tag_minted`, `SKIP`,
   and the two outputs go; the `deletion` rule leaves
   `protected-versions`, applied before the first withdraw could need it
   (reversed by step 4); regenerate.
3. **The first runs** (tasks group 4, John).
4. **The withdrawal revision** (D8, tasks group 5): `undo` reverts a
   series write alone, the withdrawal stops at a nightly's tag, and
   `protected-versions` keeps its deletion rule; it lands on `main`,
   then on `v0.1.x` by cherry-pick before the next preview, and 4.3 is
   read against it.

Rollback: every workflow is generated; reverting a step's commit and
regenerating restores the previous tree, and the commands the old
workflows ran still exist until step 2 lands.

## Follow-ups

- The nix build-and-cache pipeline as the first caller of
  `release.yaml`'s `workflow_call`.
- `channel.rs`'s `tag_pattern` and its comment that a nightly push
  trigger "would re-enter the workflow" describe the retired shape; the
  pattern `v*` is the release workflow's alone.
- `release_index.rs`'s `extra-nix-config` access token predates the
  repository going public and goes with the workflow; the `record` job's
  Nix install needs none.
- `channel.required_targets` is one set for every channel; a channel
  narrowing it would need a per-channel clause in the completeness
  count.
- **The third shape for a cut**, the cleanest implementation, and the
  one to take if the cut's second landing or the deletion rule proves a
  burden. The series' first write — `0.X.0-pre.1` and the pins — is a
  signed commit on the bot's own branch, tagged `v0.X.0-pre.1` there and
  built; `release.yaml` creates `v0.X.x` at that tag after the release
  succeeds, which the rulesets allow, since `v*.x` has no creation rule;
  and a failure deletes the bot branch and its tag, with nothing
  protected to undo, while `main`'s write and the library tags stay, as
  D8 has every failure leave a cut — so this shape would also need the
  resume to read a cut whose series was never created. It removes the
  cut's second hour-long wait, and it needs three things. xtask authors
  the signed commit through GitHub's `createCommitOnBranch` GraphQL
  mutation in `tools/github.rs` — `octocrab` has `graphql`, and the
  pull-request action uses the same mutation today — because no pull
  request carries the write; not through `actions/github-script`, since
  the work is the same mutation in either language and the project's
  rule is that steps dispatch to `xtask` through Rust SDKs, a script
  body in YAML being untested and a template-injection surface.
  `check version-integrity` runs inside the release run on the tagged
  tree, because no pull-request check sees the write before it is tagged
  and built; the builder's gates already run the release suite. And
  `library-minting`'s opening of the series at `main`'s merge commit
  becomes an opening at the first preview's tag, with the series' first
  commit the write itself rather than a merge, which its spec and
  `protected-branches`' account of a cut's two landings restate.

## Open Questions

- None remain. Whether a bump over bookkeeping alone re-tags or refuses
  was answered by John on 2026-11-21 and is `release-commands`' D1;
  whether a withdrawal leaves the write or reverts it was answered the
  same day: it reverts, by pull request (D3); how far it reverts was
  answered on 2026-12-09: the write alone, never a cut (D8).
