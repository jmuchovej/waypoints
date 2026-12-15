## 1. Early-init settings

- [x] 1.1 Commit `.config/miserc.toml` carrying only the discovery keys
      mise honours there (`auto_env`, `env_conf_d`); verify
      behaviourally against a control that the file is read — an
      `env = [...]` entry loads the named config, and removing the file
      stops it
- [x] 1.2 Move `[settings]` — `experimental`, `lockfile`,
      `idiomatic_version_file_enable_tools`, `locked`,
      `locked_verify_provenance`, `minimum_release_age` — into a
      hand-maintained `.config/mise/conf.d/base.toml` carrying
      `#:schema`, and drop it from the projection; verify each reads
      back in force, `idiomatic_version_file_enable_tools` behaviourally
      via `mise ls --current` resolving `rust` from
      `rust-toolchain.toml`, and verify treefmt lints the new file
      rather than skipping it as it must skip generated `mise.toml`.
      Omit `safe`: mise refuses it outside a global config
- [x] 1.3 Confirm `locked = true` does not break a cold `mise install` —
      verified in a scratch clone with an isolated `MISE_DATA_DIR`:
      `mise install --dry-run` resolves all 33 tools and exits 0. Note
      that `.config/mise/mise.lock` must ship alongside
      `.config/mise.lock`: `rust` reaches mise through
      `rust-toolchain.toml` rather than `[tools]`, its lock entry lands
      in the conf.d lockfile, and omitting it fails the install with
      `rust@stable is not in the lockfile`. A real provenance-checked
      install was not exercised — no GitHub token is available and the
      anonymous quota is spent; that is 7.6's job

## 2. Declare environments and dependencies

- [x] 2.1 Add a `waypoints.mise.environments` attrset declaring `xtask`,
      `test`, `format`, `build-desktop`, `build-mobile`, and
      `development`, each with a `composes` list defaulting to `[ ]`;
      verify `nix flake check` passes with all of them empty. The set
      changed in 5.2 once the audit was in: `format` became `devtools`
      and `website` joined — see D2
- [x] 2.2 Add `envs` to `tool-type` as a
      `listOf (enum <declared environment names>)` defaulting to `[ ]`.
      Note that nix forces an option's type only when the value is read,
      so while nothing consumes `envs` a bogus name evaluates clean —
      observed. The enum becomes protective once 3.1 computes membership
      from it; the negative case is verified there
- [x] 2.3 Add `depends` to `tool-type` as a list of module-level tool
      names, projected into the mise entry as mise's displayed names
      with any `core:` prefix stripped; verify `gem:rufo` renders
      `depends = [ "ruby" ]` while the config key stays `core:ruby`
- [x] 2.4 Assert that every `depends` entry names a declared tool;
      verified against a misspelled dependency, which fails with
      `waypoints.mise.tools.rufo.depends: no projected tool named ``rubby``.`
- [x] 2.5 Declare the real dependencies — `gem:fastlane` and `gem:rufo`
      on `ruby`, `npm:oxfmt` and `npm:wrangler` on `node` — and verify
      `mise ls --current` still resolves every tool with the base config
      unchanged otherwise

## 3. Generate the environment files

- [x] 3.1 Compute each environment's membership as the transitive
      closure of its declared members over `depends`, and verify by
      unit-checking that an environment containing only `gem:fastlane`
      yields both `fastlane` and `ruby`. **Reverted — the closure is now
      an assertion (D4).** Growing the set made an environment's
      contents differ from what it declared, and it computed nothing
      anyway once `node` and `ruby` carried the explicit `envs` they
      need to stay out of the base. Verified in the other direction
      instead: dropping `devtools` from node's `envs` fails evaluation
      with
      ``waypoints.mise.devtools: `npm:oxfmt` depends on `core:node`, which is not a member. Add `"devtools"` to that tool's `envs`.``
- [x] 3.2 Expand `composes` so an environment's membership includes
      every member of the environments it composes, transitively; verify
      `development` declared as composing the other five yields their
      union. **Reverted with `development` itself (D3).** `composes` had
      one user and that user had one member; `MISE_ENV` already composes
      at selection, so a union config only restated what the caller
      says. `environments` is a plain list of names now
- [x] 3.3 Derive `files` so the base entry is joined by
      `.config/mise.<env>.toml` and a seeded `.config/mise.<env>.lock`
      for each environment with at least one member; with all tools
      still defaulting to base, verify no environment file is emitted.
      **Revised: every declared environment is generated, member or
      not.** `build-desktop` became empty once the base carried the
      common working set, and skipping its file would make the workflow
      wiring conditional on what a lane currently holds. Now every build
      job carries the same `MISE_ENV` shape, and a future
      desktop-specific tool lands in a file the jobs already select.
      Verified mise loads an empty `[tools]` without complaint —
      `mise config` lists it as `(none)`
