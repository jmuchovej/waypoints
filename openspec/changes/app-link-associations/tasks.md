## 1. The link table and pure builders

- [ ] 1.1 Add `website/shared/utils/app-links.ts`. It holds the channel
      map (stable/preview/nightly to host, bundle identifier, package)
      and the link table (`/pair` associated, `/bind` and `/callback`
      reserved), plus `channelForHost`,
      `appleAssociation(host, teamId)`,
      `androidAssociation(host, fingerprints)` and
      `parseFingerprints(raw)`. `parseFingerprints` upper-cases each
      value, keeps only values matching
      `^([0-9A-F]{2}:){31}[0-9A-F]{2}$`, and reports the dropped ones.
      Verify with `app-links.test.ts` under `just website::test`. It
      must cover: each host names only its channel's app; an unknown
      host yields `{"applinks":{"details":[]}}` and `[]`;
      `so.waypoints.dev` and any `.debug` package never appear; reserved
      paths never appear; components are exact paths with no fragment
      constraint; a channel with no valid fingerprints yields no
      statement; one channel's fingerprints never appear on another
      host.
- [ ] 1.2 Add schema-shape tests in `app-links.test.ts`: valibot schemas
      transcribed from Apple's "Supporting associated domains"
      `applinks` format and from Google's Digital Asset Links
      statement-list format, with both documentation URLs cited in the
      test. Verify that every host's output, for empty, single and
      multiple fingerprint configurations, parses under them. Verify
      that a deliberately malformed statement (a missing `relation`, an
      unqualified app ID) fails them.

## 2. Website routes and channel hosts

- [ ] 2.1 Rewrite
      `website/server/routes/.well-known/apple-app-site-association.get.ts`
      and `assetlinks.json.get.ts` as thin handlers over the builders,
      keyed by the request host. Replace
      `runtimeConfig.appAssociation.androidCertFingerprints` in
      `website/nuxt.config.ts` with
      `android: { stable: "", preview: "", nightly: "" }`, and add
      `"/.well-known/**": { prerender: false }` to `routeRules`. Verify
      that `just website::test` and `just website::typecheck` add no new
      errors (compare against main for errors already there). Then,
      against `just website::dev`, verify that `curl -H 'Host: <host>'`
      returns 200 with `application/json` and that host's body for each
      of the three hosts and for `localhost`.
- [ ] 2.2 Answer the reserved paths as 404 ahead of `[...slug].vue` and
      `auth/[...slug].vue`. Add a test that no file under
      `website/app/pages` or `website/content` routes a reserved path.
      Verify that `curl -i` for `/bind` and `/callback` returns 404 on
      each host under the dev server, and that `/pair` and
      `/auth/signin` still render.
- [ ] 2.3 Add a server middleware for `preview.waypoints.so` and
      `nightly.waypoints.so`. It passes associated paths and both
      well-known files through, leaves reserved paths to their 404, and
      gives everything else a 302 to the same path on `waypoints.so`.
      Verify under the dev server with `Host` headers that
      `/download/stable` gets a 302 to the apex, `/pair` gets 200, the
      two well-known files get 200, and `/bind` gets 404. Verify that
      the stable host never redirects.
- [ ] 2.4 Make `website/app/pages/pair.vue` host-aware: its channel
      comes from `channelForHost(location.host)`, the install button
      goes to `https://waypoints.so/download/<channel>`, and the copy
      button copies a link on `window.location.origin`. Verify in the
      dev server under each host that the install target and the copied
      link match the host, and that the no-fragment branch still
      renders.

## 3. App-side declaration

- [ ] 3.1 Replace `[[plugins.deep-link.mobile]]` in
      `src-tauri/Tauri.toml` with one entry per channel host, each
      `scheme = ["https"]` and `path = ["/pair"]`, and update the
      comment above it. Run `just tauri::build android nightly` and
      `just tauri::build ios nightly` once each. Commit
      `AndroidManifest.xml` and `Waypoints_iOS.entitlements` in the
      state the plugin writes: three exact-path `https` filters, and
      `applinks:` for all three hosts. Verify that a following `stable`
      and `preview` build of each platform leaves `jj diff` empty for
      both files.
- [ ] 3.2 Add `confbox` to the website's dev dependencies through the
      pnpm catalog. Add a test in `app-links.test.ts` that parses
      `src-tauri/Tauri.toml` and asserts that the declared host and path
      set equals the channel map's hosts crossed with the associated
      paths, with `https` only. Verify that it passes, and that it fails
      when a path is temporarily associated in the table alone and when
      a host is temporarily removed from `Tauri.toml`.

## 4. A build's own link host

