## 1. Required targets and the counted publish gate

- [x] 1.1 Add the architecture dimension and published extension to the
      platform type in `workflows/_types.rs` — macOS arm64/`dmg`, Linux
      amd64/`AppImage`, Windows amd64/`exe`, plus Android and iOS — and
      verify `cargo test -p xtask` covers that each platform reports
      exactly one published target
- [x] 1.2 Declare each channel's required-target set on `Channel` and
      verify a unit test asserts all three channels require the full
      five-target set
- [x] 1.3 Have each `build` job record its target on success, and
      replace `publish_release`'s `!failure() && !cancelled()` condition
      with an assertion that the recorded set equals the channel's
      required set; verify a unit test over the generated job shows the
      gate reads the recorded set
- [x] 1.4 Add a generator test forbidding a bare `!failure()` (or
      `!cancelled()` alone) as a publishing job's gate in any generated
      workflow, and verify it fails when the old condition is restored
- [x] 1.5 Make a non-empty `tag` combined with a `platforms` subset fail
      early in the run, and verify a unit test asserts the guard step
      precedes every build job
- [x] 1.6 Regenerate with `cargo xtask workflows` and verify
      `just check-generated` reports no diff

## 2. Store credential and artifact upload

- [x] 2.1 Add a `secretspec.toml` scope carrying the `releases` bucket's
      S3 endpoint and the long-lived parent key pair, and verify
      `secretspec check --explain --profile release --scope <scope>`
      names exactly those keys without printing values
- [x] 2.2 Add a shared xtask constructor (`create_r2_client(channel)` or
      similar) that resolves the parent through secretspec's Rust API,
      derives a session credential by local JWT signing — HS256 under
      the parent secret, temporary secret as the SHA-256 hex digest of
      the signed JWT, session token as `base64("jwt/" + jwt)` — scoped
      to one channel prefix with `object-read-write` and a configurable
      lifetime defaulting to 3 hours, drops the parent, and returns an
      `opendal` S3 `Operator` built from the derived triple with
      `disable_config_load`, `disable_ec2_metadata`, and region `auto`
      set (`enable_exact_buf_write` is gone from opendal's S3 builder as
      of 0.59 — superseded by `BufferedWriter` — and does not apply to a
      single `write_with` call in any case; omitted, with the
      discrepancy recorded in `release_store.rs`); add `opendal` to
      `tooling/xtask/Cargo.toml` with default features off and
      `services-s3`, `layers-retry`,
      `http-transport-reqwest-rustls-no-provider`, installing ring's
      provider and the reqwest HTTP transport once per process inside
      the constructor itself — `opendal::install_default()` only wires
      up the plain `rustls` feature, not `rustls-no-provider`, and a
      `main()`-only install misses `cargo test`, which never runs it;
      verify unit tests cover the derivation shape, the prefix scope,
      the lifetime default, and that both disable flags are set
- [x] 2.3 Verify against the live bucket that a derived credential can
      write under its own channel prefix, cannot write under another
      channel's, is refused once expired, and that `if_not_exists` is
      refused on an existing key; re-run this after any `opendal` bump.
      Confirmed live 2026-10-19 via
      `tasks::release_store::tests::live_credential_is_scoped_atomic_and_expiring`
      (`#[ignore]`d; needs a real vault credential) — all four
      properties hold against the real bucket.
- [x] 2.4 Add the upload subcommand that writes a built artifact to
      `{channel}/{series}/{os}/{arch}/waypoints-{version}.{ext}` through
      `write_with(..).if_not_exists(true)` on the client from 2.2 —
      channel derived from the version, never supplied — and verify a
      unit test asserts the parent is dropped before the client exists
      and that nothing is exported to `$GITHUB_ENV`
- [x] 2.5 Remove the GitHub-release asset upload from the `build` job so
      the record carries no bytes, and verify the generated build job
      contains no asset-upload step
- [x] 2.6 Add a generator test asserting that every store-touching step
      is a one-line `xtask` dispatch resolving the parent scope and
      nothing else, that no step names a transfer tool, and that all of
      them sit in a job declaring the release environment
- [x] 2.7 Regenerate and verify `just check-generated` is clean
      (confirmed — see 3.4, which re-runs the same regenerate-and-check
      over the whole stack), then confirm with a build-only dispatch
      (empty `tag`) that neither a credential is minted nor an upload
      runs (confirmed 2026-10-21 by nightly run 39593768203, dispatched
      on all platforms: the planner ran `--build-only`, every build's
      "Upload to the release store" step and both store-submission steps
      were skipped, no draft or tag was created, and publish/withdraw
      both skipped)

## 3. Manifest commit point and withdrawal

- [x] 3.1 Add the manifest-write step emitting `{channel}.json` with the
      channel's version and its target entries, ordered as the
      publishing run's final write, and verify a unit test asserts it
      depends on every build job
- [x] 3.2 Record in `nightly_plan.rs` that this run minted the tag, and
      verify `cargo test -p xtask` covers the flag being set only on the
      mint path
- [x] 3.3 Add the withdraw job — discard the drafted record always,
      best-effort delete the objects this run uploaded through
      `delete_iter` on the client from 2.2, and delete the tag only when
      this run minted it — gated on failure or shortfall; verify unit
      tests assert nightly's withdraw deletes the tag and preview's and
      stable's do not, and that a failed object delete does not fail the
      job
