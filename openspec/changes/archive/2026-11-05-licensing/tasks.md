# Tasks

All work lands on one branch and reaches `main` as a single merge commit
(design.md D8). The groups are in branch order: the tree is made to
conform before anything enforces conformance, so every commit is green
under the existing hooks and the validator needs no advisory mode. The
copyright holder is `John Muchovej`; a file's copyright year is the year
it was first authored and never changes (design.md D3). Groups 4 and 5
are holder-independent and may be developed in parallel, then ordered
after group 3. External contributions stay closed after the merge, until
a follow-on change delivers the CLA portal.

## 1. License texts and documents

- [x] 1.1 Fetch `https://www.gnu.org/licenses/agpl-3.0.txt` to the root
      `LICENSE` and `https://www.gnu.org/licenses/agpl-3.0.md` to
      `docs/licensing/LICENSE.md`, unmodified, both regular files, with
      `docs/licensing/LICENSE.md` excluded from `treefmt`; verify their
      SHA-256 digests are
      `0d96a4ff68ad6d4b6f1f30f713b18d5184912ba8dd389f86aa7710db079abcb0`
      and
      `00352ab19865e23bb0ab7e0f45332206aba6a66d75b3f3cc962fdd6508d63ea4`,
      that `licensee detect . --no-packages --no-readme` (nixpkgs
      `licensee`) reports AGPL-3.0 with the exact matcher, and that
      `typos` passes on both (adding an exclusion for the two texts in
      `.config/typos.toml` if it does not) (scenarios of _The root
      LICENSE is the verbatim AGPLv3 text_ and _docs/licensing is the
      home of the licensing material_)
- [x] 1.2 Add `docs/licensing/COPYING.exceptions` with the text of
      design.md Appendix A, whose copyright line reads
      `Copyright (c) 2026 John Muchovej`; verify the file is
      byte-identical to the appendix
- [x] 1.3 Add `docs/licensing/CLA.md` with the agreement text of
      design.md Appendix B, version `1.0-draft`: the Steward named as
      `John Muchovej`, Connecticut as the governing law, the Media
      license list, the **Legal Entity** and **Incapacity** definitions,
      the §7.3 succession chain and the non-owner pointer, **without**
      the `[⚖ …]` counsel flags, which stay in the design record (D10),
      and with `[SUCCESSION_WINDOW]` and `[FALLBACK_ORGANIZATION]` still
      bracketed; verify `lychee` and `typos` pass and the file contains
      no `⚖`
- [x] 1.4 Move `.github/README.md` to `docs/README.md`, remove the root
      `README.md` stub, and point `[workspace.package] readme` in
      `Cargo.toml` at `docs/README.md`; verify `cargo metadata` reports
      the new path for every inheriting crate and the repository page
      still shows a README from `docs/`
- [x] 1.5 Add `docs/licensing/STEWARD.md`: the current Steward
      (`John Muchovej`), the governing law (Connecticut), whether a
      §7.3(b) designation is in effect and since when (initially none),
      and a pointer to CLA §7.3; verify `lychee` passes and the file
      states no private terms (scenario _A contributor looks up the
      Steward_)

## 2. Manifests, metadata and the third-party registry

- [x] 2.1 Set `[workspace.package] license = "AGPL-3.0-or-later"` and
      `bundle.copyright = "Copyright © 2026 John Muchovej"` in
      `src-tauri/Tauri.toml`, and have `Waypoints` inherit
      `publish = false` like every other crate, so `cargo-deny` and
      `cargo-about` both skip it as private; verify `cargo metadata`
      shows every first-party crate at the policy
- [x] 2.2 `tooling/gh-workflow/Cargo.toml`: replace
      `license.workspace = true` with `license = "Apache-2.0"`; add
      upstream's `LICENSE` (upstream ships no `NOTICE`); amend
      `just gh-workflow-sync` to preserve the manifest and `LICENSE` and
      the README's provenance table to list them; verify
      `cargo metadata` shows the crate at `Apache-2.0` and a dry run of
      the sync recipe keeps the files (scenarios _The vendored workflow
      generator_ and _A vendored crate is re-synced from upstream_)
