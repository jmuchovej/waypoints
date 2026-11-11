<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-License-Identifier: AGPL-3.0-or-later
-->

<script lang="ts" setup>
  const { title, description, colorMode } = defineProps<{
    title?: string;
    description?: string;
    colorMode: "light" | "dark";
  }>();

  const appConfig = useAppConfig();
  const { name: siteName } = useSiteConfig();
  const primaryColor = appConfig.ui?.colors?.primary ?? "emerald";
  const logoPath = appConfig.header?.logo?.dark || appConfig.header?.logo?.light;

  const logoSvg = await fetchLogoSvg(logoPath);

  async function fetchLogoSvg(path?: string): Promise<string> {
    if (!path) return "";
    try {
      const { url: siteUrl } = useSiteConfig();
      const url = path.startsWith("http") ? path : `${siteUrl}${path}`;
      const svg = await $fetch<string>(url, { responseType: "text" });
      return svg
        .replace(/^<\?xml[^>]+>\n/, "")
        .replace(/width="\d+px"/, "")
        .replace(/height="\d+px"/, "");
    } catch {
      return "";
    }
  }
</script>

<template>
  <div
    id="root"
    class="bg-muted grid h-full w-full grid-cols-12 grid-rows-12 gap-4 px-20 py-15 font-sans"
    :data-theme="colorMode">
    <div
      class="bg-elevated justify-content-center col-span-2 col-start-11 row-span-4 row-start-1 flex flex-1 items-center">
      <div class="h-full w-full" v-html="logoSvg" />
    </div>

    <div v-if="title" class="bg-elevated col-span-10 row-span-2 flex items-center">
      <h1 class="text-default m-0 text-start text-4xl leading-snug font-bold wrap-break-word">
        {{ title?.slice(0, 60) }}
      </h1>
    </div>

    <div v-if="description" class="bg-elevated col-span-full row-span-2 flex items-center">
      <p class="m-0 text-center text-2xl leading-[1.4] wrap-break-word text-neutral-400">
        {{ description?.slice(0, 200) }}
      </p>
    </div>
  </div>
</template>

<style>
  #root {
    font-family: "Albert Sans", sans-serif;
  }
</style>