- [x] 3.4 Keep `settings`, `min_version`, and `[env]` (including the
      `_.file` pointer at `.env`) in the base only — environment files
      carry `[tools]` and nothing else; verify by inspecting a generated
      environment file once section 5 populates one
- [x] 3.5 **Moved to group 6.** Deleting `[vars].WAYPOINTS_FORMATTERS`
      breaks `cargo xtask workflows` — `utils::mise::var` errors when
      the key is absent — and `just check-generated` runs that very
      command, so the projection edit cannot be verified before 6.1
      removes the reader. Land both together. Landed with 6.1: the
      `[vars]` table is gone from the projection and the base config is
      now `min_version` plus `[env]` alone
- [x] 3.7 Prune environment configs whose environment no longer has
      members. devenv's `files:cleanup` cannot do this: it removes a
      file it has stopped generating only when that file is a symlink
      into the nix store, and the environment configs are
      `copyMode = "copy"` because CI reads their contents. A
      `mise:prune-environments` task removes any
      `.config/mise.<name>.{toml,lock}` outside the set devenv expects;
      verified that planted strays are removed, that a populated
      environment's files survive alongside them, and that emptying an
      environment cleans up its files
- [x] 3.6 Add the generated `.config/mise.*.toml` files to
      `.config/treefmt.toml`'s excludes and narrow the `[[schemas]]`
      glob in `.config/tombi.toml` to the hand-edited configs only;
      verify `just check-generated` converges across two consecutive
      shell entries. Schemas serve LSP-assisted edits — hand or agent —
      so generated files do not want one; a malformed tool table is
      caught by mise parsing it or failing loudly, which is the
      touchpoint that motivates generating it at all. Without the
      exclusion tombi indents `[tools]` entries while devenv writes them
      flush-left, and the check never converges

## 4. Lock verification vs regeneration

- [x] 4.1 Replace `sync-mise` with a hand-invoked
      `tooling/bin/mise-lock`. It lives there rather than
      `nix/devenv/bin` because that directory is for scripts nix deploys
      as devenv tasks, and this is no longer one; `tooling/bin` is on
      PATH, so `mise-lock` runs directly as well as through
      `just mise-lock`
- [x] 4.2 Remove the lock task from devenv entirely rather than
      converting it to a verifier. Verified no remaining task writes a
      lockfile — `mise:prune-environments` is the only mise task left —
      and that two consecutive shell entries leave every lockfile
      byte-identical
- [x] 4.3 Add a `just mise-lock` recipe that refreshes every
      environment's lockfile, mapping `GH_TOKEN` to `GITHUB_TOKEN`;
      verified it refuses with rc=1 and a stated reason when no token is
      present
- [x] 4.4 **Dropped — the check was not worth its weight.**
      `locked = true` already refuses an install the lockfile does not
      cover, on whichever platform is short, and `check-generated`
      already fails on any lockfile diff; a local check could only add
      noticing before a push that some other platform is short. Against
      that, it needed a hand-maintained expected-platform set and an
      exemption table, and `mise lock` cannot even act on its findings —
      it refreshes the platforms a lockfile already carries and will not
      add one, so the remedy the check recommended could not fix what it
      reported. `mise lock --platform` is how a platform gets added, and
      `--dry-run --json` is how mise reports its own view without
      parsing anything
- [x] 4.5 **Dropped with 4.4.** Recorded for the record: the check did
      work — truncating a lockfile produced
      `cargo-deny is not locked at all` and `just missing macos-arm64`
      at rc=1 — and the test was only possible after 4.2, because while
      the task still regenerated on entry it overwrote the truncation
      before the check could read it
- [x] 4.6 Only the PR body needed changing. `paths()` already chains
      `context.devenv_files` from `devenv info`, so the commit file list
      was derived all along and picks up each new environment config and
      lockfile without an edit

## 5. Partition the tool set

