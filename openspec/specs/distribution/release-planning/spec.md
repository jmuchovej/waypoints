# distribution/release-planning Specification

## Purpose

Defines where a build's version comes from and how it names the channel,
how versions move across the release branches, what a series branch may
contain, and the invariants the release and nightly planners must hold
when deciding whether and what to publish — so that the bookkeeping a
release produces cannot itself be mistaken for the product work that
justifies the next release, and so that any tagged tree builds the
release its tag names.

## Requirements

### Requirement: The manifest version names the channel

Every tree's channel SHALL be readable from its app's version alone —
the version the group file declares for the app, which the app manifest
projects: a version whose prerelease begins with `nightly` is the
nightly line, a version with any other prerelease is a preview, and a
version with no prerelease is stable. `main` SHALL declare
`X.Y.Z-nightly`. A series branch SHALL declare `X.Y.Z-pre.N` from the
commit that cuts it and a bare `X.Y.Z` from the commit that promotes it.
No other file SHALL declare a channel.

A versioned member of a release group other than the app SHALL mirror
its group's declared version exactly, prerelease included, and SHALL NOT
be read as a version or channel source by anything. Mirroring the app's
prerelease is therefore not a channel declaration: the app's declared
version, and the app manifest that projects it, remain the only sources
any build, planner, or package consults.

Because a tag is minted from the manifest it points at, a tag's version
and its tree's manifest version SHALL classify as the same channel.

#### Scenario: Main is the nightly line

- **WHEN** `main` is inspected at any commit
- **THEN** its manifest version carries the `nightly` prerelease

#### Scenario: A cut declares preview

- **WHEN** the planner cuts `v0.2.x` from `main`
- **THEN** the branch's manifest declares `0.2.0-pre.1`, the tag
  `v0.2.0-pre.1` points at that tree, and `main` moves on to
  `0.3.0-nightly`

#### Scenario: A promotion declares stable

- **WHEN** the planner promotes `v0.2.x`
- **THEN** the branch's manifest declares `0.2.0` and the tag `v0.2.0`
  points at that tree

#### Scenario: A tag and its tree cannot disagree

- **WHEN** a tag's version classifies as one channel and the tagged
  tree's manifest version classifies as another
- **THEN** the release index refuses to record it

#### Scenario: A lockstep member mirrors the app's prerelease

- **WHEN** `main`'s group file declares `0.3.0-nightly` for the app and
  `crates/cartograph` mirrors it
- **THEN** the tree's channel is still read from the app's version
  alone, and `cartograph`'s version declares nothing

### Requirement: Version tracks the branch a commit sits on

Each release line carries its own version in its own branch's manifest,
and the lines advance independently except where they are deliberately
coupled. A version's _base_ is its `major.minor.patch`, without
prerelease or build metadata:

- `main` and the current preview branch (`v{minor}.x`) SHALL always
  declare the same base version. A change that advances one SHALL
  advance the other.
- The stable branch (`v{minor}.x` for the released minor) SHALL advance
  independently of the preview line.
- A nightly's base SHALL equal `main`'s manifest base, so a nightly's
  base advances only when the preview line cuts a new version.

Until `v1`, divergence between the stable and preview lines is confined
to the patch component; from `v1` it extends to minor and patch.

#### Scenario: Patch to preview only

- **WHEN** a patch lands in the preview line while stable is at `0.1.0`
  and preview at `0.2.0`
- **THEN** `main` and the preview branch both declare base `0.2.1`, and
  the stable branch still declares `0.1.0`

#### Scenario: Patch to stable only

- **WHEN** a patch lands in the stable line and does not belong in
  preview
- **THEN** the stable branch declares `0.1.1`, while `main` and the
  preview branch are unchanged at base `0.2.0`

#### Scenario: Patch to both lines

- **WHEN** a patch lands in stable and is also carried into preview
- **THEN** the stable branch declares `0.1.1` and `main` and the preview
  branch both declare base `0.2.1`

#### Scenario: Nightly base follows the preview line

- **WHEN** the preview line advances from `0.2.0` to `0.2.1`
- **THEN** subsequently published nightlies carry base `0.2.1`, and no
  nightly changes its base without such a cut

### Requirement: A series branch carries only cherry-picks of `main`

A series branch SHALL be cut from `main` and SHALL thereafter receive
only the planner's version commits and cherry-picks of commits already
on `main`, in the order those commits landed on `main`. No change SHALL
land on a series branch first. A series branch's tree therefore always
carries a recipe, lockfiles, and pins that some commit of `main` was
built with, which is what lets a tagged tree build itself.

Where the branch is protected, the planner's version commit SHALL arrive
as the merge commit of a pull request the release bot opened, gated by
the same required checks as any other pull request. Such a merge commit
SHALL carry only that version write, and SHALL NOT introduce any change
that is not already on `main`, so the invariant above is unchanged by
how the commit lands.

#### Scenario: A fix reaches a series

- **WHEN** a fix merged on `main` is needed on `v0.2.x`
- **THEN** it reaches the branch as a cherry-pick of the `main` commit,
  after any earlier `main` commits it depends on have been cherry-picked

#### Scenario: A tagged tree is self-sufficient

- **WHEN** any `v*` tag is checked out and built under the channel its
  manifest version names
- **THEN** the build succeeds using only that tree's recipe, lockfiles,
  and pins

#### Scenario: A version commit lands on a protected series branch

- **WHEN** the planner advances `v0.2.x` and the branch is protected
- **THEN** the version write lands as the merge commit of the release
  bot's pull request, carries no other change, and the tag points at
  that merge commit

### Requirement: Release refs are minted so their pushes are observable

Every tag and branch the planners create SHALL raise the repository's
`push` event, so that workflows triggered by a tag push run for
planner-minted tags exactly as for tags pushed by a person.

