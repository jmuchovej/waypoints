// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

import { type DefinedCollection, defineContentConfig, defineCollection, z } from "@nuxt/content";
import { useNuxt } from "@nuxt/kit";
import { join } from "pathe";

import type { DocsCollectionKey, PagesCollectionKey } from "./app/types";

const { options } = useNuxt();
const cwd = join(options.rootDir, "content");

const DocsSchema = z.object({
  title: z.string(),
  icon: z.string().optional(),
  description: z.string().optional(),
  links: z
    .array(
      z.object({
        label: z.string(),
        icon: z.string(),
        to: z.string(),
        target: z.string().optional(),
      }),
    )
    .optional(),
});

type CollectionKeys = DocsCollectionKey | PagesCollectionKey | "roadmap";
const collections = {} as Record<CollectionKeys, DefinedCollection>;

// NOTE(jmuchovej): when/if i18n is useful:
// region `i18n` adaptation for `content/**`
// const locales = options.i18n?.locales;
// const globbyOptions: GlobbyOptions = { cwd, deep: 1 };

// if (Array.isArray(locales) && locales.length > 0) {
//   for (const locale of locales as string[]) {
//     collections[`pages_${locale}`] = defineCollection({
//       type: "page",
//       source: {
//         cwd: cwd,
//         include: `${locale}/**/*`,
//         prefix: `/${locale}`,
//         exclude: [`${locale}/docs/**`],
//       },
//     });
//     collections[`docs_${locale}`] = defineCollection({
//       type: "page",
//       source: {
//         cwd: cwd,
//         include: `${locale}/docs/**`,
//         prefix: `/${locale}/docs`,
//       },
//       schema: DocsSchema,
//     });
//   }
// endregion

collections["pages"] = defineCollection({
  type: "page",
  source: {
    cwd: cwd,
    include: `**/*`,
    prefix: `/`,
    exclude: [`docs/**`],
  },
});
collections[`docs`] = defineCollection({
  type: "page",
  source: {
    cwd: cwd,
    include: `docs/**`,
    prefix: `/docs`,
  },
  schema: DocsSchema,
});

const RoadmapSchema = z.object({
  items: z.array(
    z.object({
      title: z.string(),
      description: z.string(),
      status: z.enum(["done", "in-progress", "next", "later"]),
    }),
  ),
});
collections["roadmap"] = defineCollection({
  type: "data",
  source: "roadmap.yaml",
  schema: RoadmapSchema,
});

export default defineContentConfig({ collections });
