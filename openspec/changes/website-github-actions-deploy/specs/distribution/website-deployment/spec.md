# Spec Delta

## Purpose

Governs how the website reaches its Worker: the generated job that builds, migrates, and deploys it from the repository, what triggers that job, the single committed file that owns the Worker's settings, how runtime secrets reach the Worker alongside its code, and how local development emulates the deployed runtime without a secret touching disk.

## ADDED Requirements

### Requirement: The site is deployed by a generated workflow from the default branch

The website SHALL be built and deployed by a workflow generated into the repository, running on the repository's CI platform, from the default branch only. No build system outside the repository SHALL clone, build, or deploy the site. Deploys SHALL be serialized so that two never run at once and the later push wins. A maintainer SHALL be able to start a deploy of the default branch by hand; a dispatch from any other branch SHALL be refused.

#### Scenario: A push to the default branch deploys

- **WHEN** a commit that changes the site is pushed to the default branch
- **THEN** the generated workflow builds the site and deploys the Worker, and no other system acts on the push

#### Scenario: Concurrent pushes serialize

- **WHEN** a second qualifying push lands while a deploy is running
- **THEN** the running deploy completes, the second runs after it, and the Worker ends on the later push

#### Scenario: Manual dispatch deploys the default branch

- **WHEN** a maintainer dispatches the workflow on the default branch
- **THEN** the site is built and deployed from it, with the vault's current secrets

#### Scenario: Dispatch from another branch is refused

- **WHEN** the workflow is dispatched on a branch other than the default
- **THEN** the platform refuses the run before any secret is resolved

### Requirement: Only changes to the site's inputs trigger a deploy

The workflow SHALL run when a push to the default branch changes a file the site is built from or shipped by: the website directory, the workspace manifests the package manager resolves it against, the vendored dependency patches, the shipping tool and its dependency manifests, the projected toolchain, or the workflow itself. A push changing none of these SHALL NOT run it.

#### Scenario: A website change deploys

- **WHEN** a push changes a file under the website directory
- **THEN** the workflow runs

#### Scenario: A dependency or toolchain change deploys

- **WHEN** a push changes the lockfile, the workspace manifest, the shipping tool, or a projected tool version, and nothing under the website directory
- **THEN** the workflow runs

#### Scenario: An unrelated push does not deploy

- **WHEN** a push changes only files outside the site's inputs
- **THEN** the workflow does not run

### Requirement: The job runs the toolchain the repository declares

The deploy job SHALL obtain its package manager, runtime, and the compiler for the repository's own tooling from the projected toolchain, selecting the lanes for that work, and SHALL install dependencies with the lockfile frozen. The deploy tool SHALL be the version the site's own lockfile pins. No version SHALL come from the CI image's defaults or from a setting outside the repository.

#### Scenario: Versions follow the projection and the lockfile

- **WHEN** the deploy job installs its tools
- **THEN** each projected tool's version is the one the selected lanes project, the deploy tool's is the one the lockfile pins, and changing either changes the job's tools with no edit to the workflow

#### Scenario: A stale lockfile refuses

- **WHEN** a manifest changed without its lockfile
- **THEN** the install refuses and the job does not ship

### Requirement: Dependencies are cached through the private build cache

The deploy job MAY restore its package store and its compiler registry from the repository's private build cache before installing, and save them after, under the website's own credential for that cache. It SHALL NOT restore from a cache that a run without that credential could have written, and it SHALL NOT cache build output.

#### Scenario: A warm run restores the store

- **WHEN** the deploy job runs after a previous run saved the package store under the same lockfile
- **THEN** the install restores that store and resolves nothing it already holds

#### Scenario: Build output is rebuilt

- **WHEN** the deploy job runs
- **THEN** the site's build output is produced in that run and restored from nowhere

### Requirement: Migrations are applied before the code that needs them

Each deploy SHALL apply the site's pending database migrations to the production database, using the site's own migration runner and its record of what has been applied, after the build succeeds and before any code is uploaded. A migration that fails SHALL stop the deploy with nothing uploaded. A deploy with no pending migration SHALL proceed with the database untouched.

#### Scenario: A deploy migrates first

- **WHEN** a commit adding a migration is deployed
- **THEN** the database has the migration applied before the new code serves a request

#### Scenario: A failed migration ships nothing

- **WHEN** a migration fails to apply
- **THEN** no code is uploaded, and the Worker serves what it served before

#### Scenario: No pending migration, no write

- **WHEN** a commit with no new migration is deployed
- **THEN** the migration record is unchanged

### Requirement: One committed file owns the Worker's configuration

The Worker's name, its bindings, its `workers.dev` route setting, its observability settings, and the names of the runtime secrets it requires SHALL be declared in one committed configuration file, which the deploy carries. The `workers.dev` route SHALL be off. A setting changed in the platform's dashboard SHALL be returned to the committed value by the next deploy.

