# distribution/release-publishing Specification

## Purpose

Governs what a published release is and how one comes to exist: which
channels elect to publish and on what evidence, where a release's bytes
are stored and under what name, the per-channel manifest that is the
single point at which a release becomes advertised, the rule that every
target for a channel must succeed before anything is advertised, what a
run withdraws when it falls short, and the integrity standing of the
credential that writes to the store.

## Requirements

### Requirement: A release's bytes live in the artifact store, its record in the forge

A published release SHALL consist of two parts held in two places. Built
artifacts SHALL be written to the artifact store, which is private and
reachable only under a bucket-scoped credential. The release record —
the tag and its generated notes — SHALL be held by the forge. A release
record SHALL NOT carry artifact bytes, and the artifact store SHALL NOT
be the source of release notes.

#### Scenario: Artifacts reach only the store

- **WHEN** a release build produces a distributable bundle
- **THEN** that bundle is uploaded to the artifact store and is not
  attached to the forge's release record

#### Scenario: Notes reach only the record

- **WHEN** a release's notes are generated for a tag
- **THEN** they are written to the forge's release record and no copy is
  placed in the artifact store

### Requirement: An artifact's key is derived from its release, and is written once

Each artifact SHALL be stored under a key derived from its channel,
version, operating system, and architecture, grouped so that one prefix
holds a whole channel and a nested prefix holds a whole minor line, and
so that no two distinct builds share a key. The channel in a key SHALL
be derived from the version rather than supplied independently, and a
reader SHALL recompute it and refuse any request whose channel disagrees
with its version. A key SHALL be written at most once: an upload SHALL
NOT overwrite an existing object. Where a version carries a build
counter, that counter SHALL form part of the key, so that a rebuild of
an already-published version occupies a new key rather than replacing
the bytes of the old one.

#### Scenario: The channel in a key is derived, not supplied

- **WHEN** an artifact's storage location is determined
- **THEN** its channel comes from its version's grammar rather than from
  any independent input, so an artifact cannot be filed under a channel
  its version does not belong to

#### Scenario: One prefix selects a whole channel

- **WHEN** a retention policy is expressed for a single channel
- **THEN** one key prefix selects every artifact of that channel and no
  artifact of another, across every minor line

#### Scenario: A target may carry more than one artifact

- **WHEN** a target produces more than one distributable form of the
  same version
- **THEN** each occupies its own key under that target's prefix, and the
  target counts once toward completeness

#### Scenario: Two platforms of one version do not collide

- **WHEN** two platforms upload their artifacts for the same version
- **THEN** each occupies a distinct key, and both sit under the same
  minor-line prefix

#### Scenario: A rebuild does not replace published bytes

- **WHEN** a channel's release is rebuilt and its version carries a
  build counter distinguishing the rebuild
- **THEN** the rebuild's artifacts occupy new keys and the earlier
  build's objects are left byte-for-byte intact

#### Scenario: An upload never overwrites

- **WHEN** an upload targets a key that already holds an object
- **THEN** the upload is refused and the run is treated as having failed
  that target

### Requirement: Each channel elects what it publishes

A channel SHALL publish only what its election admits. The election is
the bump's: a nightly SHALL be minted only when product work landed
since the previous nightly, and a run finding none SHALL mint no tag, so
no release run starts. The publishing run SHALL publish the tag that
started it, on every channel, or the existing tag a real re-run names. A
dry run SHALL elect nothing to publish: it MAY build for verification,
and SHALL upload nothing to the store, publish no record, and write no
manifest. A real run that names no tag SHALL be refused.

#### Scenario: A quiet repository publishes no nightly

- **WHEN** the nightly bump finds no product work landed since the
  previous nightly
- **THEN** no tag is minted, no release run starts, and no manifest is
  written

#### Scenario: A tagged channel publishes its trigger

- **WHEN** a release run is started by a tag push
- **THEN** that tag's version is the one published, and no other version
  is elected

