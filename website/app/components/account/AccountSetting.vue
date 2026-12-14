<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-License-Identifier: AGPL-3.0-or-later
-->

<script lang="ts">
  export interface AccountSettingProps {
    title: string;
    description?: string;
  }
</script>

<script setup lang="ts">
  defineProps<AccountSettingProps>();
</script>

<template>
  <div class="grid grid-flow-col-dense grid-cols-[1fr_auto] grid-rows-2 gap-1">
    <p class="text-elevated font-bold">{{ title }}</p>
    <p class="text-muted font-medium">{{ description }}</p>
    <div class="row-span-full inline-flex items-center">
      <slot />
    </div>
  </div>
</template>
