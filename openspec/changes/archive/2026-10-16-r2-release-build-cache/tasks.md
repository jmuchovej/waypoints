## 1. Verify the assumptions the design leans on

- [x] 1.1 Confirm the sccache version `pkgs.sccache` provides honours
      `SCCACHE_IGNORE_SERVER_IO_ERROR`, `SCCACHE_IDLE_TIMEOUT`,
      `SCCACHE_S3_KEY_PREFIX`, and `SCCACHE_REGION=auto` with a custom
      endpoint, and that `--start-server`, `--show-stats`, and
      `--stop-server` behave as design.md D1–D3 and D6 describe (a
      client with no `SCCACHE_*` in its environment uses an
      already-running server); check `--help` and `docs/S3.md` at that
      tag; record any differing name in design.md — _sccache 0.17.0; all
      names exist, but `SCCACHE_IGNORE_SERVER_IO_ERROR` is client-side
      and the server refuses to start on a failed storage check; D2, D3,
      and D5 rewritten accordingly_
- [x] 1.2 Verify the `r2-ci-cache` item in `wp-prod` carries `username`,
      `credential`, and `endpoint` as design.md D8 names them, that the
      `App Release` service account can read it and the `CI` service
      account can still read `botswain`, and that the item's token can
      read and write the `ci-cache` bucket — `rclone lsd` and a `copyto`
      round-trip with the item's values — _the cache scope resolves all
      three fields (3 found, 0 missing) and botswain both of its own;
      the token lists the bucket and, with `--s3-no-check-bucket`,
      writes, reads back, and deletes a probe object; the two service
      accounts' read access is a GitHub-environment fact the first
      dispatches prove_
- [x] 1.3 Confirm cc-rs's wrapper handling in the `cc` version
      `Cargo.lock` pins: `CC="sccache <compiler>"` splits on the leading
      `sccache` token and the linker is unaffected — check the pinned
      version's `lib.rs` for the known-wrapper list; record the version
      in design.md D5 — _cc 1.4.7; recorded_
- [x] 1.4 Confirm `rclone` in the `pkgs.rclone` version accepts the
      connection-string remote in design.md D9 and that `copyto` and
      `lsf` behave as described against the `ci-cache` bucket with the
      `r2-ci-cache` credentials from 1.2; record the version — _rclone
      1.75.1; endpoint via `RCLONE_S3_ENDPOINT`; the bucket-scoped token
      cannot list buckets, which rclone's pre-upload check needs, so
      every store call now passes `--s3-no-check-bucket`; with it
      `copyto`, `lsf`, read-back, and `deletefile` all succeed against
      the bucket (D9)_
- [x] 1.5 Confirm `nix/devenv/android.nix` can reach the sha256 nix
      records for the Gradle `-bin.zip` it fetches (the gradle package's
      `src` hash), and that it is the hash of the same file
      `distributionUrl` names; record the attribute path in design.md
      D12 — _reachable at `gradle.unwrapped.src.outputHash` (SRI, same
      `-bin.zip`), but moot: the wrapper is gitignored and CI runs
      mise's gradle, which `mise.lock` already pins; Lix also lacks
      `convertHash`. D12 rewritten; 4.3 retargeted_
- [x] 1.6 Confirm the pinned secretspec (`.config/mise.toml`) accepts
      `--scope` on both `run` and `export`, and that a scope restricts a
      profile's resolution to the listed names —
      `secretspec check --profile release --scope linux --explain` lists
      only the two Linux secrets — _secretspec 0.20.0; both subcommands
      take `-S/--scope`; the Linux scope lists two secrets against
      seventeen unscoped (checked with `SECRETSPEC_PROVIDER=env`, since
      the vault is not reachable from this machine)_

## 2. Tool projection

- [x] 2.1 Add `sccache` and `rclone` to `waypoints.mise.tools` in
      `devenv.nix` (`pkgs.sccache` / `aqua:mozilla/sccache`,
      `pkgs.rclone` / `aqua:rclone/rclone`), both
      `envs = [ "build-desktop" "build-mobile" ]`; enter the shell and
      verify `.config/mise.build-desktop.toml` and
      `.config/mise.build-mobile.toml` gain both entries and no other
      lane does
- [x] 2.2 Run `just mise-lock` and verify both lanes' lockfiles pin both
      tools for every platform the lockfiles already cover
      (`just mise-lock-check` is green) — _seven platforms each,
      matching gradle's coverage_

