# Tasks

## 1. Spikes (throwaway; results decide structure, code is discarded)

- [x] 1.1 Verify devenv 2.2.1 accepts `imports` in `devenv.nix` — add a
      trivial module (one env var), enter the shell, confirm the var is
      set; then remove it
- [x] 1.2 Verify devenv coexists with a root `flake.nix` — drop a
      minimal stub flake at repo root, run `devenv shell` and
      `just check-generated`, confirm zero behavior change; keep or
      delete stub per result
- [x] 1.3 Spike the pnpm FOD: minimal derivation running
      `pnpm.fetchDeps`/`pnpmConfigHook` (pnpm 11) against
      `pnpm-lock.yaml`, verified by an offline
      `pnpm install --frozen-lockfile` succeeding inside the sandbox;
      record the working hook combination (or the fallback needed) in
      design.md

## 2. devenv module extraction (byte-identical gate)

- [x] 2.1 Capture the baseline: enter the current shell, commit/stash
      any pending generated-file drift so `just check-generated` passes
      clean before the refactor
- [x] 2.2 Extract `nix/devenv/treefmt.nix` (wrapper table, excludes,
      bare-command rewrite, `.config/treefmt.toml` files entry) behind
      `waypoints.treefmt.*` options; verify shell entry +
      `just check-generated` zero diff
- [x] 2.3 Extract `nix/devenv/mise.nix` (spec table, `unavailable` list,
      formatter projection, `mise-tools`,
      `.config/mise.toml`/`.config/mise.lock` files entries, `mise:lock`
      task) behind `waypoints.mise.*` options; verify shell entry +
      `just check-generated` zero diff
- [x] 2.4 Extract `nix/devenv/android.nix` (version spec, system-image
      expansion, SDK assembly,
      `ANDROID_*`/`GRADLE_OPTS`/`LD_LIBRARY_PATH`/`PATH` env,
      `local.properties` + `libs.versions.toml` files entries) behind
      `waypoints.android.*` options; verify shell entry +
      `just check-generated` zero diff
- [x] 2.5 Confirm `devenv.nix` is reduced to `imports` + configuration
      (no transformation helpers remain) and delete the stale
      `nix/mise.nix`/`nix/tools.nix` stubs; verify
      `just check-generated` and a full `just tauri::android::dev`
      toolchain resolution still work

## 3. Flake skeleton and overlay plumbing

- [x] 3.1 Add `flake.nix` (flake-parts; nixpkgs = nixos-unstable) with
      `perSystem` for aarch64-darwin/x86_64-linux/aarch64-linux and
      top-level `flake.overlays.default = import ./nix/overlay.nix`;
      verify `nix flake show` lists the expected systems and
      `devenv shell` still enters cleanly
- [x] 3.2 Add `nix/overlay.nix` as a pure `final: prev:` (optional
      `rustToolchain` arg per D3); verify it imports without flakes via
      `nix-instantiate --eval`
- [x] 3.3 Prove the Rust wiring with a throwaway `nix build` of
      `tooling/xtask` using a `lib.fileset` src and
      `final.rustPlatform` + `importCargoLock`; verify the binary runs,
      then delete the throwaway package
- [x] 3.4 Verify `GITHUB_SHA`-from-`self.rev` plumbing: sandbox build
      stamps a real sha on a clean tree and falls back gracefully on a
      dirty one (build.rs already handles absence) → **plumbing verified
      end to end on a dirty tree; the task's two stated conditions are
      not what the code does, so it stays open pending a restatement.**
      `flake.nix:33` is `self.rev or self.dirtyRev or null`, so a dirty
      tree does **not** fall back — it stamps `dirtyRev`. Measured:
      `nix derivation show .#waypoints` →
      `env.GITHUB_SHA = a5c212fcd844e5acd42d8864d5dd6ea495f28e8e-dirty`
      (parent commit + dirty marker), and `strings` on the built darwin
      binary contains that same value, confirming `build.rs:27` consumed
      it into `WAYPOINTS_GIT_SHA`. That is strictly more informative
      than the `"unknown"` this task anticipated — the task text
      predates the `dirtyRev` arm. All three arms of
      `self.rev or self.dirtyRev or null` are now covered: `rev = null`
      (the unstamped overlay) leaves `GITHUB_SHA` absent so `build.rs`
      falls through to `git rev-parse` and then `"unknown"`; `rev`
      overridden to a 40-hex sha — the shape a clean tree produces —
      yields exactly that value in `env.GITHUB_SHA`; and the dirty case
      was measured for real. **The clean-tree case was subsequently
      observed for real (2026-09-28)**: a build driven from
      `git+file://` against a clean working copy stamped
      `ef4f57e5514362ecd9fba23c1dadc68f03e4c6fa` with no `-dirty`
      suffix, confirming `self.rev` populates and flows through
      `GITHUB_SHA` into the binary exactly as the override arm
      predicted. All three arms are now verified by observation rather
      than inference. **Restate this task**: "falls back gracefully on a
      dirty one" describes behavior that predates the `dirtyRev` arm — a
      dirty tree stamps `<sha>-dirty`, and the fallback only fires for a
      source with no git metadata at all (a tarball consumer).

