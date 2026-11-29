# Agent Guide — Waypoints

Entry point for agents working in this repo.

## Commits

Follow the commit conventions in
[`CONTRIBUTING.md`](/docs/CONTRIBUTING.md) exactly — they are the single
source of truth for both humans and agents. In short:

- `type(scope): summary — optional elaboration` (see `CONTRIBUTING.md`
  for the full type table and rules).
- The scope is `region[/subscope]`. The **region** (first segment) is
  fixed — `domain`, `cartograph`, `bedrock`, `outpost`, `transload`,
  `app`, `website` — and always tells you where the change lives. The
  optional **subscope** (second segment) is an open-ended theme that
  groups work across regions, e.g. `feat(outpost/sync): …`,
  `feat(app/editor): …`.
- Commit messages feed changelog and release-note generation — a wrong
  or missing `type`/`scope` drops the change from the notes. Get it
  right.
- Every commit is signed.

## Comments

The style is in [`CONTRIBUTING.md`](/docs/CONTRIBUTING.md) under
"Comments"; it binds humans and agents alike. The habits agents in
particular fall into:

- **Narrating the why.** A paragraph explaining the reasoning behind a
  line is not a comment, it is a design note. Keep the rule as one
  clause; the reasoning goes in the commit body.
- **Describing the task.** Nothing in the tree refers to the
  conversation, the request, a "previous version", or what was "just
  changed". A comment reads the same to someone who was not there.
- **Restating the code.** If the value, the type, or the name says it,
  say nothing.
- **Dropping the rule while shortening.** Before cutting a sentence, ask
  what edit it was stopping someone from making. If the answer is a
  concrete one, the sentence stays in some form.
- **Hedging.** No "typically", "should be fine", "can always be
  adjusted".
- **Leaving notes to the reviewer.** Questions, TODOs for the current
  change, and "verify this" belong in the pull request, not the file.

## Licensing

Every source file you add carries an SPDX header, and third-party
material follows its own rules; both are in
[`docs/licensing/README.md`](docs/licensing/README.md).
