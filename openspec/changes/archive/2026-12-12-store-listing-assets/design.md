## Context

See proposal.md, Why. Everything below was read from the tree at
`a5f5e5430`, from John's default checkout, and from the GitHub API on
2026-12-09.

**Where the run stops.** `jobs::publish` in
`tooling/xtask/src/workflows/_jobs.rs` runs these steps in order:

1. checkout, Nix, the cargo-registry cache, sccache, "Build xtask"
2. "Download the staged release"
3. "Prepare the store listings" (`steps::prepare_listing`)
4. the store upload, the record, the point of no return, both
   submissions, and the manifest
5. the dry-run counterparts and their one upload

`prepare_listing` has no `if`. It runs `xfastlane prepare "${FLAVOR}"`
on every run, dry or real, and holds no credential. The stores need what
it renders:

- Every Play lane in the Fastfile sets only `skip_upload_apk`, so supply
  also uploads the metadata, images, and screenshots it finds under
  `metadata/android/`, on the nightly and preview internal tracks as on
  production.
- The TestFlight lanes read the release notes.
- Stable's `upload_to_app_store` reads metadata and screenshots.

A run reaches the publish job only when every required target recorded
completion. That is why the mobile-only dry runs never exercised this
step, and why the full preview was the first to hit it.

**What the render needs.** `lib/screen.typ`'s `device()` calls
`require()` on the frame and then on the capture. `require()` checks
each path against the `--input files=` list that `xfastlane`'s
`present-inputs` builds by globbing `res/**/*.png` and
`captures/**/*.png`. That is how the run named the frame before it could
reach the capture.

`lib/devices.typ` records two frames:

- `/fastlane/res/apple-iphone-17-pro.png`: 1317×2716, screen 1202×2619
  at 58,49, radius 178, scale 1
- `/fastlane/res/google-pixel-10-pro.png`: 2781×5854, screen 2519×5615
  at 121,120, radius 311, scale 2

`en-US.typ`'s `local-first` screen names `capture: "library"`.
`lib/surfaces.typ` resolves that to
`/fastlane/captures/{android,ios}/en-US/library.png`. Captures are
minted by hand with `xfastlane capture`, ignored by `**/*.png`, and
present nowhere: neither in this worktree nor in John's default
checkout, which has no `captures/` directory at all. Fetching frames
alone would move the failure from the frame to the capture.

**What John's frames directory holds.**
`/Users/john/Documents/src/github.com/jmuchovej/waypoints/src-tauri/fastlane/res/`
holds:

- the tracked `.gitkeep` and `alpha-key.nu`
- the two keyed frames, at 384 KB and 1.0 MB
- `exports/<device>/<colorway>.png` for `apple-iphone-17-pro`,
  `apple-iphone-18-pro`, `google-pixel-10-pro`, and
  `google-pixel-11-pro`: fifteen files, about 13 MB
- at the top level, `backdrop.png` (590 bytes): the screen fill the
  exports are rebuilt with (John, 2026-12-09)

No render reads `backdrop.png`. AGENTS.md documents the exports as
`res/exports/<device>.png`. But `alpha-key.nu`'s default `--out` writes
the export's own basename beside the script (`silver.png` and the like),
so the keyed frames were made with an explicit `--out`. The two newer
devices have exports but no keyed frame or record yet.

**The staged release, and its three readers.** Each build job stages its
platform's files flat in `STAGE_DIR` (`release/`) through
`release distributables rename --platform`. The publish job's "Download
the staged release" merges every platform's artifact back into one
`release/`. In `tooling/xtask/src/releases/distributables.rs`, the
stage, the uploader, and the withdrawal share one derivation of keys:
`{channel}/{series}/{os}/{arch}/waypoints-{tag}.{ext}`.

- **`staged_files`** maps each flat file to its key. It refuses a
  subdirectory ("a build that skipped its rename") and any name the
  scheme would not produce.
- **`published_keys`** is the fixed set of every key a channel's
  required targets can produce. The withdrawal deletes that set, so it
  never needs to know which targets actually uploaded.
- **`Manifest::build`** hashes the staged files by the per-target names
  it derives, so it never looks at anything else in the directory.
