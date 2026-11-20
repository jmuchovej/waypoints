## 1. A release build with the demo territory, reachable by link

- [x] 1.1 Capture `/library`, which renders the demo corpus well enough
      for this change's purpose (confirmed); verified 2026-11-23 that
      release-profile nightly builds on the iPhone 17 Pro simulator and
      a `pixel_10_pro` emulator both land on the same content once the
      territory is placed (determinism scenarios of _A capture is taken
      against the demo territory_). The iOS release build needed
      `llvm-tools` in `rust-toolchain.toml` to link on Xcode 27
- [x] 1.2 Add a `cargo xtask demo-territory <dir> [--bundle <dir>]` that
      writes a returning user's whole app-data directory at `<dir>`
      through `cartograph`'s own runtime — `settings.json` with the
      territory registry, `territories/<id>/waypoints.db` seeded with
      `getting-started` (`xtask` builds `store` with `mock`), and
      `sync/` with a throwaway identity that has no Station — because
      the app's routing gate sends anyone without both a territory and
      an identity to onboarding, so a store alone would never be opened
      onto; `--bundle` names a Bundle directory ingested on top through
      `transload::ingest`; verify the output opens in a release build of
      the same commit with no onboarding, that the release build itself
      still seeds nothing, that two runs produce the same content, and
      that a second Bundle produces a different store through the same
      path with no change to the harness (scenarios _The territory comes
      from the commit_ and _A different Bundle_). Done, with tests for
      the returning user, determinism, the second Bundle and a non-empty
      target; the output opened with no onboarding in release-profile
      nightly builds on both platforms, which seed nothing themselves
- [x] 1.2a Find where each platform's release build keeps its store —
      the app data directory Tauri resolves on iOS and Android — and
      record the path shape in `AGENTS.md`; verified by the files a
      freshly launched build writes:
      `<simctl data container>/Library/Application Support/<bundle>/` on
      iOS, `/data/data/<package>/` on Android
- [x] 1.3 Move the scheme into the flavor configs — `waypoints` for
      stable and development, `waypoints-preview`, `waypoints-nightly` —
      removing `schemes` from the base `Tauri.toml` so no
      flavor-independent scheme is declared; verify each flavor's
      generated config carries only its own scheme, and that installing
      two flavors side by side sends a link to the one it names (both
      scenarios of _The link scheme identifies the flavor_). Done, and
      each flavor restates the whole `[plugins.deep-link]` table because
      configs merge as a JSON merge patch; the pairing classifier now
      accepts every flavor's `<scheme>://pair`. Verified 2026-11-24 that
      development and nightly builds each declare only their own scheme
      on both platforms, and that with both installed on the iPhone 17
      Pro simulator and a `pixel_10_pro` emulator, `waypoints://library`
      reaches only the development build, `waypoints-nightly://library`
      only the nightly one, and `waypoints-preview://library` neither
      (LaunchServices' handler lookup on iOS;
      `cmd package query-activities` and `am start` on Android). iOS
      asks "Open in …?" the first time a link opens an app that is not
      running