- [x] 2.3 Add `LICENSE-MIT` from upstream specta to
      `tooling/patches/specta-macros/` and
      `tooling/patches/specta-serde/`; note in each README that the
      directory keeps upstream's license; verify
      `cargo deny check licenses` still passes (scenarios _A patched
      registry crate_, _Third-party code in the tree_ and _Attribution
      lives beside the code_)
- [x] 2.4 Set `meta.license = lib.licenses.agpl3Plus` in
      `nix/packages/waypoints/package.nix` and
      `nix/packages/outpost/package.nix`; verify `nix eval` of each
      package's `meta.license.spdxId` is `AGPL-3.0-or-later` (scenario
      _Nix package metadata_)
- [x] 2.5 Add `.config/third-party.toml` in the shape design.md D5
      gives, with one `crate` entry each for `tooling/gh-workflow`
      (Tailcall, `Apache-2.0`, text `LICENSE`) and the two
      `tooling/patches/` crates (Oscar Beaumont, `MIT`, text
      `LICENSE-MIT`); verify every named text exists at the entry's path
      (scenario _A registered third-party crate_)

## 3. Notices in source and documentation

- [x] 3.1 Extend `tooling/xtask/src/typegen.rs` to emit the two SPDX
      tags after the generated-file marker — holder from a constant the
      validator will share, the year kept from the existing output file
      when there is one and the current year otherwise — and regenerate
      the bindings in the same commit as 3.2; verify
      `just check-generated` is clean on that commit and a second
      regeneration keeps the year (scenario _Bindings are regenerated_)
- [x] 3.2 Write the full notice to every crate `lib.rs`, every binary's
      main file, `src-tauri/src/lib.rs`, `src/app/app.vue` and
      `docs/README.md`, and the two SPDX tags to every other
      header-bearing file (design.md D3), each file's year taken from
      the year of the commit that first added it
      (`git log --diff-filter=A --follow --format=%ad --date=format:%Y -- <file>`,
      oldest entry), with a one-off script that is not committed; run
      `treefmt`; re-record the `trybuild` `.stderr` line numbers the
      headers shift, with the toolchain `cargo` rather than the `mbx`
      shim; verify the diff touches only leading comment lines, no file
      carries a year later than its first-commit year, and every
      existing hook stays green (scenarios of _Entry points carry the
      full notice_, _Every other header-bearing file carries SPDX tags
      in its initial comment block_ and _The copyright year is the year
      of first authorship_)
- [x] 3.3 Add the licensing overview `docs/licensing/README.md`, the
      long-form page the website renders: the license as a bundle (root
      `LICENSE` + `LICENSE.md` + `COPYING.exceptions`, "or later"), the
      enforcement-intent statement in the Steward's voice (design.md
      Appendix D once drafted, else a placeholder heading listing the
      points it must make), the pledge quoting `CLA.md` §2.3(a)–(d)
      verbatim with the note that the Steward's own future code is not
      bound, the header rule with both forms, the year rule and the
      file-type list, the section "Contributions containing material you
      do not own" from design.md Appendix C, the plugin-boundary note
      (design.md Appendix E once drafted), and that contributions are
      closed until the CLA portal is live; verify the quoted §2.3 is
      byte-identical to `CLA.md` (a test in group 4 may assert this),
      the section heading matches the CLA's pointer exactly, and
      `lychee` passes (scenarios _The pledge quotes the agreement_,
      _Contributors are told the header rule_, _Material the contributor
      does not own is registered or refused_)
- [x] 3.4 Add a `## Licensing` section of one or two paragraphs to
      `docs/CONTRIBUTING.md`: the license and the additional permission,
      that contributions will be accepted under the CLA and are closed
      until its portal is live, every source file carries the header,
      and links to `LICENSE`, `docs/licensing/LICENSE.md`,
      `docs/licensing/COPYING.exceptions`, `docs/licensing/CLA.md`,
      `docs/licensing/STEWARD.md` and `docs/licensing/README.md`; verify
      it restates nothing the overview says and `lychee` passes
      (scenario _A contributor starts from CONTRIBUTING_)
- [x] 3.5 Add one line to `AGENTS.md` pointing agents at the overview
      for the header rule and the non-owner section; verify `AGENTS.md`
      still reads as the entry point
