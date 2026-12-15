## Why

Only a nightly carries store build numbers. `release describe` derives
Android's `versionCode` and iOS's `CFBundleVersion` from a nightly's
date and leaves both empty off nightly, so a preview or stable build
falls back to Tauri's defaults. For Android that is major·10⁶ +
minor·10³ + patch, which is 1000 for 0.1.0. For iOS it is the version's
core, `0.1.0`. Every preview of a version, and its stable, therefore
claims the same two numbers. `v0.1.0-pre.1` took 1000 and `0.1.0`.
`v0.1.0-pre.2` was refused by Play ("Version code 1000 has already been
used", run 49153137803) after the point of no return, and the App Store
would have refused it next. No further preview or stable can reach
either store until this changes.

## What Changes

- **Previews and stables derive their build numbers from the version.**
  Android's `versionCode` is major·10⁸ + minor·10⁵ + patch·10² + n.
  iOS's `CFBundleVersion` is n alone. n is the preview's counter for
  `X.Y.Z-pre.N`, and 99 for a stable. So `0.1.0-pre.3` is 100003 and
  `3`, and `0.1.0` is 100099 and `99`. Codes order as the versions they
  number, so a preview's never meets its stable's. Each channel is its
  own store app, so a nightly's date codes never share a number space
  with these.
- **`release describe` fills the build numbers on every channel**, and
  the build stamps them as it already does for nightlies. The generated
  workflows do not change.
- **A bump refuses a version that has no build numbers.** This covers:
  - a preview past `pre.98`;
  - a minor or patch past 999;
  - a major past 19, which keeps the greatest code, 1999999999, under
    Android's ceiling;
  - a preview not counted as `pre.N`.

  The plan fails naming the version, before any ref exists.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `distribution/release-planning`: adds _Previews and stables take their
  build numbers from the version_ and _A bump mints no version without
  build numbers_, beside _A nightly is named by its UTC date_. That
  requirement keeps its date-derived numbers and its _Build numbers come
  from the identifier_ scenario unchanged.

## Impact

- `tooling/xtask/src/releases/version.rs`: `build_numbers` answers for
  every channel. A nightly keeps the date. A preview or stable derives
  from its components and refuses one outside the ranges above.
- `tooling/xtask/src/bin/xtask/tasks/release/describe.rs`: drops the
  nightly-only branch. Its preview test now expects numbers.
- `tooling/xtask/src/planners/release.rs`: `Plan::from_version` derives
  the build numbers before it returns a plan.
- `tooling/xtask/src/workflows/_jobs.rs`: the comment on `build`'s build
  code no longer says it is absent off nightly. No generated workflow
  changes.
- The v0.1.x series takes the fix by cherry-pick before its next
  preview, `0.1.0-pre.3`.

## Non-goals

- No change to a nightly's build numbers or its version grammar.
- No change to the local-build fallbacks in `build.gradle.kts` and
  `xtauri`, which still apply when no build code is injected.
- No recovery of `v0.1.0-pre.2`. Its Android build carries 1000, so it
  stays a GitHub-only prerelease, and the series moves on to `pre.3`.
- No change to the version a build reports or to how the desktop bundles
  are numbered.
