# Tasks

Requires `release-groups-guards` to have landed
`cargo xtask version-integrity` and its workflow; groups 3 and 4 land
together, because the planners' direct Contents-API writes fail the
moment a branch ruleset is active.

## 1. Lockstep manifests and the check

- [x] 1.1 Drop the `version` field from `crates/store/Cargo.toml`, set
      `crates/cartograph/Cargo.toml` to whatever `src-tauri/Cargo.toml`
      declares on the branch being worked (prerelease included,
      `0.1.0-nightly` on `main`), and give `src-tauri`
      `publish.workspace = true` so `publish = false` holds
      workspace-wide; verify `cargo metadata --no-deps` resolves and
      `cargo nextest run -p xtask` passes including
      `the_app_declares_its_own_version`
- [x] 1.2 Add the lockstep comparison to
      `cargo xtask version-integrity`: every versioned member of a group
      declares its anchor's exact version, naming both manifests on
      drift; verify unit tests cover both scenarios of _Group members
      declare their anchor's version_ (a drifted `cartograph` fails
      naming both files; a bot write setting both passes) and the check
      passes on the tree after 1.1

## 2. OpenTofu: the pieces that break nothing

- [x] 2.1 Grant the wp-botswain App `administration: write` (rulesets
      and repository settings are governed by the repository
      Administration permission) on its settings page under
      `waypoints-hq`, accept the changed permission on the
      `jmuchovej/waypoints` installation, and add a generator test that
      no `steps::app_token` call in any workflow names `administration`;
      verify `gh api apps/wp-botswain --jq .permissions.administration`
      reports `write` and `cargo nextest run -p xtask` passes.
      **AUDIT:** John grants and accepts; the widened grant is reachable
      only by a step that names it
- [x] 2.2 Pin `integrations/github` (`~> 6.13`) in
      `tooling/infra/main.tf`'s `required_providers` and add the
      `provider "github"` block per design.md D3 —
      `owner = "jmuchovej"`,
      `app_auth { id, installation_id, pem_file }` read from the App's
      vault item, since a 1Password Environment cannot hold the key's
      newlines, with the installation id recorded there from the App's
      installation page or `GET /app/installations` under an App JWT;
      verify `just init` updates `.terraform.lock.hcl` with the provider
      and `just plan` with no GitHub resources declared is clean.
      **AUDIT:** John records the installation id in the vault item; the
      move to the organization later changes `owner` and nothing else
- [x] 2.3 Add `github_repository.waypoints` to `tooling/infra/github.tf`
      per design.md D2 — `prevent_destroy`, every current setting
      declared at its live value (`visibility`, `has_*`, the three
      `allow_*_merge`, `delete_branch_on_merge`,
      `squash_merge_commit_*`), `merge_commit_message = "PR_BODY"`,
      `allow_auto_merge = true` — and import it through the justfile's
      `tofu` wrapper; verify `just plan` shows exactly the two
      attributes changing and nothing else, then `just apply`,
      `gh api repos/jmuchovej/waypoints --jq '{merge_commit_message, allow_auto_merge}'`
      reports `PR_BODY` and `true`, and a test pull request's merge
      commit carries its description, which GitHub wraps at 72 columns.
      **AUDIT:** without the message setting every summary body and
      `Covenant: break` trailer is dropped at merge
- [x] 2.4 Add `github_repository_ruleset.protected-releases` (target
      `tag`, `refs/tags/v*` and `refs/tags/*-v*`, `creation`, `update`,
      `non_fast_forward` — not `deletion`, per design.md D2 — with
      wp-botswain `4740347` as its only bypass actor, `exempt`) and
      apply it; verify `GET /rules/branches/main` is unaffected, a
      hand-pushed `v*` tag is refused while a planner-minted one is
      accepted, a `v*` tag deleted with `GITHUB_TOKEN` (as
      `steps::delete_minted_tag` does) still succeeds,
      `conventional-commits` matches neither pattern, and `tofu fmt`
      under treefmt is clean. Add a generator test asserting
      `steps::create_release` keeps `--verify-tag`: it runs under
      `GITHUB_TOKEN`, which is not the bypass actor, and the flag is
      what stops `gh release create` from trying to create the ref

## 3. The pull-request write path

- [x] 3.1 Make the planners write to the working tree instead of the
      Contents API: `planners/release.rs` writes each changed manifest
      with `set_package_version` — `src-tauri/Cargo.toml` and
      `crates/cartograph/Cargo.toml` together, with their `Cargo.lock`
      entries, per design.md D4 — and `tasks/release_index.rs` writes
      its entry with `Entry::render`, each printing what it wrote and,
      under `--dry-run`, writing nothing; verify a unit test asserts
      which paths each transition would write (both manifests and the
      lockfile on every transition; the index file for the index), and
      `release-plan advance --dry-run` and
      `release-index --tag <tag> --dry-run` leave the tree clean
