# Design

## Context

See proposal.md for motivation. What the design builds on:

- **Step helpers.** `tooling/xtask/src/workflows/_steps.rs` has `checkout`, `setup_mise`, `pin_pnpm_store`, `cache_restore`/`cache_save` over `xcache`, `pnpm_install`, `sccache_start`/`with_sccache`/`sccache_stats`, `cargo_xtask`, and `helpers::resolving`, which puts the vault credential and provider on a step. The planner job in `_jobs.rs::prepare` orders them `checkout → setup_mise → cache_restore(registry) → sccache_start → … → with_sccache(cargo step) → sccache_stats → cache_save(registry)`; the app build job adds `pin_pnpm_store → cache_restore(pnpm-store) → pnpm_install`. `tooling/bin/xcache` and `sccache_start` both resolve `--profile ci --scope cache` by those names, from the current directory's manifest. `CARGO_HOME` is the runner's, as in the planner job.
- **The secretspec SDK** is already a dependency of `xtask` at 0.21.1, the version devenv and mise pin for the CLI. It offers `Secrets::load_from(path)`, `set_profile`, `set_provider`, `set_scope`, `with_reason`, and `resolve()`. It has no equivalent of `--format gha`.
- **The site.** NuxtHub 0.10.12 with `hub.db` on D1 (`DB`), `hub.cache`/`hub.kv` on KV (`CACHE`, `KV`), `hub.blob` on R2 (`website_r2`), plus the read-only `releases` bucket; `@nuxtjs/better-auth` keyed by `NUXT_APP_SECRET`; bindings and observability in `wrangler.toml`; drizzle migrations under `server/db/migrations/sqlite/`, applied by `nuxt db migrate` and tracked in `_hub_migrations`. With the `d1` driver, `nuxt db` commands reach D1 over HTTP and require `NUXT_HUB_CLOUDFLARE_{ACCOUNT_ID,DATABASE_ID,API_TOKEN}`; without them they refuse. The `website/justfile` already mounts `server/db/migrations/justfile` as `migrations`, whose `apply <profile>` wraps the runner in `secretspec run`.
- **Two wranglers.** The website package depends on `wrangler` through the catalog, pinned by the lockfile at 4.160.0, and NuxtHub and Nitro resolve it from the node tree. devenv also declares `wrangler` as a mise tool (`devenv.nix`, `waypoints.mise.tools.wrangler`, `pkgs.wrangler` 4.151.1, lane `website`), projected to `.config/mise/conf.d/tools.website.toml` and locked under `.config/mise/locks/npm-wrangler/`. The justfile's `deploy` and `preview` recipes call that one bare.
- **The manifest.** `website/secretspec.toml` declares a `development` profile with `required = true` and `providers = ["op"]` under `[profiles.development.defaults]`, with coordinates into `wp-web` items `website` (the wrangler token), `Nuxt`, `GitHub OAuth App`, `GitHub PAT`, `Cloudflare Turnstile`, and `NuxtHub`. The root manifest's `ci` profile reads `wp-prod`; a job has one environment and so one vault token.
- **Wrangler's deploy rules** (read from source and changelog at 4.151.1; to be rechecked at the lockfile's version): bindings are replaced from config, secrets kept; observability absent from config is disabled on deploy; `workers_dev` defaults to on when the config declares no routes and is posted every deploy; routes and custom domains are published only when declared; `--secrets-file` is additive; `secrets.required` makes `wrangler dev` load exactly those names from the process environment and validates them at deploy. Nitro's `deployConfig` merges `website/wrangler.toml` under its own `main`, `assets`, and compatibility date into `.output/server/wrangler.json`.
- **The platform.** GitHub runs a `pull_request` workflow from the pull request's branch with the environment's secrets unless the environment's deployment-branch policy excludes that branch. A push's path filter always runs the workflow when the push has more than 1,000 commits or the diff cannot be computed. The live Worker is `website` on `waypoints.so` and `dev.waypoints.so`, with its `workers.dev` route enabled.

## Goals / Non-Goals

**Goals:**

- One generated job a reader can follow end to end, built from the existing step helpers.
- One `xtask` command that a maintainer can run from a laptop with a different profile and get the same result.
- One pin for wrangler, the lockfile's, resolved the same way by Nitro, NuxtHub, the recipes, and the shipping tool.

