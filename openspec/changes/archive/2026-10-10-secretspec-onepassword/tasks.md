## 1. Vault fixes (outside the repo)

- [x] 1.1 Add a base64-encoded text field (`base64`) to the
      `Android Keystore` item; verified by resolving it through a
      scratch manifest with `encoding = "base64"` and `as_path = true`:
      the delivered file is 1130 bytes and `cmp` against the attached
      `waypoints.jks` (fetched with `op read --out-file`) reports them
      identical
- [x] 1.2 Verified by the maintainer (2026-10-10) in 1Password's admin
      console: the `Website` environment's service account lists
      `wp-web` alone

## 2. Manifest

- [x] 2.1 Keep the `op` (`onepassword+token://wp-prod`) and `op-web`
      (`onepassword+token://wp-web`) aliases already in the working
      copy, add `sops-web` (`sops://website/secrets.sops.yaml`), and
      keep `sops`; verify `secretspec check --profile automation`
      resolves both botswain secrets through `op`
- [x] 2.2 Rewrite every `release` and `automation` secret from `ref` to
      `refs` with both coordinate sets from design D8, point
      `[profiles.release.defaults].providers` at `op`, and drop
      `encoding` from `GOOGLE_PLAY_JSON_KEY_PATH`; verify
      `secretspec check --profile release --scope <s>` reports every
      secret found for each of `macos`, `linux`, `windows`, `android`,
      and `ios`
- [x] 2.3 Verified by the maintainer (2026-10-07):
      `SECRETSPEC_PROVIDER=sops secretspec check --profile release --scope macos`
      reports 5 found, 0 missing from the local `secrets.sops.yaml`
      after re-keying. The agent session has no age identity, so this
      ran in the maintainer's shell
- [x] 2.4 Remove `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`,
      `APPLE_DISTRIBUTION_CERTIFICATE`, `APPLE_DISTRIBUTION_PASSWORD`,
      and `APPLE_DISTRIBUTION_PROFILE` from `default` and `release`;
      verify every remaining `release` secret appears in at least one
      `[scopes.*]` list and an unscoped
      `secretspec check --profile release` fails only on the inherited
      `GH_TOKEN` and `WP_BOTSWAIN_*`. **Revisited 2026-10-09**: the
      first nightlies to reach Apple showed those five were the only
      code-signing material the pipeline had, and they had never been in
      the `macos`/`ios` scopes — macOS bundles were built unsigned and
      un-notarized, and iOS could not export. Four return under the
      names Tauri reads and now sit in their scopes:
      `APPLE_CERTIFICATE`/`_PASSWORD` (Developer ID Application, macOS)
      and `IOS_CERTIFICATE`/`_PASSWORD` (Apple Distribution, iOS), each
      a base64 `.p12` plus password, verified to open with
      `openssl pkcs12 -legacy`. Still outstanding for iOS: the "Apple
      Distribution Certificate" item currently holds the Developer ID
      certificate again (same fingerprint as the macOS one) and needs an
      actual Apple Distribution certificate; and `IOS_MOBILE_PROVISION`
      needs one App Store profile per bundle ID (`so.waypoints`,
      `.preview`, `.nightly`) with `xtauri` selecting by flavor
- [x] 2.5 Set `inherit = false` on `automation`, giving its two secrets
      their descriptions inline; verify
      `secretspec check --profile automation` lists exactly
      `WP_BOTSWAIN_APP_ID` and `WP_BOTSWAIN_PRIVATE_KEY`
- [x] 2.6 Add the `website` profile per design D9 — ten secrets with
      `refs` for `op-web` and `sops-web`, `inherit = false`,
      `required = true`, `providers = ["op-web"]`; verified
      `secretspec check --profile website` reports all ten found from
      the vault. The `sops-web` half is covered by 2.3's
      maintainer-shell note
- [x] 2.7 Verify the delivered files are exact: through
      `secretspec run --profile release --scope android -- sh -c 'wc -c < "$GOOGLE_PLAY_JSON_KEY_PATH"; wc -c < "$ANDROID_KEYSTORE"'`
      expect 2232 and 1130 bytes, and through `--scope macos` that
      `APPLE_API_KEY_PATH` is 257 bytes with a
      `-----BEGIN PRIVATE KEY-----` header
- [x] 2.8 Run `treefmt` over the manifest and verify `prek run` is green

## 3. Workflow generator

- [x] 3.1 In `tooling/xtask/src/tasks/workflows/_helpers.rs`, remove
      `SECRETSPEC_PROVIDER` from `named_workflow`, delete the
      `SOPS_AGE_KEY` handle and env pair, and add a `Profile` enum
      carrying the `op` alias, the `OP_SERVICE_ACCOUNT_TOKEN` secret,
      and each profile's environment (`App Release`, `CI`); verified
      `cargo check -p xtask` is clean
