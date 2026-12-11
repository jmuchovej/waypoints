# Spec Delta

## REMOVED Requirements

### Requirement: Website at-rest secrets use the same resolver

**Reason**: The requirement fixed three things this change undoes: the website's profile in the repository's manifest (its profiles live in the website's own), a dev-vars file rendered to disk (no secret is written for development any more), and a runtime store fed by a standalone push (it is fed by the deploy, and only by the deploy).

**Migration**: Replaced by _Website secrets resolve through the website's manifest_ and _The website's CI profile resolves under one of its scopes_ below. The standalone push has no successor; a manual dispatch of the deploy workflow is how secrets are re-uploaded without a code change. The dev-vars file has no successor.

## MODIFIED Requirements

### Requirement: A profile resolves exactly what its consumer needs

Resolving a CI-facing profile SHALL require only the secrets its consumer needs. Three profiles face CI. The release profile holds signing material and SHALL be resolved only under a platform scope, touching only that scope's secrets. The ci profile holds every non-signing credential CI uses — the automation identity's credentials and the build-cache store's credential among them — grouped into one scope per consumer, and SHALL be resolved only under one of those scopes; no generated workflow SHALL resolve it unscoped. The website manifest's ci profile is governed by _The website's CI profile resolves under one of its scopes_. Every secret any of the three declares SHALL belong to at least one of that profile's scopes.

#### Scenario: Automation resolves only its own secrets

- **WHEN** a generated job authenticates as the automation identity
- **THEN** it resolves the ci profile under the automation identity's scope, and only that identity's secrets are required and read; no store credential, no signing material, and no developer token is consulted

#### Scenario: Build-cache store resolves under its own scope

- **WHEN** a generated job contacts the build-cache store
- **THEN** it resolves the ci profile under the store's scope, and only the store's secrets are required and read; no automation credential and no signing material is consulted

#### Scenario: Scoped release resolution stays inside the scope

- **WHEN** the release profile is resolved under one platform's scope
- **THEN** only that platform's secrets are required and reach the build, and secrets outside the scope are absent from the build's environment

#### Scenario: No unscoped resolution of a CI-facing profile

- **WHEN** the generated workflows are inspected
- **THEN** every resolution of the release profile and every resolution of the ci profile names a scope

#### Scenario: No unscoped release secret

- **WHEN** the release profile's declarations are compared with the union of all platform scopes
- **THEN** every declared release secret appears in at least one scope

#### Scenario: No unscoped ci secret

- **WHEN** the ci profile's declarations are compared with the union of its consumer scopes
- **THEN** every declared ci secret appears in at least one scope

## ADDED Requirements

### Requirement: Website secrets resolve through the website's manifest

The website's secrets SHALL be declared as profiles in the website's own manifest, with coordinates for the vault CI reads, and resolved through the same resolver as every other profile, by its command line or its library. No recipe or tool SHALL decrypt a store directly or write a secret value under the working tree. The profiles SHALL declare exactly the values the website's build, runtime, migration runner, and deploy read, under the names they read them by.

#### Scenario: Local recipes resolve into the process

- **WHEN** the website's dev, build, preview, or migration recipe runs
- **THEN** the resolver supplies the profile's values to that process's environment, and no file containing a secret value is written under the website directory

#### Scenario: The shipping tool resolves in-process

- **WHEN** the website's shipping tool runs
- **THEN** it resolves the manifest through the resolver's library, writes the runtime values only to a file outside the working tree that it removes on exit, and places no value in the job's environment

#### Scenario: Runtime store is fed at deploy

- **WHEN** the website is deployed
- **THEN** every secret in the runtime scope is uploaded to the runtime store under its declared name together with the code, additively, and nothing is read from any other source

#### Scenario: Declared names are the consumers' names

- **WHEN** the website profiles' declarations are compared with the names the site's runtime configuration and its migration runner read from the environment
- **THEN** every declared value is read under that exact name, and no name they read is undeclared

### Requirement: The website's CI profile resolves under one of its scopes

The website manifest's CI-facing profile SHALL group its declarations into scopes by consumer: the build, the runtime, the migration runner, the deploy credential, and the build-cache credential. A generated workflow, and the shipping tool it runs, SHALL resolve that profile only under one of those scopes. Every declared secret SHALL belong to at least one scope, and the deploy's credential to the deploy scope alone.

#### Scenario: The build resolves only build values

- **WHEN** the shipping tool resolves the profile for the build
- **THEN** only the build scope's values are required and read; no runtime secret and no platform credential is consulted

#### Scenario: The migration runner resolves only migration values

- **WHEN** the shipping tool applies migrations
- **THEN** only the migration scope's values reach the runner's environment, and the platform credential is not among them

#### Scenario: The upload resolves only runtime values

- **WHEN** the shipping tool renders the runtime secrets for upload
- **THEN** only the runtime scope's values are rendered, and the platform credential is not among them

#### Scenario: The cache resolves only cache values

- **WHEN** the deploy job restores or saves the build cache
- **THEN** only the cache scope's values are required and read, and the vault consulted is the website's

#### Scenario: No unscoped resolution of the website profile

- **WHEN** the generated workflow and the shipping tool's resolutions are inspected
- **THEN** every resolution of the website's CI profile names a scope

#### Scenario: No unscoped website secret

- **WHEN** the profile's declarations are compared with the union of its scopes
- **THEN** every declared secret appears in at least one scope