- [x] 5.1 Read each generated job in `.github/workflows/` and record
      which tools it actually invokes; produce that job→tool mapping as
      the input to the partition rather than assigning `envs` by
      intuition. Traced each job's `run:` steps through the `just`
      recipes and `treefmt.toml` they reach. The mapping:

  | job (workflow)                             | installs mise?                               | tools it actually invokes                                                 | environment              |
  | ------------------------------------------ | -------------------------------------------- | ------------------------------------------------------------------------- | ------------------------ |
  | `check-generated` (check-generated)        | no — nix + `nix profile install devenv just` | none through mise                                                         | none                     |
  | `devenv-update` (devenv-update)            | no — nix + devenv                            | none through mise                                                         | none                     |
  | `release-plan` (release-plan)              | yes                                          | `cargo` (rust-toolchain)                                                  | `xtask`                  |
  | `prepare` (release-nightly)                | yes                                          | `cargo`                                                                   | `xtask`                  |
  | `test-linux` (pull-request)                | yes                                          | `cargo`, `cargo-nextest`                                                  | `test`                   |
  | `test-{macos,windows,linux}` (release-\*)  | yes                                          | `cargo`, `cargo-nextest`                                                  | `test`                   |
  | `create-release` (release-\*)              | yes                                          | `git-cliff`, `gh` (runner)                                                | **unmapped — see below** |
  | `build-{macos,windows,linux}` (release-\*) | yes                                          | `just`, `secretspec`, `cargo-tauri`, `pnpm`, `node`, `yq`                 | `build-desktop`          |
  | `build-ios` (release-\*)                   | yes                                          | the above plus `nushell`, `xcodegen`, `fastlane`(→`ruby`)                 | `build-mobile`           |
  | `build-android` (release-\*)               | yes                                          | the above plus `nushell`, `fastlane`(→`ruby`); JDK/SDK from setup actions | `build-mobile`           |
  | `publish-release` (release-\*)             | no                                           | `gh` (runner)                                                             | none                     |

  Derivations worth recording, because none is visible in the job YAML:
  `yq` and `node`/`pnpm` reach the desktop builds through
  `src/justfile`'s `_identifier` and `via-nuxi`; `nushell` reaches the
  mobile builds because `_build` is `[script("nu")]` there and plain
  bash on desktop; `ruby` arrives only via the `depends` closure on
  `fastlane`.

  `devtools`' membership comes from `.config/treefmt.toml` and `hk.pkl`
  rather than a job, since no generated job runs treefmt: `treefmt`,
  `nixfmt`, `keep-sorted`, `ktfmt`, `oxfmt`(→`node`), `oxipng`,
  `rufo`(→`ruby`), `tombi`, `typos`, and `just` (the `treefmt-just`
  wrapper shells out to it). `clang-format`, `rustfmt` and
  `swift-format` are not mise tools and `allow-missing-formatter = true`
  tolerates their absence.

  Three findings that block 5.2 and want a decision, recorded rather
  than guessed:
  1. `create-release` invokes `git-cliff`, and none of the six declared
     environments names release work.
  2. `hk`, `lychee`, `cargo-deny`, `zizmor`, `sops`, `age`, `wrangler`,
     `deno`, `kotlin` and `swift` have no generated-job consumer at all
     — they are driven by `hk.pkl`, `just deny`, `website/justfile` or
     treefmt. Leaving them at `envs = [ ]` keeps them in the base, which
     contradicts 5.2's "base retains only tools every environment
     needs".
  3. `check-generated` reaches its tooling through nix, not mise, so
     D9's `xtask,format` for that job has nothing to act on.

  All three are settled in D2, D9 and D10: `git-cliff` into `xtask`; a
  `website` environment carrying `wrangler` and `deno`; `sops` and `age`
  into every lane that handles a secret; `format` renamed `devtools` and
  widened to hold every formatter _and_ every check; `kotlin` and
  `swift` into `development`, the only two with no consumer at all; and
  no `MISE_ENV` on a job that installs devenv through nix.

- [x] 5.2 Assign `envs` on every tool in `devenv.nix` from that mapping,
      replacing each `formatter = true` with `envs = [ "format" ]`;
      verify the base retains only tools every environment needs. The
      base now carries no `[tools]` at all — no tool is needed by all
      seven environments — so it holds `min_version`, `[env]` and
      `[vars]` only, as D5 intends. Resolving 5.1's findings:
      `git-cliff` → `xtask`, `format` renamed `devtools` and widened to
      every formatter and check, a new `website` environment for
      `wrangler`/`deno`, and `sops`/`age` into the four lanes that
      handle secrets — all recorded in D2. Only `kotlin` and `swift` end
      at `envs = [ "development" ]`, under the new D10. Two corrections
      found by inspecting the output rather than reasoning about it:
      `pnpm` needed `depends = [ "node" ]` (harmless while both sat in
      the base, load-bearing once `pnpm` is in three environments and
      `node` in none), and `node`/`ruby` needed explicit `envs` — the
      closure writes them into every environment that needs them, but
      `envs = [ ]` _also_ means base, so without the list `xtask` and
      `test` installed a node and a ruby neither runs
