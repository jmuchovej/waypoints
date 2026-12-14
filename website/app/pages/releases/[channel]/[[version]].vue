<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-License-Identifier: AGPL-3.0-or-later
-->

<script setup lang="ts">
  import type { ThemeProps } from "@nuxt/ui/runtime/components/Theme.vue";
  import { Shader, FractalNoise, Pixelate, SolidColor, Group, BlueNoise } from "shaders/vue";
  import { cn } from "tailwind-variants";

  import { type Channel, isChannel } from "#shared/utils/releases";
  import { useChannels } from "@/composables/useChannels";
  import { formatOgTitle, formatOgDescription } from "@/composables/usePage";

  const route = useRoute();
  const router = useRouter();
  const channel = computed(() => route.params.channel as Channel);
  const version = computed(() => route.params.version as string | undefined);

  if (!isChannel(channel.value)) {
    throw createError({
      status: 404,
      message: `Could not find a channel called ${channel.value}`,
      fatal: true,
    });
  }

  const channels = useChannels("releases");
  const releases = await useReleases(channel);

  const filtered = computed(() => {
    if (!releases.all) return [];
    if (version.value) {
      return releases.all.filter((r) => r.tag === version.value);
    }
    return releases.all;
  });

  const active = computed({
    get() {
      return toValue(channel);
    },
    set(channel: string) {
      router.push({ path: `/releases/${channel}` });
    },
  });

  if (version.value && !filtered.value.length) {
    throw createError({ statusCode: 404, statusMessage: "Release not found" });
  }

  const theme: ThemeProps = {
    props: {},
    ui: {
      contentToc: {
        root: "w-full",
      },
      container: {
        base: cn("flex-1 flex flex-col", "md:border-x border-default"),
      },
      page: {
        root: "p-4 lg:p-12 flex flex-col flex-1 min-h-full",
        left: "lg:col-span-3",
        center: "lg:col-span-7",
      },
      pageHero: {
        root: "md:border-b border-default",
        container: cn("relative py-3 sm:py-6 lg:py-12"),
      },
      changelogVersion: {
        root: "flex items-start",
        container: "w-full max-w-xl",
        header: "border-b border-default pb-4",
        title: "text-3xl",
        date: "text-xs/9 text-highlighted font-mono",
        indicator: "sticky top-0 pt-16 -mt-16 sm:pt-24 sm:-mt-24 lg:pt-32 lg:-mt-32",
      },
    },
  };

  const title = computed(() => `Waypoints’ Releases`);
  useHead({
    title: `Waypoints’ Releases`,
    titleTemplate: "%s",
  });
  defineOgImage("Pages", {
    title: formatOgTitle(title.value),
    description: formatOgDescription(title.value, `Download ${title.value}.`),
  });
</script>

<template>
  <UTheme v-bind="theme">
    <UPageHero title="Releases" description="Keep up with the latest release of Waypoints">
      <!-- <Shader class="absolute inset-0 -z-10">
        <FractalNoise
          id="band"
          colorA="#07050f"
          colorB="#8b3dff"
          :octaves="3"
          :angle="-35"
          :speed="0.05" />
        <SolidColor color="#07050f" />
        <Pixelate
          :scale="100"
          :roundness="0.15"
          :gap="{
            type: 'map',
            source: 'band',
            channel: 'luminance',
            inputMin: 0,
            inputMax: 1,
            outputMin: 0.85,
            outputMax: 0.25,
          }">
          <Group>
            <FractalNoise
              colorA="#07050f"
              colorB="#8b3dff"
              :octaves="3"
              :angle="-35"
              :speed="0.05" />
            <BlueNoise :grain="13" blend-mode="multiply" colorA="#ffffff" colorB="#25104a" />
          </Group>
        </Pixelate>
      </Shader> -->
    </UPageHero>

    <UContainer>
      <UPage>
        <template #left>
          <UPageAside>
            <template #top>
              <UTabs
                v-model="active"
                :content="false"
                :items="channels.menu.value"
                orientation="horizontal" />
            </template>

            <UNavigationMenu :items="releases.versions" orientation="vertical" />
          </UPageAside>
        </template>

        <UPageBody>
          <UChangelogVersions :indicator="false" v-if="filtered.length">
            <UChangelogVersion
              v-for="release in filtered"
              :key="release.tag"
              :title="release.title"
              :date="release.date ?? undefined"
              :to="version ? undefined : `/releases/${channel}/${release.tag}`"
              :indicator="false">
              <template #body>
                <MDC v-if="release.markdown" :value="release.markdown" />
                <p v-else class="text-muted italic">Release notes are unavailable.</p>
              </template>
            </UChangelogVersion>
          </UChangelogVersions>
        </UPageBody>

        <template #right> </template>
      </UPage>
    </UContainer>
  </UTheme>
</template>
