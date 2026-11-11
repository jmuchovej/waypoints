<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-FileCopyrightText: 2020 NuxtLabs
  SPDX-License-Identifier: AGPL-3.0-or-later

  Portions derived from docus (https://github.com/nuxt-content/docus, 7efc5aa),
  Copyright (c) 2020 NuxtLabs, licensed MIT; see third-party/LICENSE-docus.
-->

<script setup lang="ts">
  import { useColorMode } from "#imports";

  const appConfig = useAppConfig();
  const { forced: forcedColorMode } = useColorMode();

  interface FooterLink {
    icon: string;
    to: string;
    target: "_blank";
    "aria-label": string;
  }

  const links = computed<FooterLink[]>(() =>
    Object.entries(appConfig.socials || {})
      .filter(([key, url]) => typeof url === "string" && url.length > 0)
      .map(([key, url]) => ({
        icon: `i-simple-icons-${key}`,
        to: url,
        target: "_blank" as const,
        "aria-label": `${key} social link`,
      })),
  );

  const theme = {
    props: {
      button: {
        color: "neutral" as const,
        variant: "ghost" as const,
        size: "sm" as const,
      },
    },
    ui: {
      footer: {
        root: "border-t border-solid border-default",
      },
    },
  };
</script>

<template>
  <UTheme :props="theme.props" :ui="theme.ui">
    <UFooter>
      <template #left>
        <div class="text-muted text-sm">Copyright © {{ new Date().getFullYear() }}</div>
      </template>

      <template #right>
        <template v-if="links.length">
          <UButton v-for="(link, index) of links" :key="index" v-bind="link" />
        </template>
        <UColorModeButton v-if="!forcedColorMode" />
      </template>
    </UFooter>
  </UTheme>
</template>
