<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-License-Identifier: AGPL-3.0-or-later
-->

<script setup lang="ts">
  import type { NavigationMenuItem } from "@nuxt/ui";
  import type { ThemeProps } from "@nuxt/ui/runtime/components/Theme.vue";

  const { user } = useUserSession();

  const theme: ThemeProps = {
    props: {},
    ui: {
      link: {
        base: "text-primary hover:underline",
      },
      pageCard: {
        root: "mx-auto w-full max-w-md",
      },
    },
  };
</script>

<template>
  <UTheme v-bind="theme">
    <UContainer>
      <UPage>
        <UPageBody>
          <UPageCard>
            <NuxtPage />
          </UPageCard>
        </UPageBody>
      </UPage>
    </UContainer>
  </UTheme>
</template>
