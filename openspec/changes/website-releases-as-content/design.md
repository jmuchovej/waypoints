# Design

## Context

See proposal.md for motivation. The pieces that shape the approach:

- **Nuxt Content 3.16 on the website.** Collections are defined in `website/content.config.ts`, scanned when the Content module sets up, and stored in SQLite with the parsed Markdown AST. The schema handed to `defineCollection` is converted to JSON Schema to derive columns: a zod-v4 object is accepted; a `.transform()` is not representable and collapses the collection; the adapter drops string formats, so a `date-time` field is stored as the string given. Server routes may query a collection through `@nuxt/content/server`, and the generated collection types reach the server program only when `.nuxt/content/types.d.ts` is included in the node tsconfig — both are already in place from the fixture route this change removes.
- **The forge credential is a build value.** The in-flight deploy change (`website-github-actions-deploy`) places `NUXT_GITHUB_TOKEN` in the environment of the `nuxi build` child for both deploy and preview jobs, masked in the log, and nowhere else. The build may therefore make authenticated reads; the Worker never holds the credential for notes.
- **Shared code.** `website/shared/` is reachable from the app, the server, and local modules as `#shared/…`; `content.config.ts` is loaded outside that graph and imports it relatively. `shared/utils/releases.ts` is already the home every consumer imports `Channel` and `channelOf` from; `shared/types.ts` carries a second copy plus the draft release schema.
- **Routes today.** `/releases/[channel]/[[version]]` lists a channel and shows one release; `/releases/**` is `prerender: true`; `routeRules` also prerenders the update manifests directly. The prerender module that fetched ungh.cc to add per-release routes is the only other consumer of the forge on the site side.
- **Immutable releases.** A published release's record does not change, so there is nothing to reconcile between builds.
- **Tag grammar.** `v{major}.{minor}.{patch}` is stable, `v{major}.{minor}.{patch}-pre.{N}` is preview, `v{major}.{minor}.{patch}-nightly.{YYYYMMDD}` is nightly. `channelOf` already classifies by the `-pre.` and `-nightly.` markers and needs no change.

## Goals / Non-Goals

**Goals:**

- One read of the forge per build, authenticated when the build has the credential; zero reads at request time.
- Release pages that are ordinary Content pages: queried by channel, rendered from the stored AST, prerendered by the crawler.
- A development loop that never touches the network unless asked.
- One declaration of the release types that app, server, module, and content configuration all import.

**Non-Goals:**

- Triggering a site build when a release is published. The site's deploy triggers are its own inputs and manual dispatch; a nightly appears on the site at the next build. Wiring a release event to a deploy is a workflow-generation change and is left for its own proposal.
- Changing how the download API enumerates versions: that stays with the artifact store; only its notes lookup moves (D10).
- Caching anything across builds. Immutability makes a fresh listing cheap enough.

## Decisions

### D1. The ingest is a local Nuxt module registered ahead of `@nuxt/content` (2026-11-14)

**Decision.** `website/modules/releases.ts` is a Nuxt module listed before `@nuxt/content` in `nuxt.config.ts`. Its `setup()` checks the switch (D4), and when on, lists the forge's releases and writes them into `content/releases/` (D5) before Content's own setup scans the directory; when off, it returns at once. It replaces `modules/prerender-releases.ts`, whose route additions are no longer needed (D7).

**Why.** Module order is deterministic and `setup()` may be async, so "write the files, then let Content index them" needs no hook into Content's internals and no second tool in the build. Every build of the site, by any path — `nuxi build`, `cargo xtask website deploy`, a preview — runs it, which is the "prebuild hook" the change wants. The module also sees `nuxt.options.dev` and `nuxt.options._prepare`, which is exactly what D4 keys on.

**Rejected.**

- _An `xtask` subcommand that writes the files before `nuxi build`._ Ties every site build, including a laptop `nuxi build`, to compiling the Rust toolchain for a few HTTP calls, and leaves `nuxi dev` with no path to the same files.
- _Committing the generated files._ Turns each release into a repository commit the site must wait for, puts the forge's content under version control twice, and gains nothing immutability does not already give.
- _A `build:before` hook in `nuxt.config.ts`._ Works, but the logic is large enough to deserve a file, and a module is the shape Nuxt gives that file.

### D2. The source is the forge's releases API, paginated, with the build credential when present (2026-11-14)

**Decision.** The module calls `GET /repos/{owner}/{repo}/releases?per_page=100` on the forge's API, following `Link: rel="next"` until exhausted, with `Authorization: Bearer` when `NUXT_GITHUB_TOKEN` is set and anonymously otherwise. The repository comes from `appConfig.repository`, read through `nuxt.options.appConfig`. Drafts are dropped; prereleases and nightlies are kept.

