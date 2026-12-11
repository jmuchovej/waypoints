# Tasks

## 1. Shared release types

- [ ] 1.1 Add `ReleaseSchema` to `website/shared/utils/releases.ts` beside `ChannelSchema` and `channelOf` (tag, name, draft, prerelease, channel, ISO `createdAt`/`publishedAt`) with a `superRefine` that `channel` equals `channelOf(tag)`; verify a vitest case parses a nightly, a preview, and a stable record and rejects a mismatched channel.
- [ ] 1.2 Remove the duplicate `ChannelSchema`, `Channel`, `ChannelTagSchema`, and draft release schema from `website/shared/types.ts`, leaving the roadmap types; verify `nuxi typecheck` reports no missing exports and `rg "from \"#shared/types\"" website` shows only roadmap consumers.

## 2. Placeholders and collection

- [ ] 2.1 Bring the four committed placeholder releases in `website/content/releases/<tag>.md` to the `ReleaseSchema` front matter (channel added, timestamps quoted) and add a nightly placeholder in the `v{major}.{minor}.{patch}-nightly.{YYYYMMDD}` grammar; verify each file parses with `ReleaseSchema.parse` in a vitest case.
- [ ] 2.2 Define the `releases` page collection in `website/content.config.ts` over `content/releases/**` with `ReleaseSchema.extend({ rawbody })`, not dev-gated; verify `nuxi prepare` emits `ReleasesCollectionItem` with `channel` and `rawbody` fields in `.nuxt/content/types.d.ts`.
- [ ] 2.3 Add `content/releases/*` to `website/.gitignore`; verify the committed placeholders still show as tracked in `jj status` while a scratch file written beside them does not appear.

## 3. The ingest module

- [ ] 3.1 Create `website/modules/releases.ts` with the `RELEASES_INGEST` switch per design D4 (on for production builds, off for dev and prepare unless set) and a setup-time assertion that it is registered ahead of `@nuxt/content`; verify `nuxi prepare` with the switch unset makes no network request and logs that the ingest was skipped, and a config with the order swapped fails with the module's own message.
- [ ] 3.2 Implement the ingest: paginated listing of `/repos/{repo}/releases` with `Authorization: Bearer` when `NUXT_GITHUB_TOKEN` is set, drafts dropped, one file per release at `content/releases/<tag>.md` with front matter from `ReleaseSchema` (channel computed with `channelOf`) and the body verbatim, overwriting by tag and deleting nothing, failing the build on any listing error; verify `RELEASES_INGEST=1 nuxi prepare` writes a file per published release while the placeholders remain, and a run against an unreachable host exits non-zero.
- [ ] 3.3 Register the module ahead of `@nuxt/content` in `nuxt.config.ts` and delete `modules/prerender-releases.ts`; verify `nuxi prepare` passes and `rg prerender-releases website` is empty.
- [ ] 3.4 Unit-test the ingest's pure parts (record to front matter, channel computation, draft filtering, `Link`-header pagination, overwrite-by-tag) with vitest against recorded forge responses; verify the suite runs under `just website::test`.

## 4. Pages on the collection

- [ ] 4.1 Rewrite `useReleases(channel)` as a `useAsyncData` over `queryCollection("releases").where("channel", "=", channel).order("publishedAt", "DESC").all()`, removing the `UnghRelease` shape and the ungh.cc URL; verify `nuxi typecheck` is clean for the composable and the stable, preview, and nightly listings each show only their own placeholders in dev.
- [ ] 4.2 Rewrite `/releases/[channel]/[[version]].vue` to render each release with `ContentRenderer` and to resolve a single version with `.where("tag", "=", version).first()`, keeping the 404 for an unknown version; verify the three channel listings, one per-release page per channel, and an unknown tag behave as specified against the placeholders.
- [ ] 4.3 Delete `website/server/routes/__dev/releases.get.ts`; verify `rg "__dev" website` is empty and `nuxi typecheck` passes.

## 5. The download API and the updater on the collection

- [ ] 5.1 Add a server utility that looks a tag up in the collection through `@nuxt/content/server` and returns `{ title, date, markdown }` from `name`, `publishedAt`, and `rawbody` (front matter stripped), or `null` when the tag has no document; verify a vitest case against the placeholders returns a stable tag's notes and `null` for an unknown tag.
- [ ] 5.2 Point `server/utils/updater.ts`, `/api/v1/releases/[channel]/index.get.ts`, and `/api/v1/releases/[channel]/current.get.ts` at that utility, keeping the null-notes fallbacks each already has, and delete `server/utils/notes.ts`; verify `rg "fetchReleaseNotes|api.github.com" website/server` is empty, the three responses carry the placeholder notes in dev, and a store version with no document still lists with `markdown: null`.
- [ ] 5.3 Drop the runtime `github.token` read that only the notes used, leaving the OAuth client values; verify `rg "github.token" website` is empty and `nuxi typecheck` passes.

## 6. Build verification

- [ ] 6.1 Run a production build with the token set; verify `.output/public/releases/` contains the channel listings and a page per published release on every channel, nightly included, alongside the placeholders; that `.output/public/api/v1/update/*.json` carries each channel's notes; and that no page's HTML contains Markdown source.
- [ ] 6.2 Run `just license` and the website test suite; verify both pass with the new module, utility, and shared schema headed as the licensing docs require.

## Workflow follow-up

- When the forge lists its first real releases, delete the placeholder documents from `website/content/releases/` in the same change.