#### Scenario: A build-only run publishes nothing

- **WHEN** a dry run is asked to build
- **THEN** the build proceeds for verification, and nothing is uploaded,
  advertised, or recorded

#### Scenario: A real run without a tag is refused

- **WHEN** the pipeline is dispatched as a real run with no tag
- **THEN** the run refuses before building, and nothing is published

### Requirement: A channel advertises a release only once every target has succeeded

Each channel SHALL have a declared set of required targets. A build of a
target SHALL NOT publish anything: it SHALL hand its artifacts on, named
as they will be stored, and every publishing act SHALL be performed by a
single job that runs only after the whole set has built. That job SHALL
write the channel's manifest only after every target's artifacts are in
the store, and the manifest SHALL be the last write to the store. The
release-index entry SHALL follow the manifest and SHALL be the run's
only write after it. Completeness SHALL be determined by counting
successful target builds against the required set, and SHALL NOT be
inferred from the absence of failure — a target that was skipped SHALL
block publication exactly as a target that failed.

#### Scenario: A skipped target blocks publication

- **WHEN** a run is invoked for a subset of its channel's required
  targets, with a tag
- **THEN** the publishing job does not run: nothing is uploaded,
  submitted, or advertised, and no release record is published, even
  though no target failed

#### Scenario: A failed target blocks publication

- **WHEN** one target's build fails and the rest succeed
- **THEN** the publishing job does not run: nothing is uploaded,
  submitted, or advertised, and no release record is published

#### Scenario: A complete run advertises exactly once

- **WHEN** every required target for a channel has built successfully in
  a tagged run
- **THEN** the publishing job uploads every target's artifacts,
  publishes the release record, and writes the channel's manifest naming
  that version and its targets

#### Scenario: The manifest is written last

- **WHEN** a publishing run uploads artifacts and writes a manifest
- **THEN** every artifact the manifest names is already present in the
  store at the moment the manifest becomes readable

#### Scenario: The record follows the manifest

- **WHEN** a publishing run writes its index entry
- **THEN** the channel's manifest is already readable, and nothing is
  written to the store afterwards

### Requirement: Every published artifact is retained, and retention changes cost rather than availability

The store SHALL retain every artifact it has ever published, for every
channel and every target, including targets that have no download link.
Reclaiming storage SHALL be achieved by moving an object to a lower-cost
storage class and SHALL NOT be achieved by removing it. An artifact
SHALL remain reachable through the same request path whatever class it
is held in, and the delivery surface SHALL NOT require a client to
initiate a restore before reading one.

#### Scenario: An old release stays available

- **WHEN** an artifact has aged past any retention threshold
- **THEN** it is still retrievable, and a request for it differs from a
  request for a current artifact only in what it costs to serve

#### Scenario: A quiet period changes nothing

- **WHEN** no release is published for an extended period
- **THEN** every previously published artifact remains retrievable, and
  none is removed for having aged

#### Scenario: Targets without a download link are still archived

- **WHEN** a target's artifact has no advertised download path
- **THEN** it is uploaded and retained with the rest of its release

#### Scenario: A client never restores an artifact itself

- **WHEN** an artifact in the lower-cost class is requested
- **THEN** it is reached through the same URL as any other artifact, and
  no separate restore request is asked of the client

### Requirement: The store's write credential is an integrity credential

The credential that writes to the artifact store SHALL be treated as
governing integrity, not confidentiality: whoever holds it can place
bytes that users install as a signed release. It SHALL be resolved only
by the publishing steps that contact the store, under the environment
their job declares, and SHALL NOT be exported into the job environment,
made available to any build, or reachable by any third-party step or
build script in the dependency graph. The same SHALL hold for every
other publishing credential — the app-store credentials and the forge's
write access — each resolved only by the step that uses it, so that no
step holds a credential another step needs.

#### Scenario: Only the contacting steps resolve it

