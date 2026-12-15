# Design

## Context

See proposal.md — Why. The pieces that shape the approach:

`cargo xtask generate notices` renders the file from three inputs: the
third-party registry, `cargo about generate --workspace` over
`Cargo.lock` through `.config/about.hbs`, and a walk of
`src/node_modules` from `src/package.json`. It passes cargo-about
neither `--offline` nor `--fail`: the tool may consult clearlydefined.io
for an ambiguous text, and an unresolved text is a warning. Both flags
exist in the pinned cargo-about 0.9.0; `--offline` reads license texts
from each crate's own files only. All twelve clarifications in
`.config/about.toml` name files inside their crate's directory.

Tauri copies `bundle.resources` for every build and `tauri-build` fails
the compile of the app crate when a listed path is missing. The CI test
job compiles that crate — its nextest run covers the `Waypoints` package
— and so do a developer's `cargo build` and `cargo test`, none of which
run the generator. Both builders already merge a configuration fragment
over the base `Tauri.toml`: `xtauri` renders one JSON `--config` per run
from `tauri-config`, and `package.nix` passes `build-config`.

The Nix recipe builds with crane, which vendors every registry crate
whole under `vendor/`; `_frontend.nix` installs the frontend's packages
with pnpm inside its own derivation and installs only `.output/`.

The Licenses settings page reads `licenses/THIRD-PARTY-NOTICES.md` from
the resource directory and shows "The notices ship with the installed
application" when it is absent, which is what it shows today, since
nothing maps the committed file into the bundle.

## Goals / Non-Goals

**Goals:**

- No committed notices, no lockstep check on them, no pull request
  blocked by them.
- Every bundle a user can install carries notices generated from its own
  checkout.
- The one failure that matters — a license text that cannot be found —
  surfaces on the pull request, before any build.
- A plain compile or test of the app crate stays independent of the
  notices.

**Non-Goals:**

- Determinism of the frontend walk across machines. It runs where the
  bundle is built, from that build's installed packages.
- Notices in a build nothing launched through the tooling.

## Decisions

### D1 — The output is `src-tauri/assets/licenses/THIRD-PARTY-NOTICES.md`, gitignored

The generator writes into the app's asset tree, beside the icons, and
`src-tauri/.gitignore` ignores `assets/licenses/`. The directory is the
app's, because the file is something the app ships; `docs/licensing/`
describes Waypoints' own license and the terms contributions arrive
under.

Rejected: keeping the path under `docs/licensing/` and ignoring it there
— an ignored file among committed licensing material invites the "is
this stale?" question. Rejected: the cargo target directory — mbx
manages it through a symlink and prunes it, and a resource path must be
stable relative to `src-tauri/`.

### D2 — The resource mapping lives in each flavor configuration, not the base `Tauri.toml`

Each of the four files under `src-tauri/res/configs/flavors/` gains
`[bundle.resources]` with
`"assets/licenses/THIRD-PARTY-NOTICES.md" = "licenses/THIRD-PARTY-NOTICES.md"`.
The base `Tauri.toml` keeps only `LICENSE` and `COPYING.exceptions`.

`tauri-build` reads only `Tauri.toml`, so a plain `cargo build` or
`cargo test` of the app crate — the CI test job's nextest run among them
— never sees the mapping and needs no notices. A flavor file reaches
Tauri only through `--config`, and every build that bundles passes one:
`xtauri` merges it into its rendered configuration and `package.nix`
names it in `tauriBuildFlags`. Both generate first, so for them the
mapping is a guard — a bundle cannot be assembled without the file — and
the mapping itself is static configuration, written out where the
flavor's other bundle settings are.

Rejected: the base `Tauri.toml` — every compile and test of the app
crate would then need the generator and its inputs. Rejected: composing
the mapping in `xtauri`'s `tauri-config` record and `package.nix`'s
`build-config` — those fragments exist to patch what differs per
invocation (the version, the dev host, the frontend path); a mapping
that never varies would be hidden in two tools instead of read in one
file.

### D3 — `xtauri` generates before every launch

`run-tauri` runs `cargo xtask generate notices` before composing the
command, for `dev` and `build` on every target, so no target can skip it
and a development launch shows the same notices a release would. The
generator needs `cargo-about` and `src/node_modules`: the devenv shell
has cargo-about, the CI build jobs run under mise so `cargo-about` joins
the `build-desktop` and `build-mobile` lanes, and `pnpm install`
precedes every build already.

Rejected: generating from `beforeBuildCommand`/`beforeDevCommand` —
those are the frontend build, are overridden to empty in the Nix recipe,
and run after `tauri-build` has already read the configuration.

### D4 — The generator runs cargo-about offline and fails on an unresolved text

`cargo_about` gains `--offline --fail`. Offline, every license text
comes from the crate's own files, so the output is the same on every
runner and inside the Nix sandbox, and no build reaches the network for
a license. `--fail` turns an unresolved text into an error, which is the
behaviour the spec already describes and the generator did not enforce.