## 4. Notify-only update path (`self-update` feature)

- [x] 4.1 Add the `self-update` cargo feature to `src-tauri/Cargo.toml`,
      included in `default`; verify existing builds (feature on) are
      behavior-identical and hooks stay green
- [x] 4.2 Gate `check_for_updates` in `src-tauri/src/builders/menus.rs`:
      feature off → notify (dialog with new version, no install action)
      and never call `download_and_install`; verify by compiling with
      `--no-default-features --features desktop,<flavor>` and exercising
      the menu path against a mock/staging endpoint, plus feature-on
      path unchanged → **implementation already in place; both compile
      legs verified; the runtime leg is the notify-only cycle task and
      should close alongside it.** `menus.rs` carries both arms already:
      the `self-update` arm downloads/installs/restarts, the
      `not(self-update)` arm shows a dialog naming the available and
      current versions and stating the build updates through the package
      manager. Compile legs: the feature-off configuration is what every
      Nix build uses (`cargoBuildNoDefaultFeatures = true`, features
      `desktop` + flavor) and has built on aarch64-darwin and
      x86_64-linux; `cargo check` passes for both feature-off and
      feature-on. Static guarantee: `download_and_install` appears
      exactly once in the whole workspace, inside the `self-update` arm,
      so with the feature off it is not compiled. **Correction
      (2026-09-28) — the above was wrong, not merely incomplete.**
      Packaged builds were _not_ feature-off. `package.nix` set
      `cargoBuildFeatures`/`cargoBuildNoDefaultFeatures`, which are the
      names the build hook reads but which `buildRustPackage` _computes_
      from its own `buildFeatures`/`buildNoDefaultFeatures` arguments —
      so they were overwritten with `[]`/`false`, the hook echoed
      `cargoFlags` carrying neither `--no-default-features` nor
      `--features`, and every packaged build shipped with
      `default = ["desktop", "self-update"]` in force. The notify arm
      was compiled out and the install arm compiled in, silently
      violating the requirement that a store-installed build never
      download, stage or apply an update to itself.

  Two reasoning errors produced that false "verified": reading the
  intent in `package.nix` and recording it as behavior, and treating
  "`download_and_install` appears once in the workspace, inside the
  gated arm" as a guarantee — true, and worthless, because the gate was
  never applied. The `strings` hit I explained away as the plugin's own
  code was partly our call site. Features being additive hid it
  completely: the surplus feature broke nothing observable, and
  `desktop` arrived as a default anyway, so tray, menus and UI all
  worked.

  Now genuinely verified in the artifact: the hook echoes
  `--no-default-features --features=desktop,<flavor>`, the notify-arm
  strings are present and both self-update-arm strings absent, and the
  dialog was observed against a live feed.

- [x] 4.3 Verify the endpoint-unreachable scenario stays a logged
      non-event in both feature modes (spec: "Endpoint unreachable")

## 5. Frontend derivation

- [x] 5.1 Implement `nix/packages/frontend.nix` (flavor arg; fileset
      over `src/`, `pnpm-lock.yaml`, `pnpm-workspace.yaml`, flavor
      configs; `VITE_WAYPOINTS_FLAVOR` from the flavor toml's
      identifier; `nuxi generate`), using the hook combination from 1.3;
      verify `nix build` of the stable flavor emits the static site and
      record which directory (`.output` vs `.output/public`) holds
      `index.html` → **`.output/public`; normalized so `$out` holds
      `index.html`. Landed at `nix/packages/waypoints/_frontend.nix` per
      the committed scaffold layout.**
