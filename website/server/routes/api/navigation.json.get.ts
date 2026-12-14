// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

import type { ContentNavigationItem } from "@nuxt/content";
import { queryCollectionNavigation } from "@nuxt/content/server";
import { defineEventHandler } from "h3";

// apply the "group" to every page so we can filter the tree in `usePage`.
// additionally, drop nulls so we have a trimmed payload on every page.
function compact(items: ContentNavigationItem[], group: string): ContentNavigationItem[] {
  return items.map((item) => {
    const { stem, children, ...rest } = item;
    const entries = Object.entries(rest).filter(([, value]) => value !== null);

    return {
      ...Object.fromEntries([...entries, ["group", group]]),
      ...(children ? { children: compact(children, group) } : {}),
    } as ContentNavigationItem;
  });
}

export default defineEventHandler(async (event) => {
  const docs = await queryCollectionNavigation(event, "docs", ["description"]);
  const site = await queryCollectionNavigation(event, "site", ["description"]);
  // unwrap `/docs` since the prefix is a wrapper, rather than a page.
  const sections = docs.flatMap((root) => root.children ?? [root]);
  return [...compact(sections, "docs"), ...compact(site, "site")];
});