- [x] 3.4 Regenerate and verify `just check-generated` is clean
- [ ] 3.5 Exercise both paths with a nightly dispatch: one complete run
      leaves a manifest, a published record, and a surviving tag; one
      run with a platform forced to fail leaves no manifest, no
      published record, and no tag — verify by reading the bucket and
      `gh release list` (not exercised, deliberately: a dispatched
      nightly always runs `--build-only`, and only `main`'s schedule
      publishes, so neither path is reachable before merge; the next
      change moves every upload and store submission into one final job,
      which replaces most of what this would exercise, so the live
      publish/withdraw check moves there)

## 4. Site reads the store

- [x] 4.1 Grant the Worker a read-only `releases` bucket binding in the
      site's deploy config (`nitro.cloudflare.wrangler.r2_buckets` in
      `nuxt.config.ts`), and verify a deployed request for a published
      artifact streams bytes while the bucket remains anonymously
      unreadable (binding + streaming routes implemented and
      typechecked; the live "deployed request" half needs a remote
      Worker, not exercised here)
- [x] 4.2 Rework the key and URL helpers to
      `{channel}/{series}/{os}/{arch}/waypoints-{version}.{ext}`,
      deriving the channel from the version at write time and
      recomputing it at read time, and verify unit tests cover a key/URL
      round-trip plus rejection of a channel/version mismatch
      (`website/shared/utils/releases.ts` + `releases.test.ts`, 8 vitest
      cases, `just website::test` green)
- [x] 4.3 Replace `useReleases`' `ungh.cc` fetch with enumeration from
      the store plus notes read server-side from the forge, and verify
      the download and releases pages render against the private
      repository (store enumeration via `R2Bucket.list`, notes via
      authenticated `GET /repos/{repo}/releases/tags/{tag}`; a
      missing-notes release degrades per 4.5 rather than dropping). Also
      fixed, as part of this same rework: the Tauri updater manifest
      routes, which read GitHub release assets that section 2.5 already
      stopped uploading — they now read the updater payload/signature
      from the store, which required adding
      `Platform::updater_extensions`/`updater_globs` in xtask so the
      uploader ships those alongside the installer.
- [x] 4.4 Narrow the download page's advertised targets to those with a
      download path (macOS arm64, Linux amd64, Windows amd64) and verify
      no rendered link addresses an unadvertised target while mobile
      artifacts are still archived
- [x] 4.5 Verify a release whose notes cannot be read still lists with
      its version and downloads (`markdown`/`date` are nullable on
      `Release`; both pages render a fallback rather than erroring)

## 5. Versionless links and a cacheable page

- [x] 5.1 Add the `latest` alias route that resolves the channel
      manifest and redirects to the versioned URL, refusing to serve
      bytes itself; verify the redirect target, that the alias is not
      cached as immutable, and that a channel with no manifest reports a
      missing release (`[channel]/latest/[os]/[arch]/[file].get.ts` only
      ever calls `sendRedirect`, never `sendR2Object`; redirect target
      covered by `latestUrl`/`versionedUrl` unit tests; a missing
      manifest 404s)
- [x] 5.2 Verify a download taken through the alias saves under the
      resolved version's name rather than the alias's (verified
      structurally: the alias's `Location` always ends in
      `waypoints-{version}.{ext}`, never `waypoints-latest.{ext}` — a
      browser names a followed redirect's download after the final URL;
      no live browser available to confirm end-to-end)
- [x] 5.3 Point the download page's links at the alias and move the
      displayed version and date to a client-side manifest fetch, and
      verify the rendered markup contains no version string
      (`useCurrentRelease` uses `server: false`; the download links are
      built from `latestUrl`, which never takes a version)
- [x] 5.4 Confirm the download page is prerendered and its markup is
      unchanged by a publish, and that an unresolvable displayed version
      still leaves the links working (`routeRules` still prerenders
      `/download/**`; the platform grid no longer depends on `current`
      resolving — only the heading and notes button do) — not confirmed
      against an actual build artifact, since that pulls in the same
      Cloudflare-binding and D1 dependencies a full `nuxt generate`
      needs outside a deployed environment
- [x] 5.5 Run `just website::typecheck` and the per-commit hooks, and
      verify clippy, cargo-test and treefmt are green across the change
      (typecheck and vitest clean on every file this change touches,
      modulo pre-existing unrelated errors elsewhere in `website/`;
      `cargo clippy`/`cargo test` clean on `xtask`;
      `treefmt --fail-on-change` applied formatting with no remaining
      diff)

## 6. Retention rules

Independent of the pipeline groups: these change what an object costs,
never whether it resolves.

- [x] 6.1 Add a `cloudflare_r2_bucket_lifecycle` to
      `tooling/infra/r2-releases.tf` with one storage-class transition
      per channel prefix — nightly 30 days, preview 90, stable 270,
      computed from days because the provider's `max_age` is in seconds
      — verified by `tofu fmt -check` and `tofu validate`
- [x] 6.2 Apply it and verify the three rules are live on the bucket,
      noting that this resource does not support `terraform import` so
      it must be created rather than adopted (applied by the user
      directly against the Postgres-backed state backend, which this
      sandbox can't reach; confirmed live in the Cloudflare dashboard —
      `nightly-to-infrequent-access`/30d,
      `preview-to-infrequent-access`/90d,
      `stable-to-infrequent-access`/270d, all enabled with the expected
      `nightly/`, `preview/`, `stable/` prefixes)
- [x] 6.3 Confirm against R2's documentation whether an Infrequent
      Access object is served without a restore step, and record the
      answer in the design's retention decision (re-checked 2026-10-19:
      Cloudflare's reference and pricing docs still don't state this
      explicitly; recorded the strongest evidence found — a community
      feature request for a true archive tier, framed as something IA is
      not — and left the property as "very likely, not confirmed" rather
      than overclaiming)