- **`xfastlane publish --from release`** globs `release/*.aab` and
  `release/*.ipa` without descending.

**The store as it stands.** Tofu owns the `releases` bucket:
`tooling/infra/r2-releases.tf` and `cloudflare/r2/main.tf` declare the
bucket and one bucket-scoped account token, with no custom domain and no
`r2.dev` access. The lifecycle rules match `nightly/`, `preview/`, and
`stable/` only. They move objects to Infrequent Access after 30, 90, and
270 days and never expire them.

The website Worker reads through a binding, read-only by convention. Its
versioned route,
`website/server/routes/api/v1/releases/[channel]/[series]/[os]/[arch]/[file].get.ts`,
rebuilds a five-segment key. It refuses one whose filename
`versionFromKey` cannot parse as
`waypoints-{version}.{known extension}`, or whose version disagrees with
the channel or series. It does not itself check `os` or `arch` against
the published set, so nothing below relies on that check. `listVersions`
walks `{channel}/` and skips any key whose filename does not parse.

`xtask` reaches the store in-process
(`tooling/xtask/src/releases/store.rs`):

1. `create_r2_client(channel, ttl)` resolves `R2_RELEASES_ENDPOINT`,
   `_ACCESS_KEY_ID`, and `_SECRET_ACCESS_KEY` from secretspec's
   `release` profile, `releases` scope, through the Rust API.
2. It signs an R2 temporary credential locally: `object-read-write`,
   `prefixPaths: ["{channel}/"]`, `objectPaths: ["{channel}.json"]`,
   three hours.
3. It drops the parent and returns an `opendal` S3 operator built from
   the derived credential.

`upload` writes with `If-None-Match: *`. Nothing in `xtask` lists the
bucket today.

**Credentials in the publish job.** The publish and withdraw jobs
declare the `App Release` environment on every run. The API reports no
protection rules and no deployment-branch policy for it, so a dispatch
from `main` enters it.

A step receives `OP_SERVICE_ACCOUNT_TOKEN` only if the generator puts it
there (`Tools::Devenv.resolving`). On a dry run today, the
registry-cache and sccache steps carry it, for the `ci` profile's
`cache` scope. No step resolves the `releases` scope: the upload and the
manifest write stand down, and the dry manifest builds no client. So the
job holds the vault token on a dry run but derives no store credential.
The fetch this change adds is the first step to do so on a dry run.

Locally, the `release` profile's default provider is `op`, which points
at `onepassword://wp-prod`, item `r2-releases`.
`SECRETSPEC_PROVIDER=sops` reads the same three values as `releases-*`
from `secrets.sops.yaml`.

**The frames' license.** Source: `src-tauri/fastlane/AGENTS.md`, "Device
frames", and `https://mockuuups.studio/license/`, last updated Apr 24,
2025, re-read today. D10 applies it.

## Goals / Non-Goals

**Goals:**

- Every release run, on every channel, dry or real, renders the same
  listing from the same inputs, with no file a person has to place on
  the runner.
- The inputs are reachable only by John's vault and by this repository's
  `App Release` environment. No URL, run artifact, cache, or channel
  prefix ever holds one.
- The listing is a release asset like any other: staged beside the
  builds, uploaded, withdrawn, and carried by a dry run through the
  derivation the distributables already share, with no second code path.
- One store client and one credential derivation, shared by every
  reader.

**Non-Goals:**

- No new transfer tool, Tofu resource, bucket, token, domain, or
  lifecycle rule. The `assets/` prefix stays Standard class and is
  small.
- No versioning of the inputs. A release's own uploaded listing is the
  record of what it shipped.
- No change to `xfastlane`'s commands or to the render's layout. Only
  the two missing-input hints in `lib/screen.typ` change.

## Decisions

### D1 (2026-12-09, John): Frames live under `assets/frames/`, mirroring `res/`

The store's layout is the frames directory's:

- `assets/frames/<device>.png`: a keyed frame, the image a record in
  `lib/devices.typ` names. Nothing else sits at the top level.
- `assets/frames/exports/<device>/<colorway>.png`: an untouched
  Mockuuups export a frame was keyed from.