- [x] 5.3 Declare `development.composes` as the other five environments;
      verify its generated file is their union and that no tool is
      listed in it that is absent from every other environment.
      **Dropped — see D3.** Built it first (31 tools, every projected
      tool, since the base is empty), which is what made the cost
      legible: a union config and lockfile to review on every toolchain
      move, in service of one sentence of instruction. `development`,
      `composes` and the `environment-type` submodule are all gone;
      `kotlin` and `swift`, whose only home it was, are now
      `envs = null` under D10
- [x] 5.4 Delete the `formatter` option from `tool-type` and the
      `formatter-specs` binding from `nix/devenv/mise.nix`; verify
      `nix flake check` and shell entry both succeed. The `include`
      option went the same way, folded into `envs = null` — a tool is
      projected exactly when it says where it belongs, and
      `include = true` was never written anywhere. Both pass.
      `vars.WAYPOINTS_FORMATTERS` is left as a literal `""` rather than
      deleted — it was already empty once every formatter moved into
      `format`, so generated output is unchanged, and 3.5/6.1 removes
      key and reader together
- [x] 5.5 Regenerate the config files and verify each
      `.config/mise.<env>.toml` contains exactly its closure, with
      OS-restricted tools keeping their inline `os = [ ... ]` table
      form. Rebalanced after review: the base is the common working set
      rather than the (empty) intersection — `just`, `cargo-tauri`,
      `node`, `pnpm`, `nushell`, `sops`, `age`, `secretspec`, `yq`, plus
      `rust` from `rust-toolchain.toml` (D11). Each environment then
      holds only its lane's specialism: `devtools` 14, `build-mobile` 3,
      `website` 2, `test` 1, `xtask` 1, `build-desktop` 0. Each holds
      exactly the tools that named it — with the closure gone, the file
      and the `envs` lists are the same statement. `depends` still
      projects the displayed name from the spec: `gem:rufo` renders
      `depends = ["ruby"]` while the declaration reads
      `config.waypoints.mise.tools.ruby.spec`. Renaming `format` to
      `devtools` and dropping `development` both exercised 3.7 for real
      — `mise:prune-environments` removed `mise.format.{toml,lock}` and
      `mise.development.{toml,lock}` on the next entry without being
      asked. `treefmt`, `xcodegen` and `fastlane` keep their `os`
      tables, and `fastlane`/`rufo`/`oxfmt`/`wrangler`/`pnpm` their
      `depends`
- [x] 5.6 Run `just mise-lock` and verify each environment's lockfile
      passes the 4.4 coverage check. Done, with the standing check being
      `mise-lock --check` since 4.4's coverage check is gone: it passes
      clean across the base and all six environments.
      `.config/mise.build-desktop.lock` stays a placeholder and that is
      correct — the environment declares no tools, so there is nothing
      for mise to pin; the check agrees. The seed text now names
      `just mise-lock` rather than claiming re-entry overwrites it,
      which has not been true since 4.2. Original note, now resolved:
      **Blocked on a GitHub token** (`GH_TOKEN` is `missing` in
      `secretspec check`, as in 1.3 and 7.6). 4.4's coverage check is
      gone, so the standing check is `mise-lock --check`, which
      currently fails exactly as it should: every environment lockfile
      is still the `copyMode = "seed"` stub, so each tool reports
      `not in the lockfile`. One finding worth recording —
      `.config/mise.lock` still carries all 31 pre-partition entries
      while the base config now declares none, so every environment's
      `--check` output repeats that orphaned set alongside its own stale
      tools. `just mise-lock` rewrites the base lockfile down to nothing
      and fills each environment's
- [x] 5.7 For each environment, run `MISE_ENV=<env> mise ls --current`
      in a scratch clone and verify the resolved set is base plus that
      environment's closure — confirming additivity in practice, not
      just in principle. Measured set-wise with `comm` against the base
      rather than by count, so the result is the identity of the added
      tools and not just how many. Base resolves 10 (the nine projected
      plus `rust` from `rust-toolchain.toml`), and each environment adds
      exactly its declared members and nothing else:

  | environment     | adds                                                                                 |
  | --------------- | ------------------------------------------------------------------------------------ |
  | `xtask`         | `aqua:orhun/git-cliff`                                                               |
  | `test`          | `aqua:nextest-rs/nextest/cargo-nextest`                                              |
  | `devtools`      | its 14                                                                               |
  | `build-mobile`  | `aqua:yonaskolb/XcodeGen`, `gem:fastlane`, `ruby`                                    |
  | `website`       | `deno`, `npm:wrangler`                                                               |
  | `build-desktop` | nothing — which is the claim D11 makes about the base, confirmed rather than assumed |

  Run in the working tree rather than a scratch clone:
  `mise ls --current` only resolves, so a clone would answer the same
  question. The cold-install path was exercised separately in 1.3

