<script setup lang="ts">
  import { useHead, useRoute } from "#imports";
  import { setNativeTitle } from "~/utils/window";

  const route = useRoute();

  useHead({
    titleTemplate: (title) => title ?? "Waypoints",
    htmlAttrs: {
      lang: "en",
      dir: "ltr",
    },
    meta: [
      { charset: "utf-8" },
      { name: "format-detection", content: "no" },
      {
        name: "viewport",
        content: [
          "width=device-width",
          "initial-scale=1",
          "maximum-scale=1",
          "viewport-fit=cover",
        ].join(", "),
      },
    ],
  });

  watch(
    () => route.fullPath,
    async () => {
      await nextTick(); // let useHead flush the new document.title first
      await setNativeTitle(document.title || "Waypoints");
    },
    { immediate: true },
  );
</script>

<template>
  <Html class="app-wrapper overflow-x-hidden">
    <Body class="font-sans antialiased">
      <UApp>
        <NuxtLayout>
          <NuxtPage />
        </NuxtLayout>
      </UApp>
    </Body>
  </Html>
</template>

<style>
  @reference "~/assets/css/main.css";

  .app-wrapper {
    @apply flex h-dvh flex-col overflow-hidden;
    @apply pt-[env(safe-area-inset-top)] pb-[env(safe-area-inset-bottom)];
  }
</style>