**Non-Goals:**

- Caching build output, or restoring any cache a run without the website's credential could have written.
- A second path for uploading secrets.

## Decisions

### D1. One job, built from the existing helpers

**Decision.** `deploy-website.yaml` has one job on `ubuntu-latest`: `checkout`; `setup_mise` selecting the `website` and `xtask` lanes with the action's cache off; `pin_pnpm_store`; `cache_restore` for the pnpm store and the cargo registry; `pnpm_install`; `sccache_start`; `with_sccache(cargo_xtask("website deploy"))` under `helpers::resolving`; `sccache_stats`; `cache_save` for both stores. The job declares the `Website` environment and `contents: read`.

**Why.** The planner and app build jobs already combine these steps; the website job is the union of their needs, since it compiles `xtask` and installs a Nuxt tree. `sccache_stats` is what releases the compiler-cache server and its credential.

**Rejected.** `actions/cache` (writable from any branch; the linter flags it in a publishing job); a credential-free install job handing `node_modules` across (the install itself needs the cache credential).

### D2. The `Website` environment, restricted to `main`

**Decision.** `Environment::Website`, GitHub environment `Website`, deployment-branch policy `main` only, holding `OP_SERVICE_ACCOUNT_TOKEN` for a service account granted the `wp-web` vault and nothing else.

**Why.** The spec ties an environment to the work and the credential to the environment. The branch policy is what makes a dispatch from another branch, or a workflow edited on a branch, unable to reach the credential; without it any same-repository branch could deploy production. One vault keeps the account away from `wp-prod`, which holds release signing material.

**Rejected.** Reusing the `CI` environment with its account widened to `wp-web`; a `Website` account reading `wp-prod` for the cache item.

### D3. A `ci` profile and five scopes in the website manifest

**Decision.** `[profiles.ci]` with the same coordinates as `development` plus the four cache names, `required = true` and `providers = ["op"]` under `[profiles.ci.defaults]`. Scopes, each a top-level `[scopes.<name>]` table:

- `build` — `NUXT_GITHUB_TOKEN`, `NUXT_PUBLIC_TURNSTILE_SITE_KEY`, `NUXT_PUBLIC_GITHUB_APP_ID`.
- `runtime` — `NUXT_APP_SECRET`, `NUXT_GITHUB_CLIENT_ID`, `NUXT_GITHUB_CLIENT_SECRET`, `NUXT_GITHUB_TOKEN`, `NUXT_TURNSTILE_SECRET_KEY`, and the two public keys, which Nuxt reads at both times.
- `migrate` — `NUXT_HUB_CLOUDFLARE_ACCOUNT_ID`, `NUXT_HUB_CLOUDFLARE_DATABASE_ID`, `NUXT_HUB_CLOUDFLARE_API_TOKEN`.
- `deploy` — `CLOUDFLARE_API_TOKEN`.
- `cache` — `SCCACHE_ENDPOINT`, `RCLONE_S3_ENDPOINT`, `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, from a new `wp-web` item `r2-ci-cache` with the root item's field layout (`endpoint`, `username`, `credential`): an R2 token of the website's own, Object Read & Write on the `ci-cache` bucket only.

Scopes apply to every profile, so `development` resolves under them too.

**Why.** _A profile resolves exactly what its consumer needs_ requires scoped resolution of any CI-facing profile, and five consumers want five sets. A separate `ci` profile with today's identical coordinates costs eleven lines and lets CI's credentials diverge later, such as a narrower wrangler token. The cache names match the root manifest's so `xcache` and `sccache_start` resolve them unchanged once run from `website/`.

**Rejected.** CI resolving the `development` profile (its coordinates could not diverge, and the name misleads in a workflow); a single `website` scope (the deploy token would be uploaded as a Worker secret); `wrangler d1 migrations apply` instead of `nuxt db migrate` (a second migration tracker beside NuxtHub's).

### D4. `xtask` resolves in-process and partitions the children

**Decision.** `tooling/xtask/src/website/ship.rs` loads `website/secretspec.toml` through the SDK with the profile from `--profile` (default `ci`), the provider from `SECRETSPEC_PROVIDER` when set, and a reason set in code. It resolves `build`, `migrate`, `runtime`, and `deploy` once each, before doing anything, so a missing value refuses the whole run. Every child is spawned with `env_remove` for `OP_SERVICE_ACCOUNT_TOKEN` and every `SECRETSPEC_*` variable, plus only its own scope: `pnpm exec nuxi build` in `website/` with the build values, after one `::add-mask::` line per value when `GITHUB_ACTIONS` is set; `pnpm exec nuxt db migrate` in `website/` with the migrate values; `pnpm exec wrangler deploy --config .output/server/wrangler.json --secrets-file <tmp>/secrets.env` with the deploy value, where `<tmp>` is a fresh `tempfile::TempDir` holding the runtime values as dotenv and dropped on every exit path. `--dry-run` passes through to wrangler and skips the migration.

**Why.** Resolving in-process is what keeps every value out of the job environment while still reaching three commands; masking is the one thing the CLI's `gha` format did that the SDK does not. `env_remove` is what keeps the vault credential, which the job hands to the `xtask` process, away from `nuxi`, which runs arbitrary dependency code. Migrating between build and upload is the order NuxtHub documents and the only one where a failed migration stops the code that depends on it.

**Rejected.** Shell steps of `secretspec export --format gha` and `run` around recipes (values in `GITHUB_ENV`, four places to keep scopes right); migrating after the upload.

### D5. `wrangler.toml` owns the Worker

**Decision.** `website/wrangler.toml` gains `name = "website"`, `workers_dev = false`, and `[secrets] required = [...]` naming the `runtime` scope's members, beside the bindings and observability it already holds. No routes. A test in `xtask` asserts `secrets.required` equals the `runtime` scope.

**Why.** Wrangler enables the `workers.dev` route when the config has no routes, and the live Worker shows it on. Observability stays because wrangler disables it when the config is silent. `secrets.required` is what makes `wrangler dev` read the process environment (D7) and what validates the upload. No routes keeps the custom domains with the account.

**Rejected.** Declaring routes (the deploy would replace the domain set).

### D6. Wrangler is the lockfile's, and nothing else's

**Decision.** The `wrangler` entry leaves `waypoints.mise.tools` in `devenv.nix`; devenv regenerates `.config/mise/conf.d/tools.website.toml` without it and `.config/mise/mise.lock` drops its entry, and `.config/mise/locks/npm-wrangler/` is deleted. Every caller runs `pnpm exec wrangler` from `website/`: the shipping tool (D4), the `preview` recipe (D7), and the deploy dry-run in the tasks.

**Why.** Nitro and NuxtHub resolve `wrangler` from the node tree, so the package already has to pin it, and it does, through the catalog and the lockfile. A second pin in devenv was 4.151.1 against the lockfile's 4.160.0 the day this was written, and would drift again on the next `pnpm update`. One pin, read the same way by every caller, is what lets the lockstep check and renovate own it. The projection's `website` lane keeps `deno`.

**Rejected.** Keeping the mise pin and running `pnpm exec wrangler` only in CI (two versions in use, the local one silently behind); pinning the lockfile to the mise version (the pin would then live in two places).

### D7. Local recipes resolve into the process

**Decision.**

```just
dev:
    secretspec run --profile development --reason "…" -- pnpm exec nuxi dev
build:
    secretspec run --profile development --scope build --reason "…" -- pnpm exec nuxi build
preview: build
    secretspec run --profile development --reason "…" -- pnpm exec wrangler dev --config .output/server/wrangler.json