- [x] 5.8 Verify composition end to end:
      `MISE_ENV=xtask,test mise ls --current` resolves the union of
      both, matching the two-environment result measured during design.
      `git-cliff` and `cargo-nextest` together over the base, and
      nothing else — 12 tools against the base's 10

## 6. Retire the deny-list

- [x] 6.1 Delete `formatters()` and `FORMATTERS_VAR` from
      `tooling/xtask/src/utils/mise.rs`, keeping `version()`; verify
      `cargo check` passes. `var()` went with them — it had no other
      caller — and `bail` with it, leaving `version()` reading
      `min_version` directly
- [x] 6.2 Delete `without_formatters()` from `_jobs.rs` and `formatters`
      from `WorkflowContext`; verify `cargo check` passes and no
      `MISE_DISABLE_TOOLS` reference remains under `tooling/`. Both
      gone; `grep` over `tooling/` and `.github/` is clean, including
      the one surviving mention in a doc comment, reworded to describe
      the deny-list without naming the variable so the grep stays a real
      guard
- [x] 6.3 Add a Rust enum whose variants match the nix environment enum,
      and give each job an explicit list of them so a typo cannot be
      written; verify every generated job carries exactly one `MISE_ENV`
      whose value is a comma-joined list of valid names. `MiseEnv` in
      `_types.rs`, kebab-cased by `derive_more::Display`, with
      `MiseEnv::select` building the `("MISE_ENV", "a,b")` pair.
      `Development` is deliberately not a variant, so no job can name
      it. Two tests back it: `every_variant_has_a_generated_config`
      asserts each variant's `.config/mise.<name>.toml` exists — the
      only thing connecting a variant to the nix declaration, since mise
      validates nothing — and
      `selecting_several_environments_joins_them` pins the comma-joined
      form
- [x] 6.4 Regenerate all workflows and verify no `MISE_DISABLE_TOOLS`
      line survives, no job names `development`, and the stale
      `aqua:mic92/nixfmt-rs` reference is gone from the tree. All three
      hold. The values that appear across the seven workflows: `test`
      (10 jobs), `build-desktop` (9), `build-mobile` (6), `xtask` (5).
      `devtools` and `website` appear on no job, which the 5.1 audit
      predicted — no generated job runs a formatting pass or touches the
      Worker, and `check-generated` reaches its tooling through nix. The
      `MiseEnv::Devtools` variant exists for the formatting workflow
      when one is written
- [x] 6.5 Run `just check-generated` and verify it reports the committed
      tree in lockstep with both devenv's and xtask's outputs.
      `Workflows are in sync with tooling/xtask.` The devenv half
      reports the new environment configs as differing from `HEAD`,
      which is the correct answer for an uncommitted change and resolves
      on commit

  Also fixed here, because `cargo check --all-targets` would not compile
  without it: `jobs::prepare` had been refactored to take a
  `&WorkflowContext` while two test call sites still passed the old
  `&str` of formatter specs, so the test target was already broken in
  the tree before this change touched it. Both now take a
  `WorkflowContext::stub()`, a `#[cfg(test)]` constructor with fixed
  values — the real one needs three `devenv info` evaluations a unit
  test has no business running

## 7. Verification

- [x] 7.1 Run the full per-commit hook set (clippy, cargo-check,
      cargo-test, treefmt) and verify it is green. All four green:
      clippy clean across the workspace, `cargo check --all-targets`
      clean, `cargo nextest run --workspace` 456 passed / 4 skipped,
      treefmt 0 changed over 895 files. Two pre-existing failures had to
      be fixed to get there, neither caused by this change:
  - `test_plan`'s `a_toolchain_change_tests_everything` asserted
    `.cargo/config.toml` widens the filterset while `GLOBAL_PATHS` lists
    `.config/cargo.toml`. **The source was right and the test was
    wrong** — the reverse of the first reading. `.cargo/config.toml` is
    a symlink to `.config/cargo.toml`, tracked by git as a symlink blob,
    so editing the cargo config reports the real path as changed and
    leaves the link untouched. Fixed the test's path and recorded the
    reasoning next to it, since the wrong half is the intuitive one.
    `.cargo/deny.toml` is symlinked the same way
  - `src-tauri/src/bin/waypoints.rs` tripped `disallowed_macros` on the
    `println!` behind `--version`. A genuine exception rather than a
    slip: the lint's own reason is that stdout is swallowed under the
    Tauri runtime, and this path returns before the runtime starts, so
    stdout is the flag's contract. Moved into a `print_build_identity`
    function carrying `#[expect(…, reason = …)]` — an attribute on the
    statement does not suppress it, because the lint reports at the
    macro's expansion span and only an item-level level reaches that
  - Noted but not fixed: `hk check --all` still aborts before any Rust
    step on `check-symlinks`, which finds
    `.agents/commands/commands -> ../.agents/commands` dangling (it
    resolves to `.agents/.agents/commands`). Committed as mode `120000`
    and unrelated to the toolchain; no CI job runs hk, so it blocks only
    the local all-in-one invocation