- [x] 1.4 Add the same scheme to `[[plugins.deep-link.mobile]]` via its
      `scheme` key, alongside the existing `waypoints.so` host entry
      that carries pairing's App and Universal Links; verified the
      generated `CFBundleURLTypes` entry and the manifest's
      `<data android:scheme>` appear without hand-editing the platform
      projects, and that `xcrun simctl openurl` and
      `adb shell am start -a android.intent.action.VIEW -d` each reach a
      running build. A cached build skips the plugin's build script and
      ships no scheme (tauri-apps/plugins-workspace#3596); `capture`
      refuses such an iOS app
- [x] 1.5 Make the frontend handler dispatch on link kind instead of
      funnelling every URL through `classifySetupCode`, and route a link
      whose path names an application route to that route, forwarding
      path, params, query and hash to the router unchanged; verified on
      the simulator that `/library` and `/marks/<id>` land, an unknown
      path is ignored, and a pairing link prefills onboarding without
      submitting (scenarios of _A deep link names an application route_
      and _A deep link navigates and never acts_)
- [x] 1.5a Add one convention for a page to declare and read
      presentation state from its route's query — `usePose` under
      `src/app/composables/`, documented beside the handler — and give
      `/library` one pose through it, `?sidebar=open|closed`; verified
      on both platforms that a posed link opens the library in that
      state, and on the simulator that an undeclared key is ignored and
      none acts (scenarios of _A deep link may pose the page it names_)
- [x] 1.6 Hold the navigate-never-act rule where a reader will find it —
      beside the handler, and as a test over the pairing path; verify
      the scenario _A link carrying a setup code_ still passes and that
      no route link performs its destination's action. The rule is in
      the handler's doc comment, and `deep-link.client.test.ts` and
      `usePose.test.ts` cover it and pass; they need the Storybook 10
      bump, which put the workspace on one vite so the app's vitest
      `nuxt` project starts at all. The scenario also passed on the
      simulator (1.5)
- [x] 1.7 Name the demo capture after the route it shows, so the link,
      the flow file, the capture filename and `en-US.typ` agree, and key
      the capture path by platform, locale and name — `library`
      throughout; a second capture is a new `flows/<screen>.yaml`, which
      `capture` picks up by glob, and a `capture:` on a screen in the
      locale file (scenario _A second capture is added_)

## 2. Maestro flows

- [x] 2.1 Add `maestro` to `devenv.nix`'s packages so
      `devenv shell -- maestro` works; verified 2026-11-23 against the
      Xcode 27.1 simulator and a physical Pixel (nixpkgs ships 2.11.0)
- [x] 2.2 Write one flow per screen under
      `src-tauri/fastlane/flows/<screen>.yaml`, taking only the app id
      as a parameter (`-e APP_ID=…`) so one file serves every flavor and
      platform, and declaring the screen's own `LINK` (route and pose,
      no scheme) and `READY` (text only that screen over the placed
      territory renders) in its `env`: `extendedWaitUntil` on `READY`,
      `waitForAnimationToEnd`, `takeScreenshot`. The link is opened by
      `capture` (3.1), not by the flow — Maestro's `openLink` raises an
      iOS "Open in …?" sheet whose button cannot be told apart from the
      webview's own "Open" buttons, and a mistap leaves a blank page;
      verify the demo flow passes on the iPhone 17 Pro simulator and on
      a Pixel 10 Pro emulator, that the PNGs are 1206×2622 and
      1280×2856, that the flow names no element inside the webview other
      than the text it waits on, and that an unchanged flow still passes
      after an unrelated markup change (scenarios _Capturing a screen_
      and _The frontend's markup changes_)
- [x] 2.3 Pin the rules a flow must follow in
      `src-tauri/fastlane/AGENTS.md` beside the flows: the link is
      opened by `capture`, never by `openLink`; never settle on
      `waitForAnimationToEnd` alone (it fires on the unpainted webview);
      and `READY` must exclude onboarding ("Welcome to Waypoints" is
      both the getting-started page's title and onboarding's headline);
      verify by running the demo flow against an install with no
      territory placed, which must time out rather than capture

## 3. `xfastlane capture`

- [x] 3.1 Add
      `xfastlane capture <platform> [flavor] [locale] [--package <app|apk>] [--device <id>]`
      to `tooling/bin/xfastlane`: boot the device — the newest-runtime
      iPhone 17 Pro simulator, or an AVD named `pixel_10_pro` on a
      Google APIs (non-Play) image, arm64 on Apple silicon; install the
      package fresh — on Android the given apk (a release one built by
      `xtauri build android` when none is given), on iOS the given
      simulator `.app` or one it builds
      (`xtauri build ios -- --target aarch64-sim --no-sign`, which Tauri
      refuses unless a simulator runtime at least the Xcode SDK's
      version is installed — fail with that instruction rather than
      Tauri's); refuse an iOS app that declares no `CFBundleURLTypes`
      entry for the flavor's scheme (a cached build skips the deep-link
      plugin's build script); run `cargo xtask demo-territory` and place
      its output in the installed app's data directory before first
      launch; for each flow, relaunch the app and wait for the library
      (on iOS a link that launches the app never reaches the frontend; a
      blank webview is repainted by an appearance round trip), open
      `<scheme>://<LINK>` with `simctl openurl` or `adb am start`, run
      `maestro test` with the app id, and collect `takeScreenshot`'s
      output from Maestro's debug directory into
      `src-tauri/fastlane/captures/<platform>/<locale>/<screen>.png` —
      no `<nn>-` prefix, because order is the listing's to decide and a
      reorder should not rename captures; on Android, give the pushed
      files the data directory's SELinux context; verify each platform
      writes the demo capture at the expected name, that the app was
      never launched before placement, that `build` and `prepare`
      neither call nor require it, and that it invokes no Typst.
      Verified 2026-11-23 with `--package` on both platforms, debug and
      release-profile builds alike (1206×2622 and 1280×2856, about 30 s
      and 40–60 s a run), including `capture` booting the AVD itself;
      verified 2026-11-25 that `capture` builds the package itself on
      both platforms through `xtauri build` under the release secrets
      (one 1Password approval per platform), after making `xtauri` work
      under the mbx build cache and devenv's clean room and having
      `capture` rerun the deep-link plugin's build script first. Android
      captured on the first approved run; iOS built, installed and
      placed, then hit an intermittent WebKit crash on the 26.2
      simulator that blanks every retry in a run, and the same release
      app captured on a rerun
- [x] 3.1a Refuse to capture when the territory is absent at launch —
      `capture` checks the placed store exists before launching, and the
      demo screen's capture is rejected if the library it shows is
      empty; verify the scenario _The territory is absent_ fails loudly
      rather than producing an empty screen
- [x] 3.2 Confirm captures fall under the existing ignore rule —
      `**/*.png` already covers them, so this is a check rather than a
      change, and the tracking policy stays open (proposal — Non-goals);
      verify `git check-ignore` reports a written capture ignored
      alongside `metadata/`, `index.html` and `.prepared`
- [x] 3.3 Document capture in `src-tauri/fastlane/AGENTS.md`: that it is
      run by hand and nothing in CI calls it, the flow and deep link
      that open each screen, how the territory is placed and where each
      platform keeps it, that rendering fails rather than proceeding
      when a referenced capture is missing, and that whether captures
      are committed is undecided

## 4. Frames and composition

- [x] 4.0 Export the iPhone 17 Pro and Pixel 10 Pro frames from
      Mockuuups straight-on with a white screen, key the screen out by
      flood fill and un-matte the anti-aliased edge against white, keep
      the originals under `res/exports/`, and leave both ignored with
      `res/.gitkeep` saying what belongs there; recorded in
      `src-tauri/fastlane/AGENTS.md` with the licence sections the
      arrangement rests on (design.md D2)
- [x] 4.1 Add `src-tauri/fastlane/lib/devices.typ` with a record per
      device — image path under `res/`, image size, screen rect, corner
      radius, capture scale — carrying the measured `iphone-17-pro` and
      `pixel-10-pro` values; verify a third device is a record plus a
      keyed export and nothing new is committed (scenario _Adding a
      device_)
- [x] 4.1a Fail the render when a frame image is absent from `res/`,
      naming it and pointing at `res/.gitkeep`; verify a fresh clone
      without the exports fails that way rather than with Typst's
      file-not-found (scenario _A frame is absent_). Typst cannot test
      for a file, so `xfastlane build` and `watch` pass the PNGs present
      under `res/` and `captures/` as `--input files=<json>` and
      `require()` in `lib/screen.typ` panics by name; a bare
      `typst compile` checks nothing
- [x] 4.2 Change `device()` in `lib/screen.typ` to take a capture path
      and a device profile, clipping the capture to the rounded screen
      rect and drawing the frame image over it; the slab survives as
      `slab()` for the screens not yet ported (4.6). Verified with
      stand-in captures from the Maestro spike: the island and the punch
      hole occlude the capture, the capture's aspect is preserved, and
      the frame sits centred on the surface's canvas
- [x] 4.3 Point each surface in `lib/surfaces.typ` at the platform whose
      captures it composes and the device it frames them in; verified
      both mismatch scenarios of _A capture is composed onto the store's
      canvas_ — 1206×2622 onto 1320×2868, and 20:9 onto 9:16
- [x] 4.4 Fail the render when a referenced capture is absent, naming it
      and the command that mints it; verified the scenario _A capture is
      missing_ rather than Typst's own file-not-found
- [x] 4.5 Port the demo screen in `src-tauri/fastlane/en-US.typ` to its
      capture, keeping the headline and supporting line; verify
      `xfastlane build` renders it on both surfaces into
      `metadata/<platform>/`, and that the screen's body holds no drawn
      application UI (_A listing screenshot depicts the shipping
      build_). The ported screen is `local-first` ("Your device, and
      nowhere else"), the one headline the library over a seeded
      territory does not contradict; which screen shows what is the
      content change's to revisit
- [x] 4.6 Leave the three unported screens as drawn mocks and note in
      `AGENTS.md` that they await the content change; no listing ships
      between this change and the first real release, so the mixture is
      interim by construction
- [x] 4.7 Review the rendered `index.html` against both stores'
      requirements; verified the icon keeps its alpha (512×512 RGBA),
      every screenshot and the feature graphic are flattened RGB, and
      the composed demo is 1080×1920 on Play and 1320×2868 on the App
      Store (scenario _Both stores covered_)
