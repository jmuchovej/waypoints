## ADDED Requirements

### Requirement: Bundle layout carries only domain-level identifiers

An exported Bundle SHALL be a plain directory containing
`manifest.json`, `library/<ChartID>/<MarkID>.md` (one file per exported
Landmark, grouped by its Chart), `library/<ChartID>/_schema.json` (one
per Chart directory), `terrain.jsonl`, and `marks.jsonl`. The directory
names `assets/` and `beacons/` are reserved and SHALL NOT be emitted.

No database-local identifier — rowid, sequence, or similar — SHALL
appear anywhere in a Bundle. Every identifier is a domain-level stable
handle (`MarkID`, `ChartID`, `FeatureID`, `GlyphID`) serialized
transparently.

#### Scenario: Landmark placement

- **WHEN** a store containing a Landmark of Chart `c4d8` with root Mark
  id `018f…` is exported
- **THEN** the Bundle contains `library/c4d8/018f….md` and
  `library/c4d8/_schema.json`

#### Scenario: No reserved directories

- **WHEN** any store is exported
- **THEN** the Bundle contains no `assets/` and no `beacons/` directory

### Requirement: Export-Bundles carry declared identity and never source keys

Every identity in an export-Bundle SHALL be a declared `id`. The `src`
form (importer provenance) SHALL NOT appear in an export-Bundle; an
ingester encountering a `src`-keyed identity in Bundle position SHALL
refuse it as malformed rather than resolving it.

#### Scenario: A src-keyed file is refused

- **WHEN** a Bundle file carries an identity comment of the form
  `<!-- wp:mark {"src": …} -->`
- **THEN** ingest refuses with a malformed-Bundle error naming the file
  and line
- **AND** the store is unchanged

### Requirement: The Landmark file serializes the flattened root Mark as frontmatter

A Landmark file SHALL open with YAML frontmatter carrying the flattened
root Mark: `title`, `chart` (a `ChartID` — 4-character base-36 or
`builtin.{name}`), `icon` when the Landmark has one, `created` and
`updated` as ISO-8601 UTC wall-clock timestamps with explicit `Z` and
millisecond precision, and `readings` keyed by `FeatureID`.

The `chart` value is the whole `ChartID`, `builtin.` prefix included —
not the display name, which would collapse a builtin binding and a
custom Chart of the same name onto one identity.

#### Scenario: An icon survives

- **WHEN** a Landmark carrying an icon is exported and re-ingested
- **THEN** the icon is unchanged

The frontmatter `created` and `updated` SHALL be marked `# advisory`:
`marks.jsonl` is normative for every Mark's timestamps, and the
frontmatter values are read only when a Landmark has no `marks.jsonl`
line.

Human-readable feature names SHALL ride only as YAML comments trailing
the reading's key line — advisory, regenerated on every export, and
ignored on ingest — so a reading costs no extra line. Relation Readings
serialize as lists of `{ref, label?}` where `ref` is normative and
`label` is advisory and regenerated. Rich-text Readings serialize as
YAML block scalars with normalized chomping. No hybrid logical clock,
op-log record, or sync artifact SHALL appear anywhere in a Bundle.

#### Scenario: Reading keys are FeatureIDs

- **WHEN** a Landmark with a Reading on feature `a1b2` ("Attendees") is
  exported
- **THEN** the frontmatter key is `a1b2`, with `# Attendees` present
  only as a comment on that key's line

#### Scenario: Advisory labels are not trusted

- **WHEN** a Bundle is ingested whose reading comments and `label`
  values were hand-edited to arbitrary text
- **THEN** the ingested store is identical to ingesting the same Bundle
  with those comments and labels removed

#### Scenario: Timestamps survive ingest

- **WHEN** a Bundle whose `marks.jsonl` line for a Landmark carries
  `"updated":"2026-08-02T09:41:00.000Z"` is ingested
- **THEN** the resulting Mark's update timestamp is exactly that
  instant, whatever its frontmatter's advisory `updated` says

### Requirement: Every body Mark carries an identity comment