#### Scenario: A planner-minted tag triggers its workflows

- **WHEN** the nightly planner or the release planner creates a `v*` tag
- **THEN** every workflow triggered by a `v*` tag push runs for it

### Requirement: A nightly publishes only when product work landed

The nightly planner SHALL publish a nightly only when product work
landed since the previously published nightly of the same target. A
repository in which nothing landed SHALL produce no nightly tag, no
build, and no publish.

#### Scenario: Quiet repository

- **WHEN** the nightly planner runs and no product work landed since the
  last published nightly
- **THEN** it decides to skip: no tag is created and nothing is built or
  published

#### Scenario: Work landed

- **WHEN** the nightly planner runs and product work landed since the
  last published nightly
- **THEN** it publishes the next nightly of that target, stamped with
  the run's date

### Requirement: A nightly is named by its UTC date

A nightly's version SHALL be `{target}-nightly.{YYYYMMDD}`, where the
identifier is the planner's UTC date, and SHALL carry no build metadata.
Nightlies of one target therefore order by date under semantic
versioning alone, and at most one nightly SHALL exist per UTC day. The
store build numbers SHALL be derived from that identifier. A nightly
SHALL be read only in that shape: a nightly tag that does not fit it
SHALL fail the planner, naming the tag, rather than be read or ignored.

#### Scenario: A date-named version

- **WHEN** the planner publishes a nightly of target `0.1.0` on
  2026-11-09 UTC
- **THEN** the version is `0.1.0-nightly.20261109`, the tag is
  `v0.1.0-nightly.20261109`, and no build metadata is attached

#### Scenario: Dates order without a tie

- **WHEN** `0.1.0-nightly.20261109` and `0.1.0-nightly.20261108` are
  compared
- **THEN** the later date is the greater version, with no build metadata
  to break a tie

#### Scenario: An earlier-grammar tag is refused

- **WHEN** the published tags include `v0.1.0-nightly.2+2026.11.08`
- **THEN** the planner fails naming that tag, and no decision is
  reported

#### Scenario: A second run on a taken day

- **WHEN** the planner runs on a day whose nightly tag already exists
  for the target, and product work landed since it
- **THEN** it mints no tag and publishes nothing, reporting that the
  day's nightly exists and the work ships with the next scheduled
  nightly

#### Scenario: Build numbers come from the identifier

- **WHEN** a nightly's version is `0.2.0-nightly.20260829`
- **THEN** Android's `versionCode` is `20260829` and iOS's
  `CFBundleVersion` is `2026.08.29`

### Requirement: Previews and stables take their build numbers from the version

A preview's or stable's store build numbers SHALL be derived from its
version alone. Let n be the counter N of a preview `X.Y.Z-pre.N`, or 99
for a stable. Android's `versionCode` SHALL be X·10⁸ + Y·10⁵ + Z·10² +
n, and iOS's `CFBundleVersion` SHALL be n. A version outside this shape
SHALL be refused by name:

- a preview not counted as `pre.N` with N from 1 to 98;
- a minor or patch above 999;
- a major above 19;
- build metadata.

#### Scenario: A preview's build numbers

- **WHEN** a build's version is `0.1.0-pre.3`
- **THEN** Android's `versionCode` is `100003` and iOS's
  `CFBundleVersion` is `3`

#### Scenario: A stable's build numbers

- **WHEN** a build's version is `0.1.0`
- **THEN** Android's `versionCode` is `100099` and iOS's
  `CFBundleVersion` is `99`

#### Scenario: Codes order as their versions

- **WHEN** `0.1.0-pre.98`, `0.1.0`, `0.1.1-pre.1`, `0.1.1`, and
  `0.2.0-pre.1` are numbered
- **THEN** their `versionCode`s are `100098`, `100099`, `100101`,
  `100199`, and `200001`, climbing in the versions' order

#### Scenario: The greatest version stays under Android's ceiling

- **WHEN** `19.999.999` is numbered
- **THEN** its `versionCode` is `1999999999`, under Android's ceiling of
  `2100000000`

#### Scenario: A version with no room is refused

- **WHEN** build numbers are asked of `0.1.0-pre.99`, `0.1.0-pre`,
  `0.1.0-rc.1`, `0.1000.0`, `0.1.1000`, `20.0.0`, or `0.1.0+build.5`
- **THEN** each is refused naming the version, and no number is produced

### Requirement: Release-bookkeeping commits are not product work

Commits that touch only the release index, or only another path the
group file's `[bookkeeping]` lists, SHALL NOT count as product work in
any planner decision; nor SHALL a revision `.git-blame-ignore-revs`
lists, a revision `[bookkeeping].ignore-revs` names by its full id, or a
commit the release bot authored or whose subject the file reserves to
it. A listed revision SHALL be a full commit id, and a file carrying a
shorter one SHALL be refused. This holds for the nightly planner's "did
anything land?" determination and for the target the release planner
computes for a cut, which read the same history.

#### Scenario: Index commit does not wake a quiet repository

- **WHEN** the only commit on `main` since the last published nightly is
  the index commit recording that nightly
- **THEN** the nightly planner still decides to skip

#### Scenario: Index commit does not move a cut target

- **WHEN** the commit history since the last stable release contains
  index commits alongside product commits
- **THEN** the cut target is the same as it would be with the index
  commits absent

#### Scenario: Mixed history still publishes

- **WHEN** the history since the last published nightly contains both an
  index commit and at least one product commit
- **THEN** a nightly publishes, exactly as if the index commit were not
  there

#### Scenario: A listed revision counts for nothing

- **WHEN** the group file's `[bookkeeping].ignore-revs` names a commit
  by its full id and that commit changed a path a group owns