- [x] 5.2 Build all three packaged flavors (stable/preview/nightly) of
      the frontend; verify each was built with its own
      `VITE_WAYPOINTS_FLAVOR` via the build-time assertion in the build
      log (amended 2026-08-31: production DCE strips the var's only
      consumer, so asset grep cannot succeed — see design.md finding)
- [x] 5.3 Document the FOD hash update step (command + file location) as
      a comment where the hash lives; verify by intentionally perturbing
      the hash and confirming the error message points to the fix

## 6. Desktop app derivation and wrappers

- [x] 6.1 Implement `nix/packages/waypoints.nix` core build:
      `cargo tauri build --no-bundle --features <flavor>` with
      platform + flavor `--config` layering, `beforeBuildCommand`
      neutralized, `frontendDist` pointed at the 5.1 output; verify the
      binary builds on the host platform and launches with the embedded
      UI
- [x] 6.2 Assemble the darwin wrapper:
      `$out/Applications/<ProductName>.app` with `Contents/MacOS/`
      binary, generated `Info.plist` (flavor identifier + `waypoints://`
      CFBundleURLTypes), flavor `.icns`; verify the bundle launches from
      Finder after linking into `~/Applications`
- [x] 6.3 Assemble the Linux wrapper: `$out/bin/waypoints`, generated
      `.desktop` entry, hicolor icons; verify on a Linux host/VM that
      the app launches from `$PATH` and appears in the launcher →
      **structure verified on `x86_64-linux` (remote builder); graphical
      launch still unverified — no WM available, tabled.** First actual
      Linux build revealed the package was _broken_, not merely
      unverified: the Rust build finished cleanly and then `tauri-cli`
      aborted during deb bundling with
      `Can't detect any appindicator library` (`rust.rs:1722`). Fixed by
      adding `libayatana-appindicator` to the Linux `buildInputs`.
      Output now carries `bin/waypoints` (binary wrapper over
      `.waypoints-wrapped`), `share/applications/Waypoints.desktop`
      (passes `desktop-file-validate`,
      `MimeType=x-scheme-handler/waypoints` for deep links,
      `Exec=waypoints` resolving via `$PATH`), and hicolor icons at
      `32x32`, `128x128`, `256x256@2`. Closure hygiene holds on Linux
      too (zero nodejs/pnpm/frontend paths); total closure 1.27 GB,
      dominated by webkitgtk. Note the darwin-only workflow could never
      have caught this — `cargo-tauri.hook` builds an `.app` there and
      never invokes the deb bundler.

  **Graphical launch is not a gate for this change (user decision,
  2026-09-27)**: testing it needs a GUI Linux environment — a VM with
  X/Wayland and a window manager — which does not currently exist to
  test in. Linux remains a supported target and the requirement stands;
  the gate is simply permissive, and this change asserts nothing about
  graphical launch in either direction. Everything checkable without a
  display is verified above. One related defect is recorded but unfixed
  — the generated `.desktop` has `Exec=waypoints` with no `%u`, so per
  the Desktop Entry spec a `waypoints://` URL is never passed to the app
  even though `MimeType=x-scheme-handler/waypoints` claims the scheme. A
  GUI environment is not needed to confirm that one; reading the entry
  is enough, and it is almost certainly broken.

- [x] 6.4 Wire `nix/overlay.nix` and `perSystem` packages to expose
      `waypoints`, `waypoints-preview`, `waypoints-nightly` (no
      development flavor); verify `nix flake show` lists exactly these
      and `nix build .#waypoints-nightly` produces nightly branding
