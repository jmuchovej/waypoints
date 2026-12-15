<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-License-Identifier: AGPL-3.0-or-later
-->

<script setup lang="ts">
  import type { NavigationMenuItem } from "@nuxt/ui";
  import { toRichText } from "@waypoints/domain";

  definePageMeta({ layout: "app" });

  const tabs: NavigationMenuItem[][] = [
    [
      {
        label: "Profile",
        icon: "i-lucide-user",
        to: "/settings/profile",
      },
      {
        label: "Members",
        icon: "i-lucide-users",
        to: "/settings/members",
      },
      {
        label: "Notifications",
        icon: "i-lucide-bell",
        to: "/settings/notifications",
      },
      {
        label: "Security",
        icon: "i-lucide-shield",
        to: "/settings/security",
      },
      {
        label: "Sync",
        icon: "i-lucide-radio-tower",
        to: "/settings/sync",
      },
      {
        label: "Licenses",
        icon: "i-lucide-scale",
        to: "/settings/app/licenses",
      },
    ],
    [
      {
        label: "Updates",
        icon: "i-lucide-refresh-cw",
        to: "/settings/app/updates",
      },
    ],
  ];

  useHead({
    title: "Settings",
  });

  const title = computed(() => toRichText("Settings"));
</script>

<template>
  <AppHeader :tabs="tabs" :title="title" />

  <div class="flex-1 overflow-auto">
    <div
      class="mx-auto flex w-full flex-col gap-4 px-4 py-12 sm:gap-6 lg:max-w-2xl lg:gap-12">
      <NuxtPage />
    </div>
  </div>
</template>
