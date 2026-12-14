## 1. Build numbers on every channel

The series' cherry-pick, per design.md D4.

- [x] 1.1 Make `Version::build_numbers` in `releases/version.rs` answer off nightly, per design.md D1:
  - keep the nightly arm as it is;
  - read n as 99 for an empty prerelease, or N for exactly `{PRE}.N` with N from 1 to 98;
  - refuse a major above 19, a minor or patch above 999, and any build metadata, naming the version and the bound;
  - return `(X·10⁸ + Y·10⁵ + Z·10² + n, n)`;
  - extend the doc comment's table with a preview and a stable row.

  Verify: new tests pass for each scenario of _Previews and stables take their build numbers from the version_. These are `0.1.0-pre.3` → `100003`/`3`; `0.1.0` → `100099`/`99`; the five-version ladder climbing `100098`, `100099`, `100101`, `100199`, `200001`; `19.999.999` → `1999999999` under `2100000000`; and the refusals of `0.1.0-pre.99`, `0.1.0-pre`, `0.1.0-rc.1`, `0.1000.0`, `0.1.1000`, `20.0.0`, and `0.1.0+build.5`, each naming the version. `build_numbers_come_from_the_identifier`, `version_codes_increase_with_the_date`, and `an_earlier_grammar_nightly_is_refused` pass unchanged.

- [x] 1.2 Make `release describe` call `build_numbers` on every channel and drop its nightly-only branch, per design.md D2:
  - set `a_preview_tree_keeps_its_declared_version`, which describes a `0.2.0-pre.1` tree, to expect `200001` and `1`;
  - add a test describing the tag `v0.1.0` over a `0.1.0` manifest as `100099` and `99`;
  - drop "empty off nightly" from `Description`'s field docs;
  - drop "absent off nightly" from the build-code comment in `workflows/_jobs.rs`'s `build`.

  Verify: `describe`'s tests pass, `cargo xtask generate workflows --check` reports in sync, and clippy is clean on `xtask` under both `cargo xtask` and `cargo ci-task`.

## 2. A bump refuses an unnumbered version

Stays on `main` only, per design.md D4.

- [x] 2.1 Make `Plan::from_version` in `planners/release.rs` derive the version's build numbers before it builds the plan, carrying the error under context that names the transition (design.md D3). Add a test that `plan_on_series(Transition::Advance, …)` on a series declaring `0.1.0-pre.98` fails naming `0.1.0-pre.99`. Verify: that test and every existing planner test pass under `cargo xtask` and `cargo ci-task`. A failing existing test would mean a fixture mints a version these rules cannot number.

## 3. Validation

- [x] 3.1 (2026-12-13: strict validation passes. `hk check` over the range is green for clippy, nextest (476 passed), treefmt, typos, license, lychee, and the file checks, and clippy and the suites pass under both feature shapes. `just check-generated` fails locally only on the notices' npm section, which the shared pnpm store regenerates differently while CI is clean; workflows report in sync.) Run `openspec validate preview-build-codes --strict` and `prek run`, or every `.config/hk.pkl` step by hand in a jj workspace. Verify: validation passes; clippy, cargo-check, cargo-test, and treefmt are green under both feature shapes; and `cargo xtask generate workflows --check` reports in sync.

## 4. The series and its next preview

- [ ] 4.1 Cherry-pick group 1's commit onto `v0.1.x` by pull request (design.md D4). Verify: it applies without touching `planners/release.rs`, and the series' required checks pass.
- [ ] 4.2 Bump the preview to `0.1.0-pre.3` and read its release run. Verify:
  - the Android build step's `WAYPOINTS_BUILD_CODE` is `100003` and the iOS build step's is `3`;
  - "Submit to the Play Store" and "Submit to the App Store" both succeed;
  - the record job completes.

## Workflow follow-up

- Archive the change once 4.2 holds, syncing _Previews and stables take their build numbers from the version_ and _A bump mints no version without build numbers_ into `distribution/release-planning`.