## 3. Secret declaration

- [x] 3.1 Add the `ci` profile and the `botswain` and `cache` scopes to
      `secretspec.toml` per design.md D8, moving the two botswain
      declarations out of `automation` and deleting that profile; verify
      `secretspec check --profile ci --scope botswain --explain --reason "verifying the ci profile's botswain scope"`
      lists exactly the two App secrets, `--scope cache` lists exactly
      the three store secrets, and neither lists anything from `release`
      — _four store secrets since the `xcache` lift:
      `RCLONE_S3_ENDPOINT` declares the same vault field a second time
      under rclone's own name (D8, D9)_
- [x] 3.2 With `SECRETSPEC_PROVIDER=op` and a service-account token,
      verify `secretspec check --profile ci --scope cache` and
      `--scope botswain` each resolve (values are not printed), and that
      `secretspec check --profile automation` now fails as an unknown
      profile — _cache: 3 found, 0 missing; botswain: 2 found, 0
      missing; `automation` fails as unknown_
- [x] 3.3 Verify every declared `ci` secret belongs to a scope: `rg` the
      profile's keys against the union of `[scopes.cache]` and
      `[scopes.botswain]` and confirm none is missing — _the unscoped
      `--explain` lists five names; the two scopes list two and three;
      identical sets_

## 4. Gradle dependency verification

- [x] 4.1 Add `just android::verification-metadata` running
      `gradle --write-verification-metadata sha256 <the release build's tasks>`
      in `src-tauri/gen/android` (the wrapper is gitignored; mise's
      gradle is what CI runs); decide and record in design.md D12
      whether the Tauri plugin's Rust build is short-circuited or paid
      for; verify the recipe produces `gradle/verification-metadata.xml`
      with `verify-metadata` true and `verify-signatures` false — _paid
      for, via `cargo tauri android build` under a `gradle` shim (D12
      records why the shortcuts fail); 1021 checksums in 15 minutes
      locally_
- [x] 4.2 Commit the generated `verification-metadata.xml`; verify
      `just tauri::build android nightly` (or the Gradle tasks alone)
      succeeds with verification on, and that editing one checksum in
      the file makes the same build fail naming the artifact —
      _`assembleUniversalRelease bundleUniversalRelease` pass with
      verification on; zeroing the AGP jar's checksum fails
      configuration with "One artifact failed verification:
      gradle-8.13.2.jar"_
- [x] 4.3 Confirm the Gradle distribution is pinned by the tool
      projection rather than a wrapper download:
      `.config/mise.build-mobile.lock` carries a checksummed entry for
      gradle, `gradle-wrapper.properties` names the same version, and no
      `gradlew` is committed under `src-tauri/gen/android`; record in
      design.md D12 if any of the three is false — _gradle 8.14.4 pinned
      on seven platforms with checksums; the wrapper properties name
      8.14.4; no gradlew is tracked_
- [x] 4.4 Add a line to the `devenv-update` pull-request body (in
      `workflows/devenv_update.rs`) saying that a Gradle, Kotlin, or JDK
      move requires `just android::verification-metadata` before the
      Android build passes; verify the regenerated `devenv-update.yaml`
      carries it

## 5. Build recipe: forwarding and C wrapping

- [x] 5.1 Add `RUSTC_WRAPPER` and `SCCACHE_IGNORE_SERVER_IO_ERROR` to
      `FORWARDED` in `tooling/bin/xtauri`, extending the comment above
      it to say the client carries no store configuration and the one
      `SCCACHE_` name is client behaviour; verify with a nu unit call of
      `forwarded` that both cross the scrub, that `AWS_ACCESS_KEY_ID`
      and `SCCACHE_ENDPOINT` set in the ambient environment do not, and
      that existing forwarding is untouched — _revised at 9.2: the cargo
      Xcode runs never saw `RUSTC_WRAPPER`; the forwarded name is
      `CARGO_BUILD_RUSTC_WRAPPER` alone, and the IO-error switch moved
      to `.config/cargo.toml`'s `[env]` (D3, D5)_
