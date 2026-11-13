# Spec Delta

## MODIFIED Requirements

### Requirement: Release notes are read from the forge

Release notes SHALL be read from the forge's release records using credentials the site holds, and SHALL NOT be expected in the artifact store. The read SHALL happen when the site is built: a build ingests the notes of every release the forge lists at that moment, nightlies included, into the site's own content, and the pages render that content. No request to the site and no visitor's browser SHALL fetch or parse release notes. A release whose notes cannot be read SHALL still be listed with its version and its available downloads.

#### Scenario: Notes come from the record

- **WHEN** a release's notes are rendered
- **THEN** they are the notes of that release's record in the forge, as read by the build that produced the running site

#### Scenario: Notes are parsed once

- **WHEN** a visitor opens a release's page
- **THEN** the page is served from the built content, and the visitor's browser receives no Markdown to parse and makes no request to the forge or to any mirror of it

#### Scenario: Every channel is rendered

- **WHEN** the site is built
- **THEN** stable, preview, and nightly releases listed by the forge each get a page, and each channel's listing shows its releases newest first

#### Scenario: Missing notes do not hide a release

- **WHEN** a published release's notes cannot be read
- **THEN** the release is still listed with its version and downloads

#### Scenario: Every surface serves the same notes

- **WHEN** a release's notes are served through the release listing, the current-release endpoint, or an updater manifest
- **THEN** they are the notes the build ingested for that tag, and no request to the forge is made to serve them

## ADDED Requirements

### Requirement: The notes ingest is additive and repeatable

The build step that ingests release notes SHALL write one document per release the forge lists, keyed by tag, overwriting a document of the same tag and leaving every other document in place. The same forge records SHALL produce the same documents. Draft releases SHALL be excluded. What the ingest writes SHALL NOT be kept in version control. A build that runs the ingest and cannot read the release list SHALL fail rather than publish the site without notes.

#### Scenario: Two builds of one release set agree

- **WHEN** the site is built twice against the same forge records
- **THEN** both builds carry identical release documents

#### Scenario: A tag already present is overwritten in place

- **WHEN** the forge lists a release whose tag already has a document
- **THEN** the build writes that release's document over it and touches no other document

#### Scenario: Drafts are not published

- **WHEN** the forge lists a release marked as a draft
- **THEN** the build writes no document for it

#### Scenario: The forge is unreachable at build

- **WHEN** a build runs the ingest and the release list cannot be read
- **THEN** the build fails and nothing is deployed

#### Scenario: Ingested notes are not committed

- **WHEN** the tree is inspected after a build
- **THEN** the documents the ingest wrote are ignored by version control and no commit contains them

### Requirement: Placeholder notes stand in until real releases exist

The site SHALL carry a committed set of placeholder release documents in the same place and shape as ingested notes, covering every channel, so that preparing, type-checking, and developing the site have releases to render without reaching the forge. The ingest SHALL run in a deploy build and SHALL NOT run in development or preparation unless selected explicitly. Placeholders SHALL be removed from the tree once the forge lists real releases.

#### Scenario: Preparing the site is offline

- **WHEN** the site is prepared or type-checked without the ingest selected
- **THEN** no request to the forge is made and the release pages resolve against the committed documents

#### Scenario: A developer opts into the ingest

- **WHEN** the ingest is selected for a development build
- **THEN** the forge's releases are written beside the committed documents and the release pages render both

#### Scenario: A deploy build always ingests

- **WHEN** the site is built for deployment
- **THEN** the ingest runs and every release the forge lists has a page

#### Scenario: Placeholders leave with the first real release

- **WHEN** the forge lists at least one real release
- **THEN** the change that lands it also removes the placeholder documents from the tree
