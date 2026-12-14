# Design

## Context

See proposal.md — Why. What shapes the approach:

- **The runner exists; the environment does not.** `website/package.json` carries `vitest` 5 and `@nuxt/test-utils` 4.4, and `website/nuxt.config.ts` registers `@nuxt/test-utils/module`. There is no `vitest.config.ts`, so every spec runs in node; the Nuxt environment needs `defineVitestConfig` and two peers the site does not declare, `happy-dom` and `@vue/test-utils`, both already pinned in the `app` catalog. `playwright-core` is absent, so the module's browser mode is not available.
- **Workflows are generated.** `tooling/xtask/src/workflows/pull_request.rs` composes the "Tests" workflow from `jobs::test`, `jobs::zizmor`, and `jobs::license`; `_jobs.rs` builds jobs from `_steps.rs` helpers (`checkout`, `setup_mise`, `rust_cache`, `pnpm_install`, `cargo_xtask`) and selects tools by lane through `mise_env(job, &[MiseEnv::…])`. The `website` lane (`.config/mise/conf.d/tools.website.toml`) carries deno and wrangler; node and pnpm are in the base.
- **Scoping is planned, not filtered.** The Rust job runs `cargo xtask test-plan` on the runner and consumes its `filterset` and `flavor` outputs; `planners/test.rs` maps changed files to crates and tests that a website path plans nothing. Branch protection requires four checks today; a job that a GitHub path filter skips never reports, so it cannot be required without a no-op twin.
- **The framework scans source directories.** Nuxt registers routes from `app/pages`, components from `app/components`, and auto-imports from `app/utils`, `app/composables`, and `shared/`, for `.ts` as well as `.vue`. A `*.test.ts` beside a page would become a page. The same scanning is why source placement is an API decision: a function moved into `app/utils` becomes reachable from every component.
- **Two behaviours this week turned on execution context.** A component-level `provide()` is invisible to an `inject()` reached through an awaited composable, because the await runs under `callWithNuxt` and Vue resolves against the app's provides there (see `app/composables/useNavigation.ts`). The OG image composable reads its props when called, not at render, so they must be supplied after the page has loaded. A framework-tier spec that mounts the real consumer through the real awaited path is the only automated check that sees either.
- **The site's data for authentication is a D1 binding** emulated by wrangler under `just website::dev`. Whether `@nuxt/test-utils`' in-process server brings that binding up is untested. The site's build also reads build-time values (`NUXT_PUBLIC_*`, the forge token for the prerendered update routes), which a pull-request job does not hold.
- **The local hook** (`.config/hk.pkl`) runs `just typecheck` for `**/*.{ts,tsx,vue}`, which already covers the site; no hook runs a website test. The root `just test` reaches only `app::test`.

## Goals / Non-Goals

**Goals:**

- A reviewer sees one website check on every pull request, green in under five minutes when the site did not change and within ten when it did.
- The regressions in proposal.md — Why each have a spec that would have failed, written against the surface the site's own code uses.
- A developer runs the same fast tiers before a commit lands, without a browser or a running server.
- No new assumption the generator does not already make: lanes by name, one `xtask` command per decision, generated YAML, linted.

**Non-Goals:**

- Moving code to make it testable. Where code lives follows who must reach it; the tests go to the code.
- Making the Rust job faster or changing how it plans.
- A coverage number.
- Sharing fixtures or helpers with the app's suite under `src/`; the two sites test different things with different environments.

## Decisions

### D1 — One always-running job, gated on a planner verdict (2026-11-16)

The website job joins `pull_request.rs` beside the Rust job. It runs `cargo xtask test-plan` like the Rust job does and reads a third output, `website`, that the planner publishes beside `filterset` and `flavor`; the type check and test steps carry `if: steps.test-plan.outputs.website == 'true'`. The job therefore always reports and can be required.

- _Rejected: a separate workflow with a `paths:` filter._ A required check that never runs leaves the pull request unmergeable; the workaround is a second workflow that reports success on the complement of the paths, two files to keep in agreement.
- _Rejected: a shell `git diff | grep` in the job._ It duplicates the planner's notion of "what changed" outside the planner, with no test.
- _Rejected: reading the verdict from the Rust job as a job output._ The website job would wait on a 20–33 minute job.

