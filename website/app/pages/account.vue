<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-License-Identifier: AGPL-3.0-or-later
-->

<script setup lang="ts">
  import type { NavigationMenuItem } from "@nuxt/ui";

  const { user } = useUserSession();

  const menu: ComputedRef<NavigationMenuItem[]> = computed(() => [
    { label: "Account", type: "label" },
    {
      label: user.value?.name,
      avatar: {
        src: user.value?.image,
        loading: "lazy",
      },
      to: "/account/",
      exact: true,
    },
    { label: "Preferences", icon: "i-lucide-cog", to: "/account/preferences" },
    { label: "Security", icon: "i-lucide-shield-check", to: "/account/security" },
    { label: "Billing", type: "label" },
    { label: "Current plan", icon: "i-lucide-credit-card", to: "/account/billing" },
    { label: "Explore plans", icon: "i-lucide-tags", to: "/account/plans" },
  ]);
</script>

<template>
  <UTheme>
    <UContainer>
      <UPage>
        <template #left>
          <UPageAside>
            <UNavigationMenu :items="menu" orientation="vertical" />
          </UPageAside>
        </template>

        <UPageBody>
          <NuxtPage />
        </UPageBody>
      </UPage>
    </UContainer>
  </UTheme>
</template>
