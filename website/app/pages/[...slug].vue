<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-License-Identifier: AGPL-3.0-or-later
-->

<script setup lang="ts">
  import type { ContentNavigationItem, Collections } from "@nuxt/content";
  import { findPageHeadline } from "@nuxt/content/utils";
  import { kebabCase } from "scule";

  import { usePage, useSitePageSurround } from "~/composables/usePage";
  import type { SitePage } from "~/types";

  const route = useRoute();
  const { page } = await usePage("site", { type: "article", ogImage: "Pages.takumi" });
  const { data: surround } = await usePageSurround("site");
  console.log("site", page);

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
