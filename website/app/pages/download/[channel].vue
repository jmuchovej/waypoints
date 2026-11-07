<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-License-Identifier: AGPL-3.0-or-later
-->

<script setup lang="ts">
  import { DISTRIBUTIONS, buildChannelButtons } from "#imports";
  import type { Channel } from "#shared/utils/releases";

  const route = useRoute();
  const channel = computed(() => route.params.channel as Channel);

  routeGuard(channel);
  const channels = buildChannelButtons("download", channel);

  const date = (date: string | null) =>
    date
      ? new Date(date).toLocaleDateString("en-US", {
          year: "numeric",
          month: "long",
          day: "numeric",
        })
      : null;

  // Client-side only, deliberately — the links below never depend on this,
  // so a slow or failed fetch degrades the heading, never the download
  // surface. See the design's "The download page is static; only the
  // displayed version is live" decision.
  const { data: current } = useCurrentRelease(channel);

  // Every outlet this channel offers, as cards. Desktop is what you install
  // yourself (a download or a package manager); phone is what a store or a
  // testing program hands you. Mobile builds are archived in the bucket but
  // never linked from here — see the design's "Published formats are the
  // bundler's installers" decision.
  const cards = computed(() =>
    DISTRIBUTIONS.filter((d) => d.channels.includes(channel.value)).map((d) => ({
      key: distributionKey(d),
      kind: d.kind,
      icon: d.icon,
      title: d.title,
      description: d.description,
      to: distributionLink(d, channel.value),
    })),
  );
  const desktop = computed(() =>
    cards.value.filter((card) => card.kind === "download" || card.kind === "package"),
  );
  const phone = computed(() =>
    cards.value.filter((card) => card.kind === "store" || card.kind === "invite"),
  );
</script>

<template>
  <UContainer>
    <UPage>
      <template #left>
        <img :src="`/icons/${channel}.png`" alt="Waypoints logo" class="mx-auto w-full" />
      </template>

      <template #right> </template>

      <UPageHeader
        :title="current?.title ?? 'Waypoints'"
        headline="Download"
        :description="date(current?.date ?? null) ? `Released ${date(current!.date)}` : undefined"
        :ui="{
          root: 'border-0',
          container: '!py-0',
          description: 'flex flex-1 items-center justify-between',
        }">
        <template #links>
          <UNavigationMenu :items="channels" variant="pill" />
        </template>
        <template #description>
          <span v-if="date(current?.date ?? null)">Released {{ date(current!.date) }}</span>

          <UButton v-if="current" :to="`/releases/${channel}/${current.tag}`" variant="ghost">
            See the release notes
          </UButton>
        </template>
      </UPageHeader>

      <UPageBody>
        <UPageGrid class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
          <UPageCard
            v-for="card in desktop"
            :key="card.key"
            :icon="card.icon"
            :title="card.title"
            :description="card.description"
            :to="card.to"
            target="_blank" />
          <UPageCard
            v-for="card in phone"
            :key="card.key"
            :icon="card.icon"
            :title="card.title"
            :description="card.description"
            :to="card.to"
            target="_blank" />
        </UPageGrid>
      </UPageBody>
    </UPage>
  </UContainer>
</template>