- [x] 3.2 Add the pull-request steps to the generator:
      `steps::create_pull_request` (branch
      `botswain/release-index/<channel>` or
      `botswain/release-plan/<target branch>`, the written files as
      `add-paths`, the planner's message as `title` and
      `commit-message`, `sign-commits` as `devenv-update` already sets)
      followed by a `cargo xtask` step that takes the action's
      `pull-request-number` output and, through `tools/github.rs`,
      enables auto-merge with the GraphQL `enablePullRequestAutoMerge`
      mutation (merging directly when GitHub reports the pull request
      already mergeable) and, for `release-plan`, polls the pull request
      under `GITHUB_TOKEN` until `merged_at` is set, mints a fresh App
      token, and creates the tag on `merge_commit_sha`, per design.md
      D1; `release-plan`'s App token gains `pull-requests: write`;
      `release-index`'s job gains `steps::botswain_credentials()` and
      `steps::app_token(&[("contents", "write"), ("pull-requests", "write")])`,
      checks out `main` with tags fetched, and resolves the tag's rev
      with `git rev-parse`; the job enters devenv, so its credentials
      come from the same export `devenv-update` runs; verify
      `cargo xtask workflows` renders the new steps,
      `the_tag_travels_through_the_environment` and
      `planners_check_out_the_history_they_walk` still pass, no new
      dependency joins `tooling/xtask/Cargo.toml`, and
      `just check-generated` is clean
- [x] 3.3 Route every transition through 3.1 and 3.2: the planner
      fetches and checks out the series branch once it has computed the
      version (`advance`, `promote`, `patch`, and the cut's app
      version), writes, and a cut then checks `main` out again for its
      bump; tagging happens on the merge commit after the series' pull
      request lands; delete `github::update_file` and `github::file`
      once no caller remains; verify
      `cargo xtask release-plan advance --dry-run` names the branch,
      title, and paths of the pull request it would open, the planner's
      messages still satisfy
      `every_message_the_planner_writes_is_conventional_and_skipped`,
      and a scratch-repository run shows the write landing only after
      the checks with the tag on the merge commit. **AUDIT:** a
      release-style pull request with a failing required check does not
      merge (scenario _Release-style pull request_)
- [x] 3.4 Amend `docs/CONTRIBUTING.md` with the merge policy: every pull
      request lands on `main` or a series branch as a merge commit
      titled as its subject, nothing is pushed to those branches
      directly, and the release bot's pull requests merge themselves
      when their checks pass; verify the document names the same
      branches the rulesets in `github.tf` target

## 4. The branch rulesets — applied only with group 3

- [x] 4.1 Add `github_repository_ruleset.protected-main`
      (`~DEFAULT_BRANCH`) and
      `github_repository_ruleset.protected-versions` (`refs/heads/v*.x`)
      to `github.tf` per design.md D2 — pull request with **0**
      approvals and `allowed_merge_methods = ["merge"]`, required checks
      naming the `Tests` jobs (`Test Linux`, `Audit the workflows`,
      `Check licensing`) and the `version-integrity` job by their
      rendered display names with `do_not_enforce_on_create`,
      `deletion`, `non_fast_forward`, `required_signatures`, and **no**
      bypass actor — and apply them in the same sitting as group 3
      lands; verify `GET /rules/branches/<name>` lists the expected
      rules for `main`, `v0.1.x`, and `v10.10.x`, a pull request with a
      free-form title cannot merge while a conventional one can, and
      `cargo xtask workflows` writes the rendered job names to
      `tooling/infra/github.auto.tfvars.json`, which `github.tf` reads,
      with a test holding the committed file to what it generates.
      **AUDIT:** `check-generated` is not required while it is
      path-filtered, and the settings match D2's table
- [x] 4.2 Verify before relying on it that `github::create_branch` of a
      `v*.x` branch still succeeds under `protected-versions` — the
      ruleset carries no `creation` rule and the status-checks rule has
      `do_not_enforce_on_create`, but whether the pull-request rule also
      refuses a matching branch's initial creation is undocumented and
      would break every cut. Verified on a scratch repository holding
      these rules: `v99.0.x` was created under a token the tag ruleset
      refused in the same run, so no bypass actor is needed. That token
      was a person's; the first cut under task 5.2 repeats this with the
      App's
- [x] 4.3 Verify no stale ruleset export or hand-maintained copy of the
      rules remains in the tree: `rg protected-versions` finds only
      `tooling/infra/github.tf` and openspec artifacts

## 5. Validation against the specs

- [x] 5.1 Run `openspec validate protected-branches --strict` and
      `prek run` (or every `.config/hk.pkl` step by hand in a jj
      workspace) and verify clippy, cargo-check, cargo-test, and treefmt
      are green across the change; verify the two `MODIFIED`
      requirements in the `release-planning` delta still quote the
      published text in full, so archiving cannot drop a scenario
- [x] 5.2 After landing, verify the first nightly records its index
      entry through a pull request that merged itself, the next quiet
      day still skips, and `just plan` in `tooling/infra` is clean.
      **AUDIT:** John dispatches the first cut and confirms the series
      branch is created under `protected-versions` and its version write
      lands as a merge commit tagged by the planner. Verified 2026-11-08
      to 11-10: #158 merged itself, two quiet days skipped, and
      `just infra::plan` reports no changes. The cut audit is carried by
      `release-dry-runs` task 6.2, which rehearses the cut dry before
      the first real one is made
