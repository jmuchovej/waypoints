// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

import type { NavigationMenuItem } from "@nuxt/ui";

import type { Channel, CurrentRelease } from "#shared/utils/releases";

interface UnghRelease {
  id: number;
  tag: string;
  author: string;
  name: string;
  draft: boolean;
  prerelease: boolean;
  createdAt: string;
  publishedAt: string;
  markdown: string;
  html: string;
}

export interface Release {
  tag: string;
  title: string;
  date: string;
  prerelease: boolean;
  markdown: string;
}

export function useReleases(channel: MaybeRef<Channel>) {
  const appConfig = useAppConfig();
  const isDev = import.meta.dev;

  const url = computed(() =>
    isDev ? "/__dev/releases" : `https://ungh.cc/repos/${appConfig.repository}/releases`,
  );

  const { data: all } = useFetch(url, {
    key: `releases-${toValue(channel)}`,
    transform(data: { releases: UnghRelease[] }) {
      return data.releases
        .filter((r) => !r.draft)
        .filter((r) => (toValue(channel) === "stable" ? !r.prerelease : r.prerelease))
        .map((r) => ({
          tag: r.tag,
          title: r.name || r.tag,
          date: r.publishedAt,
          prerelease: r.prerelease,
          markdown: r.markdown,
        }))
        .sort((a, b) => new Date(b.date).getTime() - new Date(a.date).getTime());
    },
  });

  const versions = computed<NavigationMenuItem[]>(() => {
    if (all.value === undefined) return [];
    if (all.value.length === 0) return [];

    return [
      { label: "Versions", type: "label" },
      ...all.value.map((r) => ({
        label: r.title,
        to: `/releases/${toValue(channel)}/${r.tag}`,
        type: "link" as NavigationMenuItem["type"],
      })),
    ];
  });

  const currentReleaseURL = computed(() => `/api/v1/releases/${toValue(channel)}/current`);
  const { data: current } = useFetch<CurrentRelease | null>(currentReleaseURL, {
    key: `current-release-${toValue(channel)}`,
    // deliberately client-side to ensure slow/failed fetches doesn't block the
    // download surface. (this only informs reactive things like headings/etc.
    // download links are static.)
    server: false,
  });

  return {
    all: toValue(all),
    versions: toValue(versions),
    current: toValue(current),
  };
}