- [x] 3.2 In `_steps.rs`, make `SecretSpec` steps and the platform
      `build` step set `SECRETSPEC_PROVIDER` and
      `OP_SERVICE_ACCOUNT_TOKEN` through one `helpers::resolving` so
      neither can be set alone; verified by regenerating and reading the
      YAML that every `secretspec` step and every `build-recipe` step
      carries both and nothing else does
- [x] 3.3 Set `environment:` to `App Release` on every build job (which
      also runs the mobile publish) and to `CI` on the devenv-update
      job; verified the generated `release-*.yaml` build jobs declare
      `App Release`, `devenv-update.yaml` declares `CI`, and
      `release-plan.yaml`, `pull-request.yaml`, `check-generated.yaml`,
      and the create/publish-release and nightly planner jobs declare
      none. Corrected from the plan: `release-plan` and the nightly
      planner mint refs with `GITHUB_TOKEN` and resolve no vault secret,
      so the spec's own rule — no environment without a resolving step —
      keeps them out
- [x] 3.4 Add a generator test asserting that every job containing a
      step that sets `OP_SERVICE_ACCOUNT_TOKEN` declares an environment,
      that no job without one declares an environment, that provider and
      credential always travel together, and that no
      environment-declaring job restores a cache; verified
      `cargo test -p xtask` passes
- [x] 3.5 Run the `devenv-update` export step inside `devenv shell` so
      `secretspec` and `op` come from the same place as the regenerate
      step before it; verified in the generated YAML that the command is
      `devenv shell -- secretspec export …` and the step env carries the
      reason, alias, and token only. Measured that `devenv shell`
      preserves an outer `SECRETSPEC_PROVIDER`, so the step env suffices
- [x] 3.6 Regenerate with `cargo xtask workflows`; verified
      `rg -n "SOPS_AGE_KEY|SECRETSPEC_PROVIDER: sops" .github/workflows`
      is empty, no workflow has a top-level `env.SECRETSPEC_PROVIDER`,
      and `just check-generated` passes. zizmor gained six
      `cache-poisoning` findings on the preview and stable _test_ jobs:
      declaring an environment anywhere makes zizmor treat the workflow
      as publishing. Those caches save only from `main` and the jobs
      publish nothing, so `.github/zizmor.yml` ignores the audit for the
      two workflows, with the generator test guarding that no publishing
      job restores a cache

## 4. Recipes

- [x] 4.1 In `src-tauri/.just/macOS.justfile`, `android.justfile`, and
      `iOS.justfile`, extend the `env -i` whitelists to forward
      `SECRETSPEC_PROVIDER`, `OP_SERVICE_ACCOUNT_TOKEN`,
      `SOPS_AGE_KEY_FILE`, and `SOPS_AGE_KEY`, each defaulting to empty
      (measured: secretspec treats an empty provider as unset); verified
      `SECRETSPEC_PROVIDER=env just tauri::macos::build-nightly` fails
      inside the scrub with `required but not set` before any build
      starts
- [x] 4.2 Dropped (2026-10-10). The maintainer keeps every secret in
      1Password and has no use for a sops-backed clean-room build; a
      contributor without vault access would point the same declarations
      at their own 1Password account rather than at a sops store. The
      `sops` provider stays in the manifest as the documented
      alternative, exercised by 2.3
- [x] 4.3 Rewrite `website/justfile`'s `gen-dev-vars` over
      `secretspec export --profile website --format dotenv --reason "…"`,
      dropping the `SOPS_AGE_KEY` guard; verified the rendered
      `.dev.vars` carries exactly the ten keys and the umask/tmp/move
      sequence is intact. `nuxi dev --dotenv .dev.vars` was not
      exercised — the dotenv format is `KEY=value` lines, which is what
      the old `yq … @json` form produced
- [x] 4.4 Rewrite `secrets-push` over
      `--format json | wrangler secret bulk` and `secrets-export` over
      `--format shell`, each with a reason; verified
      `eval "$(just website::secrets-export)"` exports exactly the ten
      names. `secrets-push` is not run here — it writes the production
      Worker — and is covered by 7.3
- [x] 4.5 Verified `secretspec run --profile website -- true` without a
      reason is refused with the `require_reason` message

## 5. Toolchain

