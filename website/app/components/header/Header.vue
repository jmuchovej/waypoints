<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-FileCopyrightText: 2020 NuxtLabs
  SPDX-License-Identifier: AGPL-3.0-or-later

  Portions derived from docus (https://github.com/nuxt-content/docus, 7efc5aa),
  Copyright (c) 2020 NuxtLabs, licensed MIT; see third-party/LICENSE-docus.
-->

<script setup lang="ts">
  import type { DropdownMenuItem, NavigationMenuItem } from "@nuxt/ui";
  import type { ThemeProps } from "@nuxt/ui/runtime/components/Theme.vue";

  import { useColorMode, useHeaderLinks } from "#imports";

  const route = useRoute();
  const links = useHeaderLinks();
  const appConfig = useAppConfig();
  const site = useSiteConfig();
  const { forced: forcedColorMode } = useColorMode();

  const { tree: navigation } = useNavigation("docs");

  const { menu, user, isLoggedIn, isPendingSignOut } = useAccount();

  useHead({
    link: [{ rel: "icon", type: "image/svg+xml", href: "/favicon.svg" }],
  });

  const theme: ThemeProps = {
    props: {
      header: {
        mode: "modal",
      },
    },
    ui: {
      header: {
        left: "lg:flex-none",
        // right: "lg:ml-auto",
        // center: "flex-1",
      },
      navigationMenu: {
        root: "flex-1",
      },
    },
  };
</script>

<template>
  <UTheme v-bind="theme">
    <UHeader>
      <template #left>
        <HeaderLogo />
      </template>

      <UNavigationMenu :items="links.desktop.value" content-orientation="vertical" />

      <template #right>
        <UTooltip text="Toggle color mode">
          <ColorModeButton v-if="!forcedColorMode" />
        </UTooltip>

        <UTooltip
          text="Search"
          :kbds="['meta', 'K']"
          class="max-lg:order-first"
          ignore-non-keyboard-focus>
          <UContentSearchButton variant="ghost" class="hidden lg:inline-flex" />
        </UTooltip>

        <USeparator orientation="vertical" class="mx-2 hidden h-8 lg:block" />

        <ClientOnly>
          <UButton
            v-if="!isLoggedIn"
            label="Sign In"
            variant="soft"
            active-variant="subtle"
            :active="route.path.startsWith('/auth/sign-in')"
            color="neutral"
            to="/auth/sign-in"
            class="hidden lg:inline-flex" />
          <LazyUDropdownMenu v-else :items="menu" :content="{ align: 'end', side: 'bottom' }">
            <UButton
              :label="user?.name"
              :avatar="{
                src: user?.image,
                loading: 'lazy',
              }"
              variant="subtle"
              color="neutral"
              class="hidden lg:inline-flex"
              :loading="isPendingSignOut" />
          </LazyUDropdownMenu>
        </ClientOnly>

        <UTooltip text="Get the app" :kbds="['shift', 'd']">
          <UButton
            variant="soft"
            color="primary"
            to="/download"
            :active="route.path.startsWith('/download')"
            active-variant="subtle"
            class="hidden lg:inline-flex"
            label="Download" />
        </UTooltip>
      </template>

      <template #toggle="{ open, toggle, ui }">
        <HeaderToggleButton
          :open="open"
          :class="ui.toggle({ toggleSide: 'right' })"
          @click="toggle" />
      </template>

      <template #body>
        <UNavigationMenu orientation="vertical" :items="links.mobile.value" />

        <template v-if="route.path.startsWith('/docs/')">
          <USeparator class="mt-4 mb-6" />
          <LazyUContentNavigation :navigation="navigation" highlight />
        </template>
      </template>
    </UHeader>
  </UTheme>
</template>