- [x] 7.2 Push a branch and verify one job per environment — an `xtask`
      job, a `test` job, a `build-desktop` job, and a `format` job —
      installs only its environment's closure, observed in the
      mise-action log. Done from a `workflow_dispatch` Nightly on `main`
      (`platforms=All`, which passes `--build-only`), across two runs as
      the fixes below landed.

  The closure claim is read straight out of the mise-action log rather
  than inferred. `Plan the nightly` resolved `MISE_ENV: xtask` to the
  base's nine plus one — `git-cliff` from `.config/mise.xtask.toml`,
  with no `treefmt`, `cargo-nextest`, `fastlane`, `wrangler` or `deno`
  anywhere in the PATH it assembled:

  ```
  git-cliff/2.13.1  age/1.3.1  secretspec/0.19.1  just/1.58.0  yq/4.53.3
  nushell/0.115.0  cargo-tauri/2.11.4  node/24.19.0  pnpm/11.21.0  sops/3.13.3
  ```

  Per lane: `xtask` green on `Plan the nightly` and `Draft the release`;
  `test` green on Linux, macOS and Windows; `build-desktop` reached its
  build step on all three desktop platforms with `Setup mise` and
  `Install JS deps` green, and `build-mobile` likewise on iOS — so both
  build closures install and resolve, and what stops them afterwards is
  signing credentials rather than tooling. Android alone never reached
  mise, failing earlier in `Setup Android SDK` on an unaccepted-licence
  prompt, fixed separately.

  `format` is unsatisfiable as written: it became `devtools`, which no
  generated job selects (6.4). Neither does `website`. Both are
  reachable only by a human naming them, which is the honest state
  rather than a gap — the enum carries them so a job _can_, and
  `every_variant_has_a_generated_config` keeps each one tied to a real
  file.

  Two findings:
  - **A pre-existing break had to be cleared first.** Every scheduled
    Nightly from 2026-10-01 died at `Setup mise` on the first job in
    ~2min: mise read `devEngines.packageManager` out of `package.json`
    as a version _request_, and
    `aqua:pnpm/pnpm@>=11.0.0 <12.0.0 is not in the lockfile` under
    `locked`. Reproduced locally with
    `MISE_IDIOMATIC_VERSION_FILE_ENABLE_TOOLS=pnpm`. It stopped
    happening because 1.2 moved `idiomatic_version_file_enable_tools`
    into `conf.d/base.toml`, where it is read early enough to govern
    idiomatic-file discovery — the same ordering trap as `auto_env`
    (D6), and an unplanned benefit of that task
  - **The partition caused one genuine regression, and it is the one the
    design predicted.** `build-macos` failed at `pnpm install` with
    `This project requires Deno ^2.9.4, but Deno was not found on the system`:
    `devEngines.runtime` lists node _and_ deno, both `onFail = "error"`,
    and pnpm enforces every entry rather than any. While every tool sat
    in the base this demand was invisible; with `deno` in `website`
    alone, it breaks every build job.
    `build-{linux,windows,ios,android}` would have failed identically.
    Fixed by dropping `devEngines.runtime` — the pins already guarantee
    the runtime — while keeping `packageManager.name`, which guards the
    one case pinning cannot (`npm` in place of `pnpm`, verified still
    rejected with `EBADDEVENGINES`). Worth recording that the 5.1 audit
    could not have caught this: it traced `just` recipes and
    `treefmt.toml`, and `devEngines` is a third kind of consumer, a
    demand enforced by pnpm from `package.json`. The Risks section's "a
    tool moved out of the base breaks a job that quietly relied on it"
    held, and so did its mitigation — CI failed closed, named the
    missing binary, and cost 38 seconds. Needs a re-dispatch to close
    `build-desktop` and `build-mobile`

