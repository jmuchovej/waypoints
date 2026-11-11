<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-License-Identifier: AGPL-3.0-or-later
-->

<script setup lang="ts">
  import type { ContentNavigationItem, PageCollections } from "@nuxt/content";

  const props = defineProps<{
    navigation?: ContentNavigationItem[];
  }>();

  const { forced: forcedColorMode } = useColorMode();

  const collectionName = computed(() => "docs");

  const { data: files } = { data: ref(null) };

  const {
    search,
    status: searchStatus,
    init,
  } = useSearchCollection(collectionName, { immediate: false, ignoredTags: ["style"] });

  const { open } = useContentSearch();
  watch(open, (value) => {
    if (value && searchStatus.value === "idle") {
      init();
    }
  });

  const links = computed(() =>
    props.navigation
      ?.filter((item) => item.children?.length)
      .map((item) => ({
        label: item.title,
        icon: item.icon,
        to: item.children![0]!.path,
      })),
  );
</script>

<template>
  <LazyUContentSearch
    :files="files"
    :search="search"
    :search-status="searchStatus"
    :links="links"
    :navigation="navigation"
    :color-mode="!forcedColorMode" />
</template>