**Why.** `release-delivery` forbids the unauthenticated mirror, and the direct API is what the deploy change provisions the credential for. Anonymous reads work within the forge's rate limit for a repository this size, which keeps a laptop build possible without a token, while the authenticated path is what CI uses.

**Rejected.**

- _ungh.cc._ The mirror the spec rules out; it also caps and reshapes the list.
- _Reading notes per tag from the store's enumeration._ The store knows versions, not notes, and would mean one forge call per release instead of one listing.

### D3. The collection is a flat feed: one file per release, the channel in front matter (2026-11-15)

**Decision.** Each release is written to `content/releases/<tag>.md`. Front matter is the `ReleaseSchema` fields: `tag`, `name`, `draft`, `prerelease`, `channel`, `createdAt`, `publishedAt`, all as the forge gives them except `channel`, which the module computes with `channelOf(tag)`. The body is the release's Markdown verbatim. Timestamps are quoted ISO-8601 strings. The directory has no further structure.

**Why.** The collection is a feed of every release across channels, ordered by `publishedAt`; a channel is a `where` on it, and a single release is a `where` on `tag`. The channel is a fact about a release, and the module that writes the file is already computing it for the front matter, so a directory that encodes it a second time adds a surface the schema's refinement would have to guard against drift. Computing the channel when the file is written is the "compute at parse time" the schema cannot do itself (Context, first bullet). Quoting the timestamps keeps YAML from turning them into dates on the way in. Content still derives a `path` for each document (`/releases/<tag>`); nothing routes on it.

**Rejected.**

- _A directory per channel, `content/releases/<channel>/<tag>.md`._ Its one gain is that Content's derived `path` coincides with the page route, so a single release could be fetched with `.path(route.path)` instead of `.where("tag", "=", version)`. That is a different one-line query, not a capability, and it costs a second encoding of the channel. Enumerating every release is the same `.all()` in both layouts.
- _`channel` as a zod transform on the schema._ Not representable to Content.
- _Rendering the pages from `rawbody` with `MDC`._ Parses in the browser; the collection already holds the AST. `rawbody` is still declared, because the download API and the updater need the Markdown as text (D10); the pages simply don't read it.

### D4. The ingest runs in deploy builds and is opt-in everywhere else (2026-11-20)

**Decision.** `RELEASES_INGEST` turns the ingest on or off. When unset it is on for a production build and off for `nuxi dev` and for `nuxi prepare` (which `nuxi typecheck` runs). When off, the module does nothing and Content indexes whatever `content/releases/` already holds. The module logs whether it ran and how many releases it wrote.

**Why.** Typecheck and dev start must not depend on the network or a credential, and a deploy must always carry the forge's releases. One switch with the safe default on each side keeps both true, and `RELEASES_INGEST=1 nuxi dev` is the opt-in for seeing real notes locally.

**Rejected.**

- _Infer from the presence of the token._ A developer with the token in their environment would silently reach the forge on every `nuxi prepare`.
- _A separate fixtures tree copied in when the ingest is off._ A second directory and a copy step for data that can simply sit where Content reads it (D5).

### D5. Placeholders live in `content/releases/` and the ingest writes over them, by tag (2026-11-20)

**Decision.** The four existing fixture releases, plus a nightly, stay committed in `content/releases/<tag>.md` as placeholders. The ingest is additive: it writes one file per forge release, overwrites a file whose tag collides, and deletes nothing. `website/.gitignore` lists `content/releases/*`, which keeps ingested files out of the tree while the already-tracked placeholders stay tracked, since an ignore rule governs only untracked files. The placeholders are deleted by hand in the change that lands the first real releases.

**Why.** With the ingest only ever adding, the committed placeholders are exactly what a build without the ingest sees and exactly what a build with it extends, so no mode, copy, or second tree is needed. Immutability means a forge release never changes after it is written, so overwriting by tag is a no-op in content and a withdrawn release is rare enough to remove by hand. Emptying the directory instead would delete tracked files on every opt-in run locally and make the deploy build's tree disagree with the commit it builds.

**Rejected.**

- _Replacing the directory on every run._ Deletes tracked placeholders; the "withdrawn release disappears" behavior it bought is not worth that under immutability.
- _Marking placeholders in front matter and filtering them out of deploy builds._ A schema field and a query clause that exist only to be removed later; deleting the files is simpler and leaves nothing behind.
- _Having the ingest delete placeholders when it finds real releases._ Puts a tracked-file deletion inside a build step.

### D6. The build fails when the ingest runs and the forge cannot be listed (2026-11-14)

**Decision.** With the ingest on, a failed listing — network error, non-2xx, or a page that fails to parse — aborts the module and therefore the build. No fallback to the placeholders alone or to an empty set.

