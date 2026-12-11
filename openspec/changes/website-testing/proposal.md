# Proposal

## Why

Nothing checks the website before it ships. The generated pull-request workflow runs the Rust suite, the workflow audit, and the license check; `cargo xtask test-plan` plans nothing for a change under `website/` by design, and the only local gate is the `typecheck` hook. Yet the site deploys from `main` on push, and in the last week every regression that reached a reviewer had passed the type checker: the docs sidebar listing every site page after its own sections, the previous/next links on every docs page rendering nothing because a surround helper flattened an array of objects, OG images minted without their title and description, a `provide()` that every page's `inject()` could not see so the whole site answered 500, and sign-in links to routes that no longer existed. Each was found by hand, in a browser, after the fact.

The runner is already in the tree: vitest 5 and `@nuxt/test-utils` 4.4 are installed, the module is registered in `website/nuxt.config.ts`, `just website::test` exists, and one pure spec (`website/shared/utils/releases.test.ts`) passes in a quarter of a second. What is missing is the config that turns the Nuxt environment on, the tests, and a job that runs them. Storybook is the app's (`src/.storybook`) and is a review surface, not a regression gate; it stays where it is.

## What Changes

- **A website job in the generated pull-request workflow.** It always runs, so it can be a required check, and it scopes itself the way the Rust job does: `cargo xtask test-plan` gains a website verdict derived from the changed files — the site's own tree, the root manifests pnpm reads, the lockfile, and the vendored patches — and the job runs `just website::typecheck` and `just website::test --run` only when the verdict says the site may have changed, reporting success otherwise. It selects the `website` mise lane (node and pnpm come with the base) and installs with a frozen lockfile.
- **Three test tiers, each with a stated reach.** _Pure_: node-environment specs over functions of plain data, with no Nuxt, network, or DOM — the release helpers and the OG trimming helpers, which already live as plain functions. _Nuxt_: specs that boot `@nuxt/test-utils`' environment and mount components or composables with the module's own helpers — endpoints registered, auto-imports mocked — never a live server; the navigation composable as a black box, through the same awaited path the pages use, and the two-factor gate. _Server_: specs that boot the site in-process through `@nuxt/test-utils/e2e` and assert over HTTP — status codes, redirect targets, rendered markup, head tags — with no browser.
- **Nothing is moved to make it testable.** Where code lives is decided by which parts of the site must reach it; a composable is exercised through the surface its callers use, in the tier that can mount it, even where a pure function would have been faster to test.
- **Fixtures are hand-written and shape-complete.** The navigation fixture carries one example of every shape the tree can hold — a section with an index child, a section without one, a site page with children, one without — rather than a snapshot of today's content, so content edits never fail a test.
- **Tests live under `website/test/`**, in one directory per tier. Nuxt scans `app/pages`, `app/components`, `app/utils` and `shared/` for routes, components and auto-imports, so a spec beside its source there would be registered as one; the existing `shared/utils/releases.test.ts` moves there too.
- **The local hook mirrors the job.** `.config/hk.pkl` gains a step globbed to the site's inputs that runs the pure and Nuxt tiers; the root `just test` recipe, which today reaches only the app, runs the website's suite as well.
- **The authentication flow is covered where the test server allows.** The sign-in → two-factor → verify sequence is exercised at the HTTP level against the test server if the site's database bindings come up there; if they do not, that sequence runs as an opt-in suite against a developer's `just website::dev` server and the proposal records the limitation rather than hiding it.

## Capabilities

The gate is reproducibility, not product: it says how a change to the site is checked, which tiers exist, what each may assume, and how the job decides whether to run — never what the site does. That is `toolchain`'s remit, beside the specs that already say how workflows are generated and how a job obtains its tools.

### New Capabilities

- `toolchain/website-verification`: what a change to the website must pass before it merges — the always-running job and the planner verdict that scopes it, the three tiers and the reach of each, that code is never relocated for a test's sake, where tests live and why, how fixtures are built so content edits cannot fail them, and the local hook that runs the fast tiers.

### Modified Capabilities

None. Adding a job to a generated workflow is what `toolchain/workflow-generation` already requires of every job, and selecting the `website` lane is what `toolchain/tool-projection` already requires of every consumer; neither spec's requirements change.

## Non-goals

- A browser tier. `@nuxt/test-utils` drives Playwright when `playwright-core` is present, and the two-factor gate's PIN entry and the account page's modals are the obvious candidates, but it adds a browser dependency to CI and a slow lane. It is the next change, once the three tiers are green.
- Storybook for the website, as a runner or otherwise.
- Testing the content. Specs assert the shapes a page renders, not the words in `website/content/`.
- Coverage targets or thresholds.
- Changing what the Rust job plans; `test-plan` gains a second verdict beside the filterset and the filterset is untouched.
- Refactoring the site's source for the tests' convenience.

## Impact

- **`website/`:** `vitest.config.ts` (new, `defineVitestConfig` with the node environment as default); `test/unit/` (new, and `shared/utils/releases.test.ts` moves into it), `test/nuxt/`, `test/e2e/`, `test/fixtures/` (new); `package.json` gains `happy-dom` and `@vue/test-utils` as dev dependencies through the `website` catalog — both already pinned in the `app` catalog and both peers the Nuxt environment needs; `justfile`'s `test` recipe unchanged; no source file under `app/` or `shared/` moves.
- **`tooling/xtask`:** `planners/test.rs` gains the website verdict and its tests, `bin/xtask/tasks/test_plan.rs` publishes it as a second output; `workflows/_jobs.rs` gains the website job, `workflows/pull_request.rs` adds it, the generator's tests gain its invariants; `.github/workflows/pull-request.yaml` is regenerated.
- **Repository root:** `.config/hk.pkl` gains the website test step; `justfile`'s `test` runs both the app's and the website's suites; `pnpm-workspace.yaml` and `pnpm-lock.yaml` carry the two dev dependencies.
- **Branch protection:** the new job becomes a required check once it has been green on `main`; that is a settings change made by hand after the merge, not part of this change's diff.