- **WHEN** the publishing job uploads artifacts or writes a manifest
- **THEN** the credential is resolved by that step alone, and no other
  step in the job can read it

#### Scenario: The build never holds it

- **WHEN** a release build compiles the application
- **THEN** no publishing credential is present in the environment that
  compilation runs in

#### Scenario: Each publishing step holds only its own credential

- **WHEN** the publishing job submits to an app store
- **THEN** that step holds the app-store credential and no store or
  forge write credential, and no other step holds the app-store
  credential

#### Scenario: Read access needs no credential of its own

- **WHEN** the download surface reads an artifact from the store
- **THEN** it does so under access granted to the deployment rather than
  a key pair held in configuration

### Requirement: An uploading job holds only a derived, expiring, scoped credential

The long-lived credential that authorises writes SHALL be resolved only
to derive a short-lived one, SHALL NOT be held by any client that
contacts the store, and SHALL be dropped once the derivation is
complete. Every client that writes to the store SHALL be built from a
credential that expires, that is confined to the key prefix of the
channel the run is publishing, and that permits writing objects without
conferring administrative access to the bucket. Only the publishing job
SHALL derive one; no build job SHALL.

The lifetime SHALL be bounded and configurable, so it can follow
publishing durations without a change to the publishing contract.
Deriving a credential SHALL NOT depend on reaching a network service, so
that no external dependency sits between a completed build and its
upload.

#### Scenario: The long-lived credential never reaches a client

- **WHEN** the publishing job prepares to contact the store
- **THEN** the long-lived credential is resolved only to derive a
  short-lived one, is dropped before any store client exists, and no
  client is built from it

#### Scenario: A job's credential expires

- **WHEN** a derived credential outlives its configured lifetime
- **THEN** it no longer authorises writes, whether or not the run that
  minted it has finished

#### Scenario: A job cannot write outside its channel

- **WHEN** a job publishing one channel attempts to write under another
  channel's prefix
- **THEN** the write is refused by the credential's own scope rather
  than by a check in the pipeline

#### Scenario: A credential cannot administer the bucket

- **WHEN** a derived credential is used against the store
- **THEN** it can read and write objects within its scope and cannot
  alter the bucket's own configuration

#### Scenario: Lifetime follows build duration without a contract change

- **WHEN** publishing grows long enough that the current lifetime is too
  short
- **THEN** the lifetime is raised by configuration, and nothing about
  the key layout, the manifest, or the completeness rule changes

#### Scenario: Minting needs no network service

- **WHEN** a derived credential is produced
- **THEN** it is computed locally from the long-lived credential, so no
  credential service can fail a release

#### Scenario: No build derives a credential

- **WHEN** any target's build runs
- **THEN** no store credential is derived or resolved in that job

### Requirement: A release reaches the app stores only after it is complete in the store

A release SHALL be submitted to an app store at most once, by the run
publishing it, and only after every required target's artifacts are
present in the artifact store and the release record is published. A run
that fell short SHALL submit nothing to any app store. A build that
compiles a mobile target SHALL NOT itself submit to a store, so that no
single target can reach a store while another target of the same release
is still building or has failed.

#### Scenario: A shortfall submits nothing

- **WHEN** any required target fails or is skipped in a tagged run
- **THEN** neither app store receives a submission for that release

#### Scenario: A build never submits

- **WHEN** a mobile target finishes building successfully
- **THEN** its artifact is handed on for publishing, and no app store
  has been contacted

#### Scenario: Submission follows the store and the record

- **WHEN** a release is submitted to an app store
- **THEN** every artifact of that release is already in the artifact
  store and the release record is already published

### Requirement: Publishing steps run in order of retractability

The publishing acts of a release SHALL run as distinct steps in one job,
ordered so that each is no less retractable than the one after it:
artifacts are written to the store, then the release record is
published, then the release is submitted to the app stores, then the
channel's manifest is written. Submission to an app store SHALL be the
point of no return: it consumes a build number the store will not accept
again, and SHALL NOT be followed by any step whose failure would require
undoing it. The manifest SHALL be written last because it is what
installed clients and the versionless download URL follow; because
writing it is idempotent, a failure in that step SHALL be repaired by
running the step again rather than by withdrawing the release.

