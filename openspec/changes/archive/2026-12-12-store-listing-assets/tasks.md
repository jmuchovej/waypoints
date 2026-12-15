## 1. Store access for the listing's assets

- [x] 1.1 Generalize `tooling/xtask/src/releases/store.rs` to design.md
      D4. `create_r2_client` takes a grant: channel, assets-read, or
      assets-write. The derivation takes lists of prefixes and objects
      and the grant's permission. Every existing caller
      (`release distributables upload`, `commit`, `withdraw`) passes the
      channel grant. Verify: unit tests decode each grant's `scope`,
      `prefixPaths`, and `objectPaths`; the existing channel tests pass
      unchanged; and `both_disable_flags_are_set_exactly_once` still
      holds.
- [x] 1.2 (John, with the vault) Prove D4's listing assumption against
      the live bucket, by extending the ignored
      `live_credential_is_scoped_atomic_and_expiring` test or adding a
      sibling. The assets-read grant lists and reads under
      `assets/frames/` and `assets/captures/`, and is refused a write
      there and a read under `nightly/`. The assets-write grant writes
      under `assets/`, and is refused under `nightly/`. The channel
      grant lists and deletes under
      `nightly/manual-verification/listing/`. The test cleans up what it
      writes. Verify it passes when run with `--ignored`. If a scoped
      list is refused, stop and revise design.md D3 and D8 as its Risks
      describe before starting group 2.
