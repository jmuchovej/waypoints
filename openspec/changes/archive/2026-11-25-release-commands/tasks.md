## 1. The renames

Every task regenerates the workflows and leaves `release prepare` and
`release plan` spelled where they are today (design.md D6).

- [x] 1.1 Move the store tasks to
      `tooling/xtask/src/bin/xtask/tasks/release/distributables/{rename,upload,commit,withdraw}.rs`
      — today's `stage.rs`, `upload.rs`, `manifest.rs`, `withdraw.rs` —
      behind a `Distributables` subcommand enum in `main.rs`, rename
      `releases/artifacts.rs` to `releases/distributables.rs` with its
      readers, and make `_steps.rs`'s stage, upload, manifest,
      dry-manifest, and withdraw steps spell
      `release distributables <verb>` with the step names from design.md
      D3; update `tooling/bin/xfastlane`'s hint and
      `src-tauri/fastlane/{AGENTS.md,Fastfile}` (design.md D3);
      regenerate; verify `cargo xtask release distributables --help`
      lists the four, the generator's command-string tests pass under
      the new spellings, `just check-generated` is clean, and
      `release-nightly.yaml` still runs
      `cargo ci-task release prepare nightly`
- [x] 1.2 (`merge` and `tag` each carry a unit test over the logic they
      hold — the output's name, the list's parsing; `open-series` holds
      none of its own beyond the planner's `open_series`, which the
      planner tests cover; the merge step enables under the App token
      and waits under the runner's `GITHUB_TOKEN`, so one step carries
      both) Replace `tasks/release/land.rs` with `merge.rs`
      (`--pull-request <n>`, `--no-wait`: enables auto-merge and, unless
      told not to, waits and publishes `merge_commit`), `tag.rs`
      (`--tags`, `--commit`), and `open_series.rs` (`--version`,
      `--commit`); make `_steps.rs`'s auto-merge and wait steps one
      `merge` step (with `--no-wait` for the index) and its tag and
      open-series steps spell the flat commands (design.md D2);
      regenerate; verify three unit tests cover the three commands,
      `release-plan.yaml` carries one `release merge` per landing and
      still `cargo ci-task release plan`, `release-index.yaml` carries
      `release merge --no-wait`, the token-mint steps' conditions are
      unchanged, and `just check-generated` is clean
- [x] 1.3 Rename `tasks/release/index.rs` to `record.rs` as
      `release record --tag <v> [--rev] [--dry-run [--into]]`, behavior
      unchanged, and make `_steps.rs`'s dry render and
      `release_index.rs`'s record step spell it (design.md D4); add
      `tasks/generate/schemas.rs` and `tasks/generate/versions.rs` from
      `tasks/release/groups.rs`'s two arms, delete `groups.rs` and the
      `Groups` variant, and spell `generate schemas` in
      `version_integrity.rs`'s hint and test, `.config/treefmt.toml`'s
      comment, `docs/CONTRIBUTING.md`, the `check-generated` recipe
      where it names the schema command, and the active changes'
      documents that name `release groups schema` or
      `release groups project` (design.md D5); regenerate; verify
      `cargo xtask generate --help` lists `schemas` and `versions`,
      `version-integrity` names `generate schemas` on a stale schema,
      `the_committed_schema_is_the_generated_one` passes,
      `release-index.yaml` runs `release record`, and
      `just check-generated` is clean

## 2. The new commands