#### Scenario: Nothing irreversible precedes a retractable write

- **WHEN** a publishing run is underway
- **THEN** no step that cannot be undone runs before a step that can

#### Scenario: A failed manifest write is retried, not withdrawn

- **WHEN** every earlier publishing step succeeded and the manifest
  write fails
- **THEN** the release is not withdrawn, the run fails visibly, and
  running the manifest step again completes the release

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

### Requirement: One pipeline publishes every channel, started by its tag

The release pipeline SHALL be one workflow, started by the push of a
release tag, by a dispatch naming an existing tag, or by a call. It
SHALL derive the channel, the version, the flavor, and the store build
numbers from the tag it was started by, SHALL refuse a tag whose tree's
manifest names another channel, and SHALL mint no tag of its own. A
library group's tag SHALL start no release.

#### Scenario: A pushed tag starts its release

- **WHEN** a release tag of any channel is pushed
- **THEN** one release run starts, reads the channel and version from
  the tag, and builds and publishes under that channel's flavor

#### Scenario: A tag disagreeing with its tree is refused

- **WHEN** a tag whose version reads as one channel points at a tree
  whose manifest reads as another
- **THEN** the run fails before any build, naming both channels

#### Scenario: A library tag starts nothing

- **WHEN** a library group's tag is pushed
- **THEN** no release run starts

#### Scenario: A rehearsal without a tag describes the day's nightly

- **WHEN** the pipeline is dispatched as a dry run from a nightly tree
  with no tag
- **THEN** it builds the manifest's version with the run's UTC date
  appended, and publishes nothing

### Requirement: The builder knows only the tree it is given

Testing and building a release SHALL be a called workflow that takes a
ref, checks it out, runs the release test gates, builds every selected
platform stamping the version and build numbers it derives from the ref,
renames the outputs as they will be stored, and hands them to its caller
as run artifacts. It SHALL hold no store, forge, or App credential,
SHALL contact no store, and SHALL report what it built as outputs its
caller counts.

#### Scenario: The builder stamps from the ref

- **WHEN** the builder is given a tag
- **THEN** the version and store build numbers it stamps come from that
  tag, and no caller supplies them

#### Scenario: The builder publishes nothing

- **WHEN** the builder completes every build
- **THEN** no object exists in the store, no release record exists, and
  no store has been contacted

#### Scenario: The caller counts the builder's targets

- **WHEN** the publishing job decides whether the run is complete
- **THEN** it counts the targets the builder reports against the
  channel's required set

### Requirement: The publishing run records the release it committed

The release-index entry for a published tag SHALL be written by the run
that published it, after the channel's manifest, as a pull request to
`main` that merges itself, and SHALL be written on a real run only. A
run that withdrew SHALL write no entry.

#### Scenario: The entry follows the manifest

- **WHEN** a real run commits its manifest
- **THEN** the same run then writes the channel's index entry and opens
  its pull request

#### Scenario: A withdrawn tag is not recorded

- **WHEN** a run falls short and withdraws
- **THEN** no index entry is written for its tag

#### Scenario: A rehearsal renders, not records

- **WHEN** a dry run reaches its publishing steps
- **THEN** the index entry is rendered into the run's artifacts and no
  pull request opens

### Requirement: A shortfall withdraws what the run created, its tag included

A run that fails before submitting to an app store, or that falls short
of its channel's required targets, SHALL withdraw: it SHALL discard the
release record it drafted, delete any objects it uploaded to the store,
and delete the release's tag when the tag's own push started the run. A
tag named by a dispatched re-publication SHALL be left in place, since
its release may already be out. Deleting uploaded objects SHALL NOT be
load-bearing: no manifest names them.

