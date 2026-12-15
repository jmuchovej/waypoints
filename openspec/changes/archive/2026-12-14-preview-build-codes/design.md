## Context

See proposal.md — Why. Verified 2026-12-13 against `main` at the
`bedrock 0.1.2` release commit (#215).

**Where the numbers come from today.** `Version::build_numbers`
(`releases/version.rs` 303–320) reads a nightly's date through
`nightly_date` and refuses every other version. Two callers use it:

- `release describe` (`bin/xtask/tasks/release/describe.rs` 71–75) calls
  it only when the version is a nightly. Off nightly it returns two
  empty strings, and its test
  `a_preview_tree_keeps_its_declared_version` asserts that.
- The nightly planner (`planners/nightly.rs` 41) calls it on a dated
  nightly.

**How they reach a build.** `describe`'s `version_code` and
`bundle_version` reach the build as `WAYPOINTS_BUILD_CODE`
(`workflows/_jobs.rs` 80–86, 842–846). The generated
`build-distributables.yaml` already sets it on every channel (743 for
iOS, 912 for Android), so an empty value is what reaches a preview
build. Two fallbacks take over:

- Gradle falls back to `tauri.android.versionCode` (`build.gradle.kts`
  43–46).
- `xtauri` passes no `bundle.iOS.bundleVersion` (259–262), and Tauri
  stamps the version's core. pre.1's iOS build log reads
  `WAYPOINTS_BUILD_CODE:` empty and "Updated CFBundleVersion … to
  0.1.0".

**Numbers already spent.** On Play, 1000 went to pre.1, and pre.2 was
refused. In App Store Connect, `0.1.0` is the build number of pre.1
under short version `0.1.0`. Nightlies hold their dates on both stores.

**Who shares a number space.** No two channels do: each is its own store
app on both stores.

- On Android, Gradle's `applicationId` is `so.waypoints` plus the
  flavor's suffix (`build.gradle.kts` 29–34), and the Appfile maps each
  lane to its own package: `so.waypoints.nightly`,
  `so.waypoints.preview`, and `so.waypoints`. pre.1 uploaded to
  `so.waypoints.preview`. The `so.waypoints` that `xtauri` forces onto
  every Android build is Tauri's identifier, which sets Gradle's
  `namespace` and source path, not the package a store sees.
- On iOS, each flavor has its own bundle identifier (`xtauri`'s
  per-flavor provisioning profiles).

So a `versionCode` has to be unique and climb only within one channel's
app. A `CFBundleVersion` has to be unique and climb only within one
channel's short version. pre.2 collided with pre.1 inside the preview
app.

**Where a bump decides a version.** Every app version a bump mints
passes `Plan::from_version` (`planners/release.rs` 287): a cut, an
advance, a promotion, a patch, and a resume. A library-only plan is
built by `Plan::library` and mints no app version. Bumps run `main`'s
planner even when they act on a series. The release run executes
`describe` from the tagged tree, though, so a series needs the
`describe` fix in its own tree.

**What the series has.** On `v0.1.x`, `describe.rs` matches `main`'s,
and `version.rs` around `build_numbers` and its tests matches too. The
series lacks the resume work, which touches neither region.
`planners/release.rs` has diverged (`from_version` is at line 394
there).

## Goals / Non-Goals

**Goals:**

- Every mobile build of a preview or stable carries build numbers no
  earlier build of its store app took, decided from the tag alone, as a
  nightly's are.
- A preview's numbers and its stable's never overlap, though they ship
  as separate apps today, so the scheme holds if previews ever become a
  track of the stable app.
- A version that cannot be numbered is refused before a bump mints it,
  not inside the release run it would start.

**Non-Goals (design-level, beyond the proposal's):**

- No new output from `describe`, and no new workflow input or step. The
  variable is already wired on every channel.
- No change to the order or wording of the nightly refusals that
  `nightly_date` makes.

## Decisions

### D1 (2026-12-13): On Android, three digits each for minor and patch and two for the counter; on iOS, the counter alone

- **Why:**
  - A build number has to be a pure function of the tag, so that a
    rehearsal, a rebuild, and the release all agree, as a nightly's
    already is.
  - Fixed-width fields make the codes order as semver orders the
    versions. A stable's 99 sits above its previews' 1–98 and below the
    next patch's first preview.
  - The room goes where versions grow. A minor or patch past 99 is
    plausible, and a major past 19 is not (John, 2026-12-13). So minor
    and patch take three digits, and the major takes what Android's
    ceiling leaves: `19.999.999` is 1999999999.
  - iOS needs uniqueness and a climb only within one short version,
    which is the version's core, so the counter is enough. TestFlight
    then shows it as `0.1.0 (3)`.
  - Both numbers climb past those pre.1 spent. 100003 is above 1000, and
    Apple compares `3` to `0.1.0` component by component, so 3 is
    above 0.
  - Nightly codes don't constrain the scheme, since nightlies ship as
    their own app on both stores.
- **Shape:** `build_numbers` keeps the nightly arm as it is. Off nightly
  it reads n:
  - the prerelease must be empty (n = 99) or exactly `pre.N` with N from
    1 to 98;
  - the major must be at most 19, and the minor and patch at most 999;
  - there must be no build metadata.

  It then returns `(X·10⁸ + Y·10⁵ + Z·10² + n, n)` as strings. Each
  refusal names the version and the bound it broke.

- **Rejected:**
  - Tauri's major·10⁶ + minor·10³ + patch: it has no room for a counter,
    which is the defect.
  - The run number or a commit count: neither can be derived from the
    tag, so a rerun or a rehearsal would disagree with the release.
  - A date, as nightlies have: two previews of one day would share a
    code, and a date says nothing of a preview's place before its
    stable.
  - The Android integer on iOS too: it works, but reads worse beside a
    short version that already says `0.1.0`, and gains nothing within a
    train.
  - Two digits for minor and patch, with a major up to 2099 (major·10⁶ +
    minor·10⁴ + patch·10² + n): that spends the room on majors the
    project will not reach, and caps minors and patches at 99, which it
    might pass.
- **Gate:** unit tests in `version.rs` for each scenario of _Previews
  and stables take their build numbers from the version_, beside the
  existing nightly tests, which stay unchanged.

### D2 (2026-12-13): One function answers for every channel, and `describe` stops branching

- **Why:** the gap lived in `describe`'s nightly-only branch. With
  `build_numbers` covering every channel, a caller cannot leave a
  channel out again.
- **Shape:**
  - `describe` calls `version.build_numbers()?` unconditionally.
  - `a_preview_tree_keeps_its_declared_version`, which describes a
    `0.2.0-pre.1` tree, expects `200001` and `1`.
  - A new test describes the tag `v0.1.0` as `100099` and `99`.
  - The doc comments on `Description`'s two fields and on `_jobs.rs`'s
    build code drop "empty off nightly" and "absent off nightly".
  - The nightly planner is untouched.
- **Rejected:** a second function for non-nightlies. It would be two
  things to keep in step, and `describe` would still branch.
- **Gate:** `describe`'s tests, and
  `cargo xtask generate workflows --check` in sync, since no generated
  file changes.

### D3 (2026-12-13): `Plan::from_version` derives the numbers before it returns

- **Why:** `describe` runs inside the release run, after the tag exists.
  A refusal there would fail a release that a bump had already minted,
  and send it through the withdrawal. Every app version a bump mints
  passes `from_version`, so one call there refuses before any ref. Dry
  runs plan the same way, so they refuse too.
- **Shape:** `version.build_numbers()` is called first in
  `from_version`, with its error carried up under context naming the
  transition. The numbers are not stored on the plan, because the
  release run derives them again from the tag.
- **Rejected:**
  - Refusing in `advance` alone: that misses a cut, patch, or promotion
    past the minor and patch ranges.
  - Relying on `describe`: it fails after the tag exists.
  - Adding the numbers to the plan's outputs: nothing reads them, and
    the tag stays the single source.
- **Gate:** a planner test where `plan_on_series(Advance, …)` on a
  series declaring `0.1.0-pre.98` fails naming `0.1.0-pre.99`.

### D4 (2026-12-13): Two commits, so the series takes only the first

- **Why:** the series needs `describe` and `build_numbers` in its own
  tree, because its release run executes them from the tag. It does not
  need the planner's refusal, because bumps run `main`'s planner. The
  planner file has also diverged on the series.
- **Shape:**
  - First commit: `version.rs`, `describe.rs`, and the `_jobs.rs`
    comment, which become the series' cherry-pick.
  - Second commit: `planners/release.rs`, which stays on `main` only.
- **Rejected:** one commit cherry-picked whole. It would conflict in
  `planners/release.rs` for code that never runs from the series.
- **Gate:** the cherry-pick applies to `v0.1.x` and passes its required
  checks.

## Risks / Trade-offs

- [The encoding has bounds: `pre.99`, a minor or patch of 1000, a major
  of 20] → Each is refused by name before minting. The counter's two
  digits leave room for 98 previews of a version, and the major's bound
  keeps every code under Android's ceiling.
- [The App Store compares `3` with pre.1's `0.1.0` as dotted integers] →
  3 is above 0, so pre.3's build number climbs. If App Store Connect
  refuses it anyway, the refusal lands at "Submit to the App Store",
  after the Play submission, and pre.4 would need an iOS encoding that
  leads with a component above 0. The pre.3 release run is the check.
- [No release can carry this fix on its own] → The fix lives in
  `tooling/`, which no release group owns, so a preview bump over it
  refuses as bookkeeping (_Bookkeeping alone moves no tag_). A
  `release.yaml` dry run on the series checks the numbers each build
  stamps. The stores see them first with the next counted cherry-pick's
  preview.

## Migration Plan

1. Land both commits on `main` by pull request.
2. Cherry-pick the first commit to `v0.1.x` by pull request.
3. Dry-run `release.yaml` on `v0.1.x`. Its mobile builds stamp `100002`
   and `2` from the series' `0.1.0-pre.2` tree.
4. The next counted cherry-pick lets a preview bump mint `0.1.0-pre.3`.
   Its release submits `100003` to Play and `3` to the App Store.
5. `v0.1.0-pre.2` stays a GitHub-only prerelease.

Rollback is a revert. A reverted tree falls back to Tauri's defaults,
which both stores already refuse for 0.1.0, so a rollback ships nothing
until the change is redone.
