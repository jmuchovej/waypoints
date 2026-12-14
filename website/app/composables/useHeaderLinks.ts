// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

import type { NavigationMenuItem, NavigationMenuChildItem } from "@nuxt/ui";
import { useRoute } from "nuxt/app";
import { computed } from "vue";

export function useHeaderLinks() {
  const route = useRoute();

  const desktop = computed(
    () =>
      [
        {
          to: "/about",
          icon: "i-lucide-compass",
          label: "About",
          description: "Learn about Waypoints' vision",
        },
        {
          to: "/roadmap",
          icon: "i-lucide-map",
          label: "Roadmap",
          description: "What's coming next",
        },
        {
          to: "/docs/getting-started",
          icon: "i-lucide-compass",
          label: "Docs",
          description: "How to use & customize Waypoints",
          active: route.path.startsWith("/docs"),
        },
        {
          to: "/releases/stable",
          icon: "i-lucide-package",
          label: "Releases",
          description: "What's new",
          active: route.path.startsWith("/releases"),
        },
        // {
        //   to: "/download/stable",
        //   icon: "i-lucide-download",
        //   label: "Download",
        //   description: "Get the app",
        //   active: route.path.startsWith("/download"),
        // },
      ] as NavigationMenuItem[],
  );

  const mobile = computed(
    () =>
      [
        {
          to: "/about",
          icon: "i-lucide-compass",
          label: "About",
          description: "Learn about Waypoints' vision",
        },
        {
          to: "/roadmap",
          icon: "i-lucide-map",
          label: "Roadmap",
          description: "What's coming next",
        },
        {
          to: "/docs/getting-started",
          icon: "i-lucide-compass",
          label: "Docs",
          description: "How to use & customize Waypoints",
          active: route.path.startsWith("/docs"),
        },
        {
          to: "/releases/stable",
          icon: "i-lucide-package",
          label: "Releases",
          description: "What's new",
          active: route.path.startsWith("/releases"),
        },
        // {
        //   to: "/download/stable",
        //   icon: "i-lucide-download",
        //   label: "Download",
        //   description: "Get the app",
        //   active: route.path.startsWith("/download"),
        // },
      ] as NavigationMenuItem[],
  );

  return {
    desktop,
    mobile,
  };
}
