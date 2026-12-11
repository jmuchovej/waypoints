// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * Channel, target, and object-key modeling for the `releases` R2 store.
 *
 * Mirrors `tooling/xtask/src/platform.rs` and
 * `tooling/xtask/src/releases/manifest.rs` by convention — nothing here is
 * generated, so a change to the Rust shape has to be carried over by hand.
 * The schemas below are what catches a drift: the manifest is parsed against
 * them at the store boundary, so a shape this file doesn't know fails there
 * rather than somewhere downstream.
 */
import { z } from "zod";

export const ChannelSchema = z.enum(["nightly", "preview", "stable"]);
export type Channel = z.infer<typeof ChannelSchema>;
export const CHANNELS: Channel[] = [...ChannelSchema.options];

export function isChannel(value: string): value is Channel {
  return ChannelSchema.safeParse(value).success;
}

const DesktopSchema = z.enum(["macos", "linux", "windows"]);
const MobileSchema = z.enum(["android", "ios"]);
/** The `{os}/{arch}` key segments — `Platform::slug` and `Arch`. */
export const SystemSchema = z.enum([...DesktopSchema.options, ...MobileSchema.options]);
export type System = z.infer<typeof SystemSchema>;
export const ArchSchema = z.enum(["arm64", "amd64"]);
export type Arch = z.infer<typeof ArchSchema>;

/** Every installer extension a target publishes — `Platform::published_target`. */
export const InstallerExtensionSchema = z.enum([
  "dmg",
  "AppImage",
  "deb",
  "rpm",
  "exe",
  "apk",
  "aab",
  "ipa",
]);
export type InstallerExtension = z.infer<typeof InstallerExtensionSchema>;

/** One row of a channel's manifest — `ManifestTarget`. */
export const ReleaseTargetSchema = z.object({
  os: SystemSchema,
  arch: ArchSchema,
  extensions: z.array(InstallerExtensionSchema).nonempty(),
  /** Extension → SHA-256 hex of every file the target published, updater
   * payloads and signatures included. Absent from manifests written before
   * digests were recorded. */
  digests: z.record(z.string(), z.string()).optional(),
});
export type ReleaseTarget = z.infer<typeof ReleaseTargetSchema>;

/** Every target a channel's manifest can name — see `Channel::required_targets`. */
export const REQUIRED_TARGETS: ReleaseTarget[] = [
  { os: "macos", arch: "arm64", extensions: ["dmg"] },
  { os: "windows", arch: "amd64", extensions: ["exe"] },
  { os: "linux", arch: "amd64", extensions: ["AppImage", "deb", "rpm"] },
  { os: "ios", arch: "arm64", extensions: ["ipa"] },
  { os: "android", arch: "arm64", extensions: ["apk", "aab"] },
];

/**
 * The subset with an actual download path. Mobile ships through its own app
 * store and is archived in the bucket without ever being linked here — see
 * the design's "Published formats are the bundler's installers" decision.
 */
export const DOWNLOADABLE_TARGETS = REQUIRED_TARGETS.filter(
  (target) => DesktopSchema.safeParse(target.os).success,
);

/** The user-facing `{os}-{arch}` target spelling the download routes take. */
export function targetSlug(target: Pick<ReleaseTarget, "os" | "arch">): string {
  return `${target.os}-${target.arch}`;
}

export const UpdaterTargetSchema = z.object({
  os: SystemSchema,
  arch: ArchSchema,
  /** The extension of the file the updater downloads and installs. */
  extension: InstallerExtensionSchema,
});
export interface UpdaterTarget {
  os: System;
  arch: Arch;
  /** The extension of the file the updater downloads and installs. */
  payload: string;
  /** The extension of that file's updater signature. */
  signature: string;
}

/**
 * Tauri's own updater target spellings, each mapped to our `{os, arch}` and
 * the payload it installs — mirrors `Platform::updater_extensions`. Linux
 * and Windows sign the installer in place, so the payload is the file
 * already published; macOS's updater cannot consume a `.dmg`, so its payload
 * is the separate `.app.tar.gz`.
 *
 * An app installed from a deb or rpm asks for `{os}-{arch}-{bundle_type}`
 * before the bare `{os}-{arch}`, and refuses a payload of any other format,
 * so each Linux installer has its own entry. The bare `linux-x86_64` is the
 * AppImage.
 */
export const TAURI_UPDATER_TARGETS: Record<string, UpdaterTarget> = {
  "darwin-aarch64": {
    os: "macos",
    arch: "arm64",
    payload: "app.tar.gz",
    signature: "app.tar.gz.sig",
  },
  "linux-x86_64": { os: "linux", arch: "amd64", payload: "AppImage", signature: "AppImage.sig" },
  "linux-x86_64-deb": { os: "linux", arch: "amd64", payload: "deb", signature: "deb.sig" },
  "linux-x86_64-rpm": { os: "linux", arch: "amd64", payload: "rpm", signature: "rpm.sig" },
  "windows-x86_64": { os: "windows", arch: "amd64", payload: "exe", signature: "exe.sig" },
};

/**
 * Classifies a version string into the channel its tag grammar names —
 * mirrors `release_plan::channel_of`. Preview and nightly are both
 * pre-releases, so the suffix has to be matched, most specific first.
 */