- [x] 3.6 Add a `## License` section to `docs/README.md`:
      AGPL-3.0-or-later, the additional permission, links to the root
      `LICENSE`, `docs/licensing/LICENSE.md`,
      `docs/licensing/COPYING.exceptions`, `docs/licensing/CLA.md`,
      `docs/licensing/README.md` and `docs/CONTRIBUTING.md`; verify
      `lychee` passes (scenario _The README_)

## 4. The validator and its gates

- [x] 4.1 Add `spdx` (0.13) to `[workspace.dependencies]` and
      `tooling/xtask`; add `ignore` for the gitignore-aware walk; verify
      `cargo build -p xtask` and `cargo deny check` pass (both crates
      are Apache-2.0/MIT)
- [x] 4.2 Add `tooling/xtask/src/license.rs` with the policy constant,
      the holder constant `John Muchovej` shared with `typegen`, the
      header-bearing extension list, the platform-scaffolding exempt
      path `src-tauri/gen/`, and a reader for `.config/third-party.toml`
      that yields the third-party crate set and the header-exempt paths
      from its `crate` and `files` entries; register a `License` task
      with `check` (default) and `notices` subcommands in
      `src/bin/xtask/main.rs`; verify `cargo xtask license --help` lists
      both and a test over a temp registry yields the expected sets
- [x] 4.3 Implement the manifest check: parse every workspace package's
      `license`, fail on parse error (naming the canonical form when
      `Expression::canonicalize` offers one) or deprecated id, require
      the policy to satisfy first-party crates, an allowlisted id to
      satisfy crates the registry marks third-party, and
      `MIT OR Apache-2.0` plus both license files for a declared
      permissive tier; verify unit tests cover a valid policy crate,
      `AGPL-3.0` (deprecated), a registered `Apache-2.0` crate, and an
      unregistered `MIT` crate failing with both remedies named, and
      that the check passes on the tree (scenarios of _Every first-party
      workspace crate inherits the policy_ and _One registry records
      every piece of third-party code_)
- [x] 4.4 Implement the header check: gitignore-aware walk, registry and
      scaffolding paths skipped, header-bearing by extension plus
      extensionless under `tooling/bin/`; read each file's initial
      comment block after any shebang or `#:tombi` directive; require at
      least one `SPDX-FileCopyrightText` line with a single four-digit
      year and no `[`, exactly one `SPDX-License-Identifier` line, and
      canonical equality of that expression with the owning crate's
      (longest prefix) or the policy; never compare the year with the
      current date; verify tests over a temp tree cover a shebang-first
      script, a `#:tombi`-first TOML, a Vue file with an HTML comment
      block, a missing tag, a second holder line (accepted), a year
      range (rejected), a header disagreeing with its crate, an
      unparsable expression, a registered third-party file (skipped),
      and a placeholder holder, and that the check passes on the tree
      (scenarios of _Header, manifest and policy agree_, _Every other
      header-bearing file carries SPDX tags in its initial comment
      block_, _The copyright year is the year of first authorship_ and
      _Header-bearing files are defined by type and ownership_)
- [x] 4.5 Implement the layering check over `cargo metadata`'s resolve
      graph, normal-kind edges only, copyleft as "every satisfying path
      requires a copyleft id"; verify tests for
      `MIT OR GPL-3.0-or-later` not copyleft, a permissive crate
      reaching a copyleft one through a normal edge failing with both
      names, and the same through a dev edge passing (scenarios of
      _Permissive is a birth policy, bounded by the layering rule_)
- [x] 4.6 Implement the license-text and registry checks: the root
      `LICENSE` and `docs/licensing/LICENSE.md` are regular files with
      the digests from 1.1, no other `LICENSE*`/`COPYING*` regular file
      sits at the root, every registry entry's license is on the
      allowlist and every text file it names exists; verify tests cover
      a one-byte edit to either text, a root symlink, a missing file, a
      second root license file, a registry entry with an unlisted
      license, and a missing text (scenarios of _The root LICENSE is the
      verbatim AGPLv3 text_, _docs/licensing is the home of the
      licensing material_ and _One registry records every piece of
      third-party code_)
