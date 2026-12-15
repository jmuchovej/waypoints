## Why

The first real preview, `v0.1.0-pre.1` (run 48128585727), built all five
platforms and then failed in the publish job at "Prepare the store
listings". `xfastlane prepare` composes the phone screenshots into
device frames, and the frames are absent on the runner:
`/fastlane/res/google-pixel-10-pro.png is absent; export it into res/ as res/.gitkeep says`.
That is the design as published. A frame is a licensed Mockuuups render,
held in a person's tree and never committed, so no runner has one. The
step runs unconditionally on every channel, so every real release fails
there. Earlier dry runs passed only because they built mobile alone, and
a run short of its required targets never reaches the publish job.

The frames are not the only gap. The `local-first` screen composes a
capture (`captures/<platform>/en-US/library.png`), and captures are
minted by hand, ignored by `**/*.png`, and present on no runner. Once
the frames arrive, the render fails on the capture next. This change
gets both inputs to every release run, ships the rendered listing with
the release, and lands before the next preview.

## What Changes

- **The listing's inputs live in the artifact store, under `assets/`.**
  The keyed frames sit at the top of `assets/frames/`. Everything they
  are made from sits beneath `assets/frames/exports/`: the Mockuuups
  exports, and the `backdrop.png` screen fill the exports are rebuilt
  with. The layout mirrors `src-tauri/fastlane/res/`. Captures sit under
  `assets/captures/`, mirroring `src-tauri/fastlane/captures/`. Neither
  is committed, and both are outside every channel's prefix, where no
  download route can name them.
- **A person uploads them; a run only reads them.**
  - `cargo xtask release assets upload`, compiled only for the
    workstation build, writes `res/` and `captures/` to their prefixes.
    It runs behind `just tauri::upload-assets`, and keeps an object that
    already exists unless told to replace it.
  - `cargo ci-task release assets fetch` runs in the publish job before
    "Prepare the store listings", on every channel, dry or real. It
    takes the keyed frames and every capture, and nothing a frame is
    made from.
  - Both go through the existing in-process store client, under derived
    credentials confined to the two prefixes.
- **The rendered listing is a release asset, carried by the
  distributables path.** The listing is every PNG `xfastlane build`
  writes under `metadata/`, plus the contact sheet that indexes them. It
  joins the derivation `distributables.rs` shares among the stage, the
  upload, and the withdrawal:
  - `release distributables rename --listing` stages it in
    `release/listing/`, beside the builds.
  - `release distributables upload` stores it under
    `{channel}/{series}/listing/{tag}/<path as rendered>` with the
    artifacts, before the record is published. Each key is written once
    and retained by the channel's lifecycle rule.
  - The withdrawal removes everything under that release's listing
    directory.
  - On a dry run, `release distributables upload --dry-run --into` puts
    the staged listing, and every key the upload would write, in the
    run's artifact.
  - No manifest names the listing, and the website never serves it.
- **The render names where to get a missing input.** The absent-frame
  and absent-capture hints in `lib/screen.typ` name the fetch command.
  `res/.gitkeep` and `src-tauri/fastlane/AGENTS.md` say where frames and
  captures live, and give the export layout really in use:
  `exports/<device>/<colorway>.png`, keyed with `alpha-key.nu --out`,
  beside `exports/backdrop.png`.
- **The series gets it before its next preview.** The release runs from
  the tagged tree, so the change is cherry-picked to `v0.1.x` through a
  pull request from its open pull request on `main`, which merges once
  the change is archived.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `distribution/store-screenshots`:
  - _A device frame is a sourced render_ is **MODIFIED**. A frame and
    the sources it was made from are held in the store's frames prefix
    rather than in a person's tree, with the keyed frames alone at its
    top level, and remain uncommitted. _Adding a device_ now includes
    uploading it, _A frame is absent_ names the fetch as where to get
    it, and a new scenario says no download serves a frame.
  - Two requirements are **ADDED**: _A capture is held in the store once
    minted_ and _A release run fetches the listing's inputs before
    rendering_.
  - _A listing screenshot depicts the shipping build_ and _A capture is
    minted from a build of the commit it depicts_ stand as published.
    Their "not present in the tree" scenarios still hold once a run has
    fetched.