- **THEN** no group counts it in any planner decision, the nightly
  planner does not read it as work landed, and `git blame` still credits
  its lines to it

#### Scenario: A short id is refused

- **WHEN** `[bookkeeping].ignore-revs` carries an id shorter than forty
  hex digits
- **THEN** the planner refuses to run and names the entry

### Requirement: The published version is unrecoverable unless recorded

A nightly's version SHALL be considered recoverable only from its tag.
The planners SHALL NOT be relied upon to reproduce a previously
published version: a nightly's date stamp is taken from the wall clock
at plan time, so a later run of the same planner against the same commit
produces a different version.

Consequently, any consumer that needs a published version — including
Nix builds — SHALL read it from the recorded tag rather than recompute
it.

#### Scenario: Replanning does not reproduce a published nightly

- **WHEN** the nightly planner is run on a later date against the same
  commit that a previous nightly was published from
- **THEN** the version it computes differs in its date stamp from the
  published one, and the published version is obtainable only from the
  tag

### Requirement: A channel's release is built and tested under its own flavor

Every release on every channel SHALL be a fresh build under that
channel's flavor; a promotion SHALL rebuild under the stable flavor
rather than relabel the preview build. The release test suite SHALL run
under the same flavor the build enables, so the compiled combination
that ships is the one that was tested. A shipped flavor MAY gate
behaviour at compile time; what distinguishes channels is for each
channel's own build to carry.

#### Scenario: Promotion rebuilds

- **WHEN** `v0.2.x` is promoted from `0.2.0-pre.7` to `0.2.0`
- **THEN** the stable artifacts come from a build under the stable
  flavor, after the release suite has run under that flavor, and no
  preview artifact is relabelled

#### Scenario: The suite runs under the shipped flavor

- **WHEN** the nightly release suite gates the nightly builds
- **THEN** it ran with the nightly flavor enabled on every crate that
  declares one, and a nightly-only code path is exercised by it

#### Scenario: A pull request is tested under its branch's channel

- **WHEN** a pull request targets `main`, whose manifest declares a
  nightly version
- **THEN** its test suite runs with the nightly flavor enabled; a pull
  request against a series branch runs with that branch's channel flavor

#### Scenario: Gates form a staircase

- **WHEN** an item is gated to the preview flavor and another to the
  nightly flavor
- **THEN** a nightly build compiles both, a preview build compiles the
  preview-gated item alone, and a stable build compiles neither

### Requirement: A build enables exactly one shipped flavor

A build SHALL enable exactly one shipped flavor, and a crate that gates
on flavors SHALL refuse to compile with two shipped flavors enabled,
since Cargo features are additive and flavors are not. The development
flavor is not a channel: it MAY be enabled beside a shipped flavor by
test and development builds, SHALL only add to a channel's behaviour and
never override a channel gate, and SHALL NOT reach a released artifact.

#### Scenario: Two flavors refused

- **WHEN** feature unification would enable both `preview` and `stable`
  on one crate
- **THEN** the crate fails to compile, naming the conflict

#### Scenario: The wrong flavor for the tree

- **WHEN** `main` declares `0.3.0-nightly` and a build enables `stable`
  alone
- **THEN** the build is refused, naming `stable` and the nightly channel
  the manifest declares

#### Scenario: Development beside a shipped flavor

- **WHEN** `main` declares `0.3.0-nightly` and a workstation build
  enables `development` and `stable`
- **THEN** the build compiles stable's baseline with the development
  additions, and nothing treats it as a release

#### Scenario: A release build without a shipped flavor

- **WHEN** a release build enables no shipped flavor
- **THEN** the build is refused, naming the flavors it accepts

#### Scenario: A test build without a shipped flavor

- **WHEN** `cargo test` or a dev server compiles the app with no shipped
  flavor enabled
- **THEN** the compile succeeds on the ungated baseline, since it
  produces no release build

### Requirement: Every workspace crate is named in the group file

Every workspace member outside `tooling/` SHALL be named in
`tooling/release-groups.toml` as a versioned member of exactly one group
or an unversioned internal of exactly one group. Members under
`tooling/` build the repository, not the product, and SHALL NOT be
named. Each group SHALL declare its `version`, which every versioned
member's `[package].version` projects. A planner SHALL refuse to run
while any member outside `tooling/` is unnamed, any member is named
twice, any member under `tooling/` is named, or any group declares no
version.

#### Scenario: Unnamed crate

- **WHEN** `crates/importer` is a workspace member and the file does not
  name it
- **THEN** the planner refuses to run and names the crate

#### Scenario: Crate in two groups

- **WHEN** one crate is named by two groups
- **THEN** the planner refuses to run and names both groups

#### Scenario: Tooling crates are out of scope

- **WHEN** `tooling/xtask` and `tooling/gh-workflow` are workspace
  members and the file names neither
- **THEN** the planner runs; and if the file did name one, it would
  refuse and name the crate

#### Scenario: New crate joins the workspace

- **WHEN** a crate such as `crates/transload` becomes a workspace member
- **THEN** every planner run refuses until the file names it

#### Scenario: Group without a version

- **WHEN** a group in the file declares no `version`, or one that is not
  a semantic version
- **THEN** the planner refuses to run and names the group

### Requirement: A dry run decides as a real run and mints nothing

A dry run SHALL reach the decision a real run would reach on the same
tree, tags, and date, SHALL create no ref, and SHALL report the tag and
version it would have minted. Asked to build, it SHALL build the day's
version whatever it decided. A run that does not build SHALL only be a
dry run, since a tag with no artifacts behind it must not be minted. A
dry run SHALL happen only by dispatch, never on a schedule.

#### Scenario: A dry run reports the would-be tag