- [x] 2.1 (a reference that parses as a tag is one, and its tree is read
      through the app manifest as `release record` already reads it;
      `describe --ref HEAD` on this tree prints today's nightly) Add
      `tasks/release/describe.rs` as `release describe --ref <ref>`,
      beside `prepare.rs`, which stays: a tag gives its version and must
      agree with the tree's group file on the channel; any other ref
      gives the group file's app version with today's UTC date appended
      when it is a nightly; outputs `tag`, `version`, `channel`,
      `flavor`, `version_code`, `bundle_version` (design.md D4, D6);
      verify unit tests refuse a tag whose tree names another channel,
      append the date to a nightly manifest on a non-tag ref, and leave
      a preview manifest's version as is, and `prepare`'s tests still
      pass
- [x] 2.2 (the logic is `releases/undo.rs`, tested over the fixture
      repository; a cut's undo deletes its series and library tags and
      reverts `main`, where its one landing goes, since the series write
      has no base once the branch goes — design.md D4 as amended
      2026-11-25; `version-integrity` needed no new clause, and a test
      holds the admission and the refusal) Add `tasks/release/undo.rs`
      as `release undo --tag <v> --commit <sha>`: refuses a nightly tag
      and a commit that is not the merge of the write declaring the
      tag's version; finds the series branch containing the commit,
      checks it out, runs `git revert --no-commit -m 1 <commit>`, and
      publishes the landing — `head=botswain/release-undo/<series>`, a
      `chore(release): revert …` title, the paths — as the planners
      publish theirs; for a `-pre.1` tag it instead deletes every `*-v*`
      tag pointing at the commit's first parent and the series branch
      through the API, checks `main` out, and reverts that parent the
      same way for a landing on `main`; make `version_integrity.rs`
      admit a bot revert — a backwards version whose group file,
      manifests, and lockfile move together, and a multi-group summary
      whose headers name the groups the revert moves — and add to
      `planners/release.rs` the withdrawal-in-flight reader: a series
      declaring a version no tag names, or `main` more than one minor
      above the newest series, naming the open revert pull request by
      its head branch (design.md D1, D4); verify unit tests over
      `fixture::Repo` cover the series revert with its landing, the
      `-pre.1` deletions and the `main` revert, and the two refusals,
      `version-integrity` passes a revert fixture and still refuses a
      hand-made backwards write, and the reader reports both in-flight
      states
- [x] 2.3 (the inference is `planners::release::infer` over each series'
      state, tested as a pure function with the counting read through
      the history walk; `--major` with `--group` and `--floor` with
      `--channel` are refused by clap through `conflicts_with`, since
      `requires` is excused once the other target satisfies the argument
      group, and a unit test holds the pairings; the remote's group
      files go through `GroupFile::parse`, so a remote of an earlier
      shape refuses the bump until the shape lands there — design.md
      Risks; the dry run was rehearsed against a scratch clone whose
      origin carries this tree as `main`, where a preview bump inferred
      a cut and rendered `refs.md`, a stable bump refused with no series
      open, and a group bump planned `bedrock` alone, and against the
      real `origin/main`, whose older file the strict parser refused
      naming its line) Add `tasks/release/bump.rs` with
      `--channel <nightly|preview|stable>` and `--group <name>` as a
      required, mutually exclusive argument group, `--major` requiring
      `--channel`, `--floor` requiring `--group`, and
      `--dry-run [--into]`; in `planners/release.rs` add the series
      reader — the `v*.x` branches and each series' group file at
      `origin/<branch>` through `git show` after a fetch — and
      `infer(channel) -> Transition` with the refusals design.md D1
      names: the in-flight states from task 2.2, and only bookkeeping on
      the series since its tag, read through `history`'s first-parent
      walk; route `--channel nightly` to `plan_nightly`, which
      `prepare.rs` keeps calling, and `--group` to today's group-scoped
      cut, and publish the inferred transition as an output; leave
      `plan.rs` and `release_plan.rs` as they are (design.md D1, D6);
      verify planner tests over `fixture::Repo` cover every scenario of
      _A bump infers the transition from the series_ and _Bookkeeping
      alone moves no tag_, `--major` with `--group` and `--floor` with
      `--channel` fail to parse,
      `the_release_planner_refuses_an_unnamed_crate` and
      `the_release_planner_refuses_a_stale_projection` hold through
      `bump` and through `plan`,
      `cargo xtask release bump --channel preview --dry-run --into "$dir"`
      on the tree prints the inferred transition and renders `refs.md`,
      and `release-plan.yaml` still runs `cargo ci-task release plan`

## 3. Validation

- [x] 3.1 (2026-11-25: the change validates strictly; clippy, check,
      rustfmt, and the suites are green under `cargo xtask` and
      `cargo ci-task`, whose `release` listings both read
      `bump prepare describe plan distributables record merge tag open-series undo`;
      zizmor, typos, tombi, `just --fmt --check`, oxfmt, and
      `just license` are clean, and treefmt's other steps were run by
      hand since a workspace's `treefmt` rewrites the whole tree; the
      workflows report in sync, `release-nightly.yaml` runs
      `release prepare nightly` and `release-plan.yaml` runs
      `release plan`; the tree outside the archive spells none of the
      retired commands except this file, which names them as what was
      renamed; `just check-generated` fails locally only on the notices
      the shared pnpm store regenerates differently) Run
      `openspec validate release-commands --strict --no-interactive` and
      `prek run` (or every `.config/hk.pkl` step by hand in a jj
      workspace) and verify clippy, cargo-check, cargo-test, and treefmt
      are green across the change under both `cargo xtask` and
      `cargo ci-task`, `just check-generated` is clean with every
      workflow regenerated under the new spellings,
      `cargo xtask release --help` lists `bump`, `describe`,
      `distributables`, `merge`, `open-series`, `plan`, `prepare`,
      `record`, `tag`, and `undo`, `rg` over the tree outside
      `openspec/changes/archive` finds no `release stage`,
      `release upload`, `release manifest`, `release withdraw`,
      `release land`, `release index`, or `release groups`, and
      `release-nightly.yaml` and `release-plan.yaml` still run
      `release prepare` and `release plan` (design.md D6)