- [x] 4.7 Add a `license` recipe to the `justfile` running
      `cargo xtask license check` and `cargo deny check licenses`,
      beside the existing `deny` recipe; verify `just license` passes on
      the tree and its exit code follows the two commands, and that the
      summary line names the crate count and
      `spdx::identifiers::VERSION` (scenario _Everything agrees_)
- [x] 4.10 Add a `license` step to `.config/hk.pkl` globbed on the
      header-bearing types, `**/Cargo.toml`, `Cargo.lock`,
      `pnpm-lock.yaml`, `.config/deny.toml`, `.config/third-party.toml`,
      `src/nuxt.config.ts`, `LICENSE`, `docs/licensing/**`, running
      `just license`; verify `hk check` runs it and a deliberately
      broken header fails the push locally
- [x] 4.11 Add a `license` job to
      `tooling/xtask/src/workflows/pull_request.rs` via a new
      `jobs::license` on the mise `devtools` lane — checkout, mise, the
      Rust cache, then `cargo xtask license check` and
      `cargo deny check licenses` (design.md D7 records why it left the
      devenv shape); run `cargo xtask workflows`; verify
      `.github/workflows/pull-request.yaml` gains exactly that job and
      zizmor is clean (scenario _The dependency license check runs on
      every pull request_)

## 5. Dependency gates and notices

- [x] 5.1 Add `cargo-about` to `devenv.nix`'s tool set, shell-only since
      only devenv lanes generate the notices; add `.config/about.toml`
      and `.config/about.hbs`, the template excluded from `treefmt`
      because `oxfmt` reads Handlebars as HTML, with `accepted` set to
      the sixteen allowlisted ids; verify
      `cargo about generate --workspace --config .config/about.toml .config/about.hbs`
      runs to completion, adding `[[licenses.clarify]]` entries (in both
      files) for any crate whose text it cannot find rather than
      loosening the config (scenario _A dependency without a license
      text_)
- [x] 5.2 Implement `cargo xtask license notices`: render every
      `.config/third-party.toml` entry — crates, files and portions —
      into a hand-authored "In-tree third-party code" section, then run
      cargo-about and walk the frontend's installed packages from
      `src/package.json` with Node's resolution, dev dependencies
      included at the root and platform packages dropped, and merge all
      three into `docs/licensing/THIRD-PARTY-NOTICES.md` with name,
      version, expression and text per package, sorted, excluded from
      `treefmt`, `typos` and `lychee`; fail loudly on an unreadable
      manifest; verify two consecutive runs produce no diff and the
      committed file lists a registry entry, a Rust crate and a frontend
      package (scenarios _Regeneration is idempotent_, _A third-party
      notices file is generated and committed_ and _A ported portion_)
- [x] 5.3 Add `Cargo.lock`, `pnpm-lock.yaml`, `.config/third-party.toml`
      and the two `cargo-about` files to `check_generated.rs`'s
      `SOURCES` and `docs/licensing/THIRD-PARTY-NOTICES.md` to
      `OUTPUTS`; add the notices regeneration to `just check-generated`;
      run `cargo xtask workflows`; verify the regenerated workflow diff
      is exactly those paths and `just check-generated` fails after a
      lockfile or registry change until the notices are regenerated
      (scenario _A dependency changes_)
- [x] 5.4 Add `rollup-license-plugin` to `src/package.json` (catalog
      `app`) and to `nuxt.config.ts`'s `vite.plugins` with
      `unacceptableLicenseTest` evaluating each package's expression
      against a named `LICENSE_ALLOWLIST` constant, `licenseOverrides`
      holding what upstream's license files establish (`vaul-vue@0.4.1`
      is MIT), `outputFilename: false`, and Nuxt's `virtual:` modules
      filtered out of what it reads; refresh the `pnpmDeps` pin with
      `nix-pins`; implement the validator's allowlist-equality check
      against `.config/deny.toml`'s `[licenses].allow` in the same
      commit; verify `just app::generate` succeeds on the current tree
      and fails when the allowlist is temporarily emptied, and that a
      test with the two lists differing by one id fails naming the id
      and the side (scenarios _The frontend bundle_ and _One side is
      edited_)