#### Scenario: The route is off

- **WHEN** a deploy completes
- **THEN** the Worker's `workers.dev` route is disabled

#### Scenario: Bindings and observability are as declared

- **WHEN** a deploy completes
- **THEN** the Worker's bindings and observability settings equal the committed file's, with none reset to a default by the deploy

#### Scenario: A dashboard edit does not survive

- **WHEN** a setting the file declares is changed in the dashboard and a deploy follows
- **THEN** the setting holds the committed value again

### Requirement: Custom domains are outside the deploy's reach

The committed configuration SHALL declare no routes and no custom domains, so the deploy neither creates, removes, nor alters the hostnames the Worker serves. Those are managed on the platform account, apart from the site's code.

#### Scenario: Domains survive a deploy

- **WHEN** a deploy completes
- **THEN** the set of custom domains attached to the Worker is unchanged

### Requirement: Runtime secrets ride every deploy, completely

Each deploy SHALL carry every runtime secret the Worker requires, resolved from the vault at deploy time and written to a file that exists only on the runner's temporary disk for the length of the upload. The credential that performs the upload SHALL NOT be among the secrets uploaded. The deploy SHALL be the only path by which the repository uploads secrets to the Worker.

#### Scenario: A rotation lands on the next deploy

- **WHEN** a runtime secret's value is replaced in the vault and a deploy follows, by push or by dispatch
- **THEN** the Worker holds the new value, with no change to the repository

#### Scenario: The upload credential stays off the Worker

- **WHEN** the Worker's secret names are listed after a deploy
- **THEN** the upload's platform credential is not among them

#### Scenario: Nothing is written into the tree

- **WHEN** a deploy runs
- **THEN** no file containing a secret value is created under the checked-out repository

#### Scenario: No other upload path

- **WHEN** the repository's recipes, tools, and generated workflows are inspected
- **THEN** the deploy is the only one that uploads secrets to the Worker

### Requirement: A required runtime secret cannot be missing silently

The committed configuration SHALL name every runtime secret the Worker reads, and the profile the deploy resolves SHALL require every one of them. A deploy lacking a named secret SHALL be refused before anything is built, migrated, or uploaded.

#### Scenario: A missing required secret refuses the deploy

- **WHEN** a secret named as required cannot be resolved
- **THEN** the shipping tool refuses, names the missing secret, and neither builds, migrates, nor uploads

### Requirement: Each child of the shipping tool sees only its own values

The shipping tool SHALL hand each process it runs only the values that process needs, through that process's environment or a file it names, and SHALL withhold from every child the credential that unlocks the vault. Build-time values SHALL be masked in the job's log. Private runtime values SHALL NOT be present in the build output.

#### Scenario: The build sees build values and no vault credential

- **WHEN** the build runs under the shipping tool
- **THEN** its environment holds the build-time values and holds neither a runtime secret, the platform credential, nor the vault credential

#### Scenario: The migration runner sees migration values and no vault credential

- **WHEN** the migration runner runs under the shipping tool
- **THEN** its environment holds the migration values and holds neither a runtime secret, the platform credential, nor the vault credential

#### Scenario: The uploader sees the platform credential and a file

- **WHEN** the upload runs under the shipping tool
- **THEN** its environment holds the platform credential, the runtime values reach it only through the named file, and the vault credential is absent

#### Scenario: Build values are masked

- **WHEN** a build-time value is printed by the build or a dependency
- **THEN** the job's log shows it redacted

#### Scenario: Private values are absent from the bundle

- **WHEN** the build output is searched for any private runtime value
- **THEN** none is found

### Requirement: Local development emulates the deployed runtime without a secret on disk

The website SHALL offer two local modes: a fast loop under the framework's own dev server with local stores, and an emulation of the deployed runtime on the built output with emulated bindings. Both, and the local build, SHALL receive their values from the resolver through the process environment. The emulation SHALL load only the names the committed configuration declares as required. None SHALL write a secret value to disk.

#### Scenario: The fast loop reads the process environment

- **WHEN** the dev recipe runs under the resolver
- **THEN** the dev server reads every declared value from its environment, uses local stores, and no secrets file is created

#### Scenario: The local build carries its build-time values

- **WHEN** the build recipe runs under the resolver
- **THEN** the prerendered routes and the client bundle carry the build-time values, and no secrets file is created

#### Scenario: The emulation loads only declared names

- **WHEN** the preview recipe runs under the resolver with the platform credential present in the environment
- **THEN** the emulated Worker holds the declared runtime secrets and does not hold the platform credential

#### Scenario: Emulation and deploy agree

- **WHEN** the same commit is run under the preview recipe and deployed
- **THEN** both run the same build output under the same committed configuration