Rejected: leaving the flags off and tolerating the warnings in Nix — the
output would differ by builder, and a missing text would ship silently.

### D5 — The Nix recipe generates in `preBuild`

`package.nix` adds `cargo-about` to `nativeBuildInputs`, stages the
frontend derivation's installed packages at `src/node_modules`, runs
`cargo xtask generate notices` in `preBuild` beside the `frontend-dist`
copy. The committed file leaves the fileset. The recipe already passes
`res/configs/flavors/${flavor}.toml` in `tauriBuildFlags`, so the
mapping reaches it with no change to `build-config`. `_frontend.nix`
gains a `modules` output holding its `node_modules`, so the walk sees
what that derivation installed.

cargo-about runs against crane's vendored sources without network: it
resolves texts from each package's directory, and the vendored copies
are whole crates. A clarification that pointed outside a crate's
directory would not resolve under vendoring; none here does, and D4's
`--fail` would name one that did.

Rejected: a notices derivation importing the file into the package — it
would still need cargo-about and `node_modules`, so it moves the work
without removing it.

### D6 — The pull-request licensing job runs the resolvability pass

`cargo xtask check licenses` gains a pass that runs cargo-about with
`--offline --fail` over the workspace and reports an unresolved text as
a finding, beside the manifest, header, registry and text findings. It
is the Rust half of the generator; the frontend walk needs
`src/node_modules`, which the licensing job does not install, and the
frontend's missing texts are tolerated today. `cargo-about` joins the
`devtools` lane for it.

Rejected: running the whole generator in the licensing job — adds a
`pnpm install` to a job that otherwise needs no JavaScript, for a half
whose failure mode does not block.

### D7 — The decision entry for the main spec

Recorded here because a delta's `## Decisions` is not carried into the
main spec at archive; appended by hand then.

> ### 2026-12-15 — Notices are generated by the build that ships them
>
> **Decision.** `THIRD-PARTY-NOTICES.md` is generated by the same
> command, from the same inputs, into a gitignored path under
> `src-tauri/assets/licenses/`, by every build that produces a bundle —
> the release tooling for `dev` and `build` on every platform, and the
> Nix recipe inside its derivation — and mapped into the bundle by the
> flavor configuration every such build passes. cargo-about runs offline
> and fails on an unresolved text. No copy is committed; the
> pull-request licensing check locates every Rust dependency's license
> text so a missing one fails before release. Supersedes 2026-11-02's
> "generated from the lockfiles and committed".
>
> **Rationale.** The committed file was a pure function of the
> lockfiles, the registry and the configuration, and committing it made
> every lockfile change and every cargo-about inconsistency a failed
> pull request whose only fix was to regenerate; seven of thirteen
> recent `check-generated` failures were this file, two of them on pull
> requests that changed no dependency. The allowlist check cargo-deny
> runs is the review that matters, and it is unchanged. Generating where
> the file is consumed removes the blocker; running offline removes the
> inconsistency.
>
> **Rejected alternatives.**
>
> - _Regenerate and push from CI when the committed file is stale._
>   Automates the fixup but keeps a write-capable job on pull requests,
>   and with hundreds of crates shipping several license files the bot
>   would flip-flop until every one was pinned.
> - _Split the file into a record and deduplicated texts to make it
>   reviewable._ Smaller diffs, but the same failures for the same
>   reasons, and the listing was never read in review.
> - _Embed the notices in the binary._ Three megabytes per binary for no
>   change in what the user sees.
> - _Map the resource in the base configuration so a compile without the
>   notices fails._ Every compile and test of the app crate would then
>   need the generator and its inputs.
> - _Compose the mapping in each builder's configuration fragment._ A
>   mapping that never varies would live in two tools instead of beside
>   the flavor's other bundle settings.

## Risks / Trade-offs

- [`--fail` surfaces texts cargo-about could not resolve that the
  committed file silently lacked] → the first generation names them;
  each is a clarification in `about.toml`, the mechanism the spec
  already describes, and the pull-request pass keeps new ones from
  landing.
- [The frontend derivation's `node_modules` differs from a developer's]
  → it is what that build ships, which is the set the notices should
  list; the Rust half is identical everywhere.
- [A developer launches outside the tooling and sees no notices] → the
  page says the notices ship with the installed application, as today;
  one `cargo xtask generate notices` populates the gitignored file.
- [The Nix build grows a cargo-about run] → seconds against a full
  compile; the frontend derivation already installs the packages the
  walk reads.

## Migration Plan

1. Generator flags, output path, gitignore, `xtauri`, mise lanes, and
   the licensing pass, with the committed file still present and the
   ledger unchanged.
2. The Nix recipe.
3. Delete the committed file, drop the ledger entry and the exclusions,
   update the docs. Each step reverts cleanly; nothing a user has
   installed depends on the order.

## Open Questions

None.
