// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

export default defineAppConfig({
  repository: "jmuchovej/waypoints",
  app: {
    rootAttrs: {
      "data-vaul-drawer-wrapper": "",
    },
  },
  ui: {
    colors: {
      primary: "indigo",
      neutral: "mist",
    },
    container: {
      base: "lg:max-w-6xl",
    },
  },
  seo: {
    titleTemplate: "%s | %siteName",
    title: "Waypoints",
    description: "",
  },
  header: {
    title: "Waypoints",
    logo: {
      light: "/logo/logo-light-xs.svg",
      dark: "/logo/logo-dark-xs.svg",
      alt: "The Waypoints Logo",
      class: "h-8",
      wordmark: {
        light: "/logo/wordmark-light-md.svg",
        dark: "/logo/wordmark-dark-md.svg",
      },
      favicon: "/favicon.svg",
      // brandAssetsUrl: "/brand",
    },
  },
  socials: {
    discord: "https://discord.gg/kMrCfcY4R5",
    github: "https://github.com/jmuchovej/waypoints",
  },
});
