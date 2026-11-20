<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-License-Identifier: AGPL-3.0-or-later
-->

<script setup lang="ts">
  import { usePage, usePageSurround } from "~/composables/usePage";
  import type { SitePage } from "~/types";

  const route = useRoute();
  const { page } = await usePage("site", {
    type: route.path === "/" ? "website" : "article",
    ogImage: "Pages.takumi",
  });
  const { data: surround } = await usePageSurround("site");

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
