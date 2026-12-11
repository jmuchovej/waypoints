<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-License-Identifier: AGPL-3.0-or-later
-->

<script setup lang="ts">
  import type { SelectItem } from "@nuxt/ui";

  const { user } = useUserSession();

  const themeItems = ref([
    { label: "Follow system", value: "system", icon: "i-lucide-sun-moon" },
    { label: "Light mode", value: "light", icon: "i-lucide-sun" },
    { label: "Dark mode", value: "dark", icon: "i-lucide-moon" },
  ] satisfies SelectItem[]);

  const colorMode = useColorMode();

  const theme = ref(colorMode.preference);
  const themeIcon = computed(
    () => themeItems.value.find((item) => item.value === theme.value)?.icon,
  );

  const enterForNewline = ref(false);
</script>

<template>
  <UPageHeader title="Preferences" description="Choose how you want Waypoints to look and behave" />

  <ProseH2>Appearance</ProseH2>
  <USeparator />

  <AccountSetting title="Theme" description="Use light- or dark-mode on this device.">
    <USelect
      v-model="theme"
      :items="themeItems"
      :icon="themeIcon"
      :content="{ position: 'item-aligned' }" />
  </AccountSetting>

  <ProseH2>Input options</ProseH2>
  <USeparator />

  <AccountSetting
    title="Use enter to add a newline"
    description="This applies to chat, comments, and other input fields. You'll need to press">
    <USwitch v-model="enterForNewline" />
  </AccountSetting>
</template>
