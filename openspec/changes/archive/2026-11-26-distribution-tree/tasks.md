# Tasks

`just check-generated` diffs against `HEAD`, so where a task names it
the check passes once that task's commit exists. Group 7 depends on
`self-update-policy`, which lands first. `release-dry-runs` archives
before group 3 runs; if it has not, its remaining tasks get the same
path updates as 3.3.

## 1. Move the deployment tree

- [x] 1.1 Move `deploy/kubernetes/{base,kind}/` to
      `distribution/kubernetes/{base,kind}/` unchanged
      (`kind/kustomization.yaml` keeps `resources: [../base]`); verify
      `kubectl kustomize distribution/kubernetes/base | kubeconform -strict -summary`
      and the same for `distribution/kubernetes/kind` both pass
- [x] 1.2 Move `deploy/justfile` to `distribution/kubernetes/justfile`,
      keeping every recipe name and repointing `lint`'s paths (`base`,
      `kind`), `kind-up`'s config path (`kind/kind-config.yaml`),
      `kind-apply`'s `-k kind`, and `image`'s flake ref
      (`../..#packages…`); add `distribution/justfile` with
      `mod kubernetes "kubernetes/justfile"`; replace the root
      `mod deploy "deploy/justfile"` with
      `mod dist "distribution/justfile"`; verify
      `just dist::kubernetes::lint` passes and `just --list dist` shows
      the six recipes under `kubernetes`
- [x] 1.3 Update the recipe names in the comments of
      `distribution/kubernetes/base/kustomization.yaml`,
      `distribution/kubernetes/base/statefulset.yaml`, and
      `distribution/kubernetes/kind/kind-config.yaml` (`just deploy::…`
      → `just dist::kubernetes::…`); verify `rg "deploy::" distribution`
      is empty
- [x] 1.4 Rename the mise lane `deploy` to `dist` in `devenv.nix`
      (kubeconform, kubectl, kind, and the lane's comment naming
      `deploy/` and `just deploy::…`) and in the header comment of
      `distribution/kubernetes/justfile`, and regenerate its projection
      so `.config/mise/conf.d/tools.deploy.toml` is replaced by
      `tools.dist.toml`; verify `just dist::kubernetes::lint` still
      resolves its tools and, once committed, `just check-generated`
      passes
- [x] 1.5 Remove the now-empty `deploy/`; verify
      `rg -n "deploy/" --glob "!openspec/**" --glob "!*.lock"` is empty
      (the main spec and the open changes are handled in group 3)

## 2. Move the Nix channel and the devenv modules

- [x] 2.1 Move `nix/overlay.nix`, `nix/channel.nix`, `nix/packages/`,
      and `nix/releases/` to `distribution/nix/`; in `overlay.nix` set
      `tree = ../..` and the fetched-tree recipe path to
      `/distribution/nix/packages/waypoints/package.nix`; update the
      path strings in `releases/default.nix`'s error messages and the
      two recipes' comments; verify
      `nix eval --raw .#checks.aarch64-darwin.waypoints-in-tree.drvPath`
      and `nix eval --raw .#outpost.drvPath` succeed from the main
      checkout
- [x] 2.2 Repoint `flake.nix`'s five `./nix/` references (`overlay.nix`
      at the flake level and in `perSystem`, `channel.nix`,
      `packages/outpost/_image.nix`, `packages/waypoints/package.nix`)
      and its header comment to `./distribution/nix/…`; verify
      `nix flake show` lists the same outputs as before the move and
      `nix eval .#packages.aarch64-darwin.nightly` fails only because
      the recorded tree lacks `distribution/nix/`
- [x] 2.3 Update `tooling/bin/nix-pins` (`PINS_FILE` and the
      `callPackage` path), add `distribution/nix/justfile` with `pins`
      and `pins-check` wrapping it, register `mod nix` in
      `distribution/justfile`, and remove the root
      `nix-pins`/`nix-pins-check` recipes; verify
      `just dist::nix::pins-check` reports no change and
      `rg -n "just nix-pins" --glob "!openspec/**"` is empty
