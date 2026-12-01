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
      primary: "sky",
      secondary: "fuchsia",
      "brand-sw": "pink",
      "brand-nw": "violet",
      "brand-se": "sky",
      "brand-ne": "emerald",
      info: "indigo",
      success: "emerald",
      warning: "amber",
      error: "rose",
      neutral: "mist",
    },
  },
  seo: {
    titleTemplate: "%s | %siteName",
  },
  socials: {
    discord: "https://discord.gg/kMrCfcY4R5",
    github: "https://github.com/jmuchovej/waypoints",
  },
});
