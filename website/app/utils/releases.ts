// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

import { ref, type ComputedRef } from "vue";
import { z } from "zod";

import {
  ArchSchema,
  ChannelSchema,
  InstallerExtensionSchema,
  isChannel,
  latestUrl,
  SystemSchema,
  type Channel,
} from "#shared/utils/releases";

export function routeGuard(channel: ComputedRef<Channel>) {
  if (!isChannel(channel.value)) {
    throw createError({ statusCode: 404, statusMessage: "Not Found" });
  }
}

export type ChannelPrefix = "download" | "releases";

/**
 * Deliberately narrower than `ButtonProps`: these links are rendered both by
 * `UPageHero` (which wants `ButtonProps`) and by `UNavigationMenu` (which wants
 * `NavigationMenuItem`), and the two disagree on `type`. Only the three fields
 * below are ever set, and both components accept all of them.
 */
export type ChannelLink = {
  label: string;
  to: string;
  active: boolean;
};

export function buildChannelButtons(prefix: ChannelPrefix, channel: ComputedRef<Channel>) {
  return ref<ChannelLink[]>([
    {
      label: "Stable",
      to: `/${prefix}/stable`,
      active: channel.value === "stable",
    },
    {
      label: "Preview",
      to: `/${prefix}/preview`,
      active: channel.value === "preview",
    },
    {
      label: "Nightly",
      to: `/${prefix}/nightly`,
      active: channel.value === "nightly",
    },
  ]);
}

/**
 * What every outlet shows on its card, and which channels offer it. A
 * distribution is one way to get the app — a direct download, a store
 * listing, a package manager, a testing-program invite — and sits on top of
 * a release target rather than being one: a single Linux build fans out to
 * an AppImage, a Flatpak, an AUR package, and so on, each its own card.
 */
const PresentationSchema = z.object({
  icon: z.string().startsWith("i-dist-"),
  title: z.string(),
  description: z.string(),
  channels: z.array(ChannelSchema).nonempty(),
});

/** An installer served from our own store; its link is the `latest` alias. */
const DownloadDistributionSchema = PresentationSchema.extend({
  kind: z.literal("download"),
  os: SystemSchema,
  arch: ArchSchema,
  extension: InstallerExtensionSchema,
});

/** A public listing on a platform's app store. */
const StoreDistributionSchema = PresentationSchema.extend({
  kind: z.literal("store"),
  store: z.enum(["google-play", "app-store"]),
  to: z.httpUrl(),
});

/** A third-party package manager's entry for the app. */
const PackageDistributionSchema = PresentationSchema.extend({
  kind: z.literal("package"),
  manager: z.enum(["homebrew", "nix", "flatpak", "aur", "snap", "scoop"]),
  os: SystemSchema,
  to: z.httpUrl(),
  command: z.string().optional(),
});

/** An invitation into a pre-release testing program. */
const InviteDistributionSchema = PresentationSchema.extend({
  kind: z.literal("invite"),
  program: z.enum(["testflight", "play-testing"]),
  to: z.httpUrl(),
});

export const DistributionSchema = z.discriminatedUnion("kind", [
  DownloadDistributionSchema,
  StoreDistributionSchema,
  PackageDistributionSchema,
  InviteDistributionSchema,
]);
export type Distribution = z.infer<typeof DistributionSchema>;

const DESKTOP_CHANNELS = ["stable", "preview", "nightly"] satisfies Channel[];

// `satisfies` keeps the literal checked at compile time; the parse below adds
// what the types can't express (URL shape, the `i-` icon prefix) and fails
// at module load rather than on first render.
const CATALOG = [
  {
    kind: "download",
    os: "macos",
    arch: "arm64",
    extension: "dmg",
    icon: "i-dist-apple",
    title: "macOS",
    description: "Apple Silicon",
    channels: DESKTOP_CHANNELS,
  },
  {
    kind: "download",
    os: "linux",
    arch: "amd64",
    extension: "AppImage",
    icon: "i-dist-appimage",
    title: "Linux",
    description: "AppImage (x86_64)",
    channels: DESKTOP_CHANNELS,
  },
  {
    kind: "download",
    os: "windows",
    arch: "amd64",
    extension: "exe",
    icon: "i-dist-microsoft-windows",
    title: "Windows",
    description: "64-bit installer",
    channels: DESKTOP_CHANNELS,
  },
  // Per `fastlane/Fastfile`, stable on Play is the only publicly reachable
  // listing: iOS is never submitted to the App Store (`skip_submission`), and
  // preview/nightly are internal-track.
  {
    kind: "store",
    store: "google-play",
    to: "https://play.google.com/store/apps/details?id=so.waypoints",
    icon: "i-dist-google-play",
    title: "Android",
    description: "Google Play",
    channels: ["stable"],
  },
  {
    kind: "store",
    store: "app-store",
    to: "https://play.google.com/store/apps/details?id=so.waypoints",
    icon: "i-dist-app-store",
    title: "iOS",
    description: "App Store",
    channels: ["stable"],
  },
] satisfies Distribution[];

export const DISTRIBUTIONS: Distribution[] = DistributionSchema.array().parse(CATALOG);

/** A stable `v-for` key: the fields that make one distribution distinct. */
export function distributionKey(distribution: Distribution): string {
  switch (distribution.kind) {
    case "download":
      return `${distribution.os}-${distribution.arch}-${distribution.extension}`;
    case "store":
      return `store-${distribution.store}`;
    case "package":
      return `${distribution.manager}-${distribution.os}`;
    case "invite":
      return `invite-${distribution.program}`;
  }
}

/**
 * Where a distribution's card points. Downloads resolve through the
 * versionless alias so the page's markup never changes on a publish — see
 * the design's "`latest` is a redirect to the versioned URL" decision; every
 * other kind carries its own external URL.
 */
export function distributionLink(distribution: Distribution, channel: Channel): string {
  return distribution.kind === "download"
    ? latestUrl(channel, distribution.os, distribution.arch, distribution.extension)
    : distribution.to;
}