Every Mark in a Landmark body SHALL be preceded by a `wp:mark` identity
comment carrying its `id` and nothing else: `<!-- wp:mark <MarkID> -->`.
A Mark with children SHALL use paired
`<!-- wp:mark … --> … <!-- /wp:mark -->` comments enclosing them; a Mark
without children SHALL use a single unpaired comment. Sibling blocks
SHALL be separated by a blank line, so each reads as its own paragraph
to any markdown reader and an editor can fold it.

A Landmark nested under another Mark SHALL appear in its parent's body
at its sibling position, as an identity comment over a `[[Title]]` line
naming it; its content lives in its own file.

A Mark shared by multiple Landmarks SHALL be rendered once and
byte-copied into every containing file — identical identity comment,
identical content — so divergence within a single export is impossible.
On ingest, identical `id` resolves to the same Mark.

#### Scenario: Leaf and container pairing

- **WHEN** a Landmark body containing a paragraph and a blockquote with
  children is exported
- **THEN** the paragraph carries one preceding identity comment and no
  closing comment
- **AND** the blockquote carries an opening and a closing comment
  enclosing its children

#### Scenario: Siblings are separated

- **WHEN** a Landmark body with two sibling paragraphs is exported
- **THEN** a blank line stands between the first paragraph and the
  second's identity comment

### Requirement: Divergent same-id duplicates refuse loudly

When ingest encounters the same `id` with byte-different content across
files, it SHALL refuse the Bundle with a per-UUID conflict report naming
every involved file. It SHALL NOT pick a winner silently.

#### Scenario: Bundle surgery is detected

- **WHEN** two hand-merged files carry the same `wp:mark` id with
  different paragraph text
- **THEN** ingest refuses with a conflict report listing that id and
  both file paths
- **AND** the store is unchanged

### Requirement: Terrain edges export by exactly one of two tiers

Structural (child) edges SHALL be carried by document nesting; every
other edge kind, `Reading` included, by a `terrain.jsonl` line. The
exporter's dispatch over edge kinds SHALL be exhaustive without a
wildcard: introducing a new edge kind without an explicit tier
assignment fails compilation. The ingester SHALL reconstruct Terrain as
exactly the union of the two tiers — no edge is silently dropped, and
none is synthesized from reading refs.

`terrain.jsonl` lines are `{src, dst, kind, order?, extra?}`.
Constitutive lines are the edge record. Annotative lines (child kind)
exist only to attach `extra` to an edge whose structure lives in the
projection, addressed by the natural key `(src, dst, kind, order)`; an
annotative line matching no projected edge SHALL refuse the Bundle as
malformed.

A `TerrainID` SHALL NOT appear in a Bundle; edge identities regenerate
unconditionally on ingest. `order` is an ordinal among parallel
`(src, dst, kind)` edges; runtime order strings regenerate on ingest and
SHALL NOT be carried.

#### Scenario: Custom edge survives via the sidecar

- **WHEN** a store containing a custom-kind edge with an `extra` payload
  is exported and re-ingested
- **THEN** the edge exists with its kind, endpoints, and `extra` intact,
  under a fresh edge identity

#### Scenario: Orphan annotative line refuses

- **WHEN** `terrain.jsonl` carries a child-kind line whose
  `(src, dst, kind, order)` matches no edge reconstructible from the
  projection
- **THEN** ingest refuses with a malformed-Bundle error citing that line

#### Scenario: New edge kind cannot ship untiered

- **WHEN** a new `TerrainKind` variant is added without a tier
  assignment in the exporter dispatch
- **THEN** the workspace fails to compile

### Requirement: Entity residue lands in per-entity carriers

Every Mark in the Bundle (Landmark roots and Content Marks alike) SHALL
export one `marks.jsonl` line, `{id, created, updated, extra?}`,
carrying its normative timestamps and, when it has one, its `extra`. A
Content Mark with no line SHALL refuse. `extra` on edges rides in their
`terrain.jsonl` lines. `extra` on Charts rides inside the Chart's
`_schema.json`. Re-ingesting a Bundle SHALL restore every `extra` value
unchanged.

