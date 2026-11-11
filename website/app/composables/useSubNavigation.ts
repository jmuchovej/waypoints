// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-FileCopyrightText: 2020 NuxtLabs
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// Portions derived from docus (https://github.com/nuxt-content/docus, 7efc5aa),
// Copyright (c) 2020 NuxtLabs, licensed MIT; see third-party/LICENSE-docus.

import type { ContentNavigationItem } from "@nuxt/content";

export function getFirstPagePath(item: ContentNavigationItem): string {
  let current = item;
  while (current.children?.length) {
    current = current.children[0]!;
  }
  return current.path;
}

export function useSubNavigation(
  providedNavigation?: Ref<ContentNavigationItem[] | null | undefined>,
) {
  const route = useRoute();
  const navigation = providedNavigation ?? inject<Ref<ContentNavigationItem[]>>("navigation");

  const currentSection = computed(() => {
    if (!navigation?.value) return undefined;
    return navigation.value.find(
      (item) => route.path === item.path || route.path.startsWith(item.path + "/"),
    );
  });

  const sidebarNavigation = computed(() => navigation?.value || []);

  return {
    currentSection,
    sidebarNavigation,
  };
}
