<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-License-Identifier: AGPL-3.0-or-later
-->

<script setup lang="ts">
  import type { ContentNavigationItem, Collections } from "@nuxt/content";
  import { findPageHeadline } from "@nuxt/content/utils";
  import { kebabCase } from "scule";

  import type { Page } from "#imports";

  definePageMeta({
    layout: "pages",
  });

  const route = useRoute();
  const appConfig = useAppConfig();
  const navigation = inject<Ref<ContentNavigationItem[]>>("navigation");

  const collectionName = "pages";

  const [{ data: page }, { data: surround }] = await Promise.all([
    useAsyncData(
      kebabCase(route.path),
      () => queryCollection(collectionName).path(route.path).first() as Promise<Page>,
    ),
    useAsyncData(`${kebabCase(route.path)}-surround`, () => {
      return queryCollectionItemSurroundings(collectionName, route.path, {
        fields: ["description"],
      });
    }),
  ]);

  if (!page.value) {
    throw createError({
      statusCode: 404,
      statusMessage: "Page not found",
      fatal: true,
    });
  }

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

  defineOgImage("Pages", {
    headline: headline.value,
    title: formatOgTitle(title),
    description: formatOgDescription(title, description),
  });

  const theme = {
    props: {},
    ui: {
      pageHero: {
        container: "border-default md:border-x",
      },
      pageSection: {
        container: "border-default md:border-x",
      },
    },
  };
</script>

<template>
  <UTheme :ui="theme.ui" :props="theme.props">
    <UPage v-if="page" :key="`page`">
      <ContentRenderer v-if="page" :value="page" />
    </UPage>
  </UTheme>
</template>