- `assets/frames/exports/backdrop.png`: the screen fill the exports are
  rebuilt with.

`exports/` holds everything a frame is made from, so a frame can be
rebuilt from any machine. A run fetches the top-level PNGs and nothing
beneath them (D3), which is exactly the set of images the render reads.

`backdrop.png` sits with the exports rather than at the top level
because it is a source, not a frame. With it at the top level, "the top
level is what the render reads" would stop being true, and the fetch
would need a name list instead. Keeping the mirror exact means John
moves it to `res/exports/backdrop.png` in his checkout before the first
upload (task 7.1), and AGENTS.md documents it there.

**A frame's geometry is fixed for its name.** `lib/devices.typ` is in
the tree and the image is not, so every tree a release can still build
from reads the same stored image. A re-export whose size or screen rect
differs takes a new device name and a new record. It never replaces the
image an older record names. The upload keeps an existing object unless
told otherwise (D5), and AGENTS.md states the rule.

**Gate** — after John's upload, the frames prefix lists exactly the two
keyed frames at its top level, and the fifteen exports and
`backdrop.png` under `exports/`.

### D2 (2026-12-09, John): Captures travel the same way, under `assets/captures/`

The brief settled frames. Captures were the other half of the failure,
and John settled them the same way.
`assets/captures/<platform>/<locale>/<screen>.png` mirrors
`src-tauri/fastlane/captures/`. The fetch, the upload command, and the
credentials that frames need take a second prefix and nothing else.
AGENTS.md's "whether the PNGs are ever committed is undecided" stays
open.

The cost is drift. A series' run renders whatever capture was uploaded
last, which may show UI newer than the series ships. What makes that
visible is D6: every release now keeps the listing it shipped, and a dry
run shows it before anything is submitted. John mints from the build the
next release ships.

**Rejected:**

- **Committing captures under `captures/`.** Each tag would render its
  own capture. The costs are binary history on every re-mint, and a PR
  plus a cherry-pick between a capture and a preview.
- **Minting in CI.** That needs an iOS simulator and an Android emulator
  with `adb root` in the release pipeline, which is a change of its own.

**Gate** — after John mints and uploads,
`assets/captures/{android,ios}/en-US/library.png` exist. A fetch into a
tree with no `captures/` then lets `xfastlane build` render
`02-local-first.png` on both surfaces.

### D3 (2026-12-09): One fetch step, before the render, on every run

`cargo ci-task release assets fetch` runs as its own step, "Fetch the
listing assets". It sits between "Download the staged release" and
"Prepare the store listings", with no `if`: dry or real, every channel.
It works in five steps:

1. It lists `assets/frames/` without descending and keeps its `*.png`
   objects, which yields the keyed frames and skips `exports/`.
2. It lists `assets/captures/` recursively.
3. It downloads each object to the same path under
   `src-tauri/fastlane/res/` or `src-tauri/fastlane/captures/`,
   replacing what is there.
4. It prints each key.
5. It fails when the frames prefix yields nothing, naming the prefix and
   `just tauri::upload-assets`. A missing individual frame or capture is
   left to the render, whose `require()` names it.

**Why its own step** — `xfastlane prepare` runs typst, ImageMagick, and
nushell from the Nix store, and on Linux it downloads and unpacks
Apple's Transporter. _The store's write credential is an integrity
credential_ keeps credentials away from steps like that. A step that
only fetches holds the vault token for exactly as long as the fetch
takes.

**Rejected:**

- **Fetching inside `xfastlane prepare`.** The render step would then
  hold the vault token.
- **Fetching all of `assets/`.** That pulls 13 MB of sources, which no
  render reads, onto every runner.
- **Reading the frame names from `lib/devices.typ`.** That is a second
  parser of a Typst record. `typst eval` could make it tolerable, so it
  is kept as the fallback if R2 refuses a list under a scoped credential
  (Risks).
- **An Actions cache of the frames.** That is a second copy outside the
  vault's control, readable by any workflow in the repository, and it
  would outlive the bucket's own state.

**Gate** — generator tests show the fetch precedes `prepare-listing`,
has no `if`, and is the only step between `download-staged` and
`upload-to-store` that carries `OP_SERVICE_ACCOUNT_TOKEN`. The full dry
run on the change's branch shows the fetch's key list in its log.

