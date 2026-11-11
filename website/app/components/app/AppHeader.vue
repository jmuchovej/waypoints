<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-License-Identifier: AGPL-3.0-or-later
-->

<script setup lang="ts">
  import type { ContentNavigationItem } from "@nuxt/content";

  import { useColorMode, useSubNavigation, useUIConfig, useLogoAssets } from "#imports";
  import { resourceLinks, resourceGroups } from "~/data/navigation";

  const appConfig = useAppConfig();
  const site = useSiteConfig();
  const { header } = appConfig;
  const { forced: forcedColorMode } = useColorMode();

  const { sections, subNavigationMode } = useSubNavigation();
  const navigation = inject<Ref<ContentNavigationItem[]>>("navigation");

  const drawerOpen = ref(false);

  const navMenuVariants = useUIConfig("navigationMenu");
  const contentNavVariants = useUIConfig("contentNavigation");
  const ariaLabel = appConfig.header?.title || site.name;
  const { hasLogo, headerLightUrl, headerDarkUrl, contextMenuItems } = useLogoAssets();

  const menu: NavigationMenuItem[] = [
    {
      label: "Resources",
      value: "resources",
      slot: "resources" as const,
      children: [{ label: "_placeholder" }],
    },
    {
      label: "Docs",
      to: "/docs/",
    },
  ];

  const { data: session } = await useSession();
  const { signOut } = useAuth();
  const user = computed(() => session.value?.user);
  const loggedIn = computed(() => Boolean(session.value));

  const accountMenu: DropdownMenuItem[][] = [
    [
      {
        label: "Account",
        icon: "i-lucide-user",
        to: "/account",
      },
    ],
    [
      {
        label: "Sign out",
        icon: "i-lucide-log-out",
        color: "error",
        kbds: ["shift", "meta", "q"],
        onSelect() {
          signOut();
        },
      },
    ],
  ];

  defineShortcuts({
    d: () => navigateTo("/download"),
  });

  useHead({
    link: [{ rel: "icon", type: "image/svg+xml", href: header.logo.favicon }],
  });
</script>

<template>
  <UHeader
    :ui="{
      left: 'lg:flex-none',
      right: 'lg:flex-none',
      center: 'flex-1',
    }"
    :class="{ 'flex flex-col': subNavigationMode === 'header' }">
    <template #left>
      <NuxtLink to="/" :aria-label="ariaLabel">
        <UContextMenu v-if="hasLogo" :items="contextMenuItems">
          <UColorModeImage
            :light="headerLightUrl"
            :dark="headerDarkUrl"
            :alt="appConfig.header?.logo?.alt || appConfig.header?.title"
            :class="['h-6 w-auto shrink-0', appConfig.header?.logo?.class]" />
        </UContextMenu>
        <span v-else>
          {{ appConfig.header?.title || "{appConfig.header.title}" }}
        </span>
      </NuxtLink>
    </template>

    <UNavigationMenu
      :items="menu"
      :ui="{ root: 'flex-1', viewportWrapper: 'absolute top-full left-0 flex' }">
      <template #resources-content>
        <div class="divide-default grid grid-flow-col-dense divide-x">
          <div v-for="group in resourceGroups" :key="group.label" class="p-2 pt-1">
            <p class="text-muted px-2 py-1 text-xs font-semibold tracking-wider uppercase">
              {{ group.label }}
            </p>
            <ul class="space-y-0.5">
              <li v-for="link in group.items" :key="link.label">
                <NuxtLink
                  :to="link.to"
                  :target="link.target"
                  class="hover:bg-elevated flex items-start gap-2.5 rounded-md px-2 py-1.5 transition-colors">
                  <div class="min-w-0">
                    <p class="text-highlighted truncate text-sm font-medium">
                      {{ link.label }}
                    </p>
                    <p class="text-muted truncate text-xs">
                      {{ link.description }}
                    </p>
                  </div>
                </NuxtLink>
              </li>
            </ul>
          </div>
        </div>
      </template>
    </UNavigationMenu>

    <template #right>
      <ColorModeButton v-if="!forcedColorMode" />

      <UContentSearchButton
        variant="ghost"
        class="hidden lg:inline-flex"
        :ui="{ trailing: 'size-6' }">
        <UKbd variant="subtle" value="meta" />
        <UKbd variant="subtle" value="K" />
      </UContentSearchButton>

      <USeparator orientation="vertical" class="hidden h-8 lg:block" />

      <ClientOnly>
        <UButton
          v-if="!loggedIn"
          label="Sign In"
          variant="subtle"
          color="neutral"
          to="/auth/login"
          class="hidden lg:inline-flex" />
        <UDropdownMenu v-else :items="accountMenu" :content="{ align: 'end', side: 'bottom' }">
          <UButton
            :label="user?.name"
            :avatar="{
              src: user?.image,
              loading: 'lazy',
            }"
            variant="subtle"
            color="neutral"
            class="hidden lg:inline-flex" />
        </UDropdownMenu>
      </ClientOnly>

      <UButton variant="subtle" color="primary" to="/download" class="hidden lg:inline-flex">
        <template #default> Download </template>
        <template #trailing>
          <UKbd> D </UKbd>
        </template>
      </UButton>
    </template>

    <template #toggle>
      <ClientOnly>
        <UDrawer v-model:open="drawerOpen" direction="bottom" should-scale-background>
          <IconMenuToggle :open="drawerOpen" class="lg:hidden" />

          <template #body>
            <UNavigationMenu :items="resourceLinks" orientation="vertical" variant="link" />

            <USeparator class="py-4" />

            <LazyUContentNavigation
              :highlight="contentNavVariants.highlight ?? true"
              :highlight-color="contentNavVariants.highlightColor"
              :variant="contentNavVariants.variant ?? 'link'"
              :color="contentNavVariants.color"
              :navigation="navigation" />
          </template>
        </UDrawer>
      </ClientOnly>
    </template>

    <template v-if="subNavigationMode === 'header'" #bottom>
      <USeparator class="hidden lg:flex" />

      <UContainer class="hidden items-center justify-between lg:flex">
        <UNavigationMenu
          :items="sections"
          :highlight="navMenuVariants.highlight ?? true"
          :highlight-color="navMenuVariants.highlightColor"
          :variant="navMenuVariants.variant ?? 'pill'"
          :color="navMenuVariants.color"
          class="-mx-2.5 -mb-px" />

        <div />
      </UContainer>
    </template>
  </UHeader>
</template>
