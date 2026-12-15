<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-License-Identifier: AGPL-3.0-or-later
-->
<script setup lang="ts">
  import { today, getLocalTimeZone } from "@internationalized/date";
  import { ref } from "vue";

  import { AppSidebar } from "#components";
  import { ipc, listen } from "#imports";

  const siderbarOpen = ref(true);
  provide("sidebar-open", siderbarOpen);

  const newLandmarkOpen = ref(false);
  provide("new-landmark-open", newLandmarkOpen);
  const date = shallowRef(today(getLocalTimeZone()));

  // Listen for File > New menu event from native menu (⌘N / Ctrl+N)
  let unlisten: (() => void) | undefined;
  onMounted(async () => {
    unlisten = await listen("app:mark:new", () => {
      newLandmarkOpen.value = true;
    });
  });
  onUnmounted(() => unlisten?.());
</script>

<template>
  <div class="flex h-dvh flex-row">
    <AppSidebar />

    <NewLandmarkPalette v-model:open="newLandmarkOpen" />

    <div class="page-content">
      <slot />
    </div>
  </div>
</template>
