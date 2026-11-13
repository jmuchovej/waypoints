<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-FileCopyrightText: 2020 NuxtLabs
  SPDX-License-Identifier: AGPL-3.0-or-later

  Portions derived from docus (https://github.com/nuxt-content/docus, 7efc5aa),
  Copyright (c) 2020 NuxtLabs, licensed MIT; see third-party/LICENSE-docus.
-->

<script setup lang="ts">
  import type { ContentTocLink } from "@nuxt/ui";

  import { useNavigation } from "#imports";

  defineProps<{
    links?: ContentTocLink[];
  }>();

  const { tree: sidebarNavigation, section: currentSection } = useNavigation("docs");

  const menuDrawerOpen = ref(false);
  const tocDrawerOpen = ref(false);
</script>

<template>
  <div
    class="bg-default/75 border-default sticky top-(--ui-header-height) z-10 -mx-4 flex justify-between border-b border-dashed p-2 backdrop-blur lg:hidden">
    <UDrawer
      v-model:open="menuDrawerOpen"
      direction="left"
      :title="currentSection?.title"
      :handle="false"
      inset
      side="left"
      :ui="{ content: 'w-full max-w-3/4' }">
      <UButton
        label="Menu"
        icon="i-lucide-text-align-start"
        color="neutral"
        variant="ghost"
        square
        aria-label="Menu" />

      <template #body>
        <UContentNavigation
          :navigation="sidebarNavigation"
          :highlight="true"
          variant="link"
          default-open
          trailing-icon="i-lucide-chevron-right"
          :ui="{ linkTrailingIcon: 'group-data-[state=open]:rotate-90' }" />
      </template>
    </UDrawer>

    <UDrawer
      v-model:open="tocDrawerOpen"
      direction="right"
      :handle="false"
      inset
      side="right"
      no-body-styles
      :ui="{ content: 'w-full max-w-3/4' }">
      <UButton
        label="On this page"
        trailing-icon="i-lucide-chevron-right"
        color="neutral"
        variant="link"
        square
        aria-label="On this page" />

      <template #body>
        <UContentToc
          v-if="links?.length"
          :highlight="true"
          highlight-variant="circuit"
          :links="links"
          :open="true"
          default-open
          :ui="{
            root: '!mx-0 !px-1 top-0 overflow-visible',
            container: '!pt-0 border-b-0',
            trailingIcon: 'hidden',
            bottom: 'flex flex-col',
          }">
        </UContentToc>
      </template>
    </UDrawer>
  </div>
</template>