- **WHEN** the nightly planner runs dry on a day with product work since
  the latest nightly
- **THEN** it reports `v{target}-nightly.{date}` as the tag it would
  mint, marks it as not minted, and no ref is created

#### Scenario: A dry run builds when asked, whatever the decision

- **WHEN** the release pipeline is dispatched dry from a nightly tree
  with building asked for, and no product work landed since the latest
  nightly
- **THEN** the day's version is built all the same, and nothing is
  published

#### Scenario: No-build without dry-run is refused

- **WHEN** a planner is asked not to build without being asked for a dry
  run
- **THEN** it refuses before reading the tree, and nothing is decided,
  minted, or built

#### Scenario: A nightly dispatch is always dry

- **WHEN** the bump workflow is dispatched by hand with nightly as its
  target
- **THEN** the planner runs dry; only the schedule mints a nightly

#### Scenario: A dispatch defaults to dry

- **WHEN** the bump workflow or the release workflow is dispatched
  without choosing otherwise
- **THEN** the run is a dry run, and a real run has to be asked for
  explicitly

### Requirement: A dry-run transition reports its refs and renders its writes

A release-cycle transition run dry SHALL name the series branch, the
tag, each library group's current and next version and the tag it would
mint, and each pull request it would open (head, title, body), SHALL
render the version writes it would commit — the app's and every changed
group's — and the release notes for the would-be tag as artifacts of the
run, and SHALL create no branch, pull request, or tag, leaving the
working tree unchanged.

#### Scenario: A dry cut

- **WHEN** `cut` runs dry from `main` at `0.1.0-nightly` with a feature
  landed since the last stable
- **THEN** it names `v0.2.x`, `v0.2.0-pre.1`, and the series and `main`
  pull requests, renders both version-write diffs and the notes, and the
  remote gains no branch, pull request, or tag

#### Scenario: The tree is clean afterwards

- **WHEN** a dry transition finishes
- **THEN** no manifest or lockfile in the working tree differs from the
  checked-out commit

#### Scenario: A dry cut names every group it would mint

- **WHEN** `cut` runs dry and `bedrock` has counted commits since
  `bedrock-v0.3.0` while `outpost` has none
- **THEN** the refs name `bedrock-v{next}` beside the app's tag and no
  `outpost` tag, and the rendered write carries every `bedrock` member's
  manifest and lockfile entry

### Requirement: Planners discover tags from the remote

A planner SHALL read the published tags from the repository's remote
rather than from the local tag list, so a run from a workstation and a
run in the pipeline see one set of tags and decide alike. A planner that
cannot reach the remote SHALL fail rather than decide on local tags.

#### Scenario: Stale local tags do not vote

- **WHEN** a workstation holds nightly tags the remote has deleted and
  the planner runs dry
- **THEN** it decides from the remote's tags and names the same latest
  nightly the pipeline would

#### Scenario: An unreachable remote

- **WHEN** the remote cannot be reached
- **THEN** the planner fails naming the remote, and no decision is
  reported

### Requirement: A bump infers the transition from the series

A bump SHALL be asked for a channel or a library group, never a
transition. For a channel it SHALL read the open series from the remote
and infer: a preview bump advances a series in preview, cuts one when
the newest is stable, and refuses a cut while a preview is open; a
stable bump promotes a preview, patches a stable series with new
cherry-picks, and refuses otherwise. A declared version no tag names is
a withdrawal in flight, and SHALL be refused. Only a cut SHALL size from
history.

#### Scenario: A preview bump on an open preview

- **WHEN** the newest series declares `0.2.0-pre.3`, tagged, counted
  work landed since that tag, and a preview bump runs
- **THEN** it advances the series to `0.2.0-pre.4`

#### Scenario: A preview bump after a stable

- **WHEN** the newest series is stable and a preview bump runs
- **THEN** it cuts the next series from `main`, sized from `main`'s
  history since the last stable

#### Scenario: A stable bump on a preview

- **WHEN** the newest series declares a preview and a stable bump runs
- **THEN** it promotes the series in place

#### Scenario: A stable bump with nothing to patch

- **WHEN** the newest series is stable, tagged, and carries no counted
  cherry-pick since its tag
- **THEN** the bump refuses, naming the series and its tag

#### Scenario: A withdrawal in flight

- **WHEN** a series' group file declares a version no tag names, because
  a withdrawal's revert has not landed
- **THEN** the bump refuses, naming the version and the open revert, and
  moves nothing

#### Scenario: A cut's write without its series

- **WHEN** `main` declares a nightly target two minors above the newest
  series, because a withdrawn cut's revert has not landed
- **THEN** every bump, nightly included, refuses until the revert lands

#### Scenario: A library bump

- **WHEN** a bump is asked for a library group with a floor
- **THEN** it mints the group's tag on `main`, raises the bump to the
  floor, and opens no series

### Requirement: Bookkeeping alone moves no tag

A bump SHALL move or create a channel's tag only when counted product
work landed since the channel's previous tag: on `main` since the last
nightly, on a series since its last tag. A bump that finds only
bookkeeping, or nothing, SHALL refuse or skip, naming the tag it would
have moved, and SHALL create no ref. A promotion is exempt: it declares
a candidate final and moves no work. The refusal is the bump's alone;
nothing downstream is told.

#### Scenario: A preview bump with nothing new

- **WHEN** the newest series declares `0.2.0-pre.3`, tagged, and only
  bookkeeping commits landed since that tag
- **THEN** the bump refuses naming `v0.2.0-pre.3`, and no ref is created

#### Scenario: A promotion needs no new work

- **WHEN** the newest series declares a preview, tagged, with nothing
  landed since, and a stable bump runs
- **THEN** it promotes the series