### D2 — The site's inputs, as the planner defines them (2026-11-16)

`planners/test.rs` gains `website_changed(changed: &[String]) -> bool`, true when any path starts with `website/`, `tooling/patches/`, or equals `package.json`, `pnpm-workspace.yaml`, or `pnpm-lock.yaml`. Its unit tests mirror the existing ones, including that a website path still plans no Rust crate and that a crate path beside it still plans the crate. `test_plan.rs` serialises the verdict into the `TestPlan` output struct so `set_outputs_if_available` publishes it.

- _Rejected: including `.config/mise/conf.d/tools.website.toml`._ Tool projection is verified by `check-generated`; a lane edit that breaks the site shows up when the next site change runs.

### D3 — The job's tools and steps (2026-11-16)

`jobs::website(context)` selects the `website` and `xtask` lanes — the first for the site, the second for `cargo xtask test-plan`, the same way the planner jobs obtain cargo — and runs: `checkout` with full depth (the plan diffs against the merge base), `setup_mise` with its cache on, `rust_cache` (compiling `xtask` is the only Rust work, and the cache makes it seconds), `pnpm_install` (frozen lockfile), `test-plan`, then `just website::typecheck` and `just website::test --run`, both conditional on the verdict. No private build cache: the job holds no secrets, and a pull request from a fork would not have them anyway (contributions are closed, but the job should not depend on that).

- _Rejected: skipping `xtask` and the Rust toolchain by computing the verdict in shell._ See D1.
- _Rejected: restoring the pnpm store from the private cache._ It would make this the only pull-request job that resolves a secret, pulling in the environment declaration and cache-partition rules of `toolchain/secret-provisioning` for a minute of install time.

### D4 — One vitest config, three projects (2026-11-16)

`website/vitest.config.ts` uses `defineVitestConfig` from `@nuxt/test-utils/config` and declares three projects: `unit` (node environment, `test/unit/**`), `nuxt` (environment `nuxt`, `test/nuxt/**`), and `e2e` (node environment, `test/e2e/**`, sequential, with a long hook timeout for the server boot). `shared/utils/releases.test.ts` moves to `test/unit/releases.test.ts`, so every spec is under `test/` and the include globs name nothing else. `just website::test --run` runs all three; the hook runs `--project unit --project nuxt`. The Nuxt environment is selected per project rather than per file so that no spec can opt into it by comment from the wrong directory.

- _Rejected: one flat suite with `// @vitest-environment nuxt` comments._ The boot cost would be paid by whichever file happens to run first in a worker, and nothing stops a server spec from landing in the fast lane.
- _Rejected: leaving `releases.test.ts` beside its source._ `shared/` is auto-import scanned; one exception invites the next, and the include globs would have to name it forever.

### D5 — The navigation composable is tested as a black box (2026-11-16)

`useNavigation` stays whole in `app/composables/useNavigation.ts`: `provideNavigation`, the injection key, the route, and the computeds that scope the tree, order its leaves, choose previous and next, and derive breadcrumbs and headline. The Nuxt tier tests it the way its callers use it: `registerEndpoint("/api/navigation.json", fixture)`, a parent that calls `provideNavigation()`, and a consumer that awaits a composable calling `useNavigation(scope)` and renders what it gets. One spec file carries every case — each scope holds only its group, leaves in document order, previous/next at the first, a middle, and the last leaf and for an unknown path, a section index collapsing to one crumb while a page yields section then page, a page's headline being its section's — with the route set per case. Mounting through the awaited path is also what reproduces the component-level `provide()` regression, so that case lives here too.

- _Rejected: extracting the pure core into `app/utils/navigation.ts` for a node-only tier._ It would move code into an auto-imported location, reachable from every component, for a reason that has nothing to do with the code; the tier's price is one app boot per worker, paid once.

### D6 — The remaining framework-tier specs mount the real pages (2026-11-16)