- [x] 2.4 Update every code reference to `nix/releases/` to
      `distribution/nix/releases/`: `tooling/release-groups.toml`
      (`[bookkeeping] paths`); `tooling/xtask/src/releases/index.rs`
      (`INDEX_DIR`, `PRODUCT_PATHSPEC`, the doc comments, the path
      assertions); the inline group files and changed-path fixtures in
      the tests of `release_groups.rs` and `version_integrity.rs` and in
      `tests/version_write.rs` and `tests/planners_refuse.rs`; the doc
      comments in `bin/xtask/tasks/release_index.rs` and
      `releases/version.rs` (which also names `nix/channel.nix`); the
      reason string in `workflows/release_index.rs` — then regenerate
      `.github/workflows/release-index.yaml`; verify
      `rg -nP "(?<!distribution/)nix/(releases|channel)" tooling .github`
      is empty, `cargo nextest run -p xtask` passes and, once committed,
      `just check-generated` passes
- [x] 2.5 Move `nix/devenv/` to `tooling/devenv/` and `nix/AGENTS.md` to
      `tooling/devenv/AGENTS.md` trimmed to the devenv rules (layout
      table, where a script goes, generated vs hand-maintained, cleanup,
      tasks that write what they watch); update `devenv.nix`
      (`imports = [ ./tooling/devenv ]`, the
      `readFile ./tooling/devenv/bin/sync-deny-targets`, the two
      comments) and the comments in `tooling/devenv/{default,mise}.nix`,
      `tooling/bin/xtauri`, `tooling/bin/mise-lock`, and
      `.config/hk.pkl`; verify `devenv shell -q -- true` enters and
      `rg -n "nix/devenv|nix/AGENTS" --glob "!openspec/**"` is empty
