// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

import type { PageCollections } from "~/types";

// The layout and the page both call these; Nuxt dedupes the request by key,
// so each gets the same ref. The getter key follows route changes while a
// layout stays mounted.
export function usePage<C extends PageCollections>(collection: C) {
  const route = useRoute();
  return useAsyncData(
    () => `${collection}:${route.path}`,
    () => queryCollection(collection).path(route.path).first(),
  );
}

export function usePageSurround<C extends PageCollections>(collection: C) {
  const route = useRoute();
  return useAsyncData(
    () => `${collection}:${route.path}:surround`,
    () => queryCollectionItemSurroundings(collection, route.path, { fields: ["description"] }),
  );
}

export function useDocsPage() {
  return usePage("docs");
}
export function useDocsPageSurround() {
  return usePageSurround("docs");
}

export function useSitePage() {
  return usePage("site");
}
export function useSitePageSurround() {
  return usePageSurround("site");
}
