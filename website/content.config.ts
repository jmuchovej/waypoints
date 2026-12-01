// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

import { type DefinedCollection, defineContentConfig, defineCollection } from "@nuxt/content";
import { useNuxt } from "@nuxt/kit";
import { defineSitemapSchema } from "@nuxtjs/sitemap/content";
import { join } from "pathe";
import { z } from "zod";

import type { PageCollections } from "./app/types";
import { ChannelSchema, ReleaseSchema } from "./shared/types";
import { DistributionSchema } from "./shared/utils/releases";

const { options } = useNuxt();
const cwd = join(options.rootDir, "content");

const sitemap = defineSitemapSchema({ z });

const PageSchema = z.object({
  title: z.string(),
  description: z.string().optional(),
  icon: z.string().optional(),
  sitemap,
});

const DocsSchema = PageSchema.extend({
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

type CollectionKeys = PageCollections | "roadmap" | "releases" | "downloads";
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

collections["site"] = defineCollection({
  type: "page",
  source: {
    cwd: cwd,
    include: `**/*.md`,
    prefix: `/`,
    exclude: [`docs/**`, "releases/**"],
  },
  schema: PageSchema,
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

collections["releases"] = defineCollection({
  type: "page",
  source: {
    cwd,
    include: "releases/**",
    prefix: "/releases",
  },
  schema: ReleaseSchema,
});

collections["downloads"] = defineCollection({
  type: "data",
  source: {
    cwd,
    include: "download/*.yaml",
  },
  schema: z.object({
    title: z.string(),
    channel: ChannelSchema,
    catalog: DistributionSchema,
  }),
});

export default defineContentConfig({ collections });
