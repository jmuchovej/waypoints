<script setup lang="ts">
  import type { ContentNavigationItem, PageCollections } from "@nuxt/content";

  import { useShortcuts } from "./composables/useShortcuts";
  import { useSubNavigation } from "./composables/useSubNavigation";

  const appConfig = useAppConfig();
  const { seo } = appConfig;
  useShortcuts();
  const site = useSiteConfig();

  const nuxtApp = useNuxtApp();
  const collectionName = computed(() => "docs");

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
    () => `navigation_${collectionName.value}`,
    () => queryCollectionNavigation(collectionName.value as keyof PageCollections),
    {},
  );

  provide("navigation", navigation);

  const { subNavigationMode } = useSubNavigation(navigation);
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

<style>
  @media (min-width: 1024px) {
    .docus-sub-header {
      /* 64px base header + 48px sub-navigation bar */
      --ui-header-height: 112px;
    }
  }
</style>
