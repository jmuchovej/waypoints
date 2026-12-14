# Proposal

## Why

The releases pages read their notes from ungh.cc, an unauthenticated public mirror of the forge, on every request, and parse the Markdown in the browser on every view. That is the arrangement `release-delivery` already forbids for enumeration, and it has been failing in practice: the repository was private until 2026-10-29, so the mirror returned nothing; the real feed has too little history to exercise the pages, so development runs against a `/__dev/releases` route and a set of hand-written fixtures; and the prerender hook that was meant to find the per-release pages never fired, because it was registered where its hook does not exist. Three mechanisms, none of them the one that serves a visitor.

Why now: releases are about to become immutable, so a release's notes never change after it is published, and there is no reason to fetch or parse them more than once. Nuxt Content already wants release notes as Markdown files with front matter, parses them once at build, stores the result, and renders it without a client-side parser. The deploy change already hands the build the forge credential for exactly this read. Downloading every release into the content tree at build time gives the pages Content's native shape, removes the mirror, the dev route and the fixture stub, and makes the site's notes exactly as current as its last build.

## What Changes

- **Release notes are ingested at build time.** A local Nuxt module, registered ahead of `@nuxt/content`, lists the repository's releases from the forge during every site build, using the build credential when present, and writes one Markdown file per release under `website/content/releases/`: front matter from the shared release schema, the release body as the document. Every channel is included, nightlies among them; drafts are not. The ingest is additive, keyed by tag: it writes over a file whose tag it already finds and deletes nothing, and what it writes is ignored by version control. Because releases are immutable, two builds of the same forge records are identical.
- **Notes are a Content collection, not a fetch.** A `releases` page collection owns the directory as one flat feed of every release, ordered by publication. The channel is computed when a file is written and validated by the schema, so pages query by channel directly. Each release is a page at `/releases/<channel>/<tag>`; each channel lists its releases newest first. Pages render the parsed document; nothing parses Markdown at request time or in the browser. `/releases/**` stays prerendered, and the per-release pages are found by the crawler, so the dedicated prerender module goes.
- **One home for the shared release types.** `Channel`, `ChannelSchema`, `channelOf` and the release schema live once under `website/shared/`, importable by the app, the server, the ingest module and the content configuration. The duplicate declarations in `shared/types.ts` and `shared/utils/releases.ts` collapse into it.
- **Placeholders stand in until real releases exist.** The four fixture releases stay committed in `content/releases/`, in the same shape the ingest writes, so development, `nuxi prepare` and typecheck have releases to render without reaching the forge. The ingest runs in deploy builds and is opt-in elsewhere; when it runs, real releases are written beside the placeholders, and once the forge lists real releases the placeholders are deleted from the tree.
- **The download API and the update manifest read the same built notes.** The releases listing, the current-release endpoint, and the Tauri update manifest attach a release's notes by looking its tag up in the collection, instead of fetching the forge per tag at request time. The collection keeps the raw Markdown for them; the pages render the parsed document. The site makes no request to the forge after it is built, and the Worker no longer needs a forge credential for notes.
- **Removed.** The ungh.cc fetch and its `UnghRelease` shape, the `useReleases` prerelease-flag channel guess, the `/__dev/releases` route, `modules/prerender-releases.ts`, and `server/utils/notes.ts` with its request-time forge read. **BREAKING** for nothing a visitor sees: the dev route was never served outside development.

## Capabilities

The notes pages are part of how a published release is reached, which `distribution/release-delivery` governs: its purpose statement already names "where release notes are read from". Reading them at build rather than at request is a change to that requirement's behavior, not a new capability, so this change amends that spec and introduces none.

### New Capabilities

None.

### Modified Capabilities

- `distribution/release-delivery`: the requirement _Release notes are read from the forge_ is amended. Notes are still read from the forge's release records with the site's own credential, but at build time, into the site's content; the pages render that content, parsed once, the download API and the updater manifests serve the same built notes, and a build publishes the notes of every release that existed when it ran, nightlies included. A release whose record cannot be read is still listed from the store with its version and downloads. A new requirement states what the ingest writes and that it is repeatable without side effects, and a new requirement fixes what development builds against.

## Impact

- **New:** `website/modules/releases.ts` (the ingest; replaces `prerender-releases.ts`), a nightly placeholder beside the four committed ones in `website/content/releases/`.
- **Changed:** `website/shared/utils/releases.ts` (the single home of the release types); `website/content.config.ts` (the `releases` collection, plain schema with `rawbody`); `website/app/composables/useReleases.ts` (a content query, filtered by channel); `website/app/pages/releases/[channel]/[[version]].vue` (renders documents); `website/server/utils/updater.ts` and the `/api/v1/releases/[channel]/{index,current}` routes (notes looked up in the collection); `website/nuxt.config.ts` (module order, runtime token no longer read for notes); `website/.gitignore` (ingested files ignored, tracked placeholders unaffected).
- **Removed:** `website/server/routes/__dev/releases.get.ts`, `website/modules/prerender-releases.ts`, `website/server/utils/notes.ts`, the duplicate channel declarations in `website/shared/types.ts`.
- **Build:** a deploy build makes one authenticated listing of the repository's releases, paginated. It already receives `NUXT_GITHUB_TOKEN` as a build-scope value under the deploy change; an unauthenticated build still works within the forge's anonymous rate limit.
- **Dependencies:** none added. The ingest uses the platform `fetch`; the shared schema uses the `zod` already in the catalog.
- **Content size:** nightlies accumulate one file a day. The directory and the prerendered page set grow with them; the design sets out what that costs and when it would warrant a cap.

## Non-goals

- No change to how the download surface enumerates: the `/api/v1/releases/**` routes and the update manifests still list versions from the artifact store and still serve downloads and aliases exactly as before. Only where they get a version's notes changes.
- No editing of release notes in the repository. The forge's release record stays the source of truth; the generated files are an artifact of the build, never committed, never hand-edited.
- No retention or pruning of nightlies on the site. Every release the forge still lists gets a page.
- No feed, search index, or syndication of release notes.
- No change to how releases are published, tagged, or recorded in the release index.
- No per-request freshness. Notes are as current as the last build, by design; a build is triggered by changes to the site's inputs and by manual dispatch, and a newly published release reaches the site at the next build.