#### Scenario: Mark extra round-trips

- **WHEN** a store whose Content Mark carries namespaced `extra` is
  exported and re-ingested
- **THEN** that Mark carries the identical `extra` value

### Requirement: Every referenced Chart exports a valid, lossless schema

Every Chart referenced by an exported Landmark — builtin or custom —
SHALL emit a `_schema.json` that validates against the JSON Schema
Draft-07 meta-schema and carries the Chart losslessly (features, name,
description, icon, and the Chart's `extra`). The ingester SHALL validate
each Landmark's frontmatter readings against its Chart's schema.

On ingest, `builtin.*` bindings resolve to the application's own builtin
Charts — a Bundle SHALL NOT overwrite a builtin definition; a Bundle
builtin schema requiring what the application's builtin lacks produces a
per-Chart conflict entry. Custom Charts ingest as upserts from their
schema documents.

#### Scenario: Meta-schema validity

- **WHEN** any store is exported
- **THEN** every `_schema.json` in the Bundle validates against the
  Draft-07 meta-schema

#### Scenario: Custom Chart round-trips

- **WHEN** a store with a user-defined Chart (select features with
  glyphs, a reference feature, and Chart `extra`) is exported and
  ingested into an empty store
- **THEN** the resulting Chart equals the original, id included

#### Scenario: Invalid reading refuses

- **WHEN** a Landmark file carries a reading value that violates its
  Chart's schema
- **THEN** ingest reports a validation error naming the file and feature

### Requirement: Ingesting an export reproduces the store

For any Waypoints store, `ingest(export(store))` SHALL equal the store
over content, structure, and identity: every live Mark (data, `extra`,
created and updated timestamps, id), every live Terrain edge (endpoints,
kind, ordinal sequence, `extra`), and every Chart. Edge identities and
order strings are regenerated machinery and are exempt. Soft-deleted
Marks and edges SHALL NOT export; a Bundle is a freeze-frame of live
knowledge, and deletion in a freeze-frame is absence.

#### Scenario: Roundtrip equality

- **WHEN** a store is exported and the Bundle is ingested into an empty
  store
- **THEN** the two stores are equal over content, structure, and
  identity, with fresh edge identities and order strings

#### Scenario: Tombstones stay behind

- **WHEN** a store containing a soft-deleted Mark is exported
- **THEN** no file, sidecar line, or schema in the Bundle references
  that Mark's id

### Requirement: The projection reads as text once comments are stripped

Stripping every comment from every projection file SHALL yield documents
that read as text, proper — every remaining marker a legible dialect
convention, with zero machine-shaped residue (`wp:` markers, and UUIDs
save as the target of a link to a Mark the Bundle does not carry).
Renderer conformance is not the bar; the claim is Org-Mode-style
plain-text legibility. Content a reader should see rides in dialect
syntax or attributes; identity and provenance ride in comments; nothing
else exists.

#### Scenario: The 1980 test

- **WHEN** all comments are stripped from every `.md` file in an
  exported Bundle
- **THEN** no file contains a `wp:` marker, a UUID, or other
  machine-shaped residue, save the bare target of a link to a Mark the
  Bundle does not carry
- **AND** every file still parses under the dialect grammar

### Requirement: Inline references project as wiki links

An inline mention SHALL project as a `[[…]]` wiki link naming its target
in plain text, and ingest SHALL resolve the name back to the same
`MarkID`:

- A Landmark is named by its title's plain text. Every Landmark sharing
  a title — and any whose title is empty or reads as an id — SHALL carry
  a suffix, `Title (4f2a)`, from the start of its id, lengthened until
  the holders differ. No holder is left unsuffixed.
- A Content Mark is named `[[Page Title#4f2a]]`: the Landmark whose file
  writes it, plus the shortest id prefix (four characters or more) that
  is unique among that file's blocks. A block written in several files
  is named in the first by Landmark id.
- A target the Bundle does not carry keeps its bare `MarkID`.

A label after a pipe (`[[target|label]]`) is the anchor text and SHALL
survive export and ingest unchanged. A label equal to its Landmark
target's title is elided, except inside a Landmark title, whose names
are built before any mention resolves. A mention carrying no label SHALL
have one generated, from the target's title, on ingest.

#### Scenario: Landmark mention round-trips

- **WHEN** a paragraph mentioning a Landmark titled "Cosmos" is exported
- **THEN** the projected text carries `[[Cosmos]]`
- **AND** re-ingesting reconstructs the mention with the same target id

#### Scenario: Shared titles are all suffixed

- **WHEN** two Landmarks titled "Cosmos" are mentioned and exported
- **THEN** both links carry a suffix drawn from their ids
- **AND** each resolves to its own Landmark on ingest

#### Scenario: A block mention names its page

- **WHEN** a paragraph mentioning a Content Mark is exported
- **THEN** the link reads `[[Page Title#prefix]]`
- **AND** re-ingesting reconstructs the mention with that block's id

#### Scenario: Anchor text is content

- **WHEN** a mention whose anchor text differs from its target's title
  is exported and re-ingested
- **THEN** the anchor text is unchanged

#### Scenario: A bare mention gains a label

- **WHEN** a Bundle carrying `[[Title]]` with no label is ingested
- **THEN** the reconstructed mention's text is the target's title

### Requirement: Export output is byte-stable

Exporting the same store twice SHALL produce byte-identical Bundles:
stable file ordering, stable key ordering (unordered collections sorted
at the serialization boundary), and normalized YAML chomping.

#### Scenario: Determinism

- **WHEN** one store is exported twice
- **THEN** the two Bundles are byte-identical file by file

### Requirement: The manifest versions the Bundle and gates ingest

`manifest.json` SHALL carry `bundle_format` (semver), the exporting
application's version, the `domain` crate's version, the export
timestamp, entity counts, a census of the content variants the Bundle
uses, and optional territory identity. While the format is pre-freeze,
exported Bundles carry a `0.x` version; the frozen `1.0.0` is reserved
for the data covenant.

An ingester SHALL support a _set_ of `bundle_format` versions, not only
the one it writes, and SHALL refuse a Bundle outside that set before
reading any other file. The supported set narrows only on a deliberate
schedule, so a Bundle written by one build stays readable by later ones
for an extended period.

The `domain` version answers whether a Bundle's grammar may be newer
than the reading build's: `domain` is its own release group, so adding a
content, reading, feature, or terrain variant necessarily bumps it. The
census answers whether anything new is actually _present_ — a Bundle
written by a newer `domain` that uses no new variants is fully readable,
and the version alone cannot say so.

#### Scenario: An unsupported format is refused before anything is read

- **WHEN** a Bundle whose manifest declares a `bundle_format` outside
  the ingester's supported set is ingested
- **THEN** ingest refuses with a version error and reads nothing else

#### Scenario: An older supported format still ingests

- **WHEN** a Bundle declaring an earlier `bundle_format` that is still
  within the supported set is ingested
- **THEN** ingest proceeds

#### Scenario: A newer grammar is reported, not guessed at

- **WHEN** a Bundle declares a `domain` version newer than the reading
  build's
- **THEN** the result reports which version wrote it, alongside the
  census of variants it uses

### Requirement: Ingest is atomic

A refused Bundle SHALL leave the store untouched: ingest applies as a
single transaction, and every refusal path — malformed grammar, identity
conflict, schema violation, orphan annotative line, version gate — rolls
back completely.

#### Scenario: No partial ingest

- **WHEN** a Bundle's final file carries a divergent duplicate and every
  earlier file is valid
- **THEN** after the refusal, the store contains none of the Bundle's
  entities

## Decisions

### 2026-08-18 — Soft-deleted entities are absent from Bundles

_Rationale:_ a Bundle is a freeze-frame carrying knowledge, not an op
log. Exporting tombstones would either resurrect deleted content on
ingest or demand marker files that violate legibility; deletion history
is sync's cargo, excluded from Bundles by the freeze-frame ruling.
_Rejected:_ exporting tombstoned entities with a deletion marker —
corpse files a CommonMark reader must see, and op-log semantics smuggled
into a format that rules them out.

### 2026-08-18 — Chart losslessness rides `x-waypoints` inside a real Draft-07 document

_Rationale:_ Draft-07 keywords generated from features make the schema
usable by external tooling and by ingest validation, but cannot carry
feature-kind richness (display modes, glyph palettes, grouped selects);
fidelity demands the canonical Chart travel too. Unknown keywords are
Draft-07-legal, so one reserved `x-waypoints` member carries it — and
the Chart's `extra` with it — while the document still validates against
the meta-schema. _Rejected:_ Draft-07-only (silently lossy — a fidelity
violation by construction); a separate chart sidecar (the schema file is
already the per-Chart structured carrier).

### 2026-10-21 — Reading edges are constitutive, not rebuilt from refs

_Rationale:_ the three-tier design assumed `References` readings and
`Reading`-kind edges are kept in step. They are not: nothing in the app
materializes those edges, so rebuilding them from refs on ingest would
invent edges and break `ingest(export(store)) == store` for every store
with a reference reading. A sidecar line per `Reading` edge is lossless
whether or not the app ever keeps the two in step. _Rejected:_
rebuilding from refs (fabricates edges today); dropping `Reading` edges
(loses them in any store that has them).

### 2026-10-21 — Content Marks carry their timestamps in the identity comment

_Rationale:_ the round trip quantifies over every Mark's timestamps, and
only a Landmark had a carrier for them (its frontmatter). Timestamps are
machine metadata, which the carrier rule assigns to comments.

### 2026-10-21 — A nested Landmark keeps its place in its parent's body

_Rationale:_ a child edge to a Landmark had no carrier — the body
skipped it and the sidecar holds only annotations for structure.
Rendering it in place as an identity comment over a `[[id|title]]` line
keeps its sibling position and reads as a link once comments are
stripped.

### 2026-10-21 — What cannot survive a round trip is a warning on export

_Rationale:_ the exporter serializes what the store holds and never
refuses — getting data out is the covenant's point — so a cycle-closing
child edge, Content unreachable from any Landmark, and a reading its own
Chart rejects are reported rather than written in a form ingest would
refuse.

### 2026-10-21 — Builtin feature and option ids derive from stable slugs

_Rationale:_ builtin ids were random and re-minted on every launch, so
no Bundle could ingest anywhere but the store that wrote it — and live
readings were orphaned at each boot. A slug's SHA-256, reduced into the
id space, gives the same id in every store; the slug is fixed and
decoupled from the display name, so renaming a feature does not re-key
readings. This is the minimal form of the stable-builtin-id work;
upgrading a drifted builtin in place remains out of scope.

### 2026-10-20 — Version skew is three problems, not one

_Rationale:_ "can this build read this Bundle" collapses three unrelated
questions (John's taxonomy, 2026-10-20), and each wants a different
answer:

1. **Wire format** — the Bundle's layout and file set. Handled like an
   LTS series: the ingester supports a set of `bundle_format` versions
   and the set narrows on a schedule, so a Bundle stays readable across
   builds for an extended period.
2. **Feature surface** — content, reading, feature and terrain variants.
   Not a refusal: the result reports what it cannot represent and which
   version wrote it, so a person can upgrade or change the value.
   `domain` is its own release group, so a variant addition necessarily
   bumps its version — that version in the manifest is the grammar
   signal, and the census says what is actually used.
3. **Builtin Chart drift** — a builtin gaining or losing features. The
   intended answer is to ingest the Bundle as it stands and then offer
   an additive in-place upgrade of the clashing Chart. **Out of scope
   here.** Builtin feature ids are now stable (derived from slugs,
   below), which was the first blocker; the second, a UI for a person to
   diff and accept the change, does not exist. Until it lands, the
   per-Chart conflict refusal above stands as the interim.

_Rejected:_ generating JSON Schemas for the domain's own variant types
(via `schemars`) to support an attribute-level diff — the `domain`
version answers the "is this newer" question with one field and no
dependency, generated-artifact drift, or generator-version coupling; and
precise per-item errors come from validating the Bundle's content
against the reading build's own schema, which needs no schema-to-schema
diffing at all.

### 2026-10-20 — A Chart's schema closes its readings object

_Rationale:_ `additionalProperties: false` on the readings object means
a reading naming no feature of its Chart is a schema violation — a
Bundle disagreeing with the schema it carries. Freeform readings on a
Landmark are not representable in the app today, so nothing is lost by
closing the object now, and reopening it later is an additive change to
the face (John's ruling, 2026-10-20; supporting freeform properties is
bracketed until there is a feature model for them).

Note this does **not** govern version skew: the face is generated from
the Chart in the same Bundle, so a newer exporter's extra feature
arrives in the Chart, the face, and the reading together, and validates.
Skew lives only where schema and data come from different versions —
`builtin.*` Charts, which resolve to the application's own and are
governed by the per-Chart conflict rule above. _Rejected:_ leaving the
object open (a typo'd feature id would ingest silently as data no Chart
describes).

### 2026-10-20 — Frontmatter carries the Landmark's icon

_Rationale:_ the requirement as first written listed title, chart,
timestamps and readings, and omitted `Landmark.icon`. The icon is domain
data on the root Mark, so leaving it out of the only carrier the root
Mark has would be a fidelity hole by construction —
`ingest(export(store))` could not return the icon. Found while
implementing the frontmatter emitter. _Rejected:_ carrying the icon in
`marks.jsonl` alongside Mark `extra` (the root Mark's own fields belong
in its own frontmatter, and a reader editing a Landmark should see its
icon there).

### 2026-10-20 — A mention's anchor text is content, not an advisory label

_Rationale:_ the label after the pipe is what a person chose to call the
target in that sentence. Regenerating it from the target's title on
every export would discard writing nobody asked to lose — "the
Foundation series" is not a worse name for a book than the book's title.
Only a bare `[[id]]` leaves nothing to preserve, and that is the one
case a label is generated, on ingest, by the side that holds the store.
Frontmatter's relation labels are unaffected and remain advisory:
`Reading::Relation` holds refs and has nowhere for a label to land.
_Rejected:_ regenerating always (the earlier draft of this requirement —
silent content loss on a round trip that exists to be lossless).

### 2026-10-20 — The wiki-link interior is a bare `MarkID`

_Rationale:_ a relative Landmark path cannot express every mention the
model allows — a mention may target a Content Mark, which has no
Landmark file to point at — and embedding the Chart directory in body
text would couple content bytes to export layout, so re-grouping a Chart
would rewrite every mentioning file. The id resolves trivially for
Waypoints and stays a unique greppable token for anything else.
_Rejected:_ a relative Landmark path; a title-keyed interior (not
lossless — titles change and collide).

### 2026-08-18 — Inline mentions are wiki links, not comments

_Rationale:_ a mention's target is content semantics — a reader should
see a link — so the carrier rule assigns it to syntax, not comments. The
dialect's internal-reference form is the `[[…]]` wiki link (John's
ruling, 2026-08-18); a mention needing extra metadata (non-default
reference display mode) may escalate to an inline component, the only
reserved use of inline components. _Rejected:_ raw `@uuid` text
(illegible as text); per-mention identity comments (identity comments
carry Mark identity, and inline comment pairs would shred readability);
`[label](wp:<MarkID>)` / relative-path CommonMark links (superseded by
the wiki-link ruling — internal and external references should not share
a spelling).

### 2026-08-18 — Pre-freeze Bundles declare `0.x`, never `1.0.0`

_Rationale:_ the covenant binds `1.0.0` to the frozen format; a draft
exporter stamping `1.0.0` would mint Bundles the covenant must honor
before it exists. Version-gating at the manifest keeps refusal cheap and
total. _Rejected:_ stamping `1.0.0-draft.N` pre-release tags — semver
orders them before `1.0.0`, but "looks frozen at a glance" is exactly
the confusion a plain `0.x` avoids.
