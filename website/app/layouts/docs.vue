<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-FileCopyrightText: 2020 NuxtLabs
  SPDX-License-Identifier: AGPL-3.0-or-later

  Portions derived from docus (https://github.com/nuxt-content/docus, 7efc5aa),
  Copyright (c) 2020 NuxtLabs, licensed MIT; see third-party/LICENSE-docus.
-->

<script setup lang="ts">
  import type { ContentNavigationItem } from "@nuxt/content";
  import { findPageHeadline } from "@nuxt/content/utils";
  import type { ThemeUI } from "@nuxt/ui";

  import { useDocsHeaderLinks } from "~/composables/useDocsHeaderLinks";
  import { useDocsPage } from "~/composables/usePage";

  const route = useRoute();
  const { sidebarNavigation } = useSubNavigation();

  // The page fetches under the same key, so this is the same request.
  const { data: page } = await useDocsPage();
  const navigation = inject<Ref<ContentNavigationItem[]>>("navigation");

  const headline = computed(() => findPageHeadline(navigation?.value, page.value?.path));
  const tocLinks = computed(() => page.value?.body?.toc?.links ?? []);
  const { items: headerMenu, copy, copied } = useDocsHeaderLinks();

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

  const theme: ThemeUI = {
    pageHeader: {
      wrapper: "flex-row items-center flex-wrap justify-between",
    },
  };
</script>

<template>
  <UTheme :ui="theme">
    <UContainer>
      <UPage>
        <template #left>
          <UPageAside>
            <LazyUContentNavigation
              :collapsible="false"
              :key="asideKey"
              hydrate-on-media-query="(min-width: 64rem)"
              @hydrated="isAsideHydrated = true"
              :highlight="true"
              variant="link"
              :navigation="sidebarNavigation" />
          </UPageAside>
        </template>

        <UPageHeader
          v-if="page"
          :title="page.title"
          :description="page.description"
          :headline="headline">
          <template #links>
            <UButton v-for="(link, index) in page.links" :key="index" size="sm" v-bind="link" />

            <UFieldGroup size="sm">
              <UButton
                label="Copy page"
                :icon="copied ? 'i-lucide-check' : 'i-lucide-copy'"
                color="neutral"
                variant="soft"
                :ui="{
                  leadingIcon: 'text-neutral size-3.5',
                }"
                @click="copy" />

              <UDropdownMenu
                size="sm"
                :items="headerMenu"
                :content="{
                  align: 'end',
                  side: 'bottom',
                  sideOffset: 8,
                }">
                <UButton
                  icon="i-lucide-chevron-down"
                  color="neutral"
                  variant="soft"
                  class="border-muted border-l" />
              </UDropdownMenu>
            </UFieldGroup>
          </template>
        </UPageHeader>

        <slot />

        <template #right>
          <UContentToc
            v-if="tocLinks.length"
            :highlight="true"
            highlight-variant="circuit"
            title="On this page"
            :links="tocLinks" />

          <DocsMobileNavbar :links="tocLinks" />
        </template>
      </UPage>
    </UContainer>
  </UTheme>
</template>