- [x] 1.3 Add `tooling/xtask/src/releases/assets.rs` (design.md D1, D3,
      D5), holding: the asset prefixes; the mapping between tree paths
      and keys (`res/<path>` ↔ `assets/frames/<path>`, `captures/<path>`
      ↔ `assets/captures/<path>`); what a fetch takes (the frames
      prefix's top-level PNGs, and every capture); and what an upload
      takes (every PNG under `res/` and `captures/`). Verify with unit
      tests: `res/exports/backdrop.png` maps to
      `assets/frames/exports/backdrop.png`;
      `res/exports/apple-iphone-17-pro/silver.png` maps to
      `assets/frames/exports/apple-iphone-17-pro/silver.png`; a fetch
      never takes anything under `exports/`; and `.gitkeep` and
      `alpha-key.nu` are never upload candidates.

## 2. The listing joins the distributables

- [x] 2.1 Extend `tooling/xtask/src/releases/distributables.rs` to
      design.md D6 and D7. `listing_prefix(channel, tag)` derives
      `{channel}/{series}/listing/{tag}/`. `stage_listing` copies every
      `*.png` under `metadata/`, plus each top-level `*.html` (one
      contact sheet per locale, `en-US.html` today), to
      `release/listing/<same path>`, and refuses an empty set naming
      `xfastlane prepare`. `staged_files` admits the one `listing/`
      subdirectory and keys each file under the listing prefix. It
      refuses, by name, a file there other than `metadata/**/*.png` or a
      top-level `*.html`; it still refuses any other subdirectory; and
      it refuses a stage with artifacts but no listing. Verify with unit
      tests over a scratch tree holding `res/`, `captures/`,
      `metadata/`, `en-US.html`, and `.txt` copy: the stage copies only
      the PNGs under `metadata/` and the sheet; `v0.1.0-pre.2` derives
      `preview/v0.1.x/listing/v0.1.0-pre.2/`, and no listing key is
      among `published_keys`; a hand-staged `listing/res/x.png` is
      refused by name; `a_nested_directory_is_refused` still refuses a
      non-listing subdirectory; `the_merged_stage_uploads_as_staged`
      counts the artifacts plus the listing; and `Manifest::build` over
      a stage with a listing equals the manifest over the same stage
      without one.
- [x] 2.2 Give `release distributables rename` a `--listing` mode beside
      `--platform`, exactly one of the two required, which runs
      `stage_listing` from `src-tauri/fastlane` (design.md D7). Verify a
      CLI test refuses both and neither, and
      `cargo xtask release distributables rename --listing` after
      `xfastlane build` stages the rendered tree under
      `release/listing/`.
- [x] 2.3 Give `release distributables upload` a
      `--dry-run --into <dir>` mode (design.md D8). It walks the same
      `staged_files`, writes `<dir>/upload.txt` naming every key the
      real upload would write, copies the staged `listing/` tree to
      `<dir>/listing/`, and builds no store client. The real upload is
      otherwise unchanged, and now writes the listing's keys beside the
      artifacts'. Verify with unit tests: over a scratch stage, a dry
      run's `upload.txt` names every artifact key and every listing key,
      its `listing/` holds exactly the staged listing, and no client is
      built.
- [x] 2.4 Make `release distributables withdraw` also list
      `listing_prefix(channel, tag)` and delete what it finds, after
      `published_keys`, folded into the same best-effort report
      (design.md D8). Verify
      `a_failed_object_delete_does_not_fail_the_command` still passes,
      and a unit test shows the withdrawn prefix comes from
      `listing_prefix`.

## 3. The assets commands and the recipe

- [x] 3.1 Add `cargo ci-task release assets fetch` (design.md D3) and
      register it in `src/bin/xtask/main.rs`. Under the assets-read
      grant, it lists `assets/frames/` without descending and
      `assets/captures/` recursively, downloads what
      `releases/assets.rs` says a fetch takes into
      `src-tauri/fastlane/res/` and `src-tauri/fastlane/captures/`, and
      prints each key. It fails when the frames prefix yields nothing,
      naming the prefix and `just tauri::upload-assets`. Verify: unit
      tests cover the empty-prefix refusal and the destination paths.
      Once 7.1 and 7.2 have run, John runs the command in a fresh
      worktree with an empty `res/`, and `xfastlane build` after it
      renders every asset.
- [x] 3.2 Add `cargo xtask release assets upload [--replace]`, compiled
      only under `local-dev` (design.md D5). Under the assets-write
      grant, it uploads what `releases/assets.rs` says an upload takes,
      keeps an existing object and reports it as kept unless
      `--replace`, and never deletes. Verify: unit tests cover the keep
      and replace outcomes, and a test compiled without `local-dev`
      shows `cargo ci-task release assets` has no `upload` subcommand.
- [x] 3.3 Add an `upload-assets *ARGS` recipe to `src-tauri/justfile`,
      with a doc comment, running
      `cargo xtask release assets upload {{ ARGS }}` and no
      `secretspec run` wrapper (design.md D4). Verify
      `just --list tauri` shows it, and
      `just tauri::upload-assets --help` prints the command's usage.

## 4. The workflow generator

- [x] 4.1 Add three steps to `tooling/xtask/src/workflows/_steps.rs`,
      and place them in `jobs::publish` in design.md D8's order.
      `fetch_assets()` has no `if`, is credentialed through
      `Tools::Devenv.resolving`, and is wrapped `with_sccache`.
      `stage_listing()` has no `if` and no credential.
      `dry_upload(tag, dry_run)` runs on dry runs only, writes into
      `DRY_RUN_DIR`, and holds no credential. `prepare_listing` and
      `upload_to_store` keep their commands. Verify with the tests in
      4.2.
- [x] 4.2 Grow the generator tests.
      `the_publish_steps_run_in_order_of_retractability` covers D8's
      order.
      `every_real_write_stands_down_on_a_dry_run_and_its_counterpart_runs_only_then`
      covers `dry-upload`. `a_dry_run_leaves_one_artifact` covers the
      dry upload rendering into `DRY_RUN_DIR`.
      `provider_and_credential_are_set_together` in `workflows.rs`
      treats `cargo ci-task release assets fetch` as a store task. A new
      test holds that `fetch-assets` has no `if`, carries
      `OP_SERVICE_ACCOUNT_TOKEN`, and is the only step between
      `download-staged` and `upload-to-store` that carries it, and that
      `prepare-listing` and `stage-listing` carry none. Verify the
      `xtask` workflow tests pass.
- [x] 4.3 Regenerate with `cargo xtask generate workflows`. Verify: the
      diff is confined to the publish job of
      `.github/workflows/release.yaml`, which gains the three steps;
      `just check-generated` is clean; and `zizmor .github` reports
      nothing new.

## 5. The render and the docs

- [x] 5.1 In `src-tauri/fastlane/lib/screen.typ`, change the two
      `require()` hints to name `cargo xtask release assets fetch`
      (design.md D9), and point `lib/devices.typ`'s comment at the
      store. Verify `xfastlane build` in a tree with an empty `res/`
      fails naming the fetch command, and with John's frames in place
      renders as before.
- [x] 5.2 Rewrite `src-tauri/fastlane/res/.gitkeep`, and the `res/` row,
      "Device frames", and "Capture" sections of
      `src-tauri/fastlane/AGENTS.md`, to say: frames live at the top of
      `assets/frames/` and their sources beneath `exports/`; captures
      live under `assets/captures/`; none is in history, and every
      release run fetches the frames and captures; the sources' layout
      is `exports/<device>/<colorway>.png` plus `exports/backdrop.png`,
      the screen fill the exports are rebuilt with; a frame is keyed
      with
      `./alpha-key.nu exports/<device>/<colorway>.png --out <device>.png`;
      adding a device ends with `just tauri::upload-assets`; a re-export
      with new geometry takes a new name (design.md D1); and a re-minted
      capture goes up with `--replace`. Verify every command the
      sections quote runs as written, and
      `rg -n "in the tree, never in history|in the tree, out of history" src-tauri/fastlane`
      finds nothing.

## 6. Checks

- [x] 6.1 Run `cargo clippy -p xtask --all-targets -- -D warnings` and
      `cargo test -p xtask`, both as `cargo xtask` builds (default
      features) and as `cargo ci-task` builds (`--no-default-features`);
      then the formatter over the changed files, and
      `openspec validate store-listing-assets --strict --no-interactive`.
      Verify each is green.

## 7. Manual prerequisites (John)

- [x] 7.1 In his default checkout, John moves
      `src-tauri/fastlane/res/backdrop.png` to
      `res/exports/backdrop.png` (design.md D1), then uploads with
      `just tauri::upload-assets`. Verify the command reports every file
      written and none kept, and the R2 dashboard shows the two keyed
      frames alone at the top of `assets/frames/`, with the fifteen
      exports and `backdrop.png` under `exports/`.
- [x] 7.2 In a checkout of `v0.1.x`, John mints `library` with
      `xfastlane capture ios nightly` and
      `xfastlane capture android nightly`, then uploads it with
      `just tauri::upload-assets` (design.md D2). The flavor is
      `nightly` because the series declares main's nightly version until
      the next preview bump resumes it, and the build refuses a flavor
      its version's channel does not name; captures are keyed by
      platform and locale, not flavor, so one set serves every channel.
      Verify `assets/captures/ios/en-US/library.png` and
      `assets/captures/android/en-US/library.png` exist, and that in a
      scratch worktree `cargo xtask release assets fetch` followed by
      `xfastlane build` renders `02-local-first.png` on both surfaces.

## 8. Rehearsal on the change's branch

- [x] 8.1 With 7.1–7.2 done, dispatch `release.yaml` on the change's
      pull-request branch with `dry_run=true`, `build=true`, and
      `platforms=All`. Verify: the fetch's log lists the two keyed
      frames and both captures, and nothing under `exports/`; "Prepare
      the store listings" and "Stage the listing" pass;
      `dry-run-nightly` holds `listing/en-US.html`,
      `listing/metadata/android/en-US/images/icon.png` and
      `featureGraphic.png`, four `phoneScreenshots/0N-*.png`, and four
      `listing/metadata/ios/screenshots/en-US/0N-*.png`; `upload.txt`
      names every artifact key and every listing key under
      `nightly/<series>/listing/<tag>/`; no file in the artifact comes
      from `res/` or `captures/`; no upload, publish, mark, or submit
      step ran; and the store's `nightly/` prefix gained no object.

## 9. The series and the next preview

- [x] 9.1 Cherry-pick the change's commits from its open pull request
      onto `v0.1.x` through a pull request, regenerating the workflows
      on the series' tree. If the change's pull request changes
      afterwards, cherry-pick the difference the same way. Verify
      `just check-generated` is clean there, the required checks pass,
      and the series' `release.yaml` publish job carries the three new
      steps.
- [x] 9.2 The next real preview publishes. Verify: the fetch, the
      render, and the stage pass; the upload's log writes the listing's
      keys under `preview/v0.1.x/listing/<tag>/`, and the objects there
      match the dry artifact's `listing/` file for file; both store
      submissions succeed; `preview.json` names no listing file; and a
      request for a listing key through `/api/v1/releases/…`
      returns 404.

## Workflow follow-up

- Archive the change on its pull request once 9.2 has passed, then merge
  it, so the change and its archive reach `main` together.