### D4 (2026-12-09): One derivation, three grants, resolved in-process

`store.rs`'s derivation takes lists of prefixes and objects instead of
one channel, and `create_r2_client` takes a grant:

| Grant         | Permission          | Prefixes                             | Objects          | Built by                                          |
| ------------- | ------------------- | ------------------------------------ | ---------------- | ------------------------------------------------- |
| channel       | `object-read-write` | `{channel}/`                         | `{channel}.json` | `release distributables upload, commit, withdraw` |
| assets, read  | `object-read-only`  | `assets/frames/`, `assets/captures/` | none             | `release assets fetch`                            |
| assets, write | `object-read-write` | `assets/frames/`, `assets/captures/` | none             | `release assets upload`, under `local-dev`        |

Each grant resolves the same `release` profile and `releases` scope,
drops the parent before a client exists, and expires after the same
configurable lifetime. In CI the fetch step carries
`OP_SERVICE_ACCOUNT_TOKEN` from `App Release`, as the upload does.
Locally, John's `op` session resolves it, or `SECRETSPEC_PROVIDER=sops`
does. The listing needs no grant of its own: its keys sit under the
channel's prefix, so the upload's existing grant writes them.

**Not wrapped in `secretspec run`** — `store.rs` resolves the parent
through secretspec's Rust API precisely so it never becomes an
environment variable. A `secretspec run --scope releases` wrapper would
export the parent into the recipe's environment, beside a client that
must never hold it. The recipe calls `cargo xtask`, and secretspec
remains the only path the parent takes.

**The published credential requirement stands** — _An uploading job
holds only a derived, expiring, scoped credential_ says "every client
that writes to the store" is confined to a channel's prefix. Its title
and scenarios concern the clients a job builds. The assets writer is a
person's command outside any run, which the new _The listing's inputs
are read by a run and written only by a person_ governs. Narrowing that
wording would be a MODIFIED, which strict validation refuses because the
requirement's description is already over 500 characters. It waits for a
change that splits the requirement.

**Listing under a scoped credential** — the fetch (D3) and the
withdrawal (D8) list a prefix, which nothing in `xtask` does today. R2
documents object-read permissions as including list within the bucket.
The ignored live test grows to prove it under a prefix-scoped temporary
credential before anything is built on it (task 1.2).

**Gate** — unit tests decode each grant's JWT claims. The live test
shows three things:

- the read grant lists and reads under both asset prefixes, and is
  refused a write there and a read under `nightly/`
- the write grant is refused under `nightly/`
- the channel grant lists and deletes under `nightly/…/listing/`

### D5 (2026-12-09): The assets upload is a person's command, behind a recipe

`cargo xtask release assets upload [--replace]` exists only in the
`local-dev` build, so `cargo ci-task` cannot write the inputs at all.
`just tauri::upload-assets` runs it. The command:

- uploads every `*.png` under `src-tauri/fastlane/res/` to
  `assets/frames/<same path>`, and every `*.png` under
  `src-tauri/fastlane/captures/` to `assets/captures/<same path>` (the
  tracked `.gitkeep` and `alpha-key.nu` are not PNGs)
- keeps an object that already exists and reports it as kept;
  `If-None-Match: *` makes that atomic, as for releases, and `--replace`
  overwrites instead
- never deletes

**Why keep-unless-replace** — an accidental re-upload of a frame with
new geometry would silently break every older tree's render (D1). A
re-minted capture is meant to replace the old one, so the person says
so.

**Rejected:**

- **rclone or the AWS CLI.** `xtask` reaches R2 through `opendal`
  already, and AGENTS.md's rule is Rust-native over shelling out.
- **A CI job that uploads.** No run holds the inputs, and none may write
  them.
- **Overwriting by default.**
- **A sync that deletes what the tree lacks.** A checkout missing an
  export would erase the only other copy.

**Gate** — the `cargo ci-task` binary has no `release assets upload`,
checked by a test under `not(feature = "local-dev")`. Unit tests cover
the tree-path-to-key mapping and the keep and replace outcomes. John's
first upload reports every file written and none kept.

