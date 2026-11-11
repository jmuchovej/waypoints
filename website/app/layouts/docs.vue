<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-License-Identifier: AGPL-3.0-or-later
-->

<script setup lang="ts">
  import type { Theme } from "@nuxt/ui";

  import { useSubNavigation, useRoute } from "#imports";
  const route = useRoute();

  const { sidebarNavigation, sections, subNavigationMode } = useSubNavigation();

  // Remount instead of hydrating markup rendered for a previous route
  const asideKey = ref(route.path);
  const isAsideHydrated = ref(false);
  watch(
    () => route.path,
    (path) => {
      if (!isAsideHydrated.value) {
        asideKey.value = path;
      }
    },
  );

  const contentNavVariants = useUIConfig("contentNavigation");

  const theme: Theme = {
    pageHeader: {
      wrapper: "flex-row items-center flex-wrap justify-between",
    },
  };
</script>

<template>
  <UTheme :theme="theme">
    <UContainer>
      <UPage>
        <template #left>
          <UPageAside>
            <div v-if="subNavigationMode === 'aside'" class="mb-2">
              <UPageAnchors :links="sections" />
              <USeparator type="dashed" class="my-4" />
            </div>
            <LazyUContentNavigation
              :collapsible="false"
              :key="asideKey"
              hydrate-on-media-query="(min-width: 64rem)"
              @hydrated="isAsideHydrated = true"
              :highlight="contentNavVariants.highlight ?? true"
              :highlight-color="contentNavVariants.highlightColor"
              :variant="contentNavVariants.variant ?? 'link'"
              :color="contentNavVariants.color"
              :navigation="sidebarNavigation" />
          </UPageAside>
        </template>
        <slot />
      </UPage>
    </UContainer>
  </UTheme>
</template>
