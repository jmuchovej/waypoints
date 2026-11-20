## 1. Covenant fixtures and formatting

First, because the group file names these paths and refuses any that are
missing.

- [x] 1.1 Create
      `covenant/fixtures/{bedrock,outpost,domain,transload,waypoints}/`
      each with a README stating the append-only rule and the owning
      group, add `covenant/fixtures/` to `.config/treefmt.toml`'s
      `excludes`, and create `.git-blame-ignore-revs` (empty, with a
      header comment); verify `treefmt --fail-on-change` leaves a
      fixture with deliberately odd indentation untouched (scenario
      _Formatter leaves fixtures alone_)

## 2. Group file, parser, and schema

- [x] 2.1 Add `tooling/release-groups.toml` per design.md's Appendix and
      its parser as `tooling/xtask/src/release_groups.rs`, the config
      types deriving `serde::Deserialize` and `schemars::JsonSchema`
      (new `xtask` dependency), with the semantic checks: every
      workspace member outside `tooling/` from
      `cargo metadata --no-deps` (`workspace::load`) named exactly once
      as a member or an internal, no `tooling/` member named, every
      group's anchor among its members, every named path present, owned
      paths disjoint; verify unit tests cover the four scenarios of
      _Every workspace crate is named in the group file_ — an unnamed
      crate, a crate named by two groups, `tooling/xtask` and
      `tooling/gh-workflow` unnamed (runs) and named (refuses), and a
      synthetic new member — each refusing with the crate or groups
      named
- [x] 2.2 Add `cargo xtask release-groups schema`, commit
      `tooling/schemas/release-groups.schema.json`, bind it from the
      group file with `#:schema ./schemas/release-groups.schema.json`,
      and add `tooling/schemas/*.json` to `.config/treefmt.toml`'s
      `excludes`; verify a unit test regenerates the schema and compares
      it byte-for-byte with the committed file, and that
      `tombi lint tooling/release-groups.toml` fails when a key is
      misspelled `attribution` and passes as committed (both scenarios
      of _The group file's schema is current and enforced_)
- [x] 2.3 Make both planners load and validate the group file at start —
      `planners::release::plan` and the nightly planner's entry, before
      any history is read — refusing with the parser's diagnosis and
      attributing nothing by it; verify
      `cargo xtask release-plan cut --dry-run` and
      `cargo xtask nightly-plan --build-only` on the tree still print
      the plans they print today (a bare `nightly-plan` can mint a real
      tag), a test shows each planner refusing on a fixture workspace
      with an unnamed member, and `cargo nextest run -p xtask` passes
      including `the_app_declares_its_own_version`

## 3. The version-integrity check

- [x] 3.1 Add `cargo xtask version-integrity` reading the pull request's
      title, body, and author from the event payload and its diff from
      the merge base (`planners::test::default_base`): the merge message
      parses as a conventional commit, through `git-conventional` (new
      `xtask` dependency); a pull request touching more than one group's
      own paths is a `summary` with exactly one header per touched group
      and none for an untouched one, the group of a path resolved
      through the group file by longest prefix; a `chore(release):`
      subject is refused unless the author is `wp-botswain[bot]`; a
      `[package].version` change in a versioned member is refused unless
      the author is `wp-botswain[bot]`; the committed schema equals the
      regenerated one; verify unit tests cover every scenario of _Only
      the release bot writes versions_ and _Landing commits are
      conventional, and summaries are complete_, and the _Stale schema_
      scenario
- [x] 3.2 Add the fixture clause to `version-integrity`: a modified,
      deleted, or renamed file under `covenant/fixtures/` fails unless
      the merge message carries `Covenant: break`, an added file passes,
      and a group's own `covenant/fixtures/<group>/README.md` is exempt
      while a `README.md` any deeper is not; verify tests cover the add,
      modify-without-trailer, modify-with-trailer, and both README
      scenarios of _Covenant fixtures are append-only unless declared_
- [x] 3.3 Generate the `version-integrity` workflow from a new
      `tooling/xtask/src/workflows/version_integrity.rs`, triggered on
      `pull_request` for every branch with no path filter and on
      `edited` as well as the default activity types, one Linux job
      running 3.1 through the `xtask` mise lane and checking out full
      history so the merge base its diff needs resolves, as
      `_jobs.rs::test` already does; no ruleset names it —
      `protected-branches` requires it; verify `cargo xtask workflows`
      writes `.github/workflows/version-integrity.yaml`,
      `just check-generated` is clean, the workflow's tests in
      `workflows.rs` (`environments_follow_the_vault_credential`,
      `planners_check_out_the_history_they_walk`, and their siblings)
      still pass, and the first pull request after landing shows the
      check reporting without blocking. **AUDIT:** John confirmed the
      check stays advisory until `protected-branches` lands

## 4. Docs, release notes, and removal

- [x] 4.1 Amend `docs/CONTRIBUTING.md`: the `summary` type and its
      one-header-per-group body, the `Covenant: break` trailer and what
      it means, comma-joined regions allowed only while every region
      falls in one group, every pull request landing as a merge commit
      titled as its subject, and branch commits staying conventional for
      the release notes. The `release` scope is already documented and
      `chore(release):` stays the bookkeeping form — no new type beyond
      `summary`; verify the type and trailer names the checker in 3.1
      accepts are the ones the document lists (a test over the
      document's type table is acceptable, a read-through is the
      minimum)
- [x] 4.2 Add one `commit_parsers` entry to `.config/cliff.toml`
      skipping `^summary:`, beside the `^chore\(release\):` skip already
      there (design.md D7); verify `git-cliff --latest` against a
      fixture range containing a merge-landed pull request with
      conventional branch commits renders those commits and renders no
      entry for the `summary:` merge commit
- [x] 4.3 Remove `.config/release-plz.toml` (design.md D2; nothing
      references it); verify `rg release-plz` over the tree finds only
      openspec artifacts. **AUDIT:** John confirmed the file has no
      out-of-tree reader

## 5. Validation against the specs

- [x] 5.1 Run `openspec validate release-groups-guards --strict` and
      `prek run` (or every `.config/hk.pkl` step by hand in a jj
      workspace) and verify clippy, cargo-check, cargo-test, and treefmt
      are green across the change, and that `GET /rules/branches/main`
      still lists no required status check