#### Scenario: A pushed tag is withdrawn

- **WHEN** a run started by a tag push fails or falls short before
  submitting to an app store
- **THEN** the drafted record is discarded, the uploaded objects are
  deleted, and the tag is deleted

#### Scenario: A re-published tag survives

- **WHEN** a run dispatched against an existing tag fails or falls short
- **THEN** the drafted record is discarded and the tag is left in place

#### Scenario: Uploaded objects are removed, and their removal is not load-bearing

- **WHEN** a run that uploaded objects to the store fails before
  submitting to an app store
- **THEN** the run deletes those objects, and if a deletion fails the
  objects remain unreferenced and unadvertised rather than the
  withdrawal being treated as incomplete

### Requirement: A withdrawal reverts only the write its tag was minted from

When a withdrawal deletes a preview or stable tag, it SHALL revert the
merge of the write declaring the tag's version, on the series it landed
on, by a bot pull request that merges itself. It SHALL revert nothing
else: whatever that merge's first parent, it SHALL NOT delete a library
tag or a branch or write on `main`, so a withdrawn first preview leaves
its cut in place. A nightly's withdrawal SHALL end at its tag. A run
that leaves the tag SHALL leave the write.

#### Scenario: The write is reverted

- **WHEN** a preview or stable run started by its tag's push fails or
  falls short before submitting to an app store
- **THEN** the tag is deleted and a pull request reverting the write's
  merge commit is open on the series it landed on, merging itself once
  its checks pass

#### Scenario: A failed first preview leaves the cut to resume

- **WHEN** the first preview of a new series fails or falls short before
  submitting to an app store
- **THEN** the preview's tag is deleted and its series write is reverted
  on the series alone; the series branch, the library tags the cut
  minted, and the cut's write on `main` are untouched; and once the
  revert lands, the next preview bump resumes the cut and writes the
  `-pre.1` again

#### Scenario: A nightly's withdrawal ends at its tag

- **WHEN** a nightly run started by its tag's push fails or falls short
  before submitting to an app store
- **THEN** the tag is deleted, nothing is reverted on any branch, and
  the withdrawal reports no failure of its own

#### Scenario: A re-published tag's write stays

- **WHEN** a run dispatched against an existing tag fails or falls short
- **THEN** the write that tag was minted from is untouched

### Requirement: A withdrawal's revert can be finished by dispatch

A withdrawal whose revert never landed SHALL be finishable by a
dispatched workflow taking the withdrawn tag and the merge of the write
declaring its version. It SHALL revert that merge on the tag's series by
a bot pull request that merges itself, since only the bot may write a
version, and SHALL queue in the concurrency group the bump and release
share. It SHALL refuse a nightly tag or a commit that is not that
write's merge, and SHALL delete no ref and write nothing on `main`.

#### Scenario: A stranded revert is finished by dispatch

- **WHEN** a withdrawal deleted a preview's tag, its revert never
  landed, and the workflow is dispatched with that tag and the write's
  merge commit
- **THEN** the bot opens a pull request reverting that merge on the
  series, it merges itself once its checks pass, and bumps stop refusing
  once it lands

#### Scenario: A dispatch naming the wrong write is refused

- **WHEN** the workflow is dispatched with a nightly tag, or with a
  commit whose tree does not declare the tag's version or whose first
  parent already declares it
- **THEN** it refuses naming the tag or the commit, and no pull request
  opens

### Requirement: A failure past the point of no return is not withdrawn

A run that fails at or after submitting to an app store SHALL NOT
withdraw. The stores already hold the build, so the release record, the
store objects, and the tag SHALL be left in place, and the run SHALL
fail visibly, leaving any remaining step to be re-run.

#### Scenario: A failure past the point of no return is not withdrawn

- **WHEN** a run fails at or after submitting to an app store
- **THEN** the release record, the uploaded objects, and the tag are all
  left in place, and the run reports failure without withdrawing
