# distribution/version-integrity Specification

## Purpose

Defines the pull-request checks that make every version claim verifiable
before it reaches `main` or a series branch — who may write a version,
how a landing message must be shaped, and what evidence a declared
severity must agree with — so that the planners' output is the record of
what shipped rather than a reading of whatever was typed.

## Requirements

### Requirement: The group file's schema is current and enforced

`tooling/schemas/release-groups.schema.json` SHALL equal the schema
generated from the planner's config types, and
`tooling/release-groups.toml` SHALL bind it with a `#:schema` directive
and be linted against it.

#### Scenario: Stale schema

- **WHEN** a field is added to the planner's config types without
  regenerating the schema
- **THEN** the check fails

#### Scenario: Misspelled key

- **WHEN** the group file contains `attribution` instead of a known key
- **THEN** the TOML lint fails

### Requirement: Only the release bot writes versions

A pull request SHALL fail when it changes the `[package].version` of a
versioned member, or the `version` a group declares in the group file,
unless it is the release bot's. A `version` key that appears where none
was declared before is not a version write; what it may claim is bounded
by the lockstep rule.

#### Scenario: Hand-edited version

- **WHEN** a pull request changes `version` in
  `crates/domain/Cargo.toml`
- **THEN** the check fails and names the file

#### Scenario: Release bot write

- **WHEN** the release bot's pull request sets every member of `bedrock`
  to the same new version
- **THEN** the check passes

#### Scenario: Hand-edited group version

- **WHEN** a pull request not authored by the release bot changes
  `domain`'s `version` in `tooling/release-groups.toml`
- **THEN** the check fails and names the group file

#### Scenario: Release bot writes the file

- **WHEN** the release bot's pull request sets `bedrock`'s `version` in
  the group file and every `bedrock` member's manifest to the same new
  version
- **THEN** the check passes

### Requirement: The release bot's pull requests are gated like any other

A pull request the release bot opens SHALL be gated by the same required
checks as any other pull request, SHALL merge only when every required
check has passed, and SHALL merge without any person's intervention once
they have. No actor SHALL bypass a required check on `main` or a series
branch.

#### Scenario: Release-style pull request

- **WHEN** the release bot opens a pull request writing versions and one
  required check fails
- **THEN** the pull request does not merge

#### Scenario: Release-style pull request merges on green

- **WHEN** every required check on the release bot's pull request has
  passed
- **THEN** it lands as a merge commit without anyone approving or
  merging it by hand

### Requirement: Landing commits are conventional, and summaries are complete

Every pull request SHALL land on `main` or a series branch as a merge
commit whose message is the pull request's title and description, and
that message SHALL be a conventional commit. A pull request changing
more than one group's own paths — the members, internals, fixtures
directory, and `paths` the group file lists for each group — SHALL be a
summary with exactly one header per touched group; a path no group lists
touches no group. A `chore(release):` subject SHALL be reserved to the
release bot. Branch commits under the merge SHALL NOT be checked.

#### Scenario: Free-form message

- **WHEN** a pull request's title is `Fix sync bug`
- **THEN** the check fails

#### Scenario: Summary missing a group

- **WHEN** a summary changes `crates/bedrock/` and `crates/domain/` but
  carries only a `bedrock` header
- **THEN** the check fails and names `domain`

#### Scenario: Summary naming an untouched group

- **WHEN** a summary changes only `crates/bedrock/` but carries headers
  for `bedrock` and `outpost`
- **THEN** the check fails and names `outpost`

#### Scenario: Reserved bookkeeping subject

- **WHEN** a pull request not authored by the release bot is titled
  `chore(release): …`
- **THEN** the check fails

#### Scenario: Frontend and library in one pull request

- **WHEN** a pull request titled `feat(app): take the new filter`
  changes `src/app/a.vue` and `crates/bedrock/src/lib.rs`
- **THEN** the check fails, names `waypoints` and `bedrock`, and asks
  for a `summary: …` with one header per group

