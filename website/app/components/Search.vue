<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-FileCopyrightText: 2020 NuxtLabs
  SPDX-License-Identifier: AGPL-3.0-or-later

  Portions derived from docus (https://github.com/nuxt-content/docus, 7efc5aa),
  Copyright (c) 2020 NuxtLabs, licensed MIT; see third-party/LICENSE-docus.
-->

<script setup lang="ts">
  import type { ContentNavigationItem } from "@nuxt/content";

  const props = defineProps<{
    navigation?: ContentNavigationItem[];
  }>();

  const { forced: forcedColorMode } = useColorMode();

  const { data: files } = { data: ref(null) };

  const {
    search,
    status: searchStatus,
    init,
  } = useSearchCollection("docs", { immediate: false, ignoredTags: ["style"] });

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