- [x] 5.1 In `devenv.nix`, add `op` (`pkgs._1password-cli`,
      `aqua:1password/cli`, base membership) and declare `sops` and
      `age` shell-only (`envs = null`); verified a shell entry
      regenerates `.config/mise.toml` with `aqua:1password/cli` present,
      no `sops` or `age` in any `.config/mise.*.toml`, and
      `which sops age op` all resolving inside the shell
- [x] 5.2 Ran `just mise-lock` (with `GH_TOKEN` from `gh auth token`);
      verified `.config/mise.lock` carries `op` entries for linux-x64,
      linux-arm64, macos-x64, macos-arm64, and windows-x64, and
      `just mise-lock-check` exits 0. `just check-generated` reports
      stale until the regenerated projection is committed, which it now
      is

## 6. Take the sops files out of version control

- [x] 6.1 Added `secrets.sops.yaml` and `website/secrets.sops.yaml` to
      `.gitignore` and untracked both with `jj file untrack`; verified
      `jj file list` no longer matches them while both remain on disk at
      their original sizes. Decryption with the maintainer's key is
      2.3's check
- [x] 6.2 Removed the `waypoints-ci` recipient from `.sops.yaml`
      (verified `rg waypoints-ci` across the tree is empty); the
      maintainer ran `sops updatekeys` on both local files (2026-10-07),
      each dropping the CI recipient, and 2.3 confirms the root file
      decrypts afterwards
- [x] 6.3 Landed groups 2 through 6 as one commit per group, plus one
      for the devenv-provider decision (design D12) found during
      verification; `just check-generated`, `cargo test -p xtask`, and
      clippy are green on the committed tree and no sops reference
      remains outside the local-store plumbing. Original wording: land
      groups 2 through 6 as one commit per group (the maintainer asked
      for reviewable steps rather than one change), each with per-commit
      hooks green; verify the combined `jj diff --stat main..@` touches
      the manifest, `.gitignore`, `.sops.yaml`, generator, workflows,
      recipes, devenv config, mise projection, and the two untracked
      files, and nothing else. The intermediate commits are not
      individually coherent for CI — the manifest points at the vault
      before the workflows carry the token — which is acceptable because
      nothing between them is pushed

## 7. Cutover

- [x] 7.1 Dispatched `devenv-update` (run 38057238161, 2026-10-10):
      resolved the automation profile from the vault under `CI`, minted
      the wp-botswain token, and opened PR #142 (`devenv.lock` only),
      closed after review as validation. Three fixes on the way: the
      stock runner ran out of disk realising the shell (reclaim first,
      and the Android emulator and its ~20 GB of system images became an
      opt-in `emulator` devenv profile); and `devenv shell` honours
      `SECRETSPEC_PROVIDER` while resolving its own profile before the
      shell exists, so the step now passes `--provider op` on the
      command and keeps only the credential in its env — a workaround;
      the durable fix is the default profile's provider (see the
      maintainer's note on making `op` the default). The app also needed
      an installation on `jmuchovej/waypoints` with Contents raised to
      write
- [x] 7.2 Verified across nightly dispatches 37957668327 through
      38019164524: every platform's `build-recipe` resolves its scope
      from the vault under `App Release`; macOS signed and notarized,
      Linux and Windows green; iOS reaches TestFlight and Android the
      Play internal track (run 38008476147, both `publish-mobile-app`
      steps green). Along the way: fastlane needed the ipa path, App
      Store Connect requires the iOS 26 SDK (runner moved to `macos-26`,
      with Tauri's `$(DEVELOPER_DIR)` toolchain path for the Swift
      compatibility libraries) and rejects parenthesised executable
      names (flavor label moved to `CFBundleDisplayName`), Play requires
      an RSA upload key (keystore regenerated) and the Android Developer
      API enabled; and build-only dispatches now stamp real version
      numbers while their store uploads are gated on the tag, so
      `0.1.0 (2026.10.10)` shows on both stores
- [x] 7.3 Verified by the maintainer (2026-10-10):
      `just website::gen-dev-vars` under `sops-web` writes the same ten
      keys as the vault run. `secrets-push` is deliberately not part of
      cutover: the Worker already holds its secrets, and the recipe's
      `wrangler secret bulk` half is exercised at the next rotation
- [x] 7.4 The maintainer removed both repo-level secrets (2026-10-10);
      verified `gh secret list` is empty while `App Release`, `CI`, and
      `Website` each still carry `OP_SERVICE_ACCOUNT_TOKEN`. The 7.1
      dispatch ran after the removal and succeeded
- [x] 7.5 The maintainer retired the `waypoints-ci` identity
      (2026-10-10); `.sops.yaml` is removed with it, since its only
      remaining recipient was the maintainer's personal key, and
      `rg waypoints-ci` matches nothing outside this change's planning
      text
