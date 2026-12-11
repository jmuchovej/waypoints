# Tasks

## 1. Runner and dependencies

- [ ] 1.1 Add `happy-dom` and `@vue/test-utils` to the `website` catalog in `pnpm-workspace.yaml` at the versions the `app` catalog pins, and as `devDependencies` in `website/package.json`; run `pnpm install` and verify both resolve from `website/node_modules` and a second `pnpm install --frozen-lockfile` changes nothing
- [ ] 1.2 Move `website/shared/utils/releases.test.ts` to `website/test/unit/releases.test.ts`, repointing its import at `shared/utils/releases`; verify `just website::test --run` still runs its fifteen tests and `website/shared/` holds no spec
- [ ] 1.3 Add `website/vitest.config.ts` per design.md D4 — `defineVitestConfig` with the `unit`, `nuxt`, and `e2e` projects, their include globs under `test/`, and the `e2e` project's sequential run and long hook timeout; verify `just website::test --run --project unit` runs the moved releases spec and passes, and `--project nuxt` boots the Nuxt environment on a placeholder spec and passes
- [ ] 1.4 Create `website/test/{nuxt,e2e,fixtures}/` and write `test/fixtures/navigation.ts` per design.md D9; verify `just website::typecheck` passes and that `website/.nuxt/components.d.ts` and `website/.nuxt/imports.d.ts` name nothing under `test/`

## 2. Pure tier

- [ ] 2.1 Add `test/unit/og-image.test.ts` for `formatOgTitle` and `formatOgDescription` as they live in `app/utils/ogImage.ts` — the title cut, the shared budget, the sentence-boundary cut, and `undefined` for an empty description; verify it passes

## 3. Framework tier

- [ ] 3.1 Add `test/nuxt/navigation.test.ts` per design.md D5: register `/api/navigation.json` with the fixture, mount a parent that calls `provideNavigation()` around a consumer that awaits a composable calling `useNavigation(scope)` and renders the tree, previous/next, breadcrumbs, and headline; cover each scope holding only its group, leaves in document order, previous/next at the first, a middle, and the last leaf and for an unknown path, a section index collapsing to one crumb while a page yields section then page, and a page's headline being its section's; verify the file fails when `surround` is temporarily given the old `.flat()` body and when `provideNavigation` is switched to a component-level `provide()`, and passes with both restored
- [ ] 3.2 Add `test/nuxt/two-factor.test.ts` per design.md D6 with `useAuthClient` and `navigateTo` mocked and a route carrying `?redirect=/account/billing`: a six-digit submit with the trust box ticked reaches `verifyTotp` as `{ code, trustDevice: true }` and navigates to the redirect; the backup-code switch routes to `verifyBackupCode`; a `//host`, an absolute URL, and a non-string redirect each navigate to the configured authenticated route; an `INVALID_TWO_FACTOR_COOKIE` error renders the expired alert with a sign-in link that keeps the query; verify all cases pass
- [ ] 3.3 Add `test/nuxt/auth-config.test.ts`: call `onTwoFactorRedirect` from `app/auth.config.ts` with `useRouter` and `useRuntimeConfig` mocked and assert `navigateTo` receives the two-factor path with the forwarded query, and an empty query when none is present; verify it passes

## 4. Server tier

- [ ] 4.1 Spike per design.md D7: add `test/e2e/site.test.ts` with `setup({ dev: true })` and boot it with no `.dev.vars` and no secret exported; record at the top of the file which runtime values the boot asked for and whether the D1 binding came up; verify the server answers `/` with 200 under those conditions, or the recorded note states exactly what blocked it
- [ ] 4.2 In `test/e2e/site.test.ts`, assert: `/account/security` as a guest is a 302 to `/auth/sign-in?redirect=%2Faccount%2Fsecurity`; `/docs/getting-started/` lists exactly the docs sections in its aside and no site page; `/compare/notion/` carries an `og:image` naming the `Pages` template and the page title; `/auth/login` is a 404; and `/api/navigation.json` holds the same shape invariants the fixture is built to (every node has `group`, `title`, `path`; every `docs` path is under `/docs`); verify the project passes
- [ ] 4.3 Add `test/helpers/totp.ts` (the TOTP derivation, SHA-1, six digits, thirty seconds) and `test/e2e/auth.test.ts` with the sequence the spec names — sign-up, enable, confirm with a derived code, sign-in answering with the two-factor challenge and no session, verify yielding a session, and a verify with no pending sign-in refused with `INVALID_TWO_FACTOR_COOKIE`; enable it in the gate if 4.1 found the binding, otherwise gate it on an environment variable naming a developer's server and record the limitation beside the describe; verify it passes in whichever mode applies

## 5. Planner and job

- [ ] 5.1 Add `website_changed` to `tooling/xtask/src/planners/test.rs` per design.md D2 with tests: a site path, the lockfile, a root manifest, and a vendored patch are affirmative; crates, docs, workflows, and an empty set are negative; the existing `a_website_change_tests_nothing` still holds; a site path beside a crate path leaves the crate filterset unchanged; publish the verdict as `website` in `test_plan.rs`'s output struct and print it; verify `cargo nextest run -p xtask` passes and `cargo xtask test-plan --files website/app/app.vue` prints the verdict
- [ ] 5.2 Confirm the `website` and `xtask` lanes are selectable through `MiseEnv`, adding the variant for the website lane if it is missing; verify the generator rejects an undeclared lane name at build time as it does today
- [ ] 5.3 Add `jobs::website` to `tooling/xtask/src/workflows/_jobs.rs` per design.md D3 and add it to `pull_request.rs`; add its invariants to the generator's tests — both lanes, full-depth checkout, `pnpm_install`, the plan step, and both site steps conditional on the plan's `website` output; run `cargo xtask workflows`; verify the generator tests pass, `just check-generated` is clean, and the regenerated `pull-request.yaml` passes zizmor with no new finding

## 6. Local hook and root recipe

- [ ] 6.1 Add the `website-test` step to `.config/hk.pkl` per design.md D8, globbed to the site's inputs and running the `unit` and `nuxt` projects; verify running the step against a staged change under `website/` executes both projects and a failing spec blocks the commit
- [ ] 6.2 Make the root `justfile`'s `test` recipe run `just website::test` after `just app::test`; verify `just test --run` runs both suites

## 7. Integration

- [ ] 7.1 Open a pull request that changes only a page under `website/content/docs/` and verify the website job runs the type check and the three projects while the Rust job plans nothing; open a second that changes only a crate and verify the website job reports success with the site steps skipped
- [ ] 7.2 Run `openspec validate website-testing --strict` and every `.config/hk.pkl` step; verify both are green

## Workflow follow-up

- After the website job has been green on `main`, add it to the required checks in branch protection by hand.
- Archive the change.
