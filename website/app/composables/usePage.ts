// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-FileCopyrightText: 2020 NuxtLabs
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// Portions derived from docus (https://github.com/nuxt-content/docus, 7efc5aa),
// Copyright (c) 2020 NuxtLabs, licensed MIT; see third-party/LICENSE-docus.

import type { OgImageComponents } from "#og-image/components";
import type { PageCollections } from "~/types";

export interface UsePageOptions {
  /** `og:type`, and which schema.org nodes `useSeo` emits. */
  type?: "website" | "article";
  /** Takumi template for the OG image. */
  ogImage?: keyof OgImageComponents;
}

const OG_IMAGE: Record<PageCollections, keyof OgImageComponents> = {
  docs: "Docs.takumi",
  site: "Pages.takumi",
};

// The layout and the page both call these; Nuxt dedupes the request by key,
// so each gets the same ref. The getter key follows route changes while a
// layout stays mounted.
//
// Head and SEO are registered before the await, while the component instance
// is still current, so unhead disposes them on unmount; they read the page
// through getters. The OG image comes after it: nuxt-og-image reads its props
// when called, and only runs on the server.
export async function usePage<C extends PageCollections>(
  collection: C,
  options: UsePageOptions = {},
) {
  const { headline, breadcrumbs } = useNavigation(collection);

  const config = useAppConfig();
  const route = useRoute();

  const request = useAsyncData(
    () => `${collection}:${route.path}`,
    () => queryCollection(collection).path(route.path).first(),
  );
  const page = request.data;

  const title = computed(() => page.value?.seo?.title || page.value?.title);
  const description = computed(() => page.value?.seo?.description || page.value?.description);

  useHead({
    titleTemplate: computed(() =>
      page.value?.seo?.useTitleTemplate === false ? "%s" : config.seo.titleTemplate,
    ),
  });

  useSeo({
    title,
    description,
    type: options.type ?? "article",
    modifiedAt: () => page.value?.meta.modifiedAt as string | undefined,
    breadcrumbs,
  });

  await request;
  if (!page.value) {
    throw createError({
      status: 404,
      statusText: "Page not found",
      fatal: true,
    });
  }

  if (import.meta.server) {
    // Every template takes title and description; Docs also reads headline.
    defineOgImage(options.ogImage ?? OG_IMAGE[collection], {
      headline: headline.value,
      title: formatOgTitle(title.value),
      description: formatOgDescription(title.value, description.value),
    });
  }

  return {
    page,
    headline,
    breadcrumbs,
    title,
    description,
  };
}

export function usePageSurround<C extends PageCollections>(collection: C) {
  const route = useRoute();
  return useAsyncData(
    () => `${collection}:${route.path}:surround`,
    () => queryCollectionItemSurroundings(collection, route.path, { fields: ["description"] }),
  );
}

export function useDocsPage(options?: UsePageOptions) {
  return usePage("docs", options);
}
export function useDocsPageSurround() {
  return usePageSurround("docs");
}

export function useSitePage(options?: UsePageOptions) {
  return usePage("site", options);
}
export function useSitePageSurround() {
  return usePageSurround("site");
}

// nuxt-og-image caps the encoded URL segment at 200 chars.
// Fixed overhead (component name, param keys, path encoding) is ~50 chars,
// leaving a ~150-char budget for title + description combined.
const OG_BUDGET = 150;
const OG_TITLE_MAX = 60;

/**
 * Trims the title to fit the OG image.
 */
export function formatOgTitle(title: string | undefined): string | undefined {
  return title?.slice(0, OG_TITLE_MAX);
}

/**
 * Trims description to fit within the nuxt-og-image 200-char URL segment limit,
 * accounting for the title length and trying to cut at the last sentence boundary.
 */
export function formatOgDescription(
  title: string | undefined,
  description: string | undefined,
): string | undefined {
  if (!description) return undefined;

  const titleLen = Math.min(title?.length ?? 0, OG_TITLE_MAX);
  const maxLen = OG_BUDGET - titleLen;
  if (maxLen <= 0) return undefined;

  if (description.length <= maxLen) return description;

  const truncated = description.slice(0, maxLen);
  const lastDot = truncated.lastIndexOf(".");
  return lastDot > 0 ? truncated.slice(0, lastDot + 1) : truncated;
}
