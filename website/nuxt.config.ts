// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

import { defineNuxtConfig } from "nuxt/config";

const URL = "https://waypoints.so";
const NAME = "Waypoints";
const PORT = 9732;

// https://nuxt.com/docs/api/configuration/nuxt-config
export default defineNuxtConfig({
  compatibilityDate: "2026-08-13",

  app: {
    baseURL: "/",
    head: {
      titleTemplate: "%s | %siteName",
      templateParams: {
        siteName: NAME,
      },
    },
  },

  devServer: {
    port: PORT,
  },

  ssr: true,

  $development: {
    // debug: true,
    devtools: {
      enabled: true,
      vueDevTools: true,
      disableAuthorization: true,
      mcp: true,
      timeline: {
        enabled: true,
      },
    },
    hints: {
      devtools: true,
    },
    site: {
      url: `http://localhost:${PORT}`,
      debug: true,
    },
    runtimeConfig: {
      public: {
        siteUrl: `http://localhost:${PORT}`,
      },
    },
  },

  $production: {
    site: {
      url: URL,
    },
    devtools: {
      enabled: false,
      vueDevTools: false,
    },
    runtimeConfig: {
      public: {
        siteUrl: URL,
      },
    },
  },

  modules: [
    "@nuxt/ui",
    "@nuxt/content",
    "@nuxt/image",
    // "@nuxtjs/mcp-toolkit",
    // "nuxt-llms",
    // "@nuxt/eslint",
    // "@nuxt/a11y",
    "@nuxt/hints",
    "@nuxt/scripts",
    // "@nuxtjs/plausible",
    "@nuxt/test-utils/module",
    // "@pinia/nuxt",
    "@nuxtjs/turnstile",
    "@vueuse/nuxt",
    "@nuxt/fonts",
    "@nuxthub/core",
    "@nuxtjs/better-auth",
    // "@nuxtjs/i18n",
    "nuxt-site-config",
    "nuxt-schema-org",
    "nuxt-seo-utils",
    "nuxt-og-image",
    "nuxt-link-checker",
    "@nuxtjs/robots",
    "@nuxtjs/sitemap",
  ],

  site: {
    enabled: true,
    name: NAME,
    trailingSlash: true,
    defaultLocale: "en",
  },

  colorMode: {
    preference: "system",
  },

  content: {
    experimental: { sqliteConnector: "better-sqlite3" },
    build: {
      markdown: {
        highlight: {
          langs: [
            "bash",
            "diff",
            "json",
            "js",
            "ts",
            "html",
            "css",
            "vue",
            "shell",
            "mdc",
            "md",
            "yaml",
          ],
        },
        remarkPlugins: {
          "remark-mdc": {
            options: {
              autoUnwrap: true,
            },
          },
        },
      },
    },
  },

  mdc: {
    highlight: {
      shikiEngine: "javascript",
    },
  },

  fonts: {
    priority: ["npm", "fontsource", "bunny"],
    providers: {
      google: false,
      googleicons: false,
      fontsource: false,
      adobe: false,
    },
    npm: {
      remote: false,
    },
    defaults: {
      weights: ["400 700"],
      styles: ["normal", "italic"],
      subsets: ["latin", "latin-ext"],
    },
    families: [
      { name: "Albert Sans Variable", provider: "npm", global: true },
      { name: "Monaspace Argon", provider: "npm", global: true },
    ],
    experimental: {
      disableLocalFallbacks: true,
    },
  },

  icon: {
    clientBundle: {
      icons: ["simple-icons:discord"],
      scan: true,
      includeCustomCollections: true,
    },
    customCollections: [{ prefix: "dist", dir: "./app/assets/icons/distribution" }],
  },

  ogImage: {
    enabled: true,
  },

  // Bindings and their ids live in `wrangler.toml`; hub only names the
  // binding each driver reads (CACHE, KV, DB by default).
  hub: {
    db: {
      dialect: "sqlite",
      driver: "d1",
      casing: "snake_case",
    },
    blob: {
      driver: "cloudflare-r2",
      binding: "BLOB",
    },
    cache: {
      driver: "cloudflare-kv-binding",
    },
    kv: {
      driver: "cloudflare-kv-binding",
    },
  },

  auth: {
    redirects: {
      login: "/auth/sign-in",
      guest: "/",
      authenticated: "/account",
    },
    preserveRedirect: true,
    redirectQueryKey: "redirect",
    schema: {
      usePlural: true,
      casing: "snake_case",
    },
  },

  runtimeConfig: {
    github: {
      token: "",
      clientId: "",
      clientSecret: "",
    },
    // App/site association (served by the /.well-known routes). Override
    // per-environment via NUXT_APP_ASSOCIATION_* env vars — the Android
    // fingerprints stay empty until the release signing cert is pinned.
    appAssociation: {
      appleTeamId: "D6NBHNJ93R",
      // Comma-separated SHA-256 cert fingerprints.
      androidCertFingerprints: "",
    },
    public: {
      github: {
        appId: 3633092,
      },
      turnstile: {
        siteKey: "0x4AAAAAAF3nYyK65YE0q104",
      },
    },
  },

  routeRules: {
    "/docs": { redirect: "/docs/getting-started" },

    "/download": { redirect: "/download/stable" },
    "/download/**": { prerender: true },

    "/releases": { redirect: "/releases/stable" },
    "/releases/**": { prerender: true, experimentalNoScripts: false },

    "/api/v1/update/**": { prerender: true },

    "/app/**": { auth: { only: "user", redirectTo: "/auth/sign-in" } },
    "/account/**": { auth: { only: "user", redirectTo: "/auth/sign-in" } },
    "/auth/**": { auth: { only: "guest", redirectTo: "/account" } },
  },

  css: ["~/assets/css/main.css"],

  ui: {
    theme: {
      colors: [
        "primary",
        "secondary",
        "brand-sw",
        "brand-nw",
        "brand-se",
        "brand-ne",
        "info",
        "success",
        "warning",
        "error",
      ],
    },
  },

  typescript: {
    nodeTsConfig: {
      include: ["./content/types.d.ts"],
    },
  },

  experimental: {
    asyncContext: true,
    defaults: {
      nuxtLink: {
        trailingSlash: "append",
      },
    },
  },

  vite: {
    optimizeDeps: {
      include: [
        "@better-auth/passkey/client",
        "@nuxt/content > slugify", // CJS
        "@vueuse/core",
        "better-auth/client/plugins",
        "better-auth/vue",
        "tailwindcss/colors",
        "zod",
        // "elkjs/lib/elk.bundled.js",
      ],
    },
  },

  nitro: {
    preset: "cloudflare-module",
    moduleSideEffects: ["reflect-metadata"],
    cloudflare: {
      deployConfig: true,
      nodeCompat: true,
    },
    prerender: {
      crawlLinks: true,
      failOnError: false,
      autoSubfolderIndex: false,
    },
  },

  schemaOrg: {
    identity: {
      type: "Organization",
      name: "Waypoints",
      logo: "/favicon.svg",
      sameAs: ["https://github.com/waypoints-hq", "https://bsky.app/profile/waypoints.so"],
    },
  },

  sitemap: {
    zeroRuntime: true,
  },
});
