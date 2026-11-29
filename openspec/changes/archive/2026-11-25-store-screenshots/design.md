## Context

See proposal.md — Why. Every claim about current behaviour names its
file and says what kind of fact it is: _implemented_ (in code),
_decided_ (stated, not yet in code), _researched_ (verified against an
external source on the date given), or _proposed_ (this change).
Re-verified 2026-10-27 against `a227f684`, after `r2-release-publishing`
(archived 2026-10-21), `icongen-xtask` and `transload-pipeline`
(2026-10-23) and `consolidated-release-publish` (2026-10-26) landed;
external research is dated as taken. Narrowed 2026-10-28 to the manual
minting process — see D4. Capture tool settled 2026-11-23 by a spike on
both devices — see D1.

| Fact                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             | Where                                                                                                                                                     | Status                                       |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------- |
| Phone screenshots are hand-drawn. `device()` draws a slab; the locale file fills it with `block-row`, `check-row`, `callout`, and a mocked `Book` Landmark.                                                                                                                                                                                                                                                                                                                                      | `src-tauri/fastlane/lib/screen.typ`, `src-tauri/fastlane/en-US.typ`                                                                                       | implemented                                  |
| A screen is declared once and fanned across surfaces; each surface carries its own canvas and `band`/`card` fractions. Content is sized in `em` against a root `screen` derives from the surface.                                                                                                                                                                                                                                                                                                | `src-tauri/fastlane/lib/surfaces.typ`, `lib/screen.typ`                                                                                                   | implemented                                  |
| `xfastlane build` renders every asset and `metadata` writes the copy; both land under `metadata/<platform>/<locale>/`, which is where supply and deliver read screenshots and text alike. `prepare` runs both; the publish job runs `prepare` under devenv.                                                                                                                                                                                                                                      | `tooling/bin/xfastlane`, `src-tauri/fastlane/metadata/`                                                                                                   | implemented                                  |
| `store/mock` seeds the `getting-started` Bundle through `transload::ingest` when the store opens, idempotent on an anchor Landmark; `development = ["mock"]` turns it on. The books/people corpus under `collections/data/` is gone.                                                                                                                                                                                                                                                             | `crates/store/Cargo.toml`, `crates/store/src/store.rs:54`, `collections/getting_started.rs`                                                               | implemented                                  |
| Neither platform project carries a test harness: `src-tauri/gen/apple/project.yml` declares no UI test target and `src-tauri/gen/android/app/src/` holds `main` and the four flavor sets only. Maestro needs neither — it installs its own driver beside the app — so both stay as they are.                                                                                                                                                                                                     | `src-tauri/gen/apple/project.yml`, `src-tauri/gen/android/app/src/`                                                                                       | implemented — unchanged by D1                |
| Maestro 2.11.0 (nixpkgs, in `devenv.nix` packages) launches a development-flavor simulator build and a debug apk on a Pixel from a YAML flow, writes native-resolution PNGs under `--debug-output <dir>/<flow>/takeScreenshot/`, sees the webview's text on both platforms, and delivers an `openLink` to a scheme the plugin registered. `waitForAnimationToEnd` fires on the unpainted webview; iOS shows an "Open in Waypoints?" sheet on the first custom-scheme open and caches the answer. | spike, `devenv.nix`                                                                                                                                       | demonstrated 2026-11-23                      |
| Tauri refuses `ios build --target aarch64-sim` unless an installed simulator runtime's version string is at least the Xcode simulator SDK's (a string compare in cargo-mobile2's `validate_sdk`); Xcode 27.1 needed the 27.1 runtime downloaded. `--no-sign` skips signing and provisioning; the `.app` lands at `gen/apple/build/arm64-sim/`.                                                                                                                                                   | `cargo-mobile2` `src/apple/target.rs`, `tauri-cli` `mobile/ios/build.rs`                                                                                  | researched 2026-11-23                        |
| `frameit` ships iPhone 17 Pro frames (three colourways) and iPhone 17 / 17 Pro Max; its newest Google Pixel is the **Pixel 5** (2020) and its newest Android frame of any make is the Galaxy S21.                                                                                                                                                                                                                                                                                                | `fastlane/frameit-frames` `latest/files.json`                                                                                                             | researched 2026-10-18                        |
| `frameit`'s frame snapshots are timestamped directories; the two newest decode to 2022-12-09 and 2026-02-25. The 2026 refresh added iPhone 16/17 and no Android.                                                                                                                                                                                                                                                                                                                                 | same                                                                                                                                                      | researched 2026-10-18                        |
| `frameit` also owns titles, background, and padding — the same layout `screen()` already provides.                                                                                                                                                                                                                                                                                                                                                                                               | `docs.fastlane.tools/actions/frameit`                                                                                                                     | researched 2026-10-18                        |
| iPhone 17 Pro is 1206×2622; iPhone 17 Pro Max is 1320×2868, which is the App Store's 6.9-inch slot.                                                                                                                                                                                                                                                                                                                                                                                              | Apple tech specs                                                                                                                                          | researched 2026-10-18                        |
| Pixel 10 Pro is 1280×2856 (20:9). Play's phone canvas here is 1080×1920 (9:16).                                                                                                                                                                                                                                                                                                                                                                                                                  | Google / GSMArena                                                                                                                                         | researched 2026-10-18                        |
| `snapshot` injects a helper into a UI test target and screenshots on each `snapshot("name")`; `screengrab` does the equivalent through Espresso. Both address native accessibility elements, as Maestro does.                                                                                                                                                                                                                                                                                    | fastlane docs                                                                                                                                             | researched 2026-10-18 — superseded by D1     |
| Deep links are live for pairing: `tauri-plugin-deep-link`, `schemes = ["waypoints"]` under `[plugins.deep-link.desktop]`, `register_all()` at startup, and a frontend handler that classifies a URL and routes to `/onboarding`.                                                                                                                                                                                                                                                                 | `src-tauri/Tauri.toml:72`, `src-tauri/src/lib.rs:109,122`, `src/app/plugins/deep-link.client.ts`                                                          | implemented                                  |
| The mobile deep-link config carries `host = "waypoints.so"` and `pathPrefix = ["/pair"]` — app links, not the custom scheme. `waypoints://` is registered for desktop only. A `scheme` entry merged in through `--config` produced `CFBundleURLTypes` and the manifest `<data android:scheme>` with no project edits, and the link reached the running build on both platforms.                                                                                                                  | `src-tauri/Tauri.toml:76`; spike                                                                                                                          | implemented; demonstrated 2026-11-23         |
| The frontend handler funnels every URL through `classifySetupCode` and skips anything `unknown`; pairing is the only kind, not one of several.                                                                                                                                                                                                                                                                                                                                                   | `src/app/plugins/deep-link.client.ts`, `src/app/utils/ipc/sync.ts`                                                                                        | implemented                                  |
| No page reads presentation state from the URL: nothing under `src/app/pages/` reads `route.query`, and the only `query` in `src/app` is the command menu's text filter. A link can reach a page but not pose it.                                                                                                                                                                                                                                                                                 | `src/app/pages/`, `src/app/composables/editor/useCommandMenu.ts`                                                                                          | implemented — D3d adds the convention        |
| `[plugins.deep-link.desktop]` sits in the base config and no flavor config touches `[plugins.deep-link]`, so every flavor registers the same `waypoints://` scheme despite having distinct identifiers.                                                                                                                                                                                                                                                                                          | `src-tauri/Tauri.toml:72`, `src-tauri/res/configs/flavors/*.toml`                                                                                         | implemented — the bug D3a fixes              |
| Flavor configs already override `[plugins.updater]`, so a per-flavor `[plugins.deep-link]` needs no new mechanism.                                                                                                                                                                                                                                                                                                                                                                               | `src-tauri/res/configs/flavors/*.toml`                                                                                                                    | implemented                                  |
| Brand colour is named once per flavor in `src-tauri/res/palettes/<flavor>.typ`; `lib/palette.typ` and `lib/logo.typ` bind to it and to the shared icon renderer, and `brand-palette` forbids any renderer restating a colour. A sourced product render is not one of those colours.                                                                                                                                                                                                              | `src-tauri/res/palettes/`, `src-tauri/res/icon/lib.typ`, `src-tauri/fastlane/lib/{palette,logo}.typ`, `openspec/specs/distribution/brand-palette/spec.md` | implemented — does not reach the frames (D2) |
| Keyed Mockuuups renders of both devices sit in `src-tauri/fastlane/res/`, ignored by `**/*.png`, with the un-keyed exports under `res/exports/` and `res/.gitkeep` as the only tracked file. Screen rects and radii were measured by flood fill; the iPhone export is at native resolution, the Pixel at 2×. The licence permits the use (§1.2, §4.2, §4.3, §6) and forbids redistributing the render standalone (§5, §5.1).                                                                     | `src-tauri/fastlane/res/`, `src-tauri/fastlane/AGENTS.md` §Device frames, `mockuuups.studio/license` (2025-04-24)                                         | implemented; researched 2026-10-28           |
| Routes are `/library` (with `/pinned`, `/recents`), `/marks` and `/marks/[markID]`, `/settings/*`, `/onboarding`.                                                                                                                                                                                                                                                                                                                                                                                | `src/app/pages/`                                                                                                                                          | implemented                                  |
| `[[plugins.deep-link.mobile]]` takes a `scheme` key for custom schemes on both iOS and Android; the plugin generates the `CFBundleURLTypes` entries itself. Only App Links and Universal Links need `host` and a `.well-known`.                                                                                                                                                                                                                                                                  | Tauri v2 deep-link plugin guide                                                                                                                           | researched 2026-10-18                        |
| Runtime scheme registration is Windows and Linux only. macOS is grouped with iOS and Android — config-only — and `register`/`unregister`/`is_registered` return `UnsupportedPlatform` there.                                                                                                                                                                                                                                                                                                     | same, and `tauri-plugin-deep-link` 2.6.2 API docs                                                                                                         | researched 2026-10-18                        |
| Runtime registration persists after the process exits: it writes the executable's absolute path as the OS handler, which is why `unregister` exists and why a moved AppImage invalidates its link.                                                                                                                                                                                                                                                                                               | same                                                                                                                                                      | researched 2026-10-18                        |
| Nothing in the plugin preferentially routes a scheme to a _running_ instance over another installed application. Single-instance forwarding is within one app, not across apps. Cross-app conflict resolution is undocumented.                                                                                                                                                                                                                                                                   | same                                                                                                                                                      | researched 2026-10-18                        |
| The release apk is universal: `rust-toolchain.toml` declares `aarch64-linux-android` and `x86_64-linux-android`, `xtauri build android` passes every declared triple as `--target`, and `release-stage` takes `apk/universal/release`. It installs on an x86_64 emulator as built.                                                                                                                                                                                                               | `rust-toolchain.toml`, `tooling/bin/xtauri` (`build-android`), `tooling/xtask/src/platform.rs`                                                            | implemented                                  |
| The ipa is exported with `method = app-store-connect`: an `iphoneos` arm64 binary, distribution-signed. The simulator loads `iphonesimulator` builds only, and a distribution-signed ipa cannot be sideloaded onto a device.                                                                                                                                                                                                                                                                     | `src-tauri/gen/apple/ExportOptions.plist`; Apple developer documentation                                                                                  | researched 2026-10-23                        |
| The store is one bedrock database at a path under the app's data directory; `collections::getting_started::run` fills it behind `cfg(feature = "mock")` at open. On the simulator the app container is a host directory (`simctl get_app_container`); on a non-Play emulator image `adb root` can write into the app's data directory.                                                                                                                                                           | `crates/store/src/store.rs:32-55`; Apple and Android developer documentation                                                                              | implemented; researched 2026-10-23           |
| Identity and pairing sync; notes do not — `Maneuver` ops are never serialized into Notices, endpoints bind loopback only. A paired fresh device arrives with an empty library.                                                                                                                                                                                                                                                                                                                   | `.claude/skills/waypoints-architecture/references/architecture.md` §"The gap"                                                                             | implemented — the reason D3c defers pairing  |
| `xtask` is where Rust-native work lives — anything that opens a store, reads a config, or talks to an SDK with a Rust API. `tooling/bin/` holds nushell scripts that orchestrate command-line tools (`xfastlane` wraps `fastlane`, `xtauri` wraps `cargo tauri`).                                                                                                                                                                                                                                | `tooling/xtask/`, `tooling/bin/`                                                                                                                          | implemented — places D6's two halves         |

## Decisions

### D1 — Maestro captures; fastlane's harnesses and `frameit` are used for nothing (revised 2026-11-23)

What the capture half has to do is small: boot a device, install a
build, open a link, wait for the screen, write a PNG. Maestro does all
of it from a YAML flow of a few lines, on the iOS Simulator and on an
Android emulator or device alike, through a driver it installs beside
the app — a prebuilt XCTest runner on iOS, its own instrumentation on
Android. The build under test is untouched: no UI test target in
`project.yml`, no `androidTest` source set, no Gradle dependency, no
`Snapfile` or `Screengrabfile`. It is in nixpkgs, Apache-2.0, runs on
the JVM devenv already carries, and is in `devenv.nix`'s packages.

Spiked 2026-11-23 against a development-flavor simulator build (iPhone
17 Pro, iOS 26.2, Xcode 27.1) and a debug apk on a Pixel 9 Pro:
`launchApp` and `takeScreenshot` produce 1206×2622 and 1280×2856 PNGs —
native, status bar included — and `openLink` delivers a custom-scheme
URL that reached the build through `[[plugins.deep-link.mobile]]` alone.
Two things the flow has to do that the obvious four lines do not:

- **Wait on text the screen renders, not on animation.**
  `waitForAnimationToEnd` returns on the still-white webview before
  first paint, and the capture is blank. Maestro sees the webview's text
  through the platform accessibility tree on both platforms, so
  `extendedWaitUntil: visible: <text>` is the settling condition. That
  is one string per screen, not a selector: it is the only thing inside
  the webview a flow may name, and it is used to wait, never to
  navigate.
- **Open the link outside the flow.** Maestro's `openLink` on iOS raises
  an "Open in Waypoints?" sheet, and once the library is on screen its
  button cannot be told apart from the webview's own "Open" buttons — a
  mistap cancels the sheet and leaves a blank page (found 2026-11-23,
  implementing). `xcrun simctl openurl` and `adb shell am start -d`
  raise no sheet, so `capture` opens each screen's link itself, cold,
  and the flow only waits and captures. The flow still owns the screen:
  its `env` names the `LINK` (route and pose) that `capture` opens.

fastlane's `snapshot` and `screengrab` were the earlier plan. Each needs
a test target compiled into the platform project, a per-platform config
file and a harness written in Swift or Kotlin, all to do what the flow
above does — and both address the same accessibility tree Maestro does,
so neither sees more of the webview. They are out, and fastlane keeps
`supply` and `deliver`.

`frameit` stays out. What it is wanted for — a realistic picture of a
running app — is the capture's job, and it cannot do that half anyway:
its newest Pixel frame is the Pixel 5, five generations behind the Pixel
10 Pro this change targets, its Android set is frozen around 2020–21,
and the 2026 refresh that added iPhone 16 and 17 frames added no Android
device. Where it could help, it duplicates a layer we own: `screen()`
already paints the background and sets the headline, to a design — SW→NE
gradient, `em`-scaled type, per-surface `band`/`card` proportions — that
`Framefile.json` cannot express.

So Maestro captures, Typst composes, and fastlane publishes.

### D2 — Frames are sourced renders, kept in the tree and out of history (revised 2026-10-28)

Each screenshot is a composition — headline and supporting line,
background, layout — with a capture of the app embedded in a device
frame. The frame is a Mockuuups Studio render of the real device,
exported straight-on under the commercial licence a paid plan carries,
keyed once so the screen is transparent, and placed under
`src-tauri/fastlane/res/`.

An earlier draft drew the silhouette instead, on the grounds that no
Pixel 10 Pro frame existed to source. That was true of `frameit`'s set
and false in general: Mockuuups has both devices, from one vendor, so
the two listings look like one product — which was the real reason for
drawing both, once a sourced iPhone beside a drawn Pixel was ruled out.

**What the exports are.** Mockuuups fills the screen with opaque black
on export, so each frame is exported with a white screen background and
the white is keyed out by a flood fill from the screen's centre — not a
global colour swap, because the bezel highlights are also pure white.
The recipe is in `src-tauri/fastlane/AGENTS.md`. Measured on the exports
in hand:

| device        | export    | screen rect (w×h at x,y) | corner radius | against native |
| ------------- | --------- | ------------------------ | ------------- | -------------- |
| iPhone 17 Pro | 1317×2716 | 1202×2619 at 58,49       | 222 px        | 1206×2622 — 1× |
| Pixel 10 Pro  | 2781×5854 | 2519×5615 at 121,120     | 338 px        | 1280×2856 — 2× |

So a capture drops into the iPhone frame at native scale and into the
Pixel frame at twice it, and both aspects match the device to three
decimals.

**Why out of history.** The licence permits editing a mockup and
incorporating it into marketing material, apps and online platforms with
no attribution (§4.2, §4.3), and exports outlive the subscription (§1.2,
§6). It prohibits redistributing a mockup standalone, modified or not
(§5, §5.1). A keyed frame PNG committed to a repository that could one
day be published is exactly a standalone copy, so the frames are never
committed: `**/*.png` already ignores them, `res/.gitkeep` says what
belongs there, and whoever renders obtains the exports under their own
plan. Separately, Apple's and Google's rights in their own hardware are
not the vendor's to license and apply to any render from any source;
both stores' practice tolerates device frames, and that question is
noted for legal review rather than settled here.

**What `devices.typ` holds.** Per device: the image path, the screen
rect, the corner radius and the capture scale. No drawn geometry and no
colour — `brand-palette` is not engaged, because a product render is not
one of our colours. Composition layers the capture under the frame: clip
the capture to the rounded screen rect, then draw the frame over it, so
the Dynamic Island and the punch hole occlude the capture the way the
hardware does. Simulator screenshots include the pixels behind the
island, so the status bar shows either side of it as on a real phone.

### D3 — A link names a route, not a scene

A capture must show the same thing every run, which means a configured
territory and no real user data. Nearly all of that already exists:
`store/mock` seeds the `getting-started` Bundle through `transload`, the
same ingest an import takes. How that corpus reaches a release build is
D3c; this decision is about reaching a particular screen once it has.

Getting to a _particular_ screen needs something more. The harness must
not navigate there: Maestro, like XCUITest and Espresso, addresses
native accessibility elements, so a Tauri app's UI reaches it only as a
flattened, unstable projection of the DOM, and a screenshot harness that
breaks on unrelated markup changes is worse than no harness. (That
projection is good enough to _wait_ on — a string the screen renders —
which is all D1 lets a flow use it for.) The app has to be told where to
go, and it already has a mechanism for being told things from outside:
`tauri-plugin-deep-link`, a registered scheme, and a frontend handler
that classifies a URL and routes on it.

**The link's path is the app's route.** `waypoints://library`,
`waypoints://marks/<id>`, `waypoints://settings/sync` — the routes under
`src/app/pages/` as they already exist, not a parallel vocabulary of
capture scenes. There is nothing to register and nothing to keep in
step: a route that exists is linkable, and the capture harness is one
caller among whatever else wants to link into the app.

This is what makes the feature worth more than the screenshots. A scene
registry would have been scaffolding that only the harness used; routes
are the app's own surface.

Two things nothing else currently exercises:

**The custom scheme on mobile is unproven.**
`[plugins.deep-link.desktop]` registers `schemes = ["waypoints"]`, and
`register_all()` in `src-tauri/src/lib.rs` registers at runtime — both
desktop paths. The mobile side, `[[plugins.deep-link.mobile]]`, carries
`host = "waypoints.so"` and `pathPrefix = ["/pair"]`: universal and app
links, not the custom scheme. So a scheme link on a phone is untested,
and making capture depend on it tests it on every capture run. The
plugin's `scheme` key should be enough — it generates `CFBundleURLTypes`
on iOS and the intent filter on Android — but that is a researched
claim, not yet a demonstrated one.

**A second link kind forces the dispatch to become one.**
`src/app/plugins/deep-link.client.ts` funnels every incoming URL through
`classifySetupCode` and `continue`s on `unknown`; pairing is not one
kind among several, it is the only path. A route link would be dropped
on the floor today. Making it work means the handler dispatches on kind
first, which is the additive property worth having.

The cost is that this change touches the pairing path. The constraint
that keeps it safe is D3b.

### D3a — The scheme is flavor-scoped

`[plugins.deep-link.desktop]` lives in the base `Tauri.toml`, so every
flavor registers `waypoints://`. With stable, preview and nightly
installed side by side — which is the whole point of their separate
identifiers — which app receives a `waypoints://pair` link is left to
the operating system. That is a latent bug today, not a new one; it
simply has not bitten because only one flavor is usually installed.

So the scheme carries the flavor: `waypoints`, `waypoints-preview`,
`waypoints-nightly`. The flavor configs under
`src-tauri/res/configs/flavors/` already override `[plugins.updater]`
for exactly this kind of per-channel difference, so the scheme moves
beside it and the base config stops declaring one.

For capture this matters immediately: the harness drives whichever
flavor it built, and an ambiguous scheme would make "did the right app
open" unanswerable.

**Development takes the stable scheme**, because the alternative is not
available. The appealing option — development claims all three and wins
only while it is running, yielding to whatever is installed when it is
not — is not something the platforms offer:

- Scheme registration is **persistent, not process-scoped**. It writes
  the executable's absolute path as the handler; that is why
  `unregister` exists and why a moved AppImage invalidates its own link.
  A development build that registered on launch would still own the
  scheme after it exited.
- **macOS cannot register at runtime at all.** It is grouped with iOS
  and Android as config-only, and `register` returns
  `UnsupportedPlatform` there. So even a
  register-on-start/unregister-on-exit approximation would work on
  Windows and Linux only, and would leave the scheme hijacked after any
  crash that skipped the unregister.
- **Nothing prefers a running instance across applications.**
  Single-instance forwarding routes a link into the running instance of
  _the same_ app; it does not arbitrate between apps.

So development registers `waypoints`, the same as stable. On a machine
with both installed the ambiguity returns, but that machine belongs to
whoever built the development copy, and it is the situation that exists
today.

`src-tauri/src/lib.rs` calls `register_all()` only on Windows and Linux,
where runtime registration exists; elsewhere the scheme comes from the
bundle alone.

**Pairing links follow the scheme.** The setup-code classifier in
`crates/cartograph/src/sync/setup_code.rs` accepted only
`waypoints://pair`, so a nightly receiving `waypoints-nightly://pair#…`
would have dropped it; it now accepts each flavor's head. The website's
"Open in Waypoints" button still emits `waypoints://`, which reaches
stable — it cannot know which flavor a visitor runs.

### D3b — A link navigates; it never acts

A deep link may route the app somewhere. It may not perform the thing
that route would do.

This generalises a rule the pairing path already follows — a setup code
arrives prefilled in the onboarding input and is never auto-submitted,
because "adopting an identity is not something a URL should do on its
own". Stating it once covers every kind added later, and it is what
makes route links safe in a release build: `waypoints://library` opening
the library is navigation, and navigation is not a capability worth
gating.

Which is why there is no capture-only gate on these links. An earlier
draft proposed one, on the reasoning that a link into fixture content is
a capability; that reasoning dissolves once the link names a route
rather than a scene, because the fixture content is a returning user's
data and the route is one the user can already reach.

### D3d — Presentation state is URL-addressable; this change lands the convention and one pose (2026-10-28)

A route says which page. It does not say what the page shows of itself —
which Mark is selected, which panel is open, which tab — and that is
what a listing screenshot almost always needs. Today none of it is in
the URL: nothing under `src/app/pages/` reads `route.query`, and the
only `query` in `src/app` is the command menu's text filter. A link can
reach a page but cannot pose it.

Choosing poses is content work and belongs to the next change. Being
able to express one is mechanism, and it is this change's for the same
reason route links are: it is the app's own surface, not harness
scaffolding, and anything else that wants to open the app in a state
gets it for free. Two parts:

- **The handler forwards the whole URL.** Path, params, query and hash
  go to the router unchanged. The handler classifies the kind and
  otherwise does not interpret a route link.
- **One convention for reading presentation state from the route**, so
  every page poses the same way: a page declares the query keys it
  honours and reads them through one composable; undeclared keys are
  ignored; nothing is ever written back. The convention is documented
  beside the handler. Its name and shape are implementation.

Proven once. The demo screen, `/library`, carries one pose — chosen
during implementation as whatever the library can show that the bare
route cannot — and the demo capture is taken through it. The catalogue
of which pages honour which keys rides with the content change, page by
page, because a key no screen uses is scaffolding.

D3b bounds it: a pose is presentation. Selecting a Mark or opening a
panel is navigation; creating, editing or deleting anything is not a
pose, and no key may do it.

**As built** (2026-11-23). The composable is `usePose(keys)`: a page
passes the keys it honours with their accepted values and gets back a
computed record of the ones the query sets. Unaccepted values and
repeated keys are ignored as undeclared ones are. The library's pose is
`?sidebar=open|closed`: on a phone `sidebar-open` drives the navigation
menu, so `open` shows what the bare route cannot.

A link that _launches_ the app needed three fixes, found on the devices.
The root and `/library` redirected by `navigateTo` from their pages'
setup, which overtook the handler's navigation; they are now route-level
redirects (`definePageMeta`), resolved inside the initial navigation,
and `/library`'s carries query and hash. The handler now waits for the
first render (`app:suspense:resolve`), not only `router.isReady()`,
which resolves while the first page is still suspended and lets that
page overwrite the link's navigation. And `USidebar` closes itself when
it first measures a phone-width viewport, so the library applies its
pose once mounted. Onboarding, for the same timing reason, now watches
for a pending setup code rather than reading it once on mount.

With those, a link that launches the app lands on Android. On iOS it
still does not: the launch URL never reaches the frontend, which is
below this change, in how Tauri's iOS runtime delivers a URL that
launches the app. `capture` therefore launches the app before opening
each link, and a pairing link that launches the app on iOS is lost the
same way — worth its own issue.

### D3c — The demo territory is placed on the device; the app is not built differently (2026-10-23)

The corpus has to reach a release build, and a release build seeds
nothing: `collections::getting_started::run` sits behind `store/mock`,
which only `development` enables. Three ways in were weighed.

- **Build a seeded copy.** A second build with `mock` on — the earlier
  draft. Rejected: the screenshot would depict a binary nobody installs,
  and on Android that is gratuitous, because the release apk installs on
  the emulator as it is.
- **Pair to a Station holding the demo territory.** The release build
  onboards as a returning user does: pairing link, confirm, library
  fills. It would exercise onboarding on mobile the way route links
  exercise the scheme. Deferred, not rejected: notes do not sync yet —
  identity and pairing do, `Maneuver` ops never become Notices — so a
  paired build arrives with an empty library, which the spec refuses to
  capture. It would also need a hosted Station, and would put a demo
  identity's recovery phrase wherever capture runs, since the pairing
  payload carries it.
- **Place the territory on disk before first launch.** The store is a
  bedrock database at one path under the app's data directory
  (`crates/store/src/store.rs:32`). `cargo xtask demo-territory` opens
  such a store on the host with `mock` on and ingests a Bundle through
  the path the seeder already uses — `getting-started` by default, any
  Bundle by argument, so a corpus written for the listing is a later
  input rather than a later mechanism; the harness installs the release
  build, copies the result into the app's container — a host-visible
  directory on the simulator, `adb root` on a non-Play emulator image —
  and only then launches. The app finds a returning user's data and
  opens onto it. Nothing is compiled differently, nothing crosses a
  network, no secret is held, and the content is there on first paint.

The third is the mechanism. The seeder is the same code either way; what
moves is where it runs — host rather than app — and the schema is the
commit's own because the same crates produce and open it. The harness
never authors content: copying files is placement, which is why the spec
says the territory is _brought to_ the build rather than _comes from_
it. When content sync lands, the second option replaces this one and the
requirement holds as written — still the demo territory, still brought
to a release build, by then through the front door.

**A store alone is not a returning user** (found 2026-11-23,
implementing). The app's routing gate,
`src/app/middleware/01.territory.global.ts`, sends anyone to onboarding
unless the territory registry is non-empty _and_ a sync identity exists.
Both are plain files beside the store under the app's data directory —
`settings.json` (`tauri-plugin-store`'s registry) and
`sync/mnemonic.txt` with `sync.json` — so `demo-territory` writes the
whole directory through `cartograph`'s own runtime: it mints an identity
the way onboarding does, creates the territory the way the territory
picker does, and seeds it. The identity is throwaway: minted per run,
never given a Station, so it reaches nothing and the recovery-phrase
concern that defers pairing above does not arise. Placement is then a
copy of that directory into the app's, which is still placement, not
onboarding.

**What gets installed.** On Android, the release apk itself: it is
universal (`aarch64-linux-android` and `x86_64-linux-android` are both
declared targets and `xtauri build android` passes every one), so the
same bytes Play would receive install on an x86_64 emulator. On iOS, a
simulator build of the same commit and flavor, because nothing we
control can run the ipa: it is `iphoneos` arm64 and distribution-signed,
the simulator loads `iphonesimulator` builds only, and an App
Store–signed ipa cannot be sideloaded onto a device either. Same flavor,
same configuration, same commit — only the SDK differs, and that is the
one place "a build of the commit" is weaker than "the build".

### D4 — Minting is manual; the pipeline is not touched (revised 2026-10-28)

Earlier drafts put capture in the release pipeline — a job beside each
build, an artifact handoff, the listing kept in the release store,
nightly as the canary. All of that is withdrawn from this change. What
remains is the minting process itself, run by hand:
`xfastlane capture <platform>` on a developer's machine, producing
captures the existing `xfastlane build` composes into
`metadata/<platform>/`.

Two reasons, both about not deciding things this change cannot yet know.

**Automating it needs a tracking policy first, and that policy is
open.** Whether captures are committed turns on how often they should
change, and that differs by channel: nightly churns daily, so committing
its captures inflates the repository for nothing; preview and stable
change rarely, so committing theirs is plausible and keeps the listing
reproducible from a checkout; or captures are minted when a release
group is cut and refreshed with the group, so the listing tracks the
cadence of what users see rather than the cadence of builds. Each of
those gives the pipeline a different job — regenerate, read from the
tree, or read from wherever a group's captures are kept — and the
pipeline cannot be designed before one is chosen. That choice belongs to
a change of its own; this one keeps captures as generated output under
the existing `**/*.png` rule and says nothing about their future.

**The cost is unknown until the process has been run.** Simulator and
emulator minutes, how long a territory takes to place, how often the
harness flakes — none of it has been measured, and a pipeline designed
around guesses is redesigned once. Running it by hand for a while is the
measurement.

What the pipeline does meanwhile is unchanged: `publish` runs `prepare`,
which renders from whatever captures are in the tree — today none, which
is why the demo screen is the only one ported (task 5.6) and why no
listing ships between this change and the first real release. A
referenced capture that is missing still fails the render by name (task
5.4), so a listing with a hole in it cannot be rendered by accident, in
CI or anywhere else.

### D5 — The capture's canvas is never the store's canvas

Neither device's native capture matches its upload slot:

|               | capture          | store slot           |
| ------------- | ---------------- | -------------------- |
| iPhone 17 Pro | 1206×2622        | 1320×2868 (6.9-inch) |
| Pixel 10 Pro  | 1280×2856 (20:9) | 1080×1920 (9:16)     |

A raw capture is therefore never uploadable, and compositing is required
however the frames are done — which is the pipeline's existing shape,
not a new cost. The capture goes inside the frame, the frame onto the
surface's canvas.

The mismatch between the iPhone 17 Pro and the 6.9-inch slot it is
composed onto carries no fidelity cost: the canvas is ours, and inside
it the capture sits in its own device's frame at native scale (iPhone)
or half scale (Pixel), never stretched to the slot. Both devices were
chosen as the current flagships, which is what a listing should look
like it was taken on.

### D6 — `capture` is a nushell subcommand of `xfastlane`; `demo-territory` is an xtask

`xfastlane build` renders; `xfastlane capture <platform>` boots a
device, installs the build, places the demo territory, runs the screen's
flow and writes captures. Keeping them apart is what lets `build` stay
runnable anywhere while `capture` is allowed to need a simulator, an
emulator, and minutes.

Where each half lives follows the split the tooling already has. Capture
is orchestration of command-line tools — `simctl`, `adb`, `emulator`,
`maestro` — none of which has a Rust API worth wrapping, and `xfastlane`
already is the nushell script that wraps `fastlane`; a `capture`
subcommand beside `build`, `metadata` and `prepare` is the obvious home.
Producing the territory is the opposite case: it opens a store through
`crates/store` with `mock` on, which is Rust-native and belongs in
`xtask`, so `capture` calls `cargo xtask demo-territory` the way other
scripts call `xtask` for anything that touches the crates.

The flows themselves live beside the Typst, under
`src-tauri/fastlane/flows/`, one per screen and parameterised by app id
and link, so `capture` hands a flow the flavor it installed and the
scheme that flavor registers rather than the flow knowing either.
Maestro writes the screenshot under its debug directory, not the working
directory; `capture` collects it from there into
`captures/<platform>/<locale>/`.

On Android `capture` takes the release apk it should install
(`--package`), building one with `xtauri build android` when none is
given; on iOS it builds the simulator variant itself, since no artifact
can supply one — and Tauri will refuse that build unless a simulator
runtime at least the Xcode SDK's version is installed, which `capture`
should say in those words. The territory is copied in before the first
launch — `capture` fails rather than launching if the store it placed is
not where the app will look.

## Open questions

None outstanding for this change. Closed along the way:

- **Whether the custom scheme reaches a Tauri mobile build through
  config alone.** It does, demonstrated 2026-11-23: a `scheme` entry
  under `[[plugins.deep-link.mobile]]` merged in through `--config`
  produced the `CFBundleURLTypes` entry and the manifest intent filter,
  and an opened link reached the running build on both platforms. Task
  1.4 makes it the flavor's own.
- **Which tool captures.** Maestro, after the same spike — see D1.
  fastlane's `snapshot` and `screengrab` would each have needed a
  harness compiled into the platform project for what a few lines of
  flow do.
- **Which route the demo capture shows.** `/library`.
- **The development flavor's scheme.** `waypoints`, the same as stable —
  see D3a for why the running-instance alternative is unavailable.
- **Whether capture runs in the pipeline, and where its output lives.**
  Not here — see D4. The tracking policy is a change of its own, and
  pipeline integration follows it.
- **Drawn or sourced frames.** Sourced, from one vendor for both
  devices, kept out of history by the licence's own terms — see D2. The
  device makers' rights in their hardware are flagged for legal review
  and are not resolved by this change.