- `distribution/release-publishing`: four requirements are **ADDED**:
  - _Every publishing run renders the store listing_
  - _A release's listing is stored beside its artifacts_ (staged with
    the builds, written by the same upload)
  - _A release's listing is neither advertised nor served_ (including
    the withdrawal of its whole directory)
  - _The listing's inputs are read by a run and written only by a
    person_

  One is **MODIFIED**, with every existing scenario kept: _A dry run's
  writes go to the run's own artifacts_ gains the listing, with one
  scenario extended and one added.

  _An uploading job holds only a derived, expiring, scoped credential_
  stands as published. Its title and scenarios concern the clients a job
  builds, and that is how its "every client that writes to the store"
  reads beside the new inputs requirement, whose writer is a person's
  command outside any run. Narrowing that wording would be a MODIFIED,
  which strict validation refuses because the requirement's description
  already exceeds 500 characters. Splitting it is a change of its own.

  None of this collides with `tag-driven-releases`, which modifies _Each
  channel elects what it publishes_ and _A channel advertises a release
  only once every target has succeeded_, removes the old withdrawal
  requirement, and adds its successors. Nor does it collide with
  `library-minting`, which touches `release-planning` and
  `version-integrity` only. The listing's withdrawal relies on whatever
  the withdrawal requirements say about "objects it uploaded" and
  restates none of them.

`distribution/release-delivery` is unchanged. _The artifact store is
never reached directly by a client_ holds, because the listing and the
inputs go to the same private store. _A download request names its
object formulaically, and every part is checked_ already refuses a
listing or inputs key: `listing` and `assets` are outside the published
platforms and channels, and no listing file is the name a version's
parts imply.

## Impact

- **`tooling/xtask` library:**
  - `releases/store.rs`: one derivation for three grants: a channel's
    read-write grant, as today; read-only on the asset prefixes; and
    read-write on them.
  - `releases/distributables.rs`: the listing's stage, its key prefix,
    `staged_files`'s `listing/` subdirectory, and the withdrawal's
    listing directory.
  - `releases/assets.rs` (new): the asset prefixes, the tree-to-key
    mapping, and what a fetch and an upload take.
- **`tooling/xtask` CLI:**
  - `release/distributables/{rename,upload,withdraw}.rs`: `--listing`,
    `--dry-run --into`, and the listing directory.
  - `release/assets/{fetch,upload}.rs` (new), with `upload` compiled
    only under `local-dev`.
  - The callers of `create_r2_client`, and `main.rs`.
- **Workflow generator:** `workflows/_steps.rs` gains the fetch, the
  listing's stage, and the dry upload, which `workflows/_jobs.rs` places
  in `publish`. `workflows.rs`'s credential audit learns
  `release assets fetch`. `.github/workflows/release.yaml` is
  regenerated.
- **Render and docs:** the hints in `src-tauri/fastlane/lib/screen.typ`;
  `lib/devices.typ`'s comment, `res/.gitkeep`, and
  `src-tauri/fastlane/AGENTS.md`; and an `upload-assets` recipe in
  `src-tauri/justfile`.
- **Store:** objects under `assets/frames/` and `assets/captures/`,
  uploaded by John, and per-release objects under
  `{channel}/{series}/listing/`. No Tofu change: no domain, token, or
  lifecycle rule is added.
- **Branches:** `v0.1.x` by cherry-pick pull request while the change's
  pull request on `main` stays open, then `main` when it merges with the
  archive.

## Non-goals

- No capture in CI. Minting stays a command a person runs against a
  device, as the published spec requires.
- No frame or capture in history.
- No website surface for the listing, ever, and no change to
  `distribution/release-delivery`.
- No change to which store lanes upload the listing, or to the Fastfile.
- No change to the render's layout or composition. Only the two
  missing-input hints change.
- No versioning of the asset prefixes. The store holds the current
  inputs, and a release's own uploaded listing is what records what it
  shipped.
- No change to what a withdrawal does. The listing is one more set of
  objects a run uploaded.
