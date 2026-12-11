<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-FileCopyrightText: 2020 NuxtLabs
  SPDX-License-Identifier: AGPL-3.0-or-later

  Portions derived from docus (https://github.com/nuxt-content/docus, 7efc5aa),
  Copyright (c) 2020 NuxtLabs, licensed MIT; see third-party/LICENSE-docus.
-->

<script setup lang="ts">
  const props = defineProps<{
    open: boolean;
  }>();

  const lineClass =
    "outline-none origin-center [transform-box:fill-box] transition-[translate,rotate,opacity] duration-400 ease-[cubic-bezier(0.34,1.36,0.64,1)]";
</script>

<template>
  <UButton
    size="sm"
    variant="ghost"
    color="neutral"
    class="-me-1.5"
    square
    :aria-label="props.open ? 'Close menu' : 'Open menu'">
    <svg
      xmlns="http://www.w3.org/2000/svg"
      class="size-5"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      stroke-width="2"
      stroke-linecap="round"
      stroke-linejoin="round">
      <line
        x1="4"
        y1="6"
        x2="20"
        y2="6"
        :class="[lineClass, props.open && 'translate-y-[6px] rotate-45']" />
      <line x1="4" y1="12" x2="20" y2="12" :class="[lineClass, props.open && 'opacity-0']" />
      <line
        x1="4"
        y1="18"
        x2="20"
        y2="18"
        :class="[lineClass, props.open && '-translate-y-[6px] -rotate-45']" />
    </svg>
  </UButton>
</template>