- [x] 2.6 Update `openspec/config.yaml` (`distribution`'s `code:` →
      `distribution/`, `package-channels` added to its area list;
      `toolchain`'s `code:` → `tooling/devenv`) and remove the now-empty
      `nix/`; verify
      `rg -nP "(?<!distribution/)nix/(packages|releases|overlay|channel)" --glob "!openspec/**" --glob "!*.lock"`
      and `rg -n "nix/devenv" --glob "!openspec/**"` are both empty

## 3. Spec and open-change paths

- [x] 3.1 Confirm the delta specs under
      `openspec/changes/distribution-tree/specs/` match the moved paths
      and recipe names; verify
      `openspec validate distribution-tree --strict` reports nothing
      beyond the requirement-length warning `station-deployment`'s
      published requirement already carries on `main`
- [x] 3.2 Update `deploy/…` paths and `just deploy::…` recipes in
      `fleet-roster`, `station-replication`, and `outpost-observability`
      to `distribution/kubernetes/…` and `just dist::kubernetes::…`;
      verify
      `rg -n "deploy/|deploy::" openspec/changes --glob "!archive/**" --glob "!distribution-tree/**"`
      is empty and each change validates no worse than before
      (`station-replication` already trips the requirement-length
      warning on `main`)
- [x] 3.3 Update `nix/channel.nix`, `nix/overlay.nix`, `nix/packages/…`,
      `nix/releases/`, and `nix-pins` references in `library-minting`
      and `self-update-policy` to their `distribution/nix/…` paths and
      `just dist::nix::pins`; verify
      `rg -nP "(?<!distribution/)nix/(packages|releases|overlay|channel|devenv)" openspec/changes --glob "!archive/**" --glob "!distribution-tree/**"`
      is empty and each change validates no worse than before

## 4. Digests and the manifest route

- [x] 4.1 Add `digests: BTreeMap<String, String>` (extension → SHA-256
      hex) to `ManifestTarget` in
      `tooling/xtask/src/releases/manifest.rs`, covering every file the
      run uploads for the target (installers and updater payloads and
      signatures alike), computed from the staged files;
      `Manifest::build` takes the staged directory; verify a unit test
      over a scratch stage asserts every published and updater extension
      of a target has a digest equal to the file's hash
- [x] 4.2 Thread the staged directory into `release-manifest`
      (`tooling/xtask/src/bin/xtask/tasks/release_manifest.rs`) and the
      generated publishing step so the manifest is written from what was
      uploaded; verify the workflow generator tests pass and the
      regenerated workflow is committed
- [x] 4.3 Add the optional `digests` field to `ReleaseManifest` in
      `website/shared/utils/releases.ts` and keep every reader
      compiling; verify the website's typecheck recipe passes and
      `website/shared/utils/releases.test.ts` still passes
- [x] 4.4 Add
      `website/server/routes/api/v1/releases/[channel]/manifest.get.ts`
      streaming the stored object through `readObject` and
      `sendR2Object` with `content-type: application/json` (404 on an
      unknown channel, 404 when the channel has no manifest); verify a
      route test returns a fixture object's bytes unchanged and 404s for
      `foo`

## 5. Rendering

- [x] 5.1 Add `tera` to xtask's dependencies through the workspace
      `Cargo.toml`; verify `cargo build -p xtask` succeeds and
      `cargo deny check` stays green
- [x] 5.2 Author `distribution/channels.toml` — a table per release
      channel (`stable`, `preview`, `nightly`), each mapping `brew`,
      `aur`, `winget`, and `chocolatey` to that release channel's
      package identity
      (`waypoints`/`waypoints@preview`/`waypoints@nightly`;
      `waypoints-bin`/`waypoints-preview-bin`/`waypoints-nightly-bin`;
      `Waypoints.Waypoints`/`.Preview`/`.Nightly`;
      `waypoints`/`waypoints-preview`/`waypoints-nightly`) — and its
      reader in `tooling/xtask/src/dist/`; verify a unit test parses the
      committed file, rejects a table name that is not a `Channel`, and
      reports the listed release channels for a distribution channel
- [x] 5.3 Add `Flavor::executable()` to `tooling/xtask/src/channel.rs`
      (`waypoints`, `waypoints-preview`, `waypoints-nightly`); verify a
      test pins each value to the matching `[[bin]]` name in
      `src-tauri/Cargo.toml`
- [x] 5.4 Implement the render context in `tooling/xtask/src/dist/`:
      `package` (`id` from the registry), `flavor` (`product_name`,
      `identifier` from `src-tauri/res/configs/flavors/<flavor>.toml`;
      `executable` from 5.3), `release` (`tag`, `version` without `v`,
      `series`, and the filter `pkgver`), `artifact.<os>_<arch>.<ext>`
      (`url`, `file_name`, `sha256` from a release manifest); verify
      unit tests cover `pkgver` (`v0.1.0-pre.2` → `0.1.0pre.2`;
      `v0.1.0-nightly.20261116` → `0.1.0nightly.20261116`) and a missing
      digest fails with the artifact named
- [x] 5.5 Add
      `cargo xtask dist render <channel> --flavor <flavor> [--manifest <path|url>]`
      (default `https://waypoints.so/api/v1/releases/<flavor>/manifest`)
      rendering every file under `distribution/<channel>/` — file names
      through the same context as contents — to
      `target/dist/<channel>/<flavor>/`, in tera strict mode, writing
      nothing on failure, and refusing `nix` and `kubernetes` as having
      nothing to render; verify a test renders a fixture twice and the
      outputs are byte-identical under identical names,
      `{{ package.id }}.rb` renders to `waypoints@nightly.rb`, and a
      release channel the registry does not list for the channel is
      refused naming the listed ones
- [x] 5.6 Add `cargo xtask dist check` scanning `distribution/` —
      excluding `distribution/nix/releases/` — for a concrete tag, a
      64-hex digest, or a versioned `/api/v1/releases/` URL; wire
      `just dist::check`; verify a test fixture with a stamped version
      fails naming the file and the committed
      `distribution/nix/releases/nightly.json` does not
- [x] 5.7 Add a release-manifest fixture with digests under
      `tooling/xtask/tests/fixtures/`; verify it round-trips through
      `Manifest` deserialization
- [x] 5.8 Add `*.nuspec` to the XML formatter's includes in
      `.config/treefmt.toml`; verify `treefmt --fail-on-change` is clean
      and `treefmt --tree-root . distribution/chocolatey` (once 8.2
      exists) reports the nuspec as formatted

## 6. Homebrew

- [x] 6.1 Author `distribution/brew/{{ package.id }}.rb` as one package
      manifest with placeholders inside string literals:
      `cask "{{ package.id }}"`, `version "{{ release.tag }}"`,
      `arch arm:`/`os macos: linux:` stanzas, `sha256 arm:` and
      `x86_64_linux:` from the dmg and AppImage digests, one `url` whose
      extension comes from
      `on_system_conditional macos: "dmg", linux: "AppImage"`,
      `livecheck` with `strategy :json` reading `tag` from `/current`,
      `auto_updates true`; `on_macos` with `depends_on macos: :sequoia`,
      `arch: :arm64`, `app`, `uninstall quit:`, `zap trash:` on
      `~/Library/Application Support/<identifier>` and `Caches`;
      `on_linux` with `depends_on arch: :x86_64`,
      `app_image "{{ artifact.linux_amd64.AppImage.file_name }}", target: "{{ flavor.executable }}"`,
      `zap trash:` on `~/.cache`, `~/.config`, `~/.local/share` for the
      identifier; no `license`, no second `url`, no `binary`; verify
      `cargo xtask dist render brew --flavor nightly --manifest <fixture>`
      produces `waypoints@nightly.rb` and treefmt's Ruby formatter
      accepts the package manifest
- [x] 6.2 Add `distribution/brew/justfile` with `audit` running
      `brew style` and `brew audit --cask` against
      `target/dist/brew/<flavor>/*.rb`, by name from a trusted throwaway
      tap, for the host and with `--os linux --arch intel`, where `brew`
      exists and reporting skipped otherwise; register `mod brew` in
      `distribution/justfile`; verify `just dist::brew::audit` passes on
      macOS for all three release channels under Homebrew ≥ 7.0.12

## 7. AUR (after `self-update-policy`)

- [x] 7.1 Author `distribution/aur/PKGBUILD` and
      `distribution/aur/.SRCINFO` (`pkgname={{ package.id }}`)
      extracting the published deb with bsdtar, installing the binary
      under `/usr/lib/{{ package.id }}/`, a
      `/usr/bin/{{ flavor.executable }}` wrapper that execs it with
      `--no-self-update "$@"`, and the deb's desktop entry with its
      `Exec` rewritten to the wrapper; `pkgver` from the filter;
      `sha256sums` from the deb digest; a `pkgdesc` naming the release
      channel; verify
      `cargo xtask dist render aur --flavor stable --manifest <fixture>`
      renders both files
- [x] 7.2 Add `distribution/aur/justfile` with `check` diffing the
      rendered `.SRCINFO` against `makepkg --printsrcinfo` and running
      `namcap` where `makepkg` exists, reporting skipped otherwise;
      register the module; verify the recipe reports skipped on macOS
      and passes in an Arch container

## 8. winget and Chocolatey

- [x] 8.1 Author the package manifests
      `distribution/winget/{{ package.id }}.yaml`,
      `{{ package.id }}.installer.yaml`,
      `{{ package.id }}.locale.en-US.yaml`
      (`PackageIdentifier: {{ package.id }}`,
      `PackageVersion: {{ release.version }}`, `InstallerType: nsis`,
      `Scope: user`, `InstallerSha256` from the exe digest,
      `AppsAndFeaturesEntries` with
      `DisplayName: {{ flavor.product_name }}` and
      `DisplayVersion: {{ release.version }}`; the description says the
      app updates itself after installation); verify renders for all
      three release channels carry the identifier in their file names
      and pass `winget validate` where available, skipped otherwise
- [x] 8.2 Author `distribution/chocolatey/{{ package.id }}.nuspec` and
      `tools/chocolateyinstall.ps1` (`<id>{{ package.id }}</id>`,
      `<version>{{ release.version }}</version>`; `url64` on the
      versioned exe, `checksum64` from the digest,
      `checksumType64 sha256`, `silentArgs /S`, `validExitCodes @(0)`;
      the description says the app updates itself after installation);
      verify renders for all three release channels pass `choco pack`
      where `choco` exists, skipped otherwise
- [x] 8.3 Add `distribution/winget/justfile` and
      `distribution/chocolatey/justfile` with their `check` recipes and
      register the modules; verify each reports skipped on macOS with a
      reason

## 9. Integration

- [x] 9.1 Add a `just dist::check-all` recipe that runs `dist check`,
      renders every package channel for every release channel the
      registry lists against the fixture
      (`cargo xtask dist render-all`), and runs each channel's `check`;
      add a `Distribution` workflow in
      `tooling/xtask/src/workflows/distribution.rs` whose `dist` job
      runs it on `runners::MACOS`, kept out of `Tests` so it is not a
      required check; verify it passes locally, the generator tests
      pass, and the CI log shows `brew audit` ran and the AUR, winget,
      and Chocolatey checks skipped with their reasons
- [x] 9.2 Run `jj fix -s @`, the hook steps, `just check-generated`,
      `just dist::check-all`, and `just dist::kubernetes::lint`; verify
      all green

## Workflow follow-up

- Once a nightly has published with digests and the manifest route is
  deployed: install the rendered nightly cask from a local tap on a
  Linux host with Homebrew ≥ 7.0.12 and verify the AppImage lands in the
  AppImage directory, a desktop entry appears under
  `~/.local/share/applications` with `Exec` pointing at it, the app
  launches from it, and `brew uninstall` removes both.
- A distribute workflow, triggered by a successful release, renders from
  the registry and submits upstream — self-merging pull requests where
  the upstream is ours, and per-upstream cadence rules where it is not;
  a Windows signing identity precedes submitting to winget and
  Chocolatey.
- Archive this change once the first nightly after merge has written a
  release manifest with digests and the `dist` job is green.