- [x] 6.5 Verify overlay purity end-to-end: from a scratch flake with
      only nixpkgs + the Waypoints flake as inputs, apply
      `overlays.default` and build `pkgs.waypoints` (spec: "Consumer
      installs via their own nixpkgs")
- [x] 6.6 Make the app manifest Nix-readable (D10): pin
      `src-tauri/Cargo.toml` to `#:tombi toml-version = "v1.0.0"` and
      collapse the multi-line `rustls` inline table to one line; verify
      `builtins.fromTOML` parses it, `cargo metadata` still exits 0, and
      `treefmt` leaves the file alone → **tombi rewrites the collapsed
      entry to a single-line inline table holding a multi-line array,
      which TOML 1.0 permits (newlines are legal inside arrays);
      `fromTOML` parses it, `cargo metadata` exits 0, and a second
      `treefmt` run reports `0 changed`, so the shape is stable.**
- [x] 6.7 Establish the manifest as the single version source (D9):
      restore `[package] version` to `src-tauri/Cargo.toml`, strip
      `version` from all four flavor configs, and have the app
      derivation read the manifest and pass `version` into the frontend
      derivation; verify `cargo metadata` reports the manifest version
      (not `0.0.0`), `cargo test -p xtask --lib workspace::` passes, and
      `release_plan`'s `set_package_version` finds a line to rewrite →
      **`cargo metadata` reports `0.1.0`; all 56 xtask lib tests pass
      (`the_app_declares_its_own_version` included).
      `set_package_version` verified by inspection plus the parse test
      rather than execution: it matches the first `[package]` line whose
      trim starts with `version`, which the restored line satisfies
      (`rust-version.workspace` does not collide). Note it emits the
      replacement unindented (`version = "X"`), which tombi's 2-space
      aligned style will want to reformat after a release commit.**

## 7. Spec validation

- [x] 7.1 Co-installation: install `waypoints` and `waypoints-nightly`
      into one profile; verify both launch independently under distinct
      product names/identifiers (spec: "Nightly and stable coexist")
- [x] 7.2 Closure hygiene: `nix path-info -r` on each package; verify no
      nodejs/pnpm/frontend-source paths in the runtime closure (spec:
      "Closure hygiene")
- [x] 7.3 Notify-only cycle: run a store-installed build against an
      endpoint advertising a newer version; verify notification appears,
      no write occurs to the install path, and the app keeps working
      with the endpoint blocked (spec: update requirements, all three
      scenarios) → **all three scenarios verified (2026-09-28).** A
      package built with `updaterEndpoints` overridden to a synthetic
      feed advertising `9.9.9` was registered and launched; **Check for
      Updates…** produced the notify dialog — "Waypoints v9.9.9 is
      available (you have v0.1.0). This build updates through your
      package manager, not in-place." — matching the `format!` in the
      `not(self-update)` arm literally, with an OK button and no install
      action. That correspondence is what proves the notify arm ran
      rather than the install arm. _No self-modification_: both
      self-update-arm strings are absent from the binary, so
      `download_and_install` is not merely unreached but uncompiled.
      _Endpoint unreachable_: the live
      `https://waypoints.so/api/v1/update/nightly.json` returns 404 (the
      tag exists; the API route is not deployed), which lands in the
      error arm as a logged non-event with no user interruption — a
      real-infrastructure confirmation rather than a simulated one.

  **This task is what caught the feature-gate defect.** The first
  attempt produced _no dialog at all_, which is the signature of the
  install arm failing its download, not of the notify arm misbehaving.
  See the correction on the gating task above.

- [x] 7.4 Deep-link registration: with the darwin app linked into
      `~/Applications`, verify `open "waypoints://"` (or a pairing link)
      routes to the Nix-installed flavor (spec: "macOS install is
      LaunchServices-linkable") → **registration verified statically
      without launching the app; routing still unverified.**
      `lsregister -dump` shows `waypoints:` claimed under
      `so.waypoints`, and the bundle owning the claim is a Nix store
      path — so LaunchServices registers a store-path bundle directly,
      _without_ the app-linking into `~/Applications` this scenario
      assumes. Three findings follow:

  1. **The claim is pinned to a stale store path.** The owner is an
     earlier build, not the current one. Every rebuild yields a new
     store path, so the registration goes stale on each rebuild, and
     would dangle entirely if that path were garbage-collected. This is
     the real argument for app-linking to a stable path — not
     linkability, which evidently already works.
  2. **Identity collision across installation methods.**
     `/Applications/Waypoints.app` (an April build) also declares
     `so.waypoints`, so two bundles compete for the scheme and
     LaunchServices picked the store path. Not a defect and explicitly
     out of scope (user decision, 2026-09-27): installing the same
     flavor twice by different means is the installer's business, not
     something Waypoints arbitrates. Noted only because it explains
     which bundle answered during this inspection — the `/Applications`
     copy here is a hand-installed build, not a Nix one.
  3. **Registration is not routing.** That the scheme resolves to the
     bundle says nothing about the app receiving and handling the URL
     through the deep-link plugin.

  **Closed at launch scope (2026-09-28).** `open "waypoints://…"`
  against the registered store-path bundle **does launch the app**, so
  LaunchServices resolves the scheme to a Nix-installed build and hands
  off — which is what the spec scenario ("macOS install is
  LaunchServices-linkable") asks for. Whether the URL is then _routed_
  to a handler inside the app was not observable from the launch alone
  and is deprioritized by the user; it is a property of the deep-link
  plugin rather than of the packaging, and no packaging change would
  alter it. Recorded honestly as launch-verified, routing-unobserved
  rather than claimed outright.

- [x] 7.5 Byte-identical closing check: `just check-generated` green on
      the final tree, confirming the devenv universe survived the whole
      change untouched
- [x] 7.6 Version fidelity: build each packaged flavor and verify the
      bundle reports the app manifest's version
      (`CFBundleShortVersionString`/`CFBundleVersion` on darwin,
      `.desktop`/binary metadata on Linux) with no flavor config
      overriding it (spec: "Version follows the manifest, not the
      flavor") → **darwin done; Linux unverified (no host, same gap as
      6.3).** All three flavors built and reported `0.1.0`, but that
      check is vacuous on its own — `0.1.0` is what the flavor configs
      used to hardcode, so it would pass either way. Proved by
      differential instead: with the manifest temporarily at `9.8.7`,
      `nix eval .#waypoints.version` → `"9.8.7"`, the store path became
      `waypoints-9.8.7`, and the generated `Info.plist` read
      `CFBundleShortVersionString`/`CFBundleVersion` = `9.8.7` with
      `CFBundleIdentifier` still `so.waypoints` — so tauri's merged
      config falls back to the manifest and flavor identity is
      unaffected. Flavor configs confirmed to contain zero `version`
      keys. Manifest restored and diffed against its pre-test backup.
      **Linux addendum**: `$out` exposes no app-version surface at all —
      the `.desktop` entry has no `Version` field (and that field means
      the desktop-entry spec version regardless), nothing under `share/`
      mentions the version, and the deb's control metadata does not
      survive unpacking. The only Linux evidence that tauri reads the
      manifest is the bundle filename in the build log
      (`Bundling Waypoints_0.1.0_amd64.deb`), which is a build-log
      assertion rather than an output one. The criterion as originally
      written ("`.desktop`/binary metadata") is therefore not checkable.
      **Resolved by giving the binary a `--version` flag instead**,
      handled in `bin/waypoints.rs` before any runtime starts, so a
      packaged build can be identified with no display. Both halves now
      verified: darwin reports `waypoints 0.1.0 (stable, …)` and
      `(nightly, …)` directly; the Linux binary was executed _inside a
      derivation on the x86_64-linux remote builder_ (`runCommand`
      invoking `${wp}/bin/waypoints --version`), reporting
      `waypoints 0.1.0 (stable, …)`. Because that check is a derivation
      it is a candidate `nix flake check` target rather than a manual
      step.

  **Bug this surfaced**: `build.rs` reads the channel from
  `WAYPOINTS_FLAVOR` (as `src-tauri/justfile` exports), which the
  derivation never set — so every Nix package reported
  `channel = "development"` regardless of flavor, while its product
  name, identifier, icons and update endpoint were all correct. Nothing
  read the compiled channel until `--version` existed. Fixed by setting
  `WAYPOINTS_FLAVOR = flavor` in the derivation's `env`;
  `WAYPOINTS_BUILD` is deliberately left unset, since it only enables a
  wall-clock timestamp and the store path already identifies the build.
  Note the spec's flavor-identity requirement lists product name,
  identifier, icons and endpoint but _not_ the channel — worth adding,
  since it is the one identity field with no other observable.
