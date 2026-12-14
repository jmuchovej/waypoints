# Spec Delta

## Purpose

How a change to the website is verified before it merges: the job that gates it and how that job scopes itself to the site's inputs, the tiers of checks and the reach each may assume, where tests live, how fixtures are built, and which tiers the local hook runs.

## ADDED Requirements

### Requirement: A website change is gated by a job that always reports

The pull-request workflow SHALL include a job that verifies the website on every pull request and every push to `main`. The job SHALL run and report a conclusion regardless of which files changed, so that branch protection can require it without a path filter leaving the check unreported.

#### Scenario: A change to the site runs its checks

- **WHEN** a pull request changes a file under the site's tree
- **THEN** the job runs the site's type check and its test suite, and the pull request fails if either fails

#### Scenario: A change elsewhere still reports

- **WHEN** a pull request changes nothing the site reads
- **THEN** the job reports success without running the site's type check or test suite

#### Scenario: The job can be required

- **WHEN** branch protection requires the job and a pull request touches only Rust crates
- **THEN** the job's conclusion is present on the pull request and mergeability is decided by the Rust results

### Requirement: The job scopes itself by the planner's verdict

Whether the site may have changed SHALL be decided by the repository's test planner from the changed files and published beside the Rust filterset, and the job SHALL consume that verdict rather than a path filter of its own. The site's inputs SHALL be its own tree, the root package manifests and lockfile the package manager reads, and the vendored dependency patches.

#### Scenario: A path under the site's tree is affirmative

- **WHEN** the changed set contains a path under the site's tree
- **THEN** the verdict is affirmative

#### Scenario: A dependency input is affirmative

- **WHEN** the changed set contains the lockfile or a root package manifest and nothing under the site's tree
- **THEN** the verdict is affirmative

#### Scenario: Unrelated paths are negative

- **WHEN** the changed set is empty, or contains only crates, documentation, or workflow files
- **THEN** the verdict is negative

#### Scenario: The Rust filterset is unaffected

- **WHEN** the changed set contains both a path under the site's tree and a path in a crate
- **THEN** the verdict is affirmative and the Rust filterset is exactly what the crate change alone would plan

### Requirement: The suite has three tiers with declared reach

The site's test suite SHALL be organised in three tiers, each confined to a stated reach: pure specs run in a plain runtime with no framework, network, or DOM; framework specs boot the framework's test environment and stub the endpoints and injected globals they need, never a live server; server specs boot the site in-process and assert over HTTP, never through a browser.

#### Scenario: A pure spec needs nothing but the runtime

- **WHEN** a pure spec runs with network access removed and no framework loaded
- **THEN** it passes

#### Scenario: A framework spec stubs what it fetches

- **WHEN** a framework spec needs data an endpoint serves
- **THEN** it registers a stub for that endpoint, and no request leaves the process

#### Scenario: A server spec asserts over HTTP

- **WHEN** a server spec runs
- **THEN** the site is started in-process, responses are asserted on status, headers, and body, and no browser is launched

### Requirement: Code is not relocated to make it testable

Where source lives SHALL be decided by which parts of the site must reach it, never by which tier can test it conveniently. A spec SHALL exercise a unit through the surface its callers use — a composable is mounted and observed, a component is rendered and interacted with, a plain function is called — and no function is lifted out of a composable or component for a test's sake.

#### Scenario: A composable is verified as its callers see it

- **WHEN** a spec verifies how the navigation composable scopes the tree, chooses previous and next entries, or derives a breadcrumb trail or headline
- **THEN** it provides the tree the way the application does, mounts a consumer of the composable, and asserts what that consumer renders or exposes

#### Scenario: A helper already in a shared location is called directly

- **WHEN** a spec verifies a helper that already lives in a shared or auto-imported location for reasons of its own
- **THEN** it calls the helper directly in the pure tier, and the helper is not moved to be tested

### Requirement: Fixtures are hand-written and shape-complete

Test fixtures SHALL be authored to cover every shape the data can take, rather than captured from the site's current content, so that an edit to content cannot change a test's outcome.

#### Scenario: Content edits do not fail tests

- **WHEN** a page is added to, renamed in, or removed from the site's content
- **THEN** no test outcome changes

#### Scenario: The navigation fixture covers the shapes

- **WHEN** the navigation fixture is inspected
- **THEN** it contains a section with an index page, a section without one, a top-level page with children, and a top-level page without, across both collections

### Requirement: Specs live outside the directories the framework scans

Spec files SHALL live under a dedicated test directory in the site, never beside their sources in a directory the framework scans for routes, components, or auto-imports.

#### Scenario: No spec becomes a route or an import

- **WHEN** the site's routes, components, and auto-imports are enumerated
- **THEN** no spec file appears among them

#### Scenario: A new spec has one home

- **WHEN** a spec is added for any tier
- **THEN** it is placed under the test directory in that tier's subdirectory

### Requirement: The local hook runs the fast tiers

The repository's commit hooks SHALL run the pure and framework tiers when a commit touches the site's inputs, and the root test recipe SHALL run the site's suite alongside the app's.

#### Scenario: A commit to the site is checked locally

- **WHEN** a commit touches a file among the site's inputs
- **THEN** the hook runs the pure and framework tiers and blocks the commit if either fails

#### Scenario: The root recipe reaches the site

- **WHEN** the root test recipe runs
- **THEN** the app's suite and the site's suite both run

### Requirement: The sign-in sequence is verified at the HTTP level where the test server allows

The sequence of signing in, being asked for a second factor, and verifying it SHALL be exercised against the in-process site's authentication endpoints when the site's data bindings are available there. When they are not, the sequence SHALL be an opt-in suite against a developer's running site, excluded from the gate, and that status SHALL be recorded beside the suite.

#### Scenario: The sequence runs in the gate

- **WHEN** the in-process site exposes the data bindings authentication needs
- **THEN** the server tier signs a user up, enables the second factor and confirms it, signs in and receives a second-factor challenge with no session, verifies and receives a session, and is refused when verifying with no pending sign-in

#### Scenario: The sequence is opt-in otherwise

- **WHEN** the in-process site cannot expose those bindings
- **THEN** the sequence runs only when explicitly selected against a developer's running site, the gate does not include it, and the limitation is recorded beside the suite
