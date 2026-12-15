## ADDED Requirements

### Requirement: Every publishing run renders the store listing

Every publishing run, dry or real and on every channel, SHALL render the
store listing from the tree it publishes before its first write to the
store, so a render that fails stops the run before anything is uploaded,
published, or submitted. The listing SHALL be every image the render
writes for the stores, together with the contact sheet that indexes
them.

#### Scenario: Every channel renders its listing

- **WHEN** a nightly, preview, or stable run reaches its publishing
  steps
- **THEN** the listing is rendered before the first write to the store,
  whether the run is dry or real

#### Scenario: A failed render publishes nothing

- **WHEN** the render fails
- **THEN** no object is uploaded, no release record is published, and
  neither app store is contacted

### Requirement: A release's listing is stored beside its artifacts

A publishing run SHALL stage its rendered listing with the builds it
publishes, and a real run SHALL upload it through the upload that writes
the artifacts. Each listing file SHALL be stored under its release's
minor-line prefix, beneath a listing segment no platform takes and a
directory named by its tag, at the path the render wrote it to. Each key
SHALL be written once and retained as an artifact is, and the listing
SHALL NOT be attached to the release record.

#### Scenario: The listing is staged with the builds

- **WHEN** the publishing job has rendered the listing
- **THEN** the listing is staged beside the builds' artifacts, and
  nothing but the rendered images and their contact sheet is staged with
  it

#### Scenario: A stray staged file is refused

- **WHEN** the staged listing holds a file that is neither a rendered
  image nor the contact sheet
- **THEN** the upload refuses before writing anything, naming the file

#### Scenario: The listing sits under its release's prefix

- **WHEN** a real run publishes `v0.1.0-pre.2`
- **THEN** every listing file is stored under
  `preview/v0.1.x/listing/v0.1.0-pre.2/`, so the preview prefix and the
  `v0.1.x` prefix within it both select it

#### Scenario: The listing precedes the record

- **WHEN** the release record is published
- **THEN** the listing is already in the store, written by the upload
  that wrote the artifacts

#### Scenario: A listing key is written once

- **WHEN** the upload targets a listing key that already holds an object
- **THEN** the upload is refused and the run fails before its record is
  published, as for any artifact

#### Scenario: The listing is retained as an artifact is

- **WHEN** a release's listing has aged past its channel's retention
  threshold
- **THEN** it is held in the lower-cost storage class and is not removed

### Requirement: A release's listing is neither advertised nor served

No channel manifest SHALL name a listing file, and the download surface
SHALL NOT serve one. A run that withdraws SHALL withdraw every object
under its release's listing directory, whatever files the render
produced, as it withdraws the artifacts it uploaded.

#### Scenario: No manifest names the listing

- **WHEN** a channel's manifest is written
- **THEN** it names the release's targets and their artifacts, and no
  listing file

#### Scenario: The download surface refuses a listing key

- **WHEN** a request names the key of a listing file
- **THEN** it is refused and no object is read

#### Scenario: A shortfall withdraws the listing

- **WHEN** a run that uploaded its listing withdraws
- **THEN** every object under the release's listing directory is
  withdrawn with the artifacts, under the same rule, though no fixed
  list names those objects

### Requirement: The listing's inputs are read by a run and written only by a person

A run SHALL read the frames and captures prefixes only through a client
built from a derived credential that expires, is confined to those
prefixes, and permits reading alone. Those prefixes SHALL be written
only by a person's command, outside any run, through a credential
derived from the long-lived one in the same way and confined to them. No
run SHALL derive a credential that can write there.

#### Scenario: Fetching the inputs cannot write

- **WHEN** the publishing job fetches the listing's inputs
- **THEN** its credential reads the frames and captures prefixes alone,
  and a write anywhere, or a read under a channel's prefix, is refused
  by the credential's own scope

#### Scenario: No run writes the inputs

- **WHEN** a step of any run attempts to write under the frames or
  captures prefix
- **THEN** the write is refused by its credential's own scope

#### Scenario: A person uploads the inputs

- **WHEN** a person uploads frames or captures from a workstation
- **THEN** the command derives an expiring credential confined to those
  prefixes from the long-lived one, the long-lived credential reaches no
  client, and no channel's prefix is writable through it

## MODIFIED Requirements

### Requirement: A dry run's writes go to the run's own artifacts

A dry run SHALL render what a real run would have written — the release
notes, the channel manifest, the release-index entry, and the listing —
and upload them, with any builds, as artifacts of the run itself. It
SHALL write nothing to the artifact store, create or edit no release
record, mint no tag, open no pull request, and submit to no app store.
Having created nothing, it SHALL withdraw nothing, so a dry run against
an existing tag leaves that release's record, objects, and tag intact.

#### Scenario: The rendered writes are readable from the run

- **WHEN** a dry run completes with every required target built
- **THEN** its artifacts hold the notes, the manifest, the index entry,
  and the rendered listing the real run would have written, alongside
  the builds

#### Scenario: A dry run's listing is the one a real run would upload

- **WHEN** a dry run reaches the upload
- **THEN** its artifact holds the staged listing at the paths the real
  upload would store it under, names every key that upload would write,
  and the store gains no object

#### Scenario: Nothing reaches the store or the forge

- **WHEN** a dry run completes
- **THEN** the artifact store holds no new object, no release record was
  created or changed, and no tag was created

#### Scenario: A dry run skips the stores

- **WHEN** a dry run reaches the publishing steps
- **THEN** neither app store is contacted, and the point of no return is
  never marked

#### Scenario: A dry run against a published tag withdraws nothing

- **WHEN** a dry run names a tag whose release is already published and
  one of its builds fails
- **THEN** the release's record, store objects, and tag are left as they
  were

#### Scenario: No build, no publish steps

- **WHEN** a dry run is asked not to build
- **THEN** no target records completion, and the publishing job does not
  run
