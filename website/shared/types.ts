// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

import type { PageCardProps } from "@nuxt/ui";
import { z } from "zod";

export const RoadmapItemSchema = z.object({
  title: z.string(),
  description: z.string(),
  status: z.enum(["done", "in-progress", "next", "later"]),
});
export type RoadmapItem = z.infer<typeof RoadmapItemSchema>;
export const RoadmapColors = {
  done: "brand-ne",
  "in-progress": "brand-se",
  next: "brand-nw",
  later: "brand-sw",
} as Record<RoadmapItem["status"], PageCardProps["spotlightColor"]>;

export const ChannelSchema = z.enum(["nightly", "preview", "stable"]);
export type Channel = z.infer<typeof ChannelSchema>;
export const ChannelTagSchema = z.string().transform((tag) => {
  let channel: string;

  if (/-nightly\./.test(tag)) channel = "nightly";
  else if (/-pre\./.test(tag)) channel = "preview";
  else channel = "stable";

  return ChannelSchema.safeParse(channel).data as Channel;
});

export const VersionSchema = z.object({
  major: z.number(),
  minor: z.number(),
  patch: z.number(),
  channel: ChannelSchema,
});

export const VersionInputSchema = z
  .string()
  .regex(/^v\d+\.\d+\.\d+/)
  .transform((v) => {});

export const ReleaseSchema = z.object({
  tag: z.string().startsWith("v"),
  name: z.string().startsWith("v"),
  draft: z.boolean().default(false),
  prerelease: z.boolean().default(false),
  createdAt: z.iso.datetime(),
  publishedAt: z.iso.datetime(),
});
export type ReleaseInput = z.input<typeof ReleaseSchema>;
export type Release = z.output<typeof ReleaseSchema>;