- [x] 5.5 Add a `[bundle.resources]` map to `src-tauri/Tauri.toml`
      placing the notices under `licenses/`; add a `licenses.vue` under
      `src/app/pages/settings/app/`, with a tab in `settings.vue`, that
      reads the bundled resource through the existing filesystem plugin
      and renders it; verify a development build shows the file under
      Settings (scenario _A user looks for the licenses of what they
      installed_)
- [x] 5.6 Carry the root `LICENSE`, `docs/licensing/COPYING.exceptions`
      and `THIRD-PARTY-NOTICES.md` in every installer through
      `bundle.resources`, since `xtask` stages flat installers with no
      archive of its own, and add the two files outside `src-tauri/` to
      the Nix package's source fileset; verify a build lists the three
      files in its resources (scenario _An installer_)

## 6. Closing external contributions

- [x] 6.1 Remove the publication check, `cargo xtask license publish`,
      the Gist and device-flow code in
      `tooling/xtask/src/tools/github.rs`, their constants and tests,
      and `docs/licensing/cla-metadata.json`; verify
      `cargo xtask license --help` lists `check` and `notices` and
      `just license` passes with no network access to any Gist
- [x] 6.2 Replace the overview's "How assent works" with a section
      saying contributions are closed until the CLA portal is live, why,
      and that issues are welcome; say the same in
      `docs/CONTRIBUTING.md`'s licensing section, and add to
      `docs/licensing/STEWARD.md` whether the Steward has signed as a
      contributor; verify `lychee` passes and the quoted §2.3 still
      matches `CLA.md` (scenarios _A pull request from an outside
      contributor_ and _A contributor looks up the Steward_)
- [x] 6.3 The Steward unlinks the repository at `cla-assistant.io` or
      deletes its webhook in the repository's settings, which ends the
      `license/cla` status; verify a new push reports no such check

## 7. Landing

- [x] 7.1 Merge the branch into `main` as one merge commit whose message
      states that the former `Apache-2.0` field never reflected the
      project's license, that no root `LICENSE` existed in history
      before this merge, and that no release was conveyed under the old
      field; verify the Tests workflow's `license` job is green on the
      branch head before merging and that GitHub's license detection
      reports AGPL-3.0 on `main` afterwards (scenario _The root is
      scanned for a license_)

## Workflow follow-up

- A follow-on change builds the CLA portal (design.md D9): its
  prerequisites are a green website deploy, the agreement's two blanks
  filled or tier (ii) dropped, a version past `1.0-draft`, and the
  Steward's signature reviewed by counsel. That change carries the
  scenarios of _Every contribution lands with recorded assent to a CLA
  version_, reopens contributions, and updates _External contributions
  are closed until the CLA portal is live_.
- Steward and counsel review the flags recorded in design.md Appendix B,
  confirm or change Connecticut, write the enforcement-intent statement
  (Appendix D) and the plugin-boundary note (Appendix E), choose the
  Creative Commons option for documentation and website copy, and decide
  the content-and-brand carve-out (design.md Open Questions).
- The Steward signs a §7.3(b) designation naming a successor on death or
  Incapacity, records its existence and date in
  `docs/licensing/STEWARD.md`, and executes the companion instrument the
  Incapacity definition relies on.
- Operational succession beside the legal one: a second owner on the
  GitHub organisation, the domain registrar, the Apple developer
  account, and Turso, which will hold the signature records a successor
  needs.
- Once branch rulesets exist, add the `license` job, and the portal's
  status once it exists, to the required checks, and with them a
  `docs/CODEOWNERS` naming the Steward for the licensing surface —
  `LICENSE`, `docs/licensing/`, `.config/third-party.toml`,
  `.config/deny.toml`, the workspace `Cargo.toml` and
  `src/nuxt.config.ts` — with "require review from code owners" on the
  ruleset. It only does anything once a second person holds merge rights
  (the rule is enforced by the ruleset, not the file, and today the
  Steward is the sole merger), so it lands with the rulesets rather than
  here; it governs who approves a change to those files, which the
  validator cannot, and mitigates none of the mechanical risks the
  validator already catches.
- At archive, copy each capability's dated decisions from design.md's
  "Spec decisions" into its new main spec as a `## Decisions` section,
  the way `openspec/specs/storage/spec.md` carries its own; the archive
  step does not carry a delta's extra sections.
- Archive the change after the merge; the portal is its own change and
  need not wait for this one to be archived.
