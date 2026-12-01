// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-FileCopyrightText: 2020 NuxtLabs
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// Portions derived from docus (https://github.com/nuxt-content/docus, 7efc5aa),
// Copyright (c) 2020 NuxtLabs, licensed MIT; see third-party/LICENSE-docus.

import type { ContentNavigationItem } from "@nuxt/content";
import { findPageBreadcrumb, findPageHeadline } from "@nuxt/content/utils";
import type { ContentSurroundLink } from "@nuxt/ui";
import { withoutTrailingSlash } from "ufo";
import type { InjectionKey } from "vue";

import type { PageCollections } from "~/types";

export interface BreadcrumbItem {
  title: string;
  path: string;
}

const NAVIGATION_KEY: InjectionKey<Ref<ContentNavigationItem[]>> = Symbol("navigation");

function preprocess(
  item: ContentNavigationItem,
  parent?: ContentNavigationItem,
): ContentNavigationItem | ContentNavigationItem[] {
  if (item.shadow) {
    return item.children?.flatMap((child) => preprocess(child, item)) || [];
  }

  return {
    ...item,
    title: parent?.title ? parent.title : item.title,
    badge: parent?.badge || item.badge,
    children: item.children?.length
      ? item.children?.flatMap((child) => preprocess(child))
      : undefined,
  };
}

function leaves(items: ContentNavigationItem[]): ContentNavigationItem[] {
  return items.flatMap((item) => (item.children?.length ? leaves(item.children) : [item]));
}

// Once per root (app.vue, error.vue): fetch the whole tree and provide it for `useNavigation`.
// App-level, not component-level: an `inject` reached through an awaited composable runs under
// `callWithNuxt`, where Vue resolves against the app's provides rather than the component chain.
export function provideNavigation() {
  const request = useFetch<ContentNavigationItem[]>("/api/navigation.json", { key: "navigation" });
  useNuxtApp().vueApp.provide(
    NAVIGATION_KEY,
    computed(() => request.data.value ?? []),
  );
  return request;
}

export function useNavigation(scope: PageCollections) {
  const navigation = inject(NAVIGATION_KEY);
  if (!navigation) {
    throw new Error("useNavigation() needs provideNavigation() in the root component");
  }

  const route = useRoute();
  const path = computed(() => withoutTrailingSlash(route.path));

  const tree = computed<ContentNavigationItem[]>(() =>
    navigation.value.filter((item) => item.group === scope).flatMap((item) => preprocess(item)),
  );

  const section = computed(() =>
    tree.value.find((item) => path.value === item.path || path.value.startsWith(`${item.path}/`)),
  );

  const headline = computed(() => findPageHeadline(tree.value, path.value));

  // A section and its index page share a path; keep the page's entry.
  const breadcrumbs = computed<BreadcrumbItem[]>(() =>
    findPageBreadcrumb(tree.value, path.value, { current: true, indexAsChild: true })
      .map(({ title, path }) => ({ title, path }))
      .filter((item, index, all) => all[index + 1]?.path !== item.path),
  );

  // Either end can be absent, as with Nuxt Content's own surroundings; UContentSurround guards each slot.
  const surround = computed(() => {
    const pages = leaves(tree.value);
    const index = pages.findIndex((item) => item.path === path.value);
    if (index === -1) return [];
    return [pages[index - 1], pages[index + 1]] as ContentSurroundLink[];
  });

  return { tree, section, headline, breadcrumbs, surround };
}
