<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-License-Identifier: AGPL-3.0-or-later
-->
<script lang="ts">
  import type { BadgeProps, ButtonProps, PageCardPropsm, ThemeDefaults } from "@nuxt/ui";

  import { type RoadmapItem } from "#shared/types";

  type RoadmapSection = {
    label: string;
    items: RoadmapItem[];
    grid?: string;
    colors: Partial<RoadmapItem["status"], PageCardProps["spotlightColor"]>;
    badges?: boolean;
  };
</script>

<script setup lang="ts">
  import type { BadgeProps, ButtonProps, PageCardProps } from "@nuxt/ui";
  import type { ThemeProps } from "@nuxt/ui/runtime/components/Theme.vue";
  import { createReusableTemplate } from "@vueuse/core";
  import { titleCase } from "scule";
  import { cn } from "tailwind-variants";

  // `inheritAttrs: false` keeps these bindings from also landing on the root <div> as attributes.
  const [DefineRoadmapSection, ReuseRoadmapSection] = createReusableTemplate<RoadmapSection>({
    inheritAttrs: false,
  });

  const { data: roadmap } = await useAsyncData("roadmap", () => queryCollection("roadmap").first());

  const grouped = computed(() => {
    const empty = {
      done: [],
      "in-progress": [],
      next: [],
      later: [],
    } as Record<RoadmapItem["status"], RoadmapItem[]>;
    if (!roadmap.value?.items) return empty;

    const groups = { ...empty };

    for (const item of roadmap.value.items) {
      groups[item.status as keyof typeof groups]?.push(item);
    }

    return groups;
  });

  const appConfig = useAppConfig();

  const sections = computed(() => ({
    current: {
      label: "What we're currently working on",
      items: [...grouped.value["in-progress"], ...grouped.value.done],
      badges: true,
      colors: {
        done: "brand-ne",
        "in-progress": "brand-se",
      },
    },
    next: {
      label: "What we're working on next",
      items: grouped.value.next,
      colors: { next: "brand-nw" },
    },
    later: {
      label: "Longer term",
      items: grouped.value.later,
      grid: "sm:grid-cols-2 lg:grid-cols-3",
      colors: { later: "brand-sw" },
    },
  }));

  const channels: ButtonProps[] = [
    {
      label: "Contribute to Waypoints",
      to: `https://github.com/${appConfig.repository}`,
      trailingIcon: "i-lucide-arrow-right",
      color: "info",
    },
    {
      label: "Open Issues",
      to: `https://github.com/${appConfig.repository}/issues`,
      icon: "i-simple-icons-github",
      color: "neutral",
      variant: "subtle",
    },
  ];

  const theme: ThemeProps = {
    props: {
      pageCard: {
        spotlight: true,
      },
      badge: {
        variant: "soft",
      },
      button: {
        size: "md",
        type: "button",
        target: "_blank",
      },
    },
    ui: {
      pageHero: {
        container: cn(
          "relative border-default md:border-x border-solid",
          "relative py-10 sm:py-16 lg:py-24",
        ),
      },
      pageSection: {
        container: cn(
          "border-default md:border-x border-solid",
          "gap-0 sm:gap-0",
          "py-8 sm:py-12 lg:py-16",
        ),
        wrapper: "max-w-5xl",
      },
      pageCard: {
        body: "w-full",
        title: "flex items-start gap-2",
      },
      badge: {
        base: "shrink-0",
      },
      prose: {
        h4: { base: "my-0" },
        p: { base: "my-0 text-muted" },
      },
    },
  };
</script>

<template>
  <UTheme :ui="theme.ui" :props="theme.props">
    <UPage>
      <UPageHero
        title="Roadmap"
        description="Keep up with what the Waypoints team is building next."
        :links="channels">
        <template #top>
          <div
            class="bg-primary absolute left-1/2 z-[-1] size-60 -translate-x-1/2 -translate-y-80 transform rounded-full blur-[300px] sm:size-80" />
        </template>

        <BackgroundStarfield class="absolute inset-x-5 -z-10 sm:inset-x-7 lg:inset-x-9" />
      </UPageHero>

      <DefineRoadmapSection v-slot="{ label, items, grid, colors, badges }">
        <div class="flex flex-col gap-4">
          <div class="flex items-center justify-between">
            <ProseH4> {{ label }} </ProseH4>
            <ProseP>{{ items.length }}</ProseP>
          </div>
          <div :class="cn('grid gap-3', grid)">
            <UPageCard
              v-for="item in items"
              :key="item.title"
              :description="item.description"
              :spotlight-color="colors[item.status]">
              <template #title>
                <span class="flex-1">{{ item.title }}</span>
                <UBadge
                  v-if="badges"
                  :label="titleCase(item.status)"
                  :color="colors[item.status]" />
              </template>
            </UPageCard>
          </div>
        </div>
      </DefineRoadmapSection>

      <USeparator />

      <UPageSection>
        <div class="grid gap-8 lg:grid-cols-2">
          <ReuseRoadmapSection v-bind="sections.current" />
          <ReuseRoadmapSection v-bind="sections.next" />
        </div>
      </UPageSection>

      <USeparator />

      <UPageSection v-if="sections.later.items.length">
        <ReuseRoadmapSection v-bind="sections.later" />
      </UPageSection>
    </UPage>
  </UTheme>
</template>
