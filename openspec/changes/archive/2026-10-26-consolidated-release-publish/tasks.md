## 1. Split `xfastlane` into `prepare` and `publish`

- [x] 1.1 Add `xfastlane prepare [flavor] [locale]` that renders the
      store assets and writes the listing copy and release notes for
      both stores (what `publish` does before the lane today), failing
      on an over-long field; verify running it locally produces the same
      `metadata/` and `screenshots/` trees `publish` produced before (it
      calls the same `build` and `metadata` the old `publish` did; a
      local run rendered 9 assets and wrote 8 listing files)
- [x] 1.2 On Linux only, have `prepare` fetch Transporter with
      `curl --fail --proto '=https'` from Apple's URL, unpack it with
      Makeself's `--noexec --target fastlane/.transporter` (no
      `--nocheck`), and print the unpacked build's version; gitignore
      the directory; mark the fetch with a one-line comment naming the
      `toolchain/tool-projection` requirement it is an exception under;
      verify on a Linux machine that a corrupted download fails the
      unpack and an intact one leaves `itms/bin/iTMSTransporter`
      runnable from that directory (fetch and unpack exercised on macOS
      — both are POSIX sh and curl, not Linux-specific: an intact
      download unpacked with Makeself's SHA-256 and MD5 checks passing,
      a one-byte corruption failed on SHA-256 with exit 2; the build
      fetched on 2026-10-21 was 4.3.0.4, up from 4.2.0.16 the same
      morning. Running the x86_64 JRE needs an x86_64 Linux host, so
      `iTMSTransporter` itself first runs on the first publish)
- [x] 1.3 Reduce `xfastlane publish <platform> [flavor]` to running the
      lane, refusing to run when `prepare` has not, and on Linux setting
      `FASTLANE_ITUNES_TRANSPORTER_USE_SHELL_SCRIPT=true` and
      `FASTLANE_ITUNES_TRANSPORTER_PATH` to the prepared tree for `ios`;
      verify `publish` without `prepare` fails with a message naming
      `prepare`, and that a local macOS `prepare` then `publish` still
      submits as before (refusal verified, both with no marker and with
      a marker for another flavor; a local submission was not run, since
      it would be a real store upload — on macOS `publish` runs the same
      lane invocation as before, with no Transporter variables)

- [x] 1.4 Add `xfastlane publish --from <dir>`, passing the one aab or
      ipa in a flat staged directory to the Fastfile as
      `WAYPOINTS_STORE_PACKAGE`; the iOS build stages
      `AppStoreInfo.plist` in the same directory, beside the ipa, where
      fastlane reads it; verify with a stub `fastlane` (Android received
      the staged aab; iOS received the staged ipa with the plist in its
      directory; two ipas under `--from` were refused. Later the lanes'
      build-output globs were dropped: `--from` defaults to `release/`
      and the Fastfile reads only the staged package)

## 2. The iOS export writes its App Store description

- [x] 2.1 Add `generateAppStoreInformation = true` to
      `src-tauri/gen/apple/ExportOptions.plist`; verify a local
      `cargo tauri ios build` (or the next iOS build job) writes
      `AppStoreInfo.plist` beside the ipa (key added; a local build was
      not run, since it needs the distribution signing identity — the
      check is the iOS artifact in 7.2)

## 3. Staging and upload from a directory

- [x] 3.1 Add `cargo xtask release-stage --platform <p> [--tag <t>]`
      that renames the platform's published and updater artifacts out of
      the bundler's nested output into one flat `release/`, each as
      `waypoints-{tag}.{ext}`, requiring exactly one match per expected
      output, taking `v` and the app's version when no tag is given, and
      for iOS also staging `AppStoreInfo.plist` beside the ipa; verify
      unit tests cover every platform's staged names (including Linux's
      AppImage and deb, Android's two installers, macOS's separate
      updater payload, and the iOS plist), a missing or ambiguous export
      failing the stage, and that staging resolves no credential
      (`release_stage` tests; the module never calls `release_store`)
- [x] 3.2 Change `release-upload` to `--from <dir>`, reading the flat
      merged directory, filing each file under
      `{channel}/{series}/{os}/{arch}/` by its extension, and writing
      every file with `if_not_exists` through one `create_r2_client`;
      verify unit tests refuse a file that is not a published artifact
      of the tag (another tag, an unpublished `.deb.sig`, an unrenamed
      bundler name), a nested directory, and an empty directory, before
      any client is built, and skip exactly `AppStoreInfo.plist`
      (`staged_files` runs before `create_r2_client` and is tested on
      its own)
- [x] 3.3 Remove the per-platform glob path from `release-upload` once
      nothing calls it, and verify `cargo test -p xtask` and clippy are
      green (`--from` is now required and `--platform` refused;
      `built_files` stays, as `release-stage`'s source; 154 tests and
      clippy green)

## 4. Build jobs stop publishing