- [x] 7.3 Verify a job whose environment omits a tool it needs fails on
      a missing binary rather than silently falling back, by temporarily
      removing one tool from an environment and observing the CI
      failure. Done on a throwaway branch (`spike/mise-env-73`, in an
      isolated `jj` workspace so the main checkout was untouched):
      `cargo-nextest` set to `envs = null`, which empties
      `.config/mise.test.toml` to `[tools]` and removes it from every
      config. `Tests` → `Test Linux` failed at `Run affected tests`:

  ```
  error: no such command: `nextest`
  help: find a package to install `nextest` with `cargo search cargo-nextest`
  exit code 101
  ```

  Named the tool, failed closed, no fallback. The two ways this could
  have been a false positive are both excluded by the surrounding steps:
  `cargo xtask test-plan` succeeded, so the filterset was non-empty and
  the step genuinely ran rather than being skipped by its guard — which
  is why the branch had to touch a Rust file as well — and `Setup mise`
  succeeded, so an empty environment config installs cleanly and the
  lane merely contained nothing, the condition under test rather than a
  broken install. Branch is marked `DO NOT MERGE` in both edits and the
  commit message

- [x] 7.4 Verify the `depends` closure is load-bearing: temporarily
      disable it, confirm `build-mobile` generates without `ruby`, and
      confirm a `fastlane` invocation then fails at run time rather than
      at config load — the failure mode the closure exists to prevent.
      **Not executable as written, and superseded.** The premise was a
      generator that _added_ missing runtimes, so disabling it would
      drop `ruby` from `build-mobile`. Under D4 nothing is added: `ruby`
      is in `build-mobile` because it says so, and disabling the
      assertion changes no generated file — it only stops the complaint.
      The guarantee moved earlier, and is verified at 3.1, where
      omitting the membership fails evaluation instead of shipping a
      config that resolves and then fails at run time. What remains of
      the original question — a lane genuinely missing a tool it invokes
      — is 7.3
- [x] 7.5 Verify `locked = true` refuses an unlocked install: add a tool
      to a configuration without regenerating that environment's
      lockfile and confirm installation fails rather than resolving the
      version afresh. Added `aqua:sharkdp/fd` to `xtask`, regenerated
      the config but not the lockfile, and
      `MISE_ENV=xtask mise install --dry-run` refused:
      `Failed to install aqua:sharkdp/fd@10.4.2: aqua:sharkdp/fd@10.4.2 is not in the lockfile`,
      with a hint to drop `--locked`. Every already-locked tool in the
      same run reported `would install` normally, so the refusal is
      specific to the unpinned entry rather than a blanket failure.
      Probe reverted; working copy clean and `mise-lock --check` still
      passes
- [x] 7.8 **Moot.** The `core:swift` / `macos-arm64` exemption is gone
      with the coverage check. The underlying question stands and is
      worth knowing: swift locks only Linux platforms while node, deno
      and ruby all lock `macos-arm64`, yet `mise install --dry-run` on
      macos-arm64 reports `swift@5.10.1 would install`. If a job
      installs swift through mise on macOS under `locked = true`, that
      is where it surfaces
- [x] 7.6 Re-verify the provenance negative case against the current
      mise — a deliberately wrong `slsa_signer_identity` on
      `github:getsops/sops` must fail with a signer-identity mismatch,
      not install. **Dropped: its subject is gone.**
      `secretspec-onepassword` moved CI secrets to 1Password and `sops`
      became `envs = null`, so no projected tool declares a signer
      identity — `slsa_signer_identity` now appears nowhere in the tree
      but the option's own doc comment, and the `options` attrset it
      existed for has no users. That change archives before this one, so
      re-scoping the task here would only re-add an obligation the later
      change removes; the delta spec's requirement is amended instead,
      and the reasoning for why named-signer pinning is a stronger claim
      than attestation is preserved there.

  What survives is worth separating from what went.
  `locked_verify_provenance = true` is still load-bearing: `nixfmt` and
  `ktfmt` remain `github:` tools, and mise verifies their GitHub
  artifact attestations. Both halves of that were observed rather than
  assumed — the positive case twice
  (`github:Mic92/nixfmt-rs@0.4.1 ✓ GitHub artifact attestations verified`
  in an isolated `MISE_DATA_DIR`, and
  `github:getsops/sops@3.13.3 [2/3] verify SLSA provenance` on the macOS
  runner before sops was dropped). Only the negative case is
  unexercised, and it is now a question about attestation rather than
  signer identity

  Found while establishing the above, and recorded because it is a
  silent failure mode: **mise's `github:` backend makes a tool
  `PATH`-callable only when it can infer the binary name from the asset
  filename.** `nixfmt-aarch64-darwin` installs as `nixfmt`;
  `sops-v3.13.3.darwin.arm64` keeps its full name, because the embedded
  version defeats the inference. The install succeeds, the directory is
  added to `PATH`, and nothing answers to `sops` — which is exactly why
  `Build macOS` failed with `The 'sops' CLI is not installed` while the
  same log showed sops installed and verified. `mise exec -- sops`
  works, since that resolves through mise rather than `PATH`. Verified
  both cases in an isolated data dir