export function channelOf(version: string): Channel {
  if (/-nightly\./.test(version)) return "nightly";
  if (/-pre\./.test(version)) return "preview";
  return "stable";
}

/** The series a version belongs to, e.g. `v0.1.1` → `v0.1.x`. */
export function seriesOf(version: string): string {
  const match = /^v?(\d+)\.(\d+)\./.exec(version);
  if (!match) throw new Error(`not a version: ${version}`);
  return `v${match[1]}.${match[2]}.x`;
}

export function manifestKey(channel: Channel): string {
  return `${channel}.json`;
}

/**
 * The store key for one artifact, in the same
 * `{channel}/{series}/{os}/{arch}/waypoints-{version}.{ext}` shape the
 * uploader writes. Fails closed on a channel/version mismatch rather than
 * filing — or reading — under the wrong prefix, the same rule the uploader
 * and the download routes both follow; see the design's "Channel leads the
 * key" decision.
 */
export function objectKey(
  channel: Channel,
  version: string,
  os: string,
  arch: string,
  extension: string,
): string {
  const actual = channelOf(version);
  if (actual !== channel) {
    throw new Error(`version ${version} names channel ${actual}, not ${channel}`);
  }
  return `${channel}/${seriesOf(version)}/${os}/${arch}/waypoints-${version}.${extension}`;
}

/** Every extension an object key can end in, longest first so a suffix
 * match never stops at a shorter extension nested inside a longer one
 * (`app.tar.gz.sig` before `sig`, `AppImage.sig` before `AppImage`). */
const KNOWN_EXTENSIONS = [
  ...new Set([
    ...REQUIRED_TARGETS.flatMap((target) => target.extensions),
    ...Object.values(TAURI_UPDATER_TARGETS).flatMap((target) => [target.payload, target.signature]),
  ]),
].sort((a, b) => b.length - a.length);

/**
 * Recovers the version named by one object key's filename — the inverse of
 * `objectKey`, used to enumerate what the bucket holds rather than to
 * derive a key the uploader already wrote. `null` for a key this scheme
 * did not produce.
 */
export function versionFromKey(key: string): string | null {
  const filename = key.slice(key.lastIndexOf("/") + 1);
  const prefix = "waypoints-";
  if (!filename.startsWith(prefix)) return null;
  const rest = filename.slice(prefix.length);
  for (const extension of KNOWN_EXTENSIONS) {
    if (rest.endsWith(`.${extension}`)) {
      return rest.slice(0, rest.length - extension.length - 1);
    }
  }
  return null;
}

/** `{channel}.json` at the bucket root — `Manifest`, the wire format every reader agrees on. */
export const ReleaseManifestSchema = z.object({
  version: z.string(),
  series: z.string(),
  targets: z.array(ReleaseTargetSchema),
});
export type ReleaseManifest = z.infer<typeof ReleaseManifestSchema>;

export const CurrentReleaseSchema = z.object({
  tag: z.string().regex(/^v\d+\.\d+\.\d+/),
  title: z.string(),
  date: z.date().optional(),
});
/** The channel's current version and its display metadata — the light read
 * the download page's heading needs, distinct from a full enumeration. */
export interface CurrentRelease {
  tag: string;
  title: string;
  date: string | null;
}

/**
 * The versionless alias URL a download link points at: a mutable pointer
 * in front of the immutable, fully-versioned URL. See the design's `latest`
 * decision — the saved filename never names the alias, only the resolved
 * version it redirects to.
 */
export function latestUrl(channel: Channel, os: string, arch: string, extension: string): string {
  return `/api/v1/releases/${channel}/latest/${os}/${arch}/waypoints-latest.${extension}`;
}

/** The fully-versioned URL a `latest` alias redirects to — the store key
 * itself, mounted under the download route's prefix. */
export function versionedUrl(
  channel: Channel,
  version: string,
  os: string,
  arch: string,
  extension: string,
): string {
  return `/api/v1/releases/${objectKey(channel, version, os, arch, extension)}`;
}

/**
 * Orders versions newest-first. Semver precedence in full is more than
 * this needs: numeric major/minor/patch decide almost every real
 * comparison, and the rest (the prerelease) is compared as plain text,
 * which is right for a nightly's fixed-width date and wrong only for cases
 * this project's tag grammar doesn't produce (e.g. `-pre.9` sorting before
 * `-pre.10`).
 */
export function compareVersionsDescending(a: string, b: string): number {
  const parse = (version: string) => {
    const match = /^v?(\d+)\.(\d+)\.(\d+)(.*)$/.exec(version);
    if (!match) return null;
    return {
      major: Number(match[1]),
      minor: Number(match[2]),
      patch: Number(match[3]),
      rest: match[4] ?? "",
    };
  };
  const left = parse(a);
  const right = parse(b);
  if (!left || !right) return b.localeCompare(a);
  if (left.major !== right.major) return right.major - left.major;
  if (left.minor !== right.minor) return right.minor - left.minor;
  if (left.patch !== right.patch) return right.patch - left.patch;
  return right.rest.localeCompare(left.rest);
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
