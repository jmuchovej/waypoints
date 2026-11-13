<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-License-Identifier: AGPL-3.0-or-later
-->

<script setup lang="ts">
  import { findPageHeadline } from "@nuxt/content/utils";
  import type { ThemeProps } from "@nuxt/ui/runtime/components/Theme.vue";

  import { useDocsHeaderLinks } from "~/composables/useDocsHeaderLinks";
  import { useDocsPage } from "~/composables/usePage";

  const route = useRoute();

  const { page, headline } = await usePage("docs", { type: "article", ogImage: "Docs.takumi" });

  const appConfig = useAppConfig();
  const { tree: navigation, surround } = useNavigation("docs");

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

  const repoUrl = `https://github.com/${appConfig.repository}`;
  const editLink = computed(
    () => `${repoUrl}/edit/main/website/content/${page.value?.stem}.${page.value?.extension}`,
  );

  const theme: ThemeProps = {
    props: {
      dropdownMenu: {
        size: "sm",
        content: { align: "end", side: "bottom", sideOffset: 8 },
      },
    },
    ui: {
      container: {
        base: "max-w-8xl",
      },
      pageHeader: {
        wrapper: "flex-row items-center flex-wrap justify-between",
      },
    },
  };
</script>

<template>
  <UTheme v-bind="theme">
    <UContainer>
      <UPage>
        <template #left>
          <UPageAside>
            <LazyUContentNavigation
              :key="asideKey"
              hydrate-on-media-query="(min-width: 64rem)"
              @hydrated="isAsideHydrated = true"
              highlight
              collapsible
              variant="pill"
              :navigation="navigation" />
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

              <UDropdownMenu :items="headerMenu">
                <UButton
                  icon="i-lucide-chevron-down"
                  color="neutral"
                  variant="soft"
                  class="border-muted border-l" />
              </UDropdownMenu>
            </UFieldGroup>
          </template>
        </UPageHeader>
        <UPageBody>
          <ContentRenderer v-if="page" :value="page" />

          <USeparator>
            <div class="text-muted flex items-center gap-2 text-sm">
              <UTheme
                :ui="{ button: { leadingIcon: 'size-4' } }"
                :props="{ button: { variant: 'link', color: 'neutral', target: '_blank' } }">
                <UButton label="Edit this page" :to="editLink" icon="i-lucide-pen" />
                <span>or</span>
                <UButton
                  label="Report an issue"
                  :to="`${repoUrl}/issues/new/choose`"
                  icon="i-lucide-alert-circle" />
              </UTheme>
            </div>
          </USeparator>

          <UContentSurround :surround="surround" />
        </UPageBody>

        <template #right>
          <UContentToc
            v-if="tocLinks.length"
            title="On this page"
            highlight
            highlight-variant="circuit"
            :links="tocLinks" />
        </template>
      </UPage>
    </UContainer>
  </UTheme>
</template>