#### Scenario: An unlisted path beside a library

- **WHEN** a pull request titled `fix(bedrock): a bug` changes
  `website/a.md` and `crates/bedrock/src/lib.rs`
- **THEN** the check passes: `website/` is listed by no group, so the
  pull request touches `bedrock` alone

### Requirement: Covenant fixtures are append-only unless declared

A pull request that modifies, deletes, or renames a file under
`covenant/fixtures/` SHALL fail unless it carries `Covenant: break`.
Adding fixtures SHALL pass. A group's own
`covenant/fixtures/<group>/README.md` describes the directory and SHALL
NOT count as a fixture; a file named `README.md` any deeper is data and
SHALL. Fixtures SHALL be excluded from the formatting pipeline, so a
formatter cannot rewrite one.

#### Scenario: New fixture

- **WHEN** a pull request only adds files under
  `covenant/fixtures/domain/`
- **THEN** the check passes

#### Scenario: Modified fixture without the trailer

- **WHEN** a pull request modifies an existing fixture without
  `Covenant: break`
- **THEN** the check fails and names the fixture

#### Scenario: Modified fixture with the trailer

- **WHEN** a pull request modifies an existing fixture and carries
  `Covenant: break`
- **THEN** the check passes

#### Scenario: A group's README is edited

- **WHEN** a pull request modifies `covenant/fixtures/domain/README.md`
  without `Covenant: break`
- **THEN** the check passes

#### Scenario: A README inside a corpus is edited

- **WHEN** a pull request modifies
  `covenant/fixtures/transload/vault/README.md` without
  `Covenant: break`
- **THEN** the check fails and names the file

#### Scenario: Formatter leaves fixtures alone

- **WHEN** the formatting pipeline runs over the tree
- **THEN** no file under `covenant/fixtures/` changes

### Requirement: An undeclared API break fails the pull request

For each library group a pull request touches, a break detected by the
API-compatibility check against that group's last tag SHALL fail the
check unless the group's header declares a break. A declared break with
no detected break SHALL pass. The check SHALL measure the surface
compiled under the stable flavor. A group with no tag SHALL be skipped,
and the check SHALL say so naming the group.

#### Scenario: Break in an undeclared group

- **WHEN** a summary declares `feat(bedrock)!: …` and
  `refactor(outpost): …`, and introduces an API break in `outpost`
- **THEN** the check fails and names `outpost`

#### Scenario: Over-declared break

- **WHEN** `fix(bedrock)!: …` has no detected API break
- **THEN** the check passes

#### Scenario: App API break is information only

- **WHEN** a pull request introduces an API break in `crates/cartograph`
  without a `Covenant: break` trailer
- **THEN** the check reports it and passes, since the app's contract is
  the covenant, not a Rust API

#### Scenario: No tag to measure against

- **WHEN** a pull request touches `crates/transload` and no
  `transload-v*` tag exists
- **THEN** the check skips `transload`, reports that it has no baseline
  until the first cut mints one, and passes on that ground

### Requirement: Group members declare their group's version

Every versioned member of a release group SHALL declare exactly the
version its group declares in the group file, prerelease included. A
pull request SHALL fail when any member's `[package].version` differs
from its group's declared version, and SHALL name the manifest and the
group file. The release bot's version writes SHALL set the file and
every member of a group in one commit, so a landed tree never holds a
manifest that disagrees with the file.

#### Scenario: Lockstep drift

- **WHEN** `crates/cartograph` declares a different version than the
  group file declares for the app
- **THEN** the check fails and names `crates/cartograph/Cargo.toml` and
  the group file

#### Scenario: Release bot writes the app group

- **WHEN** the release bot's pull request advances the app to
  `0.2.0-pre.2`
- **THEN** the same commit sets the group file's app version and
  `src-tauri` and `crates/cartograph` to `0.2.0-pre.2`, and the check
  passes