### Requirement: A bump mints no version without build numbers

A bump SHALL derive the store build numbers of the app version it would
mint before it creates any ref or opens any pull request, and SHALL fail
naming that version when it has none. A dry run SHALL fail the same way.

#### Scenario: A preview past its counter's room

- **WHEN** a preview bump runs on a series declaring `0.1.0-pre.98`
- **THEN** it fails naming `0.1.0-pre.99`, and no branch, tag, or pull
  request is created

#### Scenario: A dry run refuses as a real run would

- **WHEN** the same bump runs dry
- **THEN** it fails the same way and reports no plan

### Requirement: A planner reads first-parent history

A planner SHALL read `main`'s first-parent history, treating each merge
commit as one commit whose changed paths are its diff against its first
parent and whose message is the merge commit's own. Commits beneath a
merge SHALL NOT be read.

#### Scenario: A pull request lands as one commit

- **WHEN** a pull request of three branch commits merges into `main`
- **THEN** the planners count one commit, with the merge commit's
  message and the diff against its first parent, and read none of the
  three beneath it

### Requirement: Library versions are minted only by a cut

A cut SHALL compute the next version of every library group with counted
commits since its last tag, land all of them in one summary commit on
`main` through a pull request, and tag each changed group at the commit
as it landed. Advance, promote, and patch SHALL NOT change any library
version.

#### Scenario: Cut with library work

- **WHEN** a cut runs and `bedrock` has counted commits since
  `bedrock-v0.3.0`
- **THEN** the summary commit sets every `bedrock` member to the next
  version, `bedrock-v{next}` tags that commit on `main`, and the series
  branch is cut from it

#### Scenario: Cut without library work

- **WHEN** a cut runs and `outpost` has no counted commits since its
  last tag
- **THEN** no `outpost` manifest changes and no `outpost` tag is created

#### Scenario: Tags land on the merge commit

- **WHEN** the summary pull request is merged
- **THEN** every group tag points at the merge commit on `main`, which
  its first-parent history contains, not at the pull request branch's
  commit

#### Scenario: First cut of a group with no tag

- **WHEN** a cut runs and `domain` has no `domain-v*` tag
- **THEN** the cut counts `domain`'s commits over the whole first-parent
  history, from the version its anchor manifest declares, as the app's
  first cut was measured before any stable tag existed

#### Scenario: Backport to a series branch

- **WHEN** a patch on `v0.3.x` changes files under `crates/bedrock/`
- **THEN** no library version changes

### Requirement: A cut may be scoped to one library group

A group-scoped cut SHALL mint that group alone, SHALL create no branch,
SHALL NOT move the app's version or any other group's, and SHALL NOT
trigger any release workflow. A library group's bump SHALL follow
semantic versioning as Cargo reads it — a break bumps the minor before
`1.0` and the major after — and a group-scoped cut MAY name a floor of
`major`, `minor`, or `patch`, which raises the bump but never lowers it.
A group-scoped cut with no counted commits SHALL refuse and name the
group.

#### Scenario: Group-only cut

- **WHEN** a cut is scoped to `bedrock`, which has counted commits since
  `bedrock-v0.3.0`
- **THEN** one summary commit lands on `main` with a single `bedrock`
  header, `bedrock-v{next}` tags it, and no branch is created, no other
  version moves, and no release workflow runs

#### Scenario: A floor raises a group's bump

- **WHEN** a cut scoped to `outpost` at `1.4.2` finds only fixes but
  names a floor of `major`
- **THEN** it targets `2.0.0`; and the same floor on a cut whose commits
  already require a major changes nothing

#### Scenario: Nothing to cut

- **WHEN** a cut is scoped to `domain` and no counted commit has landed
  since `domain-v0.1.1`
- **THEN** the cut refuses and names `domain`

### Requirement: Library tags are created only on main

Library tags SHALL be created only on `main`. A series branch SHALL take
a library change as it takes any change, by cherry-pick of a commit
already on `main` through a pull request, and SHALL NOT mint a library
tag; its group file SHALL keep the library versions the cut minted.

#### Scenario: A fix reaches a series by cherry-pick

- **WHEN** a `bedrock` fix on `main` is cherry-picked onto `v0.2.x`,
  whose group file declares `bedrock` at `0.2.0`, and `patch` runs
- **THEN** the app patch-bumps, `bedrock` stays `0.2.0` in the series'
  group file, and no library tag is created

#### Scenario: A group-scoped cut after the series

- **WHEN** a cut scoped to `bedrock` mints `bedrock-v0.2.1` on `main`
  while `v0.2.x` is open
- **THEN** `v0.2.x` is unchanged: no dependency, version, or tag on the
  series moves

### Requirement: A multi-group commit is a summary

A commit that changes the own paths of more than one group SHALL use the
`summary` type in its subject and carry in its body one conventional
header per touched group, scoped by group name. Each group's severity
SHALL come from its own header, and the subject SHALL count for no
group. A library group's header SHALL follow the 0.x right-shift: a
feature is a patch and a break is a minor until that group reaches 1.0.

#### Scenario: Library break with caller edits elsewhere

- **WHEN** a summary carries `feat(bedrock)!: …` and
  `refactor(outpost): …`
- **THEN** it is breaking for `bedrock`, non-breaking for `outpost`, and
  a feature for `waypoints`

#### Scenario: Single-group commit with a free-form scope

- **WHEN** `fix(query): …` changes only files under `crates/bedrock/`
- **THEN** it counts as a fix for `bedrock` and for `waypoints`

### Requirement: The app breaks only on a covenant trailer

A commit SHALL be breaking for the app if and only if it carries the
trailer `Covenant: break`; a `!` in any header SHALL NOT break the app.
A cut SHALL target a major for the app only when invoked with `--major`;
when a breaking commit exists since the last stable and `--major` is
absent, the cut SHALL refuse and name the commits. A feature SHALL bump
the app's minor even before 1.0.