```

`deploy`, `gen-dev-vars`, `secrets-push`, `secrets-list`, `secrets-export`, `set dotenv-filename`, `set dotenv-required`, the `--dotenv` flag, the dead `worker` variable, and the `.dev.vars*` ignore entries are removed. The `migrations` module stays; its `apply <profile>` already targets the remote database the profile names, which for `development` is production's.

**Why.** `nuxi dev` reads `process.env` and NuxtHub keeps development data under `.data/`. `build` needs the build-time values that `.dev.vars` used to supply, or the prerender fails silently under `failOnError: false`. `wrangler dev` loads exactly the `secrets.required` names from the process environment, so the deploy credential beside them is not loaded. These are developer loops; the CLI's `run` is the right tool, and the SDK is for the tool that ships.

### D8. Trigger, concurrency, permissions

**Decision.** `on.push.branches: [main]`, `paths: [website/**, pnpm-lock.yaml, pnpm-workspace.yaml, package.json, tooling/patches/**, tooling/xtask/**, Cargo.lock, .config/mise/**, .github/workflows/deploy-website.yaml]`; `workflow_dispatch` with no inputs; `concurrency: { group: deploy-website, cancel-in-progress: false }`; `permissions: {}` at the workflow, `contents: read` on the job.

**Why.** Those are the files the build reads, the tool that ships it, and the toolchain both run on. `cancel-in-progress: false` lets a running deploy finish rather than abandon a half-uploaded version. GitHub's filter errs toward running: a push of more than 1,000 commits or an uncomputable diff always runs the workflow, which costs a deploy, not a miss.

### D9. Generator tests

**Decision.** `workflows.rs` asserts the job declares the `Website` environment; selects the `website` and `xtask` lanes; its cache and compiler-cache steps run from `website/`; the store is pinned before it is restored and restored before the install; the `xtask` step is wrapped by `with_sccache` and followed by `sccache_stats`; and no step uses `actions/cache` (matched by the action's owner and name, as the existing publishing-job tests do). The existing `every_resolution_names_a_declared_scope` reads the website manifest for website resolutions. `xtask`'s own tests assert `secrets.required` equals the `runtime` scope, that every declared secret is in a scope, and that the shipping command resolves each scope once and runs build, migrate, upload in that order with the partition D4 states.

## Risks / Trade-offs

- [Wrangler behaviors were read at 4.151.1 and the lockfile pins 4.160.0] → Task 2.1 rechecks `--secrets-file`, `secrets.required`, and the observability rule against the pinned version's help and changelog before anything depends on them.
- [`secrets.required` is marked experimental in wrangler's changelog] → It is in the configuration reference and in both versions. If it moves, `preview` falls back to `--env-file` with a file under a temporary directory; the deploy path is unaffected.
- [Removing `wrangler` from devenv leaves a shell without it until `pnpm install` has run] → `pnpm.install.enable` runs the install at shell entry, so the binary is there whenever the shell is; a contributor on mise alone gets it from the same install.
- [Compiling `xtask` in a Node job] → The planner jobs already do it under `sccache` and the registry cache; later runs are minutes.
- [The migration runner's token reaches the whole account's D1] → Cloudflare scopes D1 tokens to the account. It is the same token the `development` profile already carries.
- [The landing pull request's push to `main` is the first deploy] → Merging touches `tooling/xtask/**` and the workflow path, so the deploy runs on merge. The environment, service account, and cache token must exist before the merge, and Workers Builds must be disconnected before it so the two never race.
- [Turning the `workers.dev` route off] → `dev.waypoints.so` is a custom domain and stays; the `workers.dev` hostname was never published.
- [A second R2 token on `ci-cache`] → Same bucket and lifecycle rule; its expiry shows in the sccache stats step as the first's does.
- [The vault prompt on every `just website::dev`] → The desktop app authorizes a session once; the CLI prompts only when it has lapsed, as `just tauri::build` does today.

## Migration Plan

1. Land the manifest, `wrangler.toml`, justfile, `.gitignore`, and devenv changes. `just website::preview` is the proof: the emulated Worker starts under the lockfile's wrangler with its secrets from the environment and no `.dev.vars` exists, and `check-generated` is clean after the projection regenerates.
2. By hand: the `Website` environment with a `main`-only deployment-branch policy; a 1Password service account on `wp-web`, its token as `OP_SERVICE_ACCOUNT_TOKEN` there; the `r2-ci-cache` item in `wp-web` from a new R2 token; disconnect Workers Builds.
3. Open the pull request with `xtask`'s `website` module and the generated workflow. Its merge is the first deploy. Verify the Worker's version advanced, `workers_dev` reads false, bindings and observability equal the file, the domains are unchanged, and `wrangler secret list` equals the `runtime` scope.
4. Rollback: `wrangler rollback` to the previous version, or redeploy the previous commit by dispatch on `main`. A migration is not rolled back by either; one that must be undone is a new migration.