- [ ] 4.1 Change `crates/cartograph/src/sync/setup_code.rs` so emission
      takes a link base. Add a base for each shipped channel plus the
      development scheme form. Classification accepts `/pair#…` on the
      three channel hosts and on `waypoints://`, and nothing else.
      Thread the base through `SyncService` construction. In
      `src-tauri`, pass the base for the stamped `WAYPOINTS_CHANNEL`,
      with development as the fallback. Make the xtask dev server pass
      the development base. Verify with unit tests in `setup_code.rs`
      that each channel emits its own host and development emits the
      scheme, that a preview link classifies as pairing in any build,
      that `https://dev.waypoints.so/pair#…` and
      `https://waypoints.so/pairing#…` classify as unknown, and that the
      existing round-trip and QR tests still pass. Run
      `cargo test -p cartograph`,
      `cargo clippy --workspace --all-targets` and
      `cargo check -p xtask` inside `devenv shell`, and
      `just check-generated` if any `specta` type changed.
- [ ] 4.2 Add a cartograph test, with `toml` from the workspace as a dev
      dependency, that reads `src-tauri/Tauri.toml` from
      `CARGO_MANIFEST_DIR` and asserts that the channel hosts it accepts
      equal the hosts declared there. Verify that it passes, and that it
      fails when a host is temporarily removed from either side.

## 5. Hosting and platform setup (outside the repository)

- [ ] 5.1 Find where the Worker's `waypoints.so` hostname is bound
      (neither `nuxt.config.ts` nor `tooling/infra` declares it), and
      bind `preview.waypoints.so` and `nightly.waypoints.so` to the same
      Worker there. Verify that `dig` resolves both and that each serves
      the Worker's response over valid TLS.
- [ ] 5.2 Add a Cloudflare Access bypass application covering exactly
      `/.well-known/apple-app-site-association` and
      `/.well-known/assetlinks.json` on all three hosts. Verify that an
      unauthenticated `curl -sI` for each file on each host returns 200
      with `content-type: application/json` and no `location`, and that
      an unauthenticated `/` on each host is still gated.
- [ ] 5.3 For each channel, take the upload certificate's SHA-256
      (`keytool -list -v` on the release keystore, or
      `apksigner verify --print-certs` on a built artifact), plus Play's
      app-signing certificate where the package is enrolled. Set
      `NUXT_APP_ASSOCIATION_ANDROID_{STABLE,PREVIEW,NIGHTLY}` on the
      Worker, then remove
      `NUXT_APP_ASSOCIATION_ANDROID_CERT_FINGERPRINTS`. Verify that each
      host's `assetlinks.json` lists exactly its channel's values.
- [ ] 5.4 Enable Associated Domains on the `so.waypoints`,
      `so.waypoints.preview` and `so.waypoints.nightly` App IDs,
      regenerate their App Store profiles, and store each one with
      `tooling/bin/sync-mobileprovision <flavor>`. Verify that
      `security cms -D` on each profile shows
      `com.apple.developer.associated-domains` in its entitlements.

## 6. Association verified end to end

- [ ] 6.1 Verify that
      `https://app-site-association.cdn-apple.com/a/v1/<host>` returns
      each host's Apple file (allow for CDN refresh after 5.2), and that
      `codesign -d --entitlements :-` on each flavor's built `.app`
      lists `applinks:` for all three hosts and a `CFBundleIdentifier`
      matching the channel map.
- [ ] 6.2 Verify per host that Google's
      `https://digitalassetlinks.googleapis.com/v1/statements:list?source.web.site=https://<host>&relation=delegate_permission/common.handle_all_urls`
      returns the channel's statement with no `errorCode`. Also verify
      that `assetlinks:check` with the channel's package and fingerprint
      reports `linked: true`, and with a sibling channel's package
      reports no link.
- [ ] 6.3 On one Android device with stable, preview and nightly release
      builds installed, run
      `adb shell pm verify-app-links --re-verify <package>` and then
      `adb shell pm get-app-links <package>` for each. Verify that each
      package shows `verified` for its own host only, with the other two
      hosts not verified. Verify that
      `adb shell am start -a android.intent.action.VIEW -d 'https://preview.waypoints.so/pair#…'`
      opens preview, that the stable host opens stable, and that
      `/pairing` on any host opens the browser.
- [ ] 6.4 On one iOS device with the three TestFlight builds installed,
      use Settings → Developer → Universal Links → Diagnostics to verify
      that each host's `/pair` link reports the matching app, and that
      `/bind` and `/callback` report no match. On a Mac, use
      `swcutil dl -d <host>` to verify that each host's file downloads
      and parses. Verify that tapping a pairing link from Notes opens
      the channel whose host it names.
- [ ] 6.5 Verify that a pairing code generated on a nightly build
      carries `nightly.waypoints.so`, that one from a development build
      carries `waypoints://pair`, and that the per-commit hooks (clippy,
      cargo-test, treefmt) are green across the change.
