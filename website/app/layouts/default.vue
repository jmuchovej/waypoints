<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-FileCopyrightText: 2020 NuxtLabs
  SPDX-License-Identifier: AGPL-3.0-or-later

  Portions derived from docus (https://github.com/nuxt-content/docus, 7efc5aa),
  Copyright (c) 2020 NuxtLabs, licensed MIT; see third-party/LICENSE-docus.
-->

<script setup lang="ts">
  import type { ThemeProps } from "@nuxt/ui/runtime/components/Theme.vue";

  useHead({
    htmlAttrs: { lang: "en", dir: "ltr" },
  });

  const theme: ThemeProps = {
    ui: {
      header: {},
      container: {
        base: "lg:max-w-10xl",
      },
    },
  };
</script>

<template>
  <UTheme v-bind="theme">
    <slot />
  </UTheme>
</template>