- [x] 4.1 Replace each build job's "Upload to the release store" step
      and its nested bundle upload with `release-stage` plus one upload
      of the flat `release/` as `waypoints-<platform>-<channel>`, on
      every run, build-only included; verify a generator test asserts no
      build job resolves the store scope or runs `release-upload`
      (`no_build_job_publishes`: no build runs `release-upload`,
      `release-manifest`, or `xfastlane`; the stage step carries no
      vault credential and no condition; each build uploads exactly one
      artifact, the flat directory.
      `the_staged_files_are_named_for_the_run_s_tag`: nightly names them
      `v` and the planner's version, the others pass the tag or fall
      back to the app's version)
- [x] 4.2 Remove the fastlane step from the Android and iOS build jobs;
      verify a generator test asserts no build job resolves a `release`
      platform scope for submission (same test; the build step's own
      signing resolution is unchanged)
- [x] 4.3 Keep `record-target` on every build; verify the existing
      completeness tests still pass unchanged

## 5. The publishing job

- [x] 5.1 Add a `publish` job on Linux, in the release environment,
      needing every build and `create-release`, gated on the counted
      completeness and the tag, running its commands in the devenv
      shell, the only place typst (with its fonts), ImageMagick,
      fastlane, and git-cliff all exist; verify a generator test asserts
      the gate counts every required target and is not a bare
      `!failure()` (`publish_counts_every_required_target`; no mise lane
      carries typst or ImageMagick, so the design's devenv paragraph
      records the shell)
- [x] 5.2 Give it, in order: download-and-merge this channel's staged
      artifacts into one flat `release/`, `xfastlane prepare`,
      `release-upload --from release/`, publish the draft, mark
      `submitted=true` as a job output, `xfastlane publish android`,
      `xfastlane publish ios`, `release-manifest`; check out with full
      history and tags, since `prepare` reads the release notes from
      git-cliff; verify a generator test asserts that exact step order,
      that `prepare` resolves no credential, and that no step outside
      `xfastlane` names a fastlane variable
      (`the_publish_steps_run_in_order_of_retractability` asserts the
      eight ids with nothing between them; xtask is compiled before them
      through the compiler cache, whose server stops before the first;
      `no_publish_step_names_a_fastlane_variable`,
      `the_publish_job_checks_out_full_history_and_tags`,
      `the_publish_job_works_from_the_staged_tree`)
- [x] 5.3 Scope each resolving step to its own credential (store on
      upload and manifest, `release`/`android` and `release`/`ios` on
      the submissions, `GITHUB_TOKEN` on the draft publish); verify a
      generator test asserts no step resolves another step's scope
      (`every_publish_step_resolves_only_its_own_scope`, which also
      covers `prepare` and the mark resolving nothing)
- [x] 5.4 Remove the `publish-release` job it replaces; verify
      `release.rs` tests assert the manifest write lives in `publish`
      and depends on every build

## 6. Withdrawal and the point of no return

- [x] 6.1 Gate `withdraw-release` on a tag being present and either a
      shortfall or a failed `publish`, and on
      `needs.publish.outputs.submitted != 'true'`; verify generator
      tests assert a failure past the mark does not withdraw and a
      shortfall still does (asserted on the expression rather than
      evaluated: the shortfall and `failure()` clauses are kept, and
      `submitted != 'true'` is a top-level conjunct neither can
      override; withdraw now also needs `publish`, and gains a checkout
      and the devenv shell, without which its `cargo xtask` could never
      have run)
- [x] 6.2 Keep nightly-only tag deletion and best-effort object deletion
      unchanged; verify the existing withdraw tests pass unchanged

## 7. Regenerate and verify

- [x] 7.1 Regenerate with `cargo xtask workflows` and verify
      `just check-generated` is clean (also `zizmor --offline`: no
      findings)
- [x] 7.2 Dispatch a build-only nightly and verify every build uploads
      one flat artifact of `waypoints-v<version>.<ext>` files named for
      the nightly it would have minted, the iOS one with
      `AppStoreInfo.plist` beside the ipa, `publish` and
      `withdraw-release` are skipped, and nothing reaches the store, the
      app stores, or the forge (run 39826894532, 2026-10-22: every build
      staged under `waypoints-v0.1.0-nightly.2+2026.10.22`, the next
      nightly after the remote's `nightly.1`. Android uploaded apk and
      aab; macOS dmg, app.tar.gz, and its sig; iOS ipa and
      `AppStoreInfo.plist`; Windows exe and sig; Linux AppImage, deb,
      rpm, and a sig for each, so the export writes the plist and the
      bundler signs the deb and rpm. `publish` and `withdraw-release`
      were skipped; no tag or release exists for that version)
- [x] 7.3 After merge, verify the first scheduled nightly publishes end
      to end — staged artifacts in the store, a published record, both
      store submissions (the iOS one through Transporter on Linux, with
      `prepare`'s log naming the Transporter build used), `nightly.json`
      written last, and the tag kept. This is the first point at which a
      publishing run can be exercised: a dispatched nightly is always
      build-only. The withdraw path is covered by the generator tests in
      6.1 until a real failure exercises it (first run 39952522383,
      2026-10-23: all 14 staged files reached the store, the record went
      public, Play accepted the aab, and the tag was kept. On iOS,
      `prepare` unpacked Transporter 4.3.0.4, which authenticated and
      sent the whole ipa, but App Store Connect's commit failed
      server-side (500 UNEXPECTED_ERROR, then 409
      STATE_ERROR.INVALID_STATE) after the point of no return, so the
      run stopped without withdrawing, as designed. The ipa was then
      submitted by hand from macOS from the retained artifact, and
      `release-manifest` run by hand wrote `nightly.json` naming
      nightly.2. Run 40192363459, 2026-10-25, then published
      `v0.1.0-nightly.1+2026.10.25` end to end with nothing done by
      hand: 14 files uploaded, the record published, the point of no
      return marked, Play accepted the aab, TestFlight accepted the ipa
      from Linux through Transporter 4.3.0.4, `release-manifest` wrote
      `nightly.json` last, and the tag was kept)
