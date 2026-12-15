---
paths:
  - distribution/fastlane/*
---

# Agent Guide — `distribution/fastlane/`

Store listing assets. They live under `distribution/` with the rest of
the packaging rather than `docs/`, because they ship the app, not
describe it.

## Layout

| Path                  | Holds                                                  |
| --------------------- | ------------------------------------------------------ |
| `Appfile`, `Fastfile` | the lanes, and the App Store privacy answers           |
| `lib/lib.typ`         | facade; re-exports `lib/` so a locale has one import   |
| `lib/palette.typ`     | colors and font families, all from typewind            |
| `lib/logo.typ`        | the logo painter                                       |
| `lib/parts.typ`       | chips, rows, callouts — every size in `em`             |
| `lib/screen.typ`      | `brand-page`, `slab`, `device`, `screen`               |
| `lib/surfaces.typ`    | the store surfaces, and the screens × surfaces fan-out |
| `lib/devices.typ`     | each frame's image, screen rect, radius and scale      |
| `lib/sheet.typ`       | the `<locale>.html` contact sheet and its CSS          |
| `logo/{md,xs}.svg`    | the bare logo, quadrant ids painted at render time     |
| `res/`                | device frames — fetched from the store, not in history |
| `flows/<screen>.yaml` | one Maestro flow per captured screen                   |
| `captures/`           | `xfastlane capture`'s PNGs — fetched from the store    |
| `<locale>.typ`        | that locale's screens and fixed slots                  |
| `<locale>.toml`       | listing copy, every store in one file                  |
| `metadata/`           | generated — supply's tree, and deliver's `.txt`        |
| `screenshots/`        | generated — deliver's screenshots                      |
| `<locale>.html`       | generated — that locale's review sheet                 |

This _is_ the `fastlane` directory, so supply and deliver resolve their
default paths against it and every path below is written relative to it.

**Nothing renders to a staging directory.** The bundle's output root is
this directory and every `#document(..)` path is a full path under it,
so PNGs land straight where supply and deliver read them — no copy step
that can go stale:

| Asset                | Path                                                  |
| -------------------- | ----------------------------------------------------- |
| Play icon            | `metadata/android/<locale>/images/icon.png`           |
| Play feature graphic | `metadata/android/<locale>/images/featureGraphic.png` |
| Play screenshots     | `…/images/phoneScreenshots/<nn>-<slug>.png`           |
| Play release notes   | `metadata/android/<locale>/changelogs/default.txt`    |
| App Store shots      | `metadata/ios/screenshots/<locale>/<nn>-<slug>.png`   |
| App Store notes      | `metadata/ios/<locale>/release_notes.txt`             |

`icon` and `featureGraphic` are the names supply looks for, as are the
screenshot folder names (`sevenInchScreenshots`, `tenInchScreenshots`
for tablets). deliver takes one flat directory per locale and picks the
device class from the image resolution. Both stores order screenshots by
filename, hence the numeric prefix.

The generated trees are gitignored by path, and `*.png`/`*.html`/`*.pdf`
by extension, so a second locale needs no new ignore rule.

## Screens × surfaces

A **screen** is a claim — slug, headline, sub, body — and is
store-agnostic. A **surface** is one store's output slot: directory,
pixel size, and the share of the page its band and card take.
`phone-assets` renders every screen onto every surface, so adding a
store is a row in `lib/surfaces.typ`, not a second set of screens to
keep in step.

Play's phone is 9:16 and Apple's 6.9-inch is nearer 19.5:9, so a screen
cannot be scaled from one to the other — it has to re-lay out. Two
consequences:

- **Size content in `em`, never `pt`.** `screen` sets a root of 16pt at
  Play's 1080pt width and scales it with the surface; anything in `pt`
  would keep Play's type size on a wider canvas.
- **`band` and `card` are per-surface.** Type grows with width while the
  canvas also grows in height, so proportions that suit 9:16 leave a
  tall surface slack. Those two knobs absorb it — not the type scale.

A card clips silently when its content outgrows it. Measure rather than
guess: render the bodies on an auto-height page at the card's interior
width and read the heights off.

```typst
#import "/distribution/fastlane/lib/lib.typ": *
#import "/distribution/fastlane/en-US.typ": screens
#set page(width: 811.2pt, height: auto, margin: 0pt)  // 84% of 1080, less 2×3em
#let drawn = screens.filter(s => "body" in s)  // a captured screen has no body
#for (i, s) in drawn.enumerate() { s.body; if i < drawn.len() - 1 { pagebreak() } }
```

A screen names either a `body`, drawn into a slab, or a `capture`,
framed in its surface's device. `local-first` is the one captured screen
so far; the other three stay drawn until the change that decides what
each screen shows, and no listing ships before then, so the mixture is
interim.

## Listing copy

One file per locale, not one file per field. `description` is shared by
every store; a store needing its own sets `description` inside its own
table.

**The app name is not in there.** It is `productName` from the shipping
flavor's Tauri config, so preview and nightly list under their own names
— read it the way `src/justfile` reads the identifier:

```bash
yq -p toml '.productName' res/configs/flavors/<flavor>.toml
```

| Key                     | Store     | Limit                       |
| ----------------------- | --------- | --------------------------- |
| `description`           | both      | 4000                        |
| `google-play.short`     | Play      | 80                          |
| `app-store.subtitle`    | App Store | 30                          |
| `app-store.promotional` | App Store | 170                         |
| `app-store.keywords`    | App Store | 100 once joined with commas |

`xfastlane metadata [flavor] [locale]` writes the TOML out into the
layout fastlane reads, and refuses to write anything if a field is over
its limit — naming the field, its length and the cap. The output is
generated and gitignored, so it cannot drift from the TOML:

| Written to                        | Read by   | Default path? |
| --------------------------------- | --------- | ------------- |
| `metadata/android/<locale>/*.txt` | `supply`  | yes           |
| `metadata/<locale>/*.txt`         | `deliver` | yes           |

Those filenames are fixed by fastlane, not chosen here — supply's are
`title`, `short_description`, `full_description`
(`AVAILABLE_METADATA_FIELDS` in `supply/lib/supply.rb`), deliver's are
`name`, `subtitle`, `description`, `keywords`, `promotional_text`.

## Release notes

Every channel gets its own notes, internal testing included — a build
whose notes say nothing teaches its testers nothing. `metadata` renders
them with `git-cliff --latest` through `.config/cliff-store.tera`, a
plain-text template that drops the links, hashes and headings the GitHub
release gets, because both stores strip markup.

| Field                     | Cap  |
| ------------------------- | ---- |
| Play "What's new"         | 500  |
| App Store "What's New"    | 4000 |
| TestFlight "What to Test" | 4000 |

500 is the binding one, so the text is cut on a line boundary and an
ellipsis added rather than severing a bullet. Play reads
`changelogs/<versionCode>.txt` and falls back to `default.txt`, which is
what gets written — no need to know the version code here. The Fastfile
reads `release_notes.txt` for TestFlight's "What to Test".

When a tag carries no changelog-worthy commits the files are **not**
written: their absence is what makes a store keep the previous notes,
whereas an empty file would upload blank ones.

## Rendering

`tooling/bin/xfastlane` owns this, on `PATH` from `.env`:

| Command                              | Does                                      |
| ------------------------------------ | ----------------------------------------- |
| `xfastlane build [locale]`           | renders every store and surface, flattens |
| `xfastlane watch [locale]`           | recompiles on save, no alpha strip        |
| `xfastlane metadata [flavor] [loc]`  | listing copy and release notes            |
| `xfastlane clean`                    | removes everything generated              |
| `xfastlane prepare [flavor] [loc]`   | build + metadata; on Linux, Transporter   |
| `xfastlane publish <platform> [fl.]` | the lane only; refuses without `prepare`  |

A release runs `prepare` once, then `publish` per store. Everything that
can fail without consequence — rendering, copy limits, fetching
Transporter — is in `prepare`, so it fails before the first submission.
`publish` never prepares on its own. It invokes fastlane from
`distribution/`, because fastlane finds its Fastfile by looking for
`./fastlane` in the working directory and `distribution/fastlane` is not
the repository root.

On Linux, `prepare` fetches Apple's current Transporter build into
`.transporter/` (an exception under `toolchain/tool-projection`; never
pin it), and `publish ios` points fastlane at it. TestFlight uploads off
macOS also need the `AppStoreInfo.plist` the iOS export writes beside
the ipa.

`publish` submits the one aab or ipa in a
`release distributables rename` directory (`--from`, default
`release/`), handing it to the Fastfile as `WAYPOINTS_STORE_PACKAGE`;
the lanes never read the build output. To submit a local build, stage it
first: `cargo xtask release distributables rename --platform ios`, then
`xfastlane publish ios <flavor>`. The iOS build stages its plist in the
same flat directory, beside the ipa, where fastlane looks for it.

Inside the devenv shell on macOS, `DEVELOPER_DIR` points at a nix-store
SDK with no `xcodebuild`, so `publish ios` hands fastlane the system's
selected Xcode instead; fastlane takes Transporter from it.

Three things the recipe gets right that a bare `typst compile` does not:

- `--format bundle`. `TYPST_FEATURES=bundle` only unlocks
  `#document(..)`; the output format still has to ask for it.
- `--ppi 72`. A `pt` in the source is then a pixel on disk. The default
  144 silently doubles every dimension, and a 2048×1000 feature graphic
  is rejected.
- Alpha stripping on everything but `app-icon.png`. Both stores reject
  alpha on screenshots and the feature graphic, and both require it on
  the icon.

`TYPST_ROOT` is the repository root, so an absolute path in a `.typ`
reaches `/distribution/fastlane/…` and `/src-tauri/res/…`.

## One array drives everything

Each `<locale>.typ` ends with a single `assets` array — the fixed slots
plus `phone-assets(screens)` — whose entries carry `group`, `path`,
`spec`, an optional `todo`, and the `body`. A `for` loop emits the
documents and `contact-sheet` builds `<locale>.html` from the same
array, so a slot cannot be rendered without appearing on the sheet.

Open `<locale>.html` (`en-US.html` today) to review a build: every asset
linked and previewed on a checkerboard, with its store requirement
beside it. It sits at the output root so its `<img src>` paths resolve
against the same tree the stores read, and is named for its locale so
one locale's sheet never replaces another's.

## Capture

Captured screens are minted by hand; nothing in CI calls it, and whether
the PNGs are ever committed is undecided — `**/*.png` ignores them
meanwhile. They live in the releases bucket under `assets/captures/`,
laid out as `captures/` is, and every release run fetches them with the
frames, so a capture shows whatever was uploaded last. Mint from the
build the next release ships, and send a re-minted capture up over the
old one with `--replace`:

```bash
xfastlane capture ios     [flavor] [locale] [--package Waypoints.app] [--device <udid>]
xfastlane capture android [flavor] [locale] [--package app.apk]       [--device <serial>]
just tauri::upload-assets --replace
```

`--replace` overwrites every key it writes, frames included, so `res/`
should hold only what the store already has; a frame whose geometry
changed takes a new name instead (see "Device frames").

`capture` writes the demo territory (`cargo xtask demo-territory`),
installs a fresh build of the flavor, places the territory in the app's
data directory before the app ever launches, then for each
`flows/<screen>.yaml` opens the screen's link, runs the flow, and keeps
`captures/<platform>/<locale>/<screen>.png`. `xfastlane build` frames
them; a screen whose capture is missing fails the render by name,
pointing at `cargo xtask release assets fetch`.

**The territory is a returning user's app-data directory**, written on
the host by the app's own code: `settings.json` (the territory
registry), `territories/<id>/waypoints.db`, and `sync/` holding a
throwaway identity with no Station. The identity matters as much as the
store — the app's routing gate sends anyone without one to onboarding. A
release build seeds nothing; `xtask` builds `store` with `mock`, which
is where the corpus comes from.

| platform | data directory                                                  | written with     |
| -------- | --------------------------------------------------------------- | ---------------- |
| iOS      | `<simctl data container>/Library/Application Support/<bundle>/` | `cp` on the host |
| Android  | `/data/data/<package>/`                                         | `adb root`, push |

**A flow is one screen.** Its `env` names the screen's `LINK` (route and
pose, no scheme) and `READY` (text only that screen over the placed
territory renders); `capture` passes `APP_ID`. Three rules, each learned
the hard way:

- **`capture` opens the link, not the flow.** Maestro's `openLink`
  raises an "Open in …?" sheet on iOS whose button cannot be told apart
  from the webview's own "Open" buttons; `simctl openurl` and
  `adb am start` raise none. It launches the app first and waits for the
  library: on iOS a link that itself launches the app never reaches the
  frontend.
- **Settle on `READY`, never on `waitForAnimationToEnd` alone.** The
  latter returns on the webview before its first paint and captures a
  white screen.
- **`READY` must exclude onboarding.** "Welcome to Waypoints" is both
  the getting-started page's title and onboarding's headline. The
  library flow waits on the territory's name, which heads the open
  navigation.

**Devices.** iOS: the newest-runtime "iPhone 17 Pro" simulator. Android:
an AVD named `pixel_10_pro` on a Google APIs image — a Play image
refuses `adb root`, and a release apk's data directory is root-only.
`avdmanager` has no Pixel 10 Pro profile; the Pixel 9 Pro's has the same
1280×2856 panel:

```bash
devenv shell -P emulator -- avdmanager create avd -n pixel_10_pro \
  -k "system-images;android-36;google_apis;arm64-v8a" -d pixel_9_pro