- [x] 5.2 In `xtauri`, when `RUSTC_WRAPPER` is set, prefix every
      `CC_<triple>` / `CXX_<triple>` value it selects (iOS's
      `/usr/bin/clang`, Android's NDK clang) with `"<wrapper> "`, set
      `CC="<wrapper> cc"` / `CXX="<wrapper> c++"` for macOS and Linux,
      leave `CARGO_TARGET_*_LINKER` bare, and set nothing for Windows;
      verify by a nu unit call of the per-target environment builder for
      each target that the C compilers carry the prefix, the linker does
      not, and nothing changes when `RUSTC_WRAPPER` is unset — _keys on
      `CARGO_BUILD_RUSTC_WRAPPER` since 9.2; iOS's selection never
      reaches the cargo Xcode runs, where cc-rs's own `RUSTC_WRAPPER`
      fallback wraps the compiler instead (D5)_

## 6. Generator: profiles, scopes, environments

- [x] 6.1 In `_helpers.rs`, reshape per design.md D14:
      `Profile::{Release, Ci}` with `name()` only; a `Scope` enum
      (`Platform(Platform)`, `Cache`, `Botswain`) with `name()`; an
      `Environment` enum (`AppRelease`, `Ci`) with
      `From<Environment> for gh_workflow::Environment`; delete
      `Profile::environment()`; verify `cargo check -p xtask` fails at
      every former caller, then fix each by declaring the environment on
      the job (`jobs::build` → `AppRelease`, `devenv_update` → `Ci`) and
      `cargo nextest run -p xtask` passes — _shaped as
      `Resolution::{Release(Platform), Ci(CiScope)}` rather than a flat
      `Scope`, so the profile–scope pairing is one value and a release
      scope cannot be handed to the ci profile; a unit test checks every
      resolution against the manifest's `[scopes]` and `[profiles]`_
- [x] 6.2 In `_steps.rs`, give `SecretSpec` a `ci(scope: Scope)`
      constructor that sets profile and scope together, make
      `with_scope` take `Scope`, drop its `#[allow(dead_code)]`, and
      ensure `Profile::Ci` cannot be set without a scope (no public path
      yields `--profile ci` with no `--scope`); verify a unit test
      renders `secretspec run --profile ci --scope cache -- <cmd>` and
      `secretspec export --profile ci --scope botswain --format gha`,
      and that the type system rejects an unscoped `ci` (a
      `compile_fail` doctest or an exhaustive-match assertion) —
      _`with_profile`/`with_scope` replaced by one
      `resolving(Resolution)`; unscoped is unrepresentable because
      `Resolution` has no scopeless variant_
- [x] 6.3 Update `devenv_update.rs` to
      `SecretSpec::export().ci(Scope::Botswain)` with its existing
      reason, and declare `Environment::Ci`; verify
      `cargo xtask workflows` changes `devenv-update.yaml` by exactly
      the `--profile ci --scope botswain` flags and the step name, and
      nothing else — _plus the reason text and the 4.4 body line, which
      is the whole diff_

## 7. Generator: cache steps

- [x] 7.1 Add `steps::sccache_start() -> Step<Run>`:
      `SecretSpec::run(...)` of
      `sccache --start-server || echo "::warning::..."` (design.md D3)
      under `.ci(Scope::Cache).with_reason(...)`, id `sccache-start`,
      with `SCCACHE_BUCKET=ci-cache`, `SCCACHE_S3_KEY_PREFIX=sccache/`,
      `SCCACHE_REGION=auto`, `SCCACHE_IDLE_TIMEOUT=0` on its `env`;
      verify by `serde_json` assertion that the rendered step carries
      the provider, the credential, the reason, and those four
      variables, that its command tolerates a failed start, and that no
      `AWS_*` or `SCCACHE_ENDPOINT` appears in its `env`
- [x] 7.2 Add `steps::with_sccache(step: Step<Run>) -> Step<Run>` adding
      exactly `RUSTC_WRAPPER=sccache` and
      `SCCACHE_IGNORE_SERVER_IO_ERROR=1`, and
      `steps::sccache_stats() -> Step<Run>` running
      `sccache --show-stats && sccache --stop-server` with
      `if: always()` and id `sccache-stats` and no credential; verify by
      unit test that `with_sccache` is the only constructor that emits
      `RUSTC_WRAPPER` and adds nothing beyond those two — _since 9.2:
      exactly `CARGO_BUILD_RUSTC_WRAPPER=sccache`; the IO-error switch
      lives in `.config/cargo.toml` (D2, D3)_
- [x] 7.3 Add the `CachedDir` table from design.md D10 and
      `steps::cache_restore(&CachedDir)` /
      `steps::cache_save(&CachedDir)` per D9 (bash `run:` steps through
      `helpers::resolving`, ids `cache-restore-<name>` /
      `cache-save-<name>`, `CACHE_KEY` via `hashFiles`, `CACHE_PATH`,
      each `rclone` call wrapped in
      `secretspec run --profile ci --scope cache -- bash -c '...'` with
      `RCLONE_S3_ENDPOINT="$SCCACHE_ENDPOINT"` set inside the wrapped
      shell (design.md D9), hit/miss step output, save `if:` on the
      restore's output, every failure logged and exit 0); verify unit
      tests cover: key expression per entry; the NDK entry keys on the
      context's version string; save is conditioned on its restore;
      every `rclone` occurrence in the script is inside a wrap; the step
      `env` names no credential — _since 9.2: the path is spliced into
      the command rather than carried as `CACHE_PATH`, which reached
      bash unexpanded and saved nothing; after 9.3's fixes the scripts
      moved out of the YAML into `tooling/bin/xcache`, and each step is
      one `xcache restore|save "<key>" "<path>"` line; the wrap and
      `--s3-no-check-bucket` are asserted on the script's source instead
      (D9)_
- [x] 7.4 Pin the pnpm store with
      `npm_config_store_dir: ${{ runner.temp }}/pnpm-store` on the build
      job's `env`; verify the regenerated build jobs carry it and
      `pnpm store path` inside such a job reports that directory —
      _moved onto the install step: GitHub refuses a dispatch whose
      job-level `env` uses the `runner` context ("Unrecognized
      named-value: 'runner'"); then, after the second rollout run put
      the store under `~/Library/pnpm/store/v11` regardless, replaced by
      `--store-dir` on the command — pnpm 11 ignores the variable; then,
      after the third run's clean-room builds failed on the build's own
      `pnpm install` (a different store, a purge prompt, no TTY), pinned
      by a step writing `storeDir` into pnpm's global `config.yaml`, the
      one place pnpm 11 reads it from (D10)_
- [x] 7.5 Wire `jobs::build` per design.md D10:
      `cache-restore-pnpm-store` before `pnpm-install` and
      `cache-save-pnpm-store` after it; `cache-restore-cargo-registry`
      before the build; on Android, `cache-restore-gradle` and
      `cache-restore-android-ndk` before `install_ndk`; `sccache-start`
      immediately before `with_sccache(steps::build(...))`;
      `sccache-stats` and the remaining saves after it and before
      `upload-artifacts`; switch `setup_mise`'s cache on for build jobs;
      verify `cargo xtask workflows` regenerates the three
      `release-*.yaml` files (and `devenv-update.yaml` per 6.3) and the
      release diffs touch only `build-*` jobs
- [x] 7.6 Extend `environments_follow_the_vault_credential` per
      design.md D7 (every `RUSTC_WRAPPER` step is preceded by a server
      start resolving `--profile ci --scope cache`; every
      `cache-restore-*` / `cache-save-*` step carries the credential and
      resolves that scope in its `run`; such jobs declare an
      environment; no step `env` names `AWS_ACCESS_KEY_ID`,
      `AWS_SECRET_ACCESS_KEY`, or `SCCACHE_ENDPOINT`; `mise-action` with
      `cache: true` is allowed by name in such jobs) and add a test that
      no rendered `secretspec` invocation names `--profile ci` without
      `--scope`; rewrite the doc comment; verify the tests fail if
      `with_sccache` is applied without a preceding `sccache_start`, if
      a cache step is applied to a test job, or if a credential name is
      placed on a step `env`, then pass on the real workflows
- [x] 7.7 Update the comment in `.github/zizmor.yml` to name the
      permitted caches and why (R2-backed, credential held only by the
      processes that contact the store; mise's under GitHub's default
      write rules); run `zizmor .github/workflows` on the regenerated
      files and add `release-nightly.yaml` to the ignore only if the
      audit now flags it, with the reason in the comment — _zizmor
      1.30.1: no findings; nightly stays out of the ignore list_

## 8. Spec, lockstep, and hooks

- [x] 8.1 Confirm the delta at
      `specs/toolchain/secret-provisioning/spec.md` restates the
      published requirement in full and
      `openspec validate r2-release-build-cache --strict` passes
- [x] 8.2 Run `just check-generated` and verify the committed
      `.github/workflows/*.yaml` and `.config/mise.*` files match
      regeneration — _green once the generated files were committed; the
      recipe diffs against the commit, so it reports a dirty tree's own
      regenerated output as stale until then_
- [x] 8.3 Run `prek run` and verify clippy, cargo-check, cargo-test, and
      treefmt are green across the change — _`hk`/`prek` need a `.git`
      the jj workspace lacks, so every step in `.config/hk.pkl` was run
      by hand over the changed set: nix lints, treefmt (0 changes),
      typos, large files, lychee, workspace clippy (only pre-existing
      warnings in cartograph, store, bedrock), and nextest on
      `rdeps(Waypoints) + rdeps(xtask)` (75 passed)_

## 9. Rollout

- [x] 9.1 Dispatch `devenv-update`; verify its `Resolve the ci secrets`
      step succeeds under `--scope botswain` and the run opens or
      refreshes its pull request as before — _run 38956329416
      (2026-10-16, dispatched from the branch after it was rebased onto
      the main that had just merged the week's refresh):
      `Resolve the botswain secrets` resolved
      `--profile ci --scope botswain` under the `CI` environment's
      service account, `Mint a wp-botswain token` minted from what it
      exported, and the run opened #145 against the branch for the
      inputs that had moved since Monday — the workflow behaves as
      before with its new flags_
- [x] 9.2 Dispatch `release-nightly` with `platforms: All`; verify every
      `build-*` job's `sccache-start` resolves and starts the server,
      every `cache-restore-*` reports a miss and every `cache-save-*`
      writes, the build succeeds, and `sccache-stats` shows an `s3`
      cache location and cache writes (non-zero misses, zero errors) for
      Rust on all five platforms and for C/C++ on macOS, Linux, and
      Android, including inside the scrubbed builds — _run 38557371771
      (2026-10-14): the server started and reported `s3, name: ci-cache`
      on all five; Rust and C/C++ misses on macOS, Linux, and Android,
      Rust alone on Windows, zero errors anywhere. Three defects, each
      fixed before the re-run: iOS made zero requests (the cargo Xcode
      runs never saw `RUSTC_WRAPPER` — D5); every save found nothing at
      its path (`CACHE_PATH` reached bash as a literal — D9); Android
      failed Gradle verification on the Linux `aapt2` jar, absent from
      metadata generated on macOS (hand-added from Google Maven's
      `.sha256` sidecar — D12). Cold-run wall-clock against the last
      main nightlies that built: macOS 21m36s vs 18m34s–19m51s, Linux
      21m03s vs 25m50s–26m02s, Windows 32m43s vs 34m31s–36m54s, iOS
      21m48s vs 18m18s–20m52s. Run 38572052951 (the fixes): all five
      green; iOS now 955 requests including 53 C/C++ (cc-rs's own
      wrapper fallback — D5); Android cleared verification;
      cargo-registry, gradle, and NDK saved on macOS, Linux, iOS,
      Android; C/C++ hit 98 % on macOS, Linux, Android. Three more
      defects, fixed before run 3: pnpm 11 ignores
      `npm_config_store_dir` (store under `~/Library/pnpm`, nothing to
      save — now `--store-dir`); GNU tar on Windows reads `D:\a\_temp\…`
      as a remote host (every Windows restore and save failed — the
      archive now goes through a redirection); and the wrapper rename
      re-keyed every Rust entry, since sccache hashes all `CARGO_*` (0
      Rust hits this run; stable from here)_
- [x] 9.3 Dispatch `release-nightly` again against the same commit;
      verify every `cache-restore-*` reports a hit, `sccache-stats`
      shows hits on every dependency compilation for Rust on every
      platform and for C/C++ on the four non-Windows platforms, and the
      build jobs are faster than the first run; note the before/after
      wall-clock per platform in the pull request; investigate and
      record any miss on an unchanged crate before proceeding — _run
      38622367799 (xcache lift): every existing snapshot restored —
      cargo-registry on macOS, Linux, iOS, Android; Gradle and the NDK
      on Android; pnpm-store on Linux from the Android job's save
      minutes earlier — and the first pnpm-store and Windows snapshots
      saved. Rust hits: Linux 777 of 788, Windows 632 of 715, zero
      errors; cargo wall time Linux 14m15s → 11m36s, Windows 35m13s →
      25m01s; build-step time Linux 960s → 881s, Windows 2203s → 1581s.
      macOS, iOS, and Android failed before cargo: the build's own
      `pnpm install` (spawned under `nuxi generate`) saw a store other
      than the install step's `--store-dir`, asked to purge
      `node_modules`, and had no TTY in the clean room; Linux and
      Windows, unscrubbed, carried `CI=true` and silently purged and
      re-fetched instead. Fixed by pinning `storeDir` in pnpm's global
      `config.yaml` (D10). Run 38927159997 (2026-10-16, the pin): all
      five green, every restore hit — pnpm-store and cargo-registry on
      all five, Gradle and the NDK on Android — no purge inside the
      build, zero cache errors, `s3, name: ci-cache` everywhere. Rust
      hits: macOS 700 of 710, Linux 777 of 787, Windows 632 of 715, iOS
      685 of 700, Android 1211 of 1231; C/C++ 53/54, 53/54, 52/53,
      104/106. Build-step seconds, cold (run 38572052951) → warm: macOS
      1375 → 855, Linux 960 → 744, Windows 2203 → 1329, iOS 1102 → 827,
      Android 2302 → 1067; cargo wall time macOS 20m48s → 12m34s, Linux
      14m15s → 9m37s, Windows 35m13s → 20m37s; job totals macOS 25m33s →
      16m37s, Linux 20m08s → 18m37s (a 225 s disk-reclaim step; runner
      noise), Windows 39m31s → 26m48s, iOS 20m42s → 16m14s, Android
      46m06s → 22m26s. The 10 Rust misses per target (15 on iOS, 20
      across Android's two targets) are most likely the workspace
      crates, re-keyed by the commit and date they stamp (`GITHUB_SHA`,
      `WAYPOINTS_BUILD_CODE`) — not verified, the stats count rather
      than name. Windows alone misses 83 of 715 on both warm runs, some
      73 beyond that set, and the stats cannot say which; a Windows-only
      dispatch with `SCCACHE_LOG=sccache=debug` on the build step would
      name them. Recorded as the one open item; everything else here
      holds_
- [x] 9.4 Dispatch `release-preview` with an empty tag and verify its
      builds hit the entries the nightly wrote, directories and
      compilations alike — _run 38937544600 (2026-10-16, attempt 2;
      attempt 1 lost its Linux test job to
      `outpost::liveness stale_subscription_reaped_idle_but_signalling_retained`,
      a poll-until-deadline test that passed on the same commit two
      hours earlier — a timing flake, untouched by this change, re-run
      with `gh run rerun --failed`): all five green, every restore hit,
      and the compiler cache hit exactly the nightly's counts on every
      platform — macOS 700 Rust and 53 C/C++, Linux 777 and 53, Windows
      632, iOS 690 and 52, Android 1211 and 104 — against the same 10
      (Windows 83) misses, zero errors. The channel is not part of any
      key, as designed. Build step: macOS 943 s, Linux 653 s, Windows
      999 s, iOS 858 s, Android 1084 s_
- [x] 9.5 Confirm in the bucket that each directory key exists exactly
      once after 9.2–9.4 and that `sccache/` and `dirs/` are the only
      top-level prefixes — _checked 2026-10-16 after the fourth nightly:
      `dirs/` and `sccache/` are the only prefixes; `dirs/` holds eight
      objects, one per key (the cargo registry and pnpm store for macOS,
      Linux, and Windows; Gradle and the NDK for Android), 2.13 GiB in
      all; `sccache/` holds 8,142 objects, 5.95 GiB. The preview run
      (9.4) derives the same directory keys and can only add compiler
      objects, so the one-per-key property stands_
- [x] 9.6 Compare one platform's wall-clock with the rustc wrapper
      resolved to an absolute path instead of the mise shim (design.md
      Risks); keep the shim unless the gap is material, and record the
      result in design.md — _closed by inspection (2026-10-16): the run
      logs show `mise-action` places the sccache install directory ahead
      of the shims directory on `PATH` on every platform, inside the
      clean room included, so the bare name already resolves to the
      binary and there is no hop to measure; recorded in D4 and the
      Risks entry_