**Why.** A deploy without the forge's notes would publish only the placeholders under a green build. Failing is the only honest outcome, and the deploy job's retry is a manual dispatch away. The individual-release failure the spec allows for ("notes cannot be read") does not arise with a listing: a record either appears with its body or is absent.

### D7. The per-release pages are prerendered by the crawler, not by a hook (2026-11-14)

**Decision.** `/releases/**` keeps `prerender: true`. Each channel listing links to its release pages, so the prerender crawler reaches every page the ingest wrote. `modules/prerender-releases.ts` is deleted. The update manifests it also registered are already covered by their own `routeRules` entry.

**Why.** Content pages are the crawler's native case. A second mechanism that enumerates releases would be a second copy of the ingest's knowledge.

### D8. `useReleases` is a content query; the page renders documents (2026-11-14)

**Decision.** `useReleases(channel)` wraps `queryCollection("releases").where("channel", "=", channel).order("publishedAt", "DESC").all()` in `useAsyncData`, keyed by channel. The page renders each release with `ContentRenderer` inside the changelog component and resolves a single version with `.where("tag", "=", version).first()`, keeping the 404 when nothing matches. The `UnghRelease` shape, the prerelease-flag channel guess, and the ungh.cc URL go.

**Why.** It is the one place the channel semantics live after D3, and it makes the nightly page meaningful for the first time: nightlies are no longer mislabelled as previews.

### D9. The shared release types live in `shared/utils/releases.ts` (2026-11-14)

**Decision.** `ReleaseSchema` joins `ChannelSchema`, `Channel`, and `channelOf` in `shared/utils/releases.ts`, with a `superRefine` that `channel` equals `channelOf(tag)`. The copies in `shared/types.ts` are removed; `RoadmapItemSchema` and its colors stay there. `content.config.ts` imports the schema relatively.

**Why.** Every existing consumer already imports from that file, and a second shared file for the same domain is how the duplication arose. The refinement is where the computed field is checked, even though it is written by D3.

**Rejected.** _A new `shared/types/releases.ts`._ Adds a third location to the two being consolidated.

### D10. The download API and the updater read notes from the collection (2026-11-20)

**Decision.** A server utility looks a tag up with `queryCollection(event, "releases").where("tag", "=", tag).first()` through `@nuxt/content/server` and returns the title, date, and Markdown that `fetchReleaseNotes` returned, from `name`, `publishedAt`, and `rawbody` with the front matter stripped. The updater manifest, the channel listing route, and the current-release route call it in place of the forge read; their null-notes fallbacks stay. `server/utils/notes.ts` is deleted, and with it the Worker's only use of the runtime forge token.

**Why.** After D1 every release's notes already sit in the site's own database, so a second read of the forge for the same text is a second source of truth and a request-time dependency the spec is trying to remove. The collection keeps `rawbody` for exactly these consumers: the updater is a Tauri dialog that renders Markdown text and cannot take Content's AST. On the Worker the lookup runs against the same database the docs pages already query, through the D1 connector Content selects for that preset.

**Rejected.**

- _Leaving these routes on the forge for a follow-up._ The original scoping; it kept a forge read alive for no reason once the collection existed.
- _Having the routes fetch the notes page's HTML._ Wrong shape for the updater and a request to the site's own output.

## Risks / Trade-offs

- **Nightly volume** → one file and one prerendered page per nightly, growing by one a day. Each page is a few kilobytes of HTML and the listing is a single query; the build cost is the prerender of each page. If it ever matters, a `routeRules` entry can leave nightly pages to render on demand while keeping stable and preview static; nothing in the content layout changes.
- **Anonymous rate limit on a laptop build with the ingest on** → a listing of a few pages fits the forge's anonymous allowance; a developer who hits it sets the token or leaves the ingest off and works against the placeholders.
- **Notes lag behind releases** → by design (Non-Goals); the site is as current as its last build. The follow-up that triggers a deploy on release lands under workflow generation.
- **Content's handling of dots in file stems** → Content strips an ordering prefix of the form `<digits>.`; tags start with `v`, so they are not affected, but the fixture set includes a dotted prerelease tag to keep that covered.
- **Module order regressions** → if `@nuxt/content` is ever listed ahead of the ingest, the collection indexes an empty or stale directory. The module asserts its position at setup and fails loudly.

## Migration Plan

1. Land the shared schema consolidation and the ingest module, off by default outside deploy builds; the committed placeholders keep the old page working meanwhile.
2. Switch `useReleases` and the page to the collection; delete the dev route and the prerender module.
3. Run a deploy build with the ingest on and verify the listing and one page on each channel, with the placeholders still present.
4. Rollback is a redeploy of the previous version; no data or schema is involved.

## Open Questions

- Whether a site deploy should be triggered when a release is published, so nightlies appear the same day. Deferrable: it changes only the deploy workflow, not these specs.