```

**Traps.**

- Tauri refuses a simulator build unless an installed runtime's version
  is at least the Xcode SDK's; `capture` checks first and names the
  `xcodebuild -downloadPlatform iOS` to run.
- The iOS webview sometimes stays blank after the app is activated —
  Maestro's `launchApp` reliably, a plain launch now and then — until
  something repaints it, which a static page never does. `capture`
  launches with `simctl` and, if the library does not show, flips the
  simulator's appearance and back to force a repaint. On Android the
  same retry closes system dialogs: a freshly booted emulator can raise
  "System UI isn't responding" over the app.
- Pushed files on Android need the data directory's SELinux context, MLS
  categories included, or the app cannot read them; `restorecon` leaves
  a file whose type is already right, so `capture` uses `chcon`.
- The deep-link plugin writes `CFBundleURLTypes` and the manifest's
  intent filter from its build script, which a cached build skips. An
  app built so cannot be opened by its link. `capture` cleans the plugin
  before building one itself, and refuses a given iOS app that declares
  no scheme, naming the `cargo clean -p tauri-plugin-deep-link` that
  fixes it.
- On the iOS 26.2 simulator, a release build's page sometimes crashes
  WebKit's web-content process in JavaScriptCore
  (`JSRopeString::resolveToBuffer`, SIGBUS) before its first paint, and
  every retry in that run stays blank. A debug build has not done so.
  Rerun `capture`; the iPhone 17 Pro has no device on the 27.x runtimes.
- On Xcode 27, a release iOS build links only if swift-rs finds
  `llvm-objcopy` in the Rust sysroot; `rust-toolchain.toml` carries
  `llvm-tools` for it. Without it every Swift plugin symbol is
  undefined.

## Device frames

`res/` holds the frames the phone screenshots are composed into. None is
in history: `**/*.png` ignores them, and `res/.gitkeep` and
`res/alpha-key.nu` are the only tracked files. They live in the releases
bucket under `assets/frames/`, laid out as `res/` is, where only John's
vault and the `App Release` environment can read them. Every release run
fetches the frames and the captures; to fetch them yourself,
`cargo xtask release assets fetch`.

| Path                                  | Holds                                        |
| ------------------------------------- | -------------------------------------------- |
| `res/<device>.png`                    | a keyed frame, as `lib/devices.typ` names it |
| `res/exports/<device>/<colorway>.png` | an untouched export, one per colorway        |
| `res/exports/backdrop.png`            | the screen fill the exports are rebuilt with |

A fetch takes only the top level, which is exactly what the render
reads. The exports stay in the store so a frame can be rebuilt from any
machine.

**Source.** Mockuuups Studio, straight-on template, one per device. The
exports are licensed, not owned: the commercial license (paid plan)
permits editing them and incorporating them into marketing material,
apps and online platforms with no attribution (§4.2, §4.3), and exports
stay usable after the plan ends (§1.2, §6). It forbids redistributing a
mockup standalone, modified or not (§5, §5.1) — which is what a
committed PNG would be in any tree that could be published, and why the
release's stage refuses anything under `res/`. The device makers' own
rights in their hardware are separate from that license and apply to any
render from any vendor. `https://mockuuups.studio/license/`, last
updated 2025-04-24.

**Export.** Mockuuups fills the screen with opaque black, so export with
`exports/backdrop.png`, a white fill, as the screen and key the white
out afterwards. Keep each export at
`res/exports/<device>/<colorway>.png` and key one into the frame with
`res/alpha-key.nu`:

```bash
cd distribution/fastlane/res
./alpha-key.nu exports/<device>/<colorway>.png --out <device>.png
```

**Adding a device** is an export per colorway, one keyed frame, a record
in `lib/devices.typ` with the numbers the script prints, and then
`just tauri::upload-assets`, which writes the new files and keeps every
object the store already holds.

**A frame's geometry is fixed for its name.** `lib/devices.typ` is in
the tree and the image is not, so every tree a release can still build
from reads the same stored image. A re-export whose size or screen rect
differs takes a new device name and a new record; it never replaces the
image an older record names.

It keys in two passes, because the screen edge is anti-aliased against
white: a flood fill from the screen's center finds the pure-white
interior (never key by color — the bezel highlights are also pure
white), then a white-matte removal on a 3px ring around it turns the
gray edge pixels back into bezel color at partial alpha instead of
leaving a pale halo. Across the boundary alpha should ramp ≈0.97, 0.50,
0.03, 0. The script prints the screen rect and corner radius, which are
what `lib/devices.typ` records. The radius is the largest whose rounded
clip still covers the whole screen; a larger one shows backdrop in a
corner.

| device                | export    | screen rect          | radius | vs. native     |
| --------------------- | --------- | -------------------- | ------ | -------------- |
| `apple-iphone-17-pro` | 1317×2716 | 1202×2619 at 58,49   | 178 px | 1206×2622 — 1× |
| `google-pixel-10-pro` | 2781×5854 | 2519×5615 at 121,120 | 311 px | 1280×2856 — 2× |

Composition layers the capture under the frame: clip the capture to the
rounded screen rect, draw the frame over it, and the island or punch
hole occludes the capture as the hardware does.

## Brand

- **Gradients run SW→NE.** In Typst that is `angle: 315deg` — 0deg is
  W→E and angles wind clockwise, because y points down. Not 45deg.
- **Color comes from typewind**, never a literal hex. `lib.typ` binds
  `ink`/`paper`/`muted`/`edge`/`accent`; the contact sheet emits the
  same bindings as `oklch()` custom properties, so the page cannot drift
  from the PNGs.
- **Ask for emoji by name**, via `emoji-font` from `lib.typ` —
  `text(font: emoji-font)[📕]`. Two color faces are on
  `TYPST_FONT_PATHS` and an unqualified glyph picks one by discovery
  order. Twemoji is the default because it sits on the baseline at the
  surrounding size; Noto Color Emoji is CBDT bitmap and draws oversized
  and high.
- **The logo is painted at render time.** `logo(variant: "md")` is the
  app icons' own painter (`/res/icon/lib.typ`), styling the exported
  SVG's quadrant ids from `/res/palettes/stable.typ`. Do not commit a
  pre-colored copy, and do not read a palette's
  `background-inner`/`background-outer` as a radial: it is a flat fill
  plus an inner-shadow tint.

## What a listing may claim

Store copy is a product claim. Check
`.claude/skills/waypoints-architecture/references/architecture.md` §10
before writing a screen: sync of note content, saved views, formula
fields, full-text search, external importers, and backup/export are
**not implemented** and must not appear.

Both stores also forbid superlatives ("best", "#1"), prices, calls to
action ("download now"), award or ranking badges, and time-bound
promotions. The UI shown has to be the UI that ships.

## How many screenshots

Play takes 2–8 phone screenshots and needs 4 at 1080px or more to be
eligible for promotional placement. Four distinct claims beat eight
restatements — the first two or three are all most people scroll past
anyway.