#### Scenario: Break marker without the trailer after v1

- **WHEN** the last stable is `1.2.0` and the only commit is `feat!: …`
  without the trailer
- **THEN** the cut targets `1.3.0`

#### Scenario: The trailer after v1

- **WHEN** the last stable is `1.2.0` and any commit carries
  `Covenant: break`
- **THEN** `cut` refuses and names that commit, and `cut --major`
  targets `2.0.0`

#### Scenario: Product major without the trailer

- **WHEN** the last stable is `1.2.0`, no commit carries
  `Covenant: break`, and the cut is invoked with `--major`
- **THEN** the cut targets `2.0.0`

### Requirement: Evidence sets a floor on each group's bump

A group's bump SHALL be the greater of the bump its commits declare and
the bump its evidence requires. The evidence SHALL be the
API-compatibility check of each inspectable library member against the
group's last tag, and any modified, deleted, or renamed file under
`covenant/fixtures/<group>/` since the last stable tag, which is
breaking for that group and for the app. A group's own
`covenant/fixtures/<group>/README.md` is not a fixture and SHALL NOT
count as evidence.

#### Scenario: Undeclared API break reaches a cut

- **WHEN** the API check reports a break in `outpost` against
  `outpost-v0.2.0` and no commit declares one
- **THEN** the cut computes a breaking bump for `outpost`

#### Scenario: Domain fixture modified

- **WHEN** a file under `covenant/fixtures/domain/` was modified since
  the last stable tag
- **THEN** the cut computes a breaking bump for `domain` and for
  `waypoints`

#### Scenario: A group's README is edited

- **WHEN** `covenant/fixtures/domain/README.md` is the only file under
  `covenant/fixtures/` modified since the last stable tag
- **THEN** the fixture floor raises no bump for `domain` or for
  `waypoints`

#### Scenario: Declared break with no evidence

- **WHEN** a commit declares `fix(bedrock)!: …` and the API check
  reports no break
- **THEN** the cut computes a breaking bump for `bedrock` from the
  declaration alone

#### Scenario: Procedural macro member

- **WHEN** `bedrock-derive`, a member whose API the checker cannot
  inspect, is among a cut's counted changes
- **THEN** it contributes no detected evidence, and `bedrock` is
  versioned on its declarations and fixtures alone

#### Scenario: Group with no tag yet

- **WHEN** a cut runs and `transload` has no `transload-v*` tag to
  measure against
- **THEN** the API check is skipped for `transload`, the cut says so
  naming the group, and the bump comes from declarations and the fixture
  floor alone

### Requirement: The API floor measures the stable surface

The API check SHALL measure the surface compiled under the stable
flavor, since that is the surface every series consumes. A change gated
to the nightly or preview flavor SHALL NOT count as detected evidence.

#### Scenario: A nightly-gated break is not evidence

- **WHEN** a `bedrock` commit removes a public item that exists only
  under `cfg(feature = "nightly")`
- **THEN** the API check under the stable flavor reports no break, and
  the commit's own header decides the bump

### Requirement: Builds embed every group's version

Every build SHALL embed each group's version alongside the app's build
information. On `main` it is the group's latest tag as described from
the tree; on a series branch it is the group's tag described from the
tree the branch descends from, so a cherry-picked library change reads
as commits past the tag. Where the source carries no tag, the build
SHALL take injected values, and failing those the group file's declared
version. Only workspace groups SHALL be embedded.

#### Scenario: Built at a group tag

- **WHEN** a build is produced on `main` from the commit tagged
  `bedrock-v0.4.0`
- **THEN** it reports `bedrock` as `bedrock-v0.4.0`

#### Scenario: Built on a series

- **WHEN** a build is produced on `v0.4.x`, cut at the commit tagged
  `bedrock-v0.4.0`, after one `bedrock` fix was cherry-picked onto it
- **THEN** it reports `bedrock` as `bedrock-v0.4.0-1-g…`, described from
  the tree, while the series' group file still declares `0.4.0`

#### Scenario: Source without tags

- **WHEN** a build runs from a shallow checkout or a Nix source with
  injected group versions
- **THEN** it reports the injected values

### Requirement: Every channel builds its libraries in-tree

Every branch, `main` and each series, SHALL build each library group
from its own `crates/`; no build SHALL fetch a library group by its tag.
A cut SHALL NOT rewrite the series' dependencies or workspace members:
its first write on the series SHALL be the app's version projection
alone, with the group file carrying the versions the cut minted as the
series' bill of materials.

#### Scenario: A series builds in-tree

- **WHEN** `v0.1.x` builds the app
- **THEN** every library group compiles from the series' own `crates/`,
  resolved by path, and the binary carries one copy of each group

#### Scenario: The series' first write is the app's alone

- **WHEN** a cut opens `v0.1.x` and writes its first pull request
- **THEN** the pull request changes the group file's app version, the
  app's manifests, and the lockfile's app entries, and no dependency,
  member, or library version

#### Scenario: Main builds in-tree

- **WHEN** a nightly is built from `main` while `crates/bedrock`
  declares `0.3.0`
- **THEN** the build uses the in-tree `crates/bedrock`

### Requirement: A preview bump resumes a half-finished cut

A series branch whose group file still declares the nightly version
`main` carried when the branch was cut SHALL be read as a cut whose
series write never landed. A preview bump SHALL then plan that write
alone — the app at `{major}.{minor}.0-pre.1` from the branch's name,
landed on the series and tagged as an advance is — and SHALL NOT land on
`main`, mint a library tag, or create a branch. A dry run SHALL name the
resume.

