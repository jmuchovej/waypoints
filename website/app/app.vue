<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-FileCopyrightText: 2020 NuxtLabs
  SPDX-License-Identifier: AGPL-3.0-or-later

  Portions derived from docus (https://github.com/nuxt-content/docus, 7efc5aa),
  Copyright (c) 2020 NuxtLabs, licensed MIT; see third-party/LICENSE-docus.
-->

<script setup lang="ts">
  import { useShortcuts } from "~/composables/useShortcuts";

  const config = useAppConfig();
  useShortcuts();
  const site = useSiteConfig();

  await provideNavigation();

  useHead({
    meta: [{ name: "viewport", content: "width=device-width, initial-scale=1" }],
    link: [{ rel: "icon", href: "/favicon.svg" }],
    htmlAttrs: {
      lang: "en",
      dir: "ltr",
    },
  });

  useSeoMeta({
    titleTemplate: config.seo.titleTemplate,
    ogSiteName: "Waypoints",
    twitterCard: "summary_large_image",
  });
</script>

<template>
  <UApp>
    <NuxtLoadingIndicator color="var(--ui-primary)" />

    <NuxtLayout>
      <Header v-if="$route.meta.header !== false" />

      <UMain class="flex flex-1 flex-col">
        <NuxtPage />
      </UMain>

      <LazyFooter v-if="$route.meta.footer !== false" hydrate-on-visible />

      <ClientOnly>
        <!-- <Search :navigation="root" /> -->
      </ClientOnly>
    </NuxtLayout>
  </UApp>
</template>
