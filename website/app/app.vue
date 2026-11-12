<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-FileCopyrightText: 2020 NuxtLabs
  SPDX-License-Identifier: AGPL-3.0-or-later

  Portions derived from docus (https://github.com/nuxt-content/docus, 7efc5aa),
  Copyright (c) 2020 NuxtLabs, licensed MIT; see third-party/LICENSE-docus.
-->

<script setup lang="ts">
  import { useShortcuts } from "./composables/useShortcuts";
  import { transformNavigation } from "./utils/navigation";

  const appConfig = useAppConfig();
  const { seo } = appConfig;
  useShortcuts();
  const site = useSiteConfig();

  useHead({
    meta: [{ name: "viewport", content: "width=device-width, initial-scale=1" }],
    link: [{ rel: "icon", href: "/favicon.svg" }],
    htmlAttrs: {},
  });

  useSeoMeta({
    titleTemplate: seo.titleTemplate,
    title: seo.title,
    description: seo.description,
    ogSiteName: site.name,
    twitterCard: "summary_large_image",
  });

  const { data: navigation } = await useAsyncData(
    "navigation_docs",
    () => queryCollectionNavigation("docs"),
    { transform: transformNavigation },
  );

  provide("navigation", navigation);
</script>

<template>
  <UApp>
    <NuxtLoadingIndicator color="var(--ui-primary)" />

    <AppHeader v-if="$route.meta.header !== false" />

    <UMain class="flex flex-1 flex-col">
      <NuxtLayout>
        <NuxtPage />
      </NuxtLayout>
    </UMain>

    <LazyAppFooter v-if="$route.meta.footer !== false" hydrate-on-visible />

    <ClientOnly>
      <AppSearch :navigation="navigation" />
    </ClientOnly>
  </UApp>
</template>