- [x] 7.7 Walk each scenario in
      `specs/toolchain/tool-projection/spec.md` and
      `specs/toolchain/lockfile-integrity/spec.md` and confirm a task
      above exercises it; record any scenario that is asserted but never
      executed rather than leaving it assumed. Partly done: the walk
      over `lockfile-integrity` found five scenarios asserting behaviour
      the design had since decided against, and the spec is now revised
      rather than left contradicting it —
  - the per-platform coverage requirement and its three scenarios
    (truncated lockfile, resolution-alone, declared exemptions) are
    replaced by a requirement that completeness is enforced at
    installation, with the reasoning from D8 for why a local check
    cannot act on its own findings
  - "Entering the shell verifies lockfiles" becomes "neither writes nor
    reads", matching 4.2, with a scenario that no entry task writes a
    lockfile
  - "Each environment is locked" now covers an environment whose tools
    all sit in the base — it still emits both files (3.3)

  Verified while revising: `cargo xtask devenv-files --copied` lists all
  seven `.lock` seeds alongside their configs, so the lockstep coverage
  the first requirement demands is real.

  The walk over `tool-projection` found three more contradictions, now
  revised:
  - "An environment with no members SHALL emit no configuration file" is
    inverted — every declared environment emits one (3.3)
  - the closure requirement said the closure "SHALL be computed during
    generation"; it is now asserted and explicitly not repaired, with a
    scenario for a dependency satisfied by the base (D4)
  - shell-only membership was described as "a nix package and no mise
    spec"; it is now the absence of environment membership, with a note
    that a shell-only tool may still be a version source — `kotlin` is
    one

  `openspec validate mise-env-configs` passes. Scenario coverage,
  recording what is asserted but **not** executed rather than leaving it
  assumed:

  | scenario                                                 | exercised by                                                                                      |
  | -------------------------------------------------------- | ------------------------------------------------------------------------------------------------- |
  | Version follows the nix package                          | 5.5, and every regeneration in this change                                                        |
  | Incomplete declaration fails closed                      | **not executed** — the assertion exists and is read, but no run has tripped it                    |
  | Base is always present                                   | 5.7 — **blocked on 5.6**                                                                          |
  | Environments compose                                     | 5.8 — **blocked on 5.6**                                                                          |
  | Undeclared environment name is rejected at source        | 2.2 (nix enum) and 6.3 (Rust enum + parity test, which did fire on the empty `build-desktop`)     |
  | Missing runtime is rejected at source                    | 3.1 — fired on a deliberately shortened `node.envs`                                               |
  | A dependency satisfied by the base is accepted           | 5.5 — `pnpm` depends on a base `node` and generates clean                                         |
  | Closure is load-bearing, not decorative                  | 7.4 — needs CI                                                                                    |
  | Dangling dependency is rejected at source                | 2.4, re-verified after the spec-named `depends` refactor                                          |
  | A job names what it does                                 | 6.4                                                                                               |
  | Omitted tooling fails visibly                            | 7.3 — needs CI                                                                                    |
  | Hand-edited projection is caught                         | 6.5                                                                                               |
  | A new environment is covered without extending the check | 5.2 — `website` and `devtools` both appeared in `devenv-files --copied` with no edit to the check |
  | Early-init settings apply in a fresh checkout            | 1.1, 1.2, 1.3                                                                                     |
  | Policy is not regenerated                                | 1.2                                                                                               |
  | A lockfile short on the installing platform fails there  | 7.5 — **not executed**                                                                            |
  | Shell entry does not assess coverage                     | 4.2                                                                                               |
  | Lockfile drift is caught by the lockstep check           | 6.5                                                                                               |
  | Each environment is locked                               | 3.3, 5.6 — **lockfiles still seeds pending 5.6**                                                  |
  | Shell entry is read-only                                 | 4.2                                                                                               |
  | No entry task writes a lockfile                          | 4.2                                                                                               |
  | Unlocked install is refused                              | 7.5 — **not executed**                                                                            |
  | Wrong signer is rejected                                 | 7.6 — **not executed**, needs a token                                                             |