### D6 (2026-12-09): A release's listing is stored per file under `{channel}/{series}/listing/{tag}/`

Each listing file is stored at its path under the fastlane directory,
beneath its release's prefix. For example,
`preview/v0.1.x/listing/v0.1.0-pre.2/metadata/android/en-US/images/phoneScreenshots/02-local-first.png`,
with `preview/v0.1.x/listing/v0.1.0-pre.2/en-US.html` beside it.

The distributables code argues for this shape rather than against it:

- `object_key`'s third segment names what kind of thing follows
  (`macos`, `ios`, …), and `listing` takes that slot without colliding
  with any platform's slug.
- The tag, which an artifact carries in its file name, becomes the
  listing's directory, because the listing is many files.

| Layout                               | Channel grant writes it | Lifecycle keeps it | Withdraw lists | Readable per file | Worker serves it |
| ------------------------------------ | ----------------------- | ------------------ | -------------- | ----------------- | ---------------- |
| per file under the channel           | yes                     | yes                | yes            | yes               | no               |
| one archive per release              | yes                     | yes                | no             | no                | no               |
| outside channels, `assets/listings/` | no                      | no                 | yes            | yes               | no               |

**Per file under the channel (chosen).** Its prefix is the channel's, so
the existing upload grant writes it, and the lifecycle rule tiers it
down and never removes it, as _Every published artifact is retained_
asks. It sits under the minor-line prefix, so one prefix still selects a
whole channel or line. The tag directory keeps two releases from sharing
a key, and `If-None-Match: *` writes each file once.

The Worker cannot serve it, for two independent reasons. The versioned
route addresses five segments, and a listing key is deeper. No listing
filename parses as `waypoints-{version}.{known extension}`, so the route
404s it and `listVersions` skips it. John confirmed the website never
needs to show a release's listing.

**One archive per release.** Its one advantage is a key computable from
the tag, so the withdrawal would need no list. It costs a tar or zip
dependency and an opaque object, and the dry and real shapes would
differ.

**Outside channels.** It needs a fourth grant and a lifecycle rule of
its own, and leaves the release's prefix an incomplete account of what
the release shipped.

**Gate** — unit tests show the listing prefix for `v0.1.0-pre.2` is
`preview/v0.1.x/listing/v0.1.0-pre.2/`, that it starts with the
channel's prefix, and that no listing key is among `published_keys`. The
next real preview's objects sit there, and a request for one through the
Worker 404s.

### D7 (2026-12-09): The listing joins the distributables' derivation

The listing is every `*.png` under `src-tauri/fastlane/metadata/` plus
each top-level `src-tauri/fastlane/*.html`, the contact sheet
`xfastlane build` writes per locale (`en-US.html` today), named for its
locale so one locale's sheet never replaces another's, and whose
`<img src>` paths are relative to the same root. It joins the derivation
`distributables.rs` already shares among the stage, the uploader, and
the withdrawal. Four places grow, and the manifest is not among them:

- **The stage.** `distributables::stage_listing` copies that set to
  `release/listing/<same path>` and refuses an empty set, naming
  `xfastlane prepare`. It reads nothing under `res/` or `captures/`.
  `release distributables rename --listing` runs it, alongside the
  per-platform `--platform`.
- **The key.** `distributables::listing_prefix(channel, tag)` derives
  `{channel}/{series}/listing/{tag}/` from the tag's version, as
  `object_key` derives an artifact's.
- **`staged_files`.** It admits the one `listing/` subdirectory and
  walks it. Each file is keyed at the listing prefix plus its path
  beneath `listing/`. A file there other than `metadata/**/*.png` or a
  top-level `*.html` is refused by name, which is the structural guard
  that keeps a frame out even if one were staged by hand. Any other
  subdirectory is still refused, as is a stage with artifacts but no
  listing, because every release ships its listing. All of this is
  checked before any credential is derived, as today.
- **The withdrawal**, described in D8.

`Manifest::build` hashes the per-target names it derives and never sees
`listing/`, so no manifest can name a listing file.
`xfastlane publish`'s non-recursive glob never sees it either. The stage
is a copy taken after `xfastlane prepare` has flattened the PNGs, so the
bytes stored are the bytes supply and deliver submit from `metadata/`.

