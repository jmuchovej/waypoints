<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-FileCopyrightText: 2020 NuxtLabs
  SPDX-License-Identifier: AGPL-3.0-or-later

  Portions derived from docus (https://github.com/nuxt-content/docus, 7efc5aa),
  Copyright (c) 2020 NuxtLabs, licensed MIT; see third-party/LICENSE-docus.
-->

<script setup lang="ts">
  import type { NuxtError } from "#app";
  import { queryCollectionNavigation } from "#imports";

  const props = defineProps<{
    error: NuxtError;
  }>();

  useHead({});

  const error = computed(() => {
    return {
      ...props.error,
      statusText: "Page not found",
      message: "Uh-oh! We can't find this page...",
    };
  });

  useSeoMeta({
    title: () => "Page not found",
    description: () => "Uh-oh! We can't find this page...",
  });

  await provideNavigation();
</script>

<template>
  <UApp>
    <div class="flex min-h-svh flex-col">
      <Header />

      <UError :error="error" class="min-h-auto flex-1" />

      <LazyFooter hydrate-on-visible />
    </div>

    <ClientOnly>
      <!-- <Search :navigation="root" /> -->
    </ClientOnly>
  </UApp>
</template>