#### Scenario: A preview bump resumes a half-finished cut

- **WHEN** `v0.3.x` exists, its group file declares `0.4.0-nightly` for
  the app, and a preview bump runs
- **THEN** the plan is `resume`: the series pull request sets the app to
  `0.3.0-pre.1` in the group file and the app's manifests,
  `v0.3.0-pre.1` tags its merge commit, and nothing is written to `main`

#### Scenario: A resume is refused while its landing is in flight

- **WHEN** the bot's pull request writing `v0.3.x`'s version is open and
  a preview bump runs
- **THEN** the bump refuses and names the open pull request

### Requirement: The app's group is named `waypoints`

The group file SHALL carry `[group.waypoints]`, and every reader that
tells the app's group from a library group SHALL do so by that name
alone. A planner SHALL refuse to run on a file without that group,
naming it. Every rule a group follows is decided by whether it is the
app, so the file SHALL carry no key restating one, and a key nothing
reads SHALL NOT parse.

#### Scenario: A file without the app's group

- **WHEN** the group file names `bedrock`, `domain`, `outpost`, and
  `transload` and no `waypoints`
- **THEN** the planner refuses to run and names `waypoints` as the group
  it requires

#### Scenario: The app is told from a library by name

- **WHEN** the API check measures the group named `waypoints`, or a
  build embeds group versions, or the overlay reads the tree's channel
- **THEN** each finds the app's group as `waypoints`: the check leaves
  the app's own crate out of its measurement and reports its breaks as
  information, the build embeds the four library groups and not the app,
  and the overlay reads the channel from `waypoints`' declared version

#### Scenario: A retired key does not parse

- **WHEN** the group file carries `owns`, `counts`, `breaking`,
  `minted`, `floors`, `features-always-increment-minor`, `channels`,
  `flavors`, or an `[enforce]` table
- **THEN** the planner refuses to run and names the key, as it names a
  misspelled one

### Requirement: A group owns only the paths the group file lists

A group SHALL own its members', internals', and fixtures directories and
the directories its `paths` key lists, matched as directory prefixes
with the longest winning. A commit SHALL count for exactly the groups
whose owned paths it changes; a path no group lists, a path under
`tooling/`, and a bookkeeping path SHALL count for none. A planner SHALL
refuse a listed path that does not exist, sits under `tooling/`, or
overlaps another owned path, naming the path and the group.

#### Scenario: Library-only change

- **WHEN** a commit changes only files under `crates/bedrock-core/`
- **THEN** it counts toward `bedrock` and toward no other group

#### Scenario: Frontend change

- **WHEN** a commit changes only files under `src/`
- **THEN** it counts toward `waypoints` and toward no other group

#### Scenario: Unlisted path

- **WHEN** a commit changes only files under `website/`, `docs/`,
  `nix/`, or another directory no group lists
- **THEN** it counts toward no group, and a day whose commits all change
  such paths publishes no nightly

#### Scenario: Summary across two libraries

- **WHEN** a summary changes files under `crates/bedrock/` and
  `crates/outpost/` and no path the app owns
- **THEN** it counts toward `bedrock` and `outpost`, and not toward
  `waypoints`

#### Scenario: Listed path that does not exist

- **WHEN** a group's `paths` lists a directory the tree does not hold
- **THEN** the planner refuses to run and names the path and the group

#### Scenario: Listed path under tooling

- **WHEN** a group's `paths` lists a directory under `tooling/`
- **THEN** the planner refuses to run and names the path and the group

#### Scenario: Overlapping listed path

- **WHEN** a group's `paths` lists a directory inside another group's
  member, or one that holds another group's owned path
- **THEN** the planner refuses to run and names both paths

### Requirement: A cut with nothing counted for the app refuses

A cut SHALL refuse when no commit since the last stable release counts
for the app's group, before reading `--major`, and SHALL name the last
stable tag or say that none exists, name each library group whose
commits would mint, and point at the group-scoped cut as the way to mint
one alone. A cut SHALL NOT compute an app target from no counted commit.
A group-scoped cut SHALL be unaffected.

#### Scenario: Library-only cycle

- **WHEN** the last stable is `v0.1.0`, `bedrock` and `domain` have
  counted commits since their tags, and no commit since `v0.1.0` counts
  for `waypoints`
- **THEN** the cut refuses, names `v0.1.0`, names `bedrock` and
  `domain`, and points at `release-plan cut --group <name>`

#### Scenario: Before the first stable

- **WHEN** no stable tag exists and no commit in the history counts for
  `waypoints`
- **THEN** the cut refuses, says there is no stable tag, and names the
  library groups that would mint

#### Scenario: A group-scoped cut still mints

- **WHEN** no commit counts for `waypoints` and the cut is scoped to
  `bedrock`, which has counted commits since its tag
- **THEN** `bedrock` is minted alone, as a group-scoped cut always is

### Requirement: The group file declares a build's version

Every build's version SHALL be the version `tooling/release-groups.toml`
declares for the app at the commit being built, which the app manifest
SHALL project exactly; a build MAY read either, since a landed tree
holds them equal. No other file SHALL supply or override it, and a
flavor's Tauri config SHALL NOT declare a `version`. A publish-time
prerelease suffix SHALL extend the declared version rather than replace
it.

#### Scenario: Version comes from the built commit's declaration

- **WHEN** a build is produced from a commit whose group file declares
  app version `X`, projected into its app manifest
- **THEN** the artifact reports version `X`, optionally extended by a
  publish-time suffix, and no flavor config overrides it

#### Scenario: Publish-time suffix extends rather than replaces

- **WHEN** a nightly is published from a commit whose group file
  declares `X`