**Rejected:**

- **A separate `release listing upload` command, with its own real and
  dry steps** (this change's first draft). A second code path beside the
  one the distributables already have, with a second key set the
  withdrawal would have to learn about separately.
- **Rendering straight into `release/`.** AGENTS.md's "nothing renders
  to a staging directory" is deliberate, and supply and deliver read
  `metadata/`.
- **Staging the listing copy and release notes** (`metadata/**/*.txt`).
  The copy is in the tree as `en-US.toml`, the notes are the forge's and
  the dry artifact's, and the request was for images.

**Gate** — unit tests over a scratch tree holding `res/`, `captures/`,
`metadata/`, `en-US.html`, and `.txt` copy:

- the stage copies only the PNGs under `metadata/` and the sheet
- `staged_files` keys them under the listing prefix
- a hand-staged `listing/res/x.png` is refused by name
- `Manifest::build` over a stage with a listing equals the manifest over
  the same stage without one

### D8 (2026-12-09): Where the steps sit, the dry upload, and the withdrawal

The publish job's order becomes:

1. `download-staged`
2. `fetch-assets`
3. `prepare-listing`
4. `stage-listing`
5. `upload-to-store`, `publish-release`, `mark-submitted`,
   `submit-android`, `submit-ios`, `write-manifest`
6. `dry-upload`, `dry-notes`, `dry-manifest`, `dry-index`
7. `upload-dry-run`

What each new or changed step does:

- **`stage-listing`** runs
  `cargo ci-task release distributables rename --listing` on every run
  and resolves nothing.
- **`upload-to-store`** does not change, since its `staged_files` now
  yields the listing's keys beside the artifacts'. The listing is
  therefore written before the record, by the step _Publishing steps run
  in order of retractability_ already places first.
- **`dry-upload`** stands in for `upload-to-store` on a dry run, as
  `dry-manifest` stands in for `write-manifest`. It runs
  `release distributables upload --from release --tag "${TAG}" --dry-run --into "${RUNNER_TEMP}/dry-run"`:
  - It walks the same `staged_files`.
  - It writes `upload.txt`, naming every key the real upload would
    write: artifacts and listing.
  - It copies the staged `listing/` tree to `dry-run/listing/`. These
    are the only staged files that are not already run artifacts, since
    each build hands its own files on.
  - It builds no client, so it resolves nothing. The existing
    `upload-dry-run` carries the result in `dry-run-{channel}`, kept a
    week.
- **`release distributables withdraw`** deletes `published_keys` as
  today. It then lists `listing_prefix(channel, tag)` and deletes what
  it finds, under the same best-effort warning. The prefix is derived
  like every other key; its contents are listed rather than derived
  because they vary with the screens and stores the render covers. The
  withdraw job's steps do not change.

`provider_and_credential_are_set_together` learns
`release assets fetch`, and the `--dry-run` exception it already makes
covers `dry-upload`.

**Gate** — the following generator tests grow to the new ids:

- `the_publish_steps_run_in_order_of_retractability`
- `every_real_write_stands_down_on_a_dry_run_and_its_counterpart_runs_only_then`
- `a_dry_run_leaves_one_artifact`

The full dry run's `dry-run-nightly` holds `listing/` and an
`upload.txt` naming both kinds of key.

### D9 (2026-12-09): A missing input names the fetch

`lib/screen.typ`'s two hints become:

- frame: "fetch it with `cargo xtask release assets fetch`, or export it
  as res/.gitkeep says"
- capture: "fetch it with `cargo xtask release assets fetch`, or mint it
  with `xfastlane capture`"

These are the only Typst changes. `res/.gitkeep` and AGENTS.md's "Device
frames" and "Capture" sections say where the inputs live, and cover:

- the `exports/<device>/<colorway>.png` layout
- `exports/backdrop.png`
- the `alpha-key.nu --out` call the layout needs
- D1's geometry rule

`lib/devices.typ`'s comment points at the store.

**Gate** — `xfastlane build` in a tree with an empty `res/` fails naming
the fetch command.

### D10 (2026-12-09): Keeping the frames in the private bucket fits the license

The license lets a paid plan use exports without attribution, in three
ways that matter here:

- edited, resized, branded, and incorporated into marketing, apps,
  online platforms, and published content (§1.2, §4.2)
- with no limit on distribution channels (§4.3)
- still usable after the plan ends (§1.2, §6)

It forbids redistributing or reselling the mockups, including in
downloadable packs (§5), and forbids making one "the main standalone
product being sold or redistributed" (§5.1). It says nothing about a
licensee's private storage, its own automated pipelines, or sharing with
team members or service providers.

Holding John's exports and keyed frames in a private bucket that only
his vault and this repository's `App Release` environment can read is
his own storage and use. No one else receives them:

- the bucket has no public or `r2.dev` domain
- the Worker serves only release keys, and `assets/…` names no channel
- the fetch writes only into the runner's working tree
- the stage reads only `metadata/`, and `staged_files` refuses anything
  else under `listing/` (D7)

A fork's runs never see `App Release`'s secrets.

What leaves the runner is the composed listing: a frame with a capture
and the brand page around it, which is the "larger design, marketing
asset" §5.1 permits. That holds for the dry-run artifact too. This
repository is public, so anyone signed in to GitHub can download that
artifact. That is acceptable for images bound for public store listings,
and would not be for a frame, which is why D7's guard is load-bearing.

§5.2's bar on platforms "that let others generate or customize content"
does not reach a pipeline only John can dispatch.
`docs/licensing/README.md` governs material in the tree and the
application bundle. Frames are neither, so `.config/third-party.toml`
gains nothing. The device makers' rights in their hardware are, as
AGENTS.md notes, outside this license and unchanged by where the file
sits.

## Risks / Trade-offs

- [R2 refuses a list under a prefix-scoped temporary credential] → task
  1.2 runs first, against the live bucket. If listing is refused, the
  fetch takes frame names from `lib/devices.typ` through `typst eval`
  and capture names from the screens, and the upload also writes the
  listing's key list to a fixed key beside the listing directory for the
  withdrawal to read. Either fallback revises D3 and D8 before any later
  task is built.
- [A series renders a capture of newer UI] → accepted with D2. The
  shipped listing is kept per release and visible in every dry run, and
  John mints from the build being released.
- [A frame is replaced with new geometry] → the upload keeps existing
  objects unless `--replace`, and AGENTS.md states the rule (D1).
- [The vault or R2 is unreachable at the fetch] → the run fails before
  any write, as it would at the upload a few steps later. A real run
  withdraws, as for any failure before submission.
- [A frame reaches a public artifact] → the stage reads only
  `metadata/**/*.png` and the top-level `*.html` sheets, `staged_files`
  refuses anything else under `listing/`, and unit tests hold both (D7).
  The fetch writes nowhere the stage or `upload-dry-run` reads.
- [The fetch adds time and a credential to every dry run] → about 1.4 MB
  of frames plus the captures, and one more derived credential that
  expires with the run's lifetime.

## Migration Plan

1. Open the change's pull request against `main`, without auto-merge:
   library, commands, recipe, generator, regenerated workflows, Typst
   hints, and docs. The remaining steps and the archive ride on it, so
   the change and its archive merge together.
2. John moves `res/backdrop.png` to `res/exports/backdrop.png` in his
   default checkout and uploads the frames and exports with
   `just tauri::upload-assets`. He then mints `library` on iOS and
   Android from a preview build of `v0.1.x` and uploads it the same way.
3. A full dry run, dispatched on the pull request's branch, produces
   `dry-run-nightly` with the listing.
4. The change's commits are cherry-picked from that branch to `v0.1.x`
   through a pull request, and the workflows are regenerated there. If
   the change's pull request changes afterwards, the series takes the
   difference by another cherry-pick.
5. The next real preview publishes its listing beside its builds.
6. The change is archived on its pull request, which then merges to
   `main`. Step 2 precedes the merge, so `main`'s first nightly after it
   finds its inputs rather than failing at the fetch.

**Rollback.** Revert on both branches. Objects under `assets/` are inert
to everything else, and listing objects already under a channel prefix
are unreferenced and retained like any other object.
