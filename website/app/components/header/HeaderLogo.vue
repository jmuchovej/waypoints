<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-FileCopyrightText: 2020 NuxtLabs
  SPDX-License-Identifier: AGPL-3.0-or-later

  Portions derived from docus (https://github.com/nuxt-content/docus, 7efc5aa),
  Copyright (c) 2020 NuxtLabs, licensed MIT; see third-party/LICENSE-docus.
-->

<script setup lang="ts">
  const logo = ref();
  const toast = useToast();
  const { copy } = useClipboard();

  const items = computed(() => [
    [
      {
        label: "Copy logo as SVG",
        icon: "i-lucide-copy",
        onSelect() {
          console.log(logo.value);
          copy(logo.value.$el.outerHTML);
          toast.add({
            title: "Copied the Waypoints logo as an SVG",
            description: "You can now paste it wherever you need it.",
            icon: "i-lucide-check",
            color: "success",
          });
        },
      },
    ],
    [
      {
        label: "Browse our design kit",
        icon: "i-lucide-palette",
        to: "/design-kit",
        target: "_blank",
      },
    ],
  ]);
</script>

<template>
  <NuxtLink to="/" aria-label="Waypoints">
    <UContextMenu :items="items">
      <UColorModeImage
        ref="logo"
        light="/logo/xs-light.svg"
        dark="/logo/xs-dark.svg"
        alt="The Waypoints Logo"
        class="h-8 w-auto shrink-0" />
    </UContextMenu>
  </NuxtLink>
</template>