- **THEN** its version is `X` plus the planner's date-stamped prerelease
  identifier, and stripping that suffix yields exactly `X`

#### Scenario: Store build numbers and Nix packages read the same declaration

- **WHEN** a store build number, the identity a build reports about
  itself, or a Nix package needs the version of a commit
- **THEN** each reads the group file's app version or its projection,
  and all of them agree

### Requirement: A group's current version is the group file's declaration

A planner SHALL take each group's current version — every library
group's and the app's — from the group file's `version` key, not from
any manifest. A build that embeds group versions SHALL, where it has no
injected value and no tag to describe, report the group file's declared
version.

#### Scenario: A cut reads the current version from the file

- **WHEN** a cut plans `bedrock` while the group file declares `0.3.0`
  for it
- **THEN** the plan's current version for `bedrock` is `0.3.0`, and its
  next version is computed from that

#### Scenario: A series transition reads the app's version from the file

- **WHEN** `advance` plans on a series whose group file declares
  `0.2.0-pre.1` for the app
- **THEN** the plan targets `0.2.0-pre.2`

#### Scenario: A shallow build falls back to the declaration

- **WHEN** a build runs from a shallow checkout with no injected group
  versions, no pin in its lockfile, and no tag to describe
- **THEN** it reports each library group at the version the group file
  declares

### Requirement: A version write lands the group file and its projections together

Every version write SHALL set a group's `version` in the group file and
every member manifest's `[package].version` and lockfile entry in one
commit. A cut SHALL write the file, every changed member manifest, and
the lockfile in its one summary commit on `main`. Advance, promote, and
patch SHALL write the app's version to the file and the app's manifests,
and no library group's; on a series the file's library versions stay
what the cut minted, which is the series' bill of materials.

#### Scenario: A cut writes the file with the manifests

- **WHEN** a cut mints `bedrock-v0.2.0` and `domain-v0.1.1` and moves
  `main` to `0.3.0-nightly`
- **THEN** the summary commit sets `bedrock` to `0.2.0`, `domain` to
  `0.1.1`, and the app to `0.3.0-nightly` in the group file, and every
  member manifest and lockfile entry of those groups to the same

#### Scenario: An advance writes the app alone

- **WHEN** `advance` runs on `v0.2.x` from `0.2.0-pre.1`
- **THEN** the commit sets the app to `0.2.0-pre.2` in the group file
  and in `src-tauri` and `crates/cartograph`, and no library group's
  version changes in the file

#### Scenario: A patch writes the app alone

- **WHEN** `patch` runs on `v0.2.x` from `0.2.0`, after a `bedrock` fix
  was cherry-picked onto the series
- **THEN** the commit sets the app to `0.2.1` in the group file and the
  app's manifests, and `bedrock`'s version in the series' group file is
  unchanged

### Requirement: A command projects the group file into the member manifests

A command SHALL write every group's declared version into its member
manifests and their lockfile entries, from the group file as it stands,
so a hand-edited file or a crate newly joining a group leaves no
manifest disagreeing with it. On a tree whose manifests already agree it
SHALL change nothing. The release bot's writes SHALL use the same
projection.

#### Scenario: A hand-edited file is projected

- **WHEN** the group file's `domain` version is edited to `0.2.0` and
  the command runs
- **THEN** `crates/domain/Cargo.toml` and its lockfile entry declare
  `0.2.0`

#### Scenario: A new member takes its group's version

- **WHEN** a crate is added to `bedrock`'s members with its manifest at
  `0.0.0` and the command runs
- **THEN** that manifest declares `bedrock`'s version from the file

#### Scenario: An agreeing tree is untouched

- **WHEN** the command runs on a tree whose every member manifest equals
  its group's declared version
- **THEN** no file changes

### Requirement: A dry run renders the group file's write

A release-cycle transition run dry SHALL render the group file's version
write alongside the manifest writes it already renders: in the
`main`-side patch, each minted group's version and the app's next `main`
version; in the series patch, the app's version. The working tree SHALL
stay unchanged.

#### Scenario: A dry cut renders the file

- **WHEN** `cut` runs dry and would mint `bedrock-v0.2.0` and move
  `main` to `0.3.0-nightly`
- **THEN** the `main`-side patch carries the group file's hunk setting
  `bedrock` to `0.2.0` and the app to `0.3.0-nightly`, beside every
  `bedrock` member's manifest and the app's

#### Scenario: A dry series transition renders the app's line

- **WHEN** `patch` runs dry on `v0.2.x` from `0.2.0`
- **THEN** the series patch carries the group file's hunk setting the
  app to `0.2.1` beside the app's manifests, and no library group's line

### Requirement: One workflow bumps every channel and every group

One workflow SHALL run every bump: its schedule SHALL bump nightly, and
its dispatch SHALL take a target that is a channel or a library group,
the major flag, the floor, and a rehearsal flag that defaults on. A
nightly dispatch SHALL always rehearse. The workflow SHALL land each
write through a pull request, wait for the merge in the run, and tag the
merge commit. It SHALL share one queued concurrency group with the
release workflow, so one release cycle runs at a time.

#### Scenario: A nightly waits out a release

- **WHEN** the schedule fires while a release run is in progress
- **THEN** the nightly bump queues behind it and runs when it finishes

#### Scenario: The schedule mints a nightly

- **WHEN** the bump workflow runs on its schedule
- **THEN** it bumps nightly for real, minting the day's tag when work
  landed

#### Scenario: A dispatch names its target

- **WHEN** the bump workflow is dispatched with `stable` as its target
  and the rehearsal flag off
- **THEN** it runs the stable bump for real and lands the write

#### Scenario: A group is a target

- **WHEN** the bump workflow is dispatched with a library group as its
  target
- **THEN** it runs the group bump with the chosen floor
