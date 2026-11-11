<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-License-Identifier: AGPL-3.0-or-later
-->

<script setup lang="ts">
  import type { ContentNavigationItem } from "@nuxt/content";
  import { findPageHeadline } from "@nuxt/content/utils";

  import { useDocsPage, useDocsPageSurround } from "~/composables/usePage";

  definePageMeta({
    layout: "docs",
  });

  const [{ data: page }, { data: surround }] = await Promise.all([
    useDocsPage(),
    useDocsPageSurround(),
  ]);
  if (!page.value) {
    throw createError({
      statusCode: 404,
      statusMessage: "Page not found",
      fatal: true,
    });
  }

  const appConfig = useAppConfig();
  const navigation = inject<Ref<ContentNavigationItem[]>>("navigation");

  const title = page.value.seo?.title || page.value.title;
  const description = page.value.seo?.description || page.value.description;

  const headline = ref(findPageHeadline(navigation?.value, page.value?.path));
  const breadcrumbs = computed(() =>
    findPageBreadcrumbs(navigation?.value, page.value?.path || ""),
  );

  useSeo({
    title,
    description,
    type: "article",
    modifiedAt: (page.value as unknown as Record<string, unknown>).modifiedAt as string | undefined,
    breadcrumbs,
  });
  watch(
    () => navigation?.value,
    () => {
      headline.value = findPageHeadline(navigation?.value, page.value?.path) || headline.value;
    },
  );

  defineOgImage("Docs", {
    headline: headline.value,
    title: title?.slice(0, 60),
    description: formatOgDescription(title, description),
  });

  const repoUrl = `https://github.com/${appConfig.repository}`;
  const editLink = computed(
    () => `${repoUrl}/edit/main/website/content/${page.value?.stem}.${page.value?.extension}`,
  );
</script>

<template>
  <UPageBody>
    <ContentRenderer v-if="page" :value="page" />

    <USeparator>
      <div class="text-muted flex items-center gap-2 text-sm">
        <UButton
          variant="link"
          color="neutral"
          :to="editLink"
          target="_blank"
          icon="i-lucide-pen"
          :ui="{ leadingIcon: 'size-4' }">
          Edit this page
        </UButton>
        <span>or</span>
        <UButton
          variant="link"
          color="neutral"
          :to="`${repoUrl}/issues/new/choose`"
          target="_blank"
          icon="i-lucide-alert-circle"
          :ui="{ leadingIcon: 'size-4' }">
          Report an issue
        </UButton>
      </div>
    </USeparator>

    <UContentSurround :surround="surround" />
  </UPageBody>
</template>
