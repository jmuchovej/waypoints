<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-FileCopyrightText: 2020 NuxtLabs
  SPDX-License-Identifier: AGPL-3.0-or-later

  Portions derived from docus (https://github.com/nuxt-content/docus, 7efc5aa),
  Copyright (c) 2020 NuxtLabs, licensed MIT; see third-party/LICENSE-docus.
-->

<script setup lang="ts">
  import type { ContentNavigationItem } from "@nuxt/content";
  import type { DropdownMenuItem, NavigationMenuItem } from "@nuxt/ui";

  import { useColorMode, useLogoAssets } from "#imports";
  import { resourceLinks, resourceGroups } from "~/data/navigation";

  const appConfig = useAppConfig();
  const site = useSiteConfig();
  const { header } = appConfig;
  const { forced: forcedColorMode } = useColorMode();

  const navigation = inject<Ref<ContentNavigationItem[]>>("navigation");

  const drawerOpen = ref(false);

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

  const { user, loggedIn } = useUserSession();
  const signOut = useSignOut();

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
          signOut.execute();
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
    }">
    <template #left>
      <NuxtLink to="/" :aria-label="site.name">
        <UContextMenu v-if="hasLogo" :items="contextMenuItems">
          <UColorModeImage
            :light="headerLightUrl"
            :dark="headerDarkUrl"
            :alt="header.logo.alt"
            :class="['h-6 w-auto shrink-0', header.logo.class]" />
        </UContextMenu>
        <span v-else>{{ site.name }}</span>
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
            class="hidden lg:inline-flex"
            :loading="signOut.status.value === 'pending'" />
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

            <LazyUContentNavigation :highlight="true" variant="link" :navigation="navigation" />
          </template>
        </UDrawer>
      </ClientOnly>
    </template>
  </UHeader>
</template>