The two-factor gate is mounted from `auth/two-factor.vue` with `useAuthClient` mocked through `mockNuxtImport` to return spies for `verifyTotp` and `verifyBackupCode`, `navigateTo` mocked, and a route carrying `?redirect=`; the spec asserts the joined code and `trustDevice` reach the spy, the navigation target is the redirect, an unsafe redirect (`//host`, an absolute URL, a non-string) falls back to the configured authenticated route, and an `INVALID_TWO_FACTOR_COOKIE` error renders the expired alert with a sign-in link that keeps the query. The destination check stays inside the component; the fallback cases are observed through where the mock `navigateTo` is sent. A second, small spec calls `onTwoFactorRedirect` from `app/auth.config.ts` with `useRouter` and `useRuntimeConfig` mocked and asserts the forwarded query.

- _Rejected: unit-testing the gate's handler functions or its redirect check in isolation._ The bug class here is wiring — which composable is called from where, and where the user ends up — and only a mount sees it; lifting the check into a util would widen its reach for the test's sake.

### D7 — The server tier boots the dev server, not a build (2026-11-16)

`test/e2e` calls `setup({ dev: true })` so no prerender runs and no build-time value is needed, then asserts with `$fetch` and `fetch`: the guest redirect from `/account/security` to `/auth/sign-in?redirect=…`, the docs sidebar listing exactly the sections, `og:image` carrying the template and the title, and `/auth/login` gone. The authentication sequence is written against the same server behind a describe that the spike in tasks.md either enables or marks opt-in with an environment variable naming a developer's server, per the spec's last requirement.

- _Rejected: `setup({ build: true })`._ The build prerenders the update routes through the forge API and reads `NUXT_PUBLIC_*`, none of which the job holds; the first failure would be the build, not a test.

### D8 — The hook step and the root recipe (2026-11-16)

`.config/hk.pkl` gains a `website-test` step globbed to `website/**`, `package.json`, `pnpm-workspace.yaml`, and `pnpm-lock.yaml`, running `just website::test --run --project unit --project nuxt`. The root `justfile`'s `test` recipe runs `just website::test` after `just app::test`.

### D9 — Fixture shape (2026-11-16)

`test/fixtures/navigation.ts` exports the array the endpoint would return, hand-written: two `docs` sections (one with an index child and three pages, one with pages and no index) and four `site` entries (one with children, three without), every node carrying `group`, `title`, `path`, and the optional `children`, `icon`, `description`. Expected values in specs are written against this fixture only.

## Risks / Trade-offs

- [Compiling `xtask` in the website job adds minutes on a cold cache] → `rust_cache` keys on the resolved toolchain and `xtask`'s lockfile; after the first run on a branch it is seconds. Measured on the first green run and recorded in the pull request.
- [The Nuxt environment boots the whole app, Nuxt UI included, per worker, and the navigation cases now live there] → one project, one boot per worker; the cases share one file and one mount per route. If boot time dominates the hook, the hook drops to `--project unit` and the Nuxt tier stays in CI.
- [`setup({ dev: true })` may still need a runtime value the auth module reads at boot] → the spike task boots it with no environment first and records what it asks for; a value that is not a secret goes in the config, a secret keeps the sequence opt-in.
- [A fixture that drifts from the endpoint's real shape passes tests the site fails] → one server-tier spec fetches the real endpoint and asserts the same shape invariants the fixture is built to; the two cannot diverge silently.
- [`mountSuspended` and the module's helpers are version-coupled to Nuxt] → both are already the site's dependencies and advance with it; this adds no new coupling.

## Migration Plan

1. Land the config, the moved releases spec, the fixture, and the pure tier; the job runs them.
2. Land the Nuxt and server tiers; the job stays green or the pull request does not merge.
3. Once the job has been green on `main`, add it to the required checks by hand.

Rollback is removing the job from `pull_request.rs` and regenerating; nothing else depends on it.

## Open Questions

- Whether the in-process dev server exposes the D1 binding without wrangler. The spike answers it; both outcomes are specified and tasked, so the answer changes which describe is enabled, not the plan.
