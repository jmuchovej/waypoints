// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-FileCopyrightText: 2020 NuxtLabs
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// Portions derived from docus (https://github.com/nuxt-content/docus, 7efc5aa),
// Copyright (c) 2020 NuxtLabs, licensed MIT; see third-party/LICENSE-docus.

import type { ContentNavigationItem } from "@nuxt/content";

export const flattenNavigation = (items?: ContentNavigationItem[]): ContentNavigationItem[] =>
  items?.flatMap((item) => (item.children ? flattenNavigation(item.children) : [item])) || [];

/**
 * Strip the `/docs` level so the docs sections sit at the top of the tree
 */
export function transformNavigation(data: ContentNavigationItem[]): ContentNavigationItem[] {
  return data.find((item) => item.path === "/docs")?.children || data;
}

export interface BreadcrumbItem {
  title: string;
  path: string;
}

/**
 * Find breadcrumb path to a page in the navigation tree
 */
export function findPageBreadcrumbs(
  navigation: ContentNavigationItem[] | undefined,
  path: string,
  currentPath: BreadcrumbItem[] = [],
): BreadcrumbItem[] | undefined {
  if (!navigation) return undefined;

  for (const item of navigation) {
    const itemPath = [...currentPath, { title: item.title, path: item.path }];

    if (item.path === path) {
      return itemPath;
    }

    if (item.children) {
      const found = findPageBreadcrumbs(item.children, path, itemPath);
      if (found) return found;
    }
  }

  return undefined;
}
