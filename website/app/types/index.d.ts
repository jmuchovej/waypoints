// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-FileCopyrightText: 2020 NuxtLabs
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// Portions derived from docus (https://github.com/nuxt-content/docus, 7efc5aa),
// Copyright (c) 2020 NuxtLabs, licensed MIT; see third-party/LICENSE-docus.

import type { Collections } from "@nuxt/content";

export type PageCollections = "docs" | "site";
export type DocsPage = Collections["docs"];
export type SitePage = Collections["site"];

/**
 * An organization behind the site, emitted as a JSON-LD `Organization` node.
 */
export interface SeoOrganization {
  name: string;
  url?: string;
  logo?: string;
  /** Profile URLs (GitHub, X, LinkedIn…). */
  sameAs?: string[];
  /** Postal address, as a schema.org `PostalAddress`. */
  address?: Record<string, unknown>;
  /** Ways to reach the organization, as schema.org `ContactPoint` nodes. */
  contactPoint?: Record<string, unknown> | Record<string, unknown>[];
}

declare module "@nuxt/schema" {
  interface AppConfig {
    repository: string;
    header: {
      title: string;
      logo: {
        light: string;
        dark: string;
        alt: string;
        class?: string;
        display?: "logo" | "wordmark";
        wordmark?: {
          light?: string;
          dark?: string;
        };
        favicon?: string;
        brandAssetsUrl?: string;
      };
    };
    socials: Record<string, string>;
    seo: {
      titleTemplate: string;
      title: string;
      description: string;
      /**
       * JSON-LD identity of the site
       * Allows agents and search engines to understand what the site is about
       */
      schema?: {
        /**
         * Schema.org type describing the site.
         * @default undefined (only `WebSite` is emitted)
         */
        type?: "SoftwareApplication" | "Product" | "Organization" | "Person";
        /**
         * Canonical profile URLs (GitHub, X, LinkedIn…), used as `sameAs`.
         */
        sameAs?: string[];
        /**
         * Category of the application, e.g. `DeveloperApplication`.
         * Only used with `SoftwareApplication`.
         */
        applicationCategory?: string;
        /**
         * Platforms the application runs on, e.g. `Web`.
         * Only used with `SoftwareApplication`.
         */
        operatingSystem?: string;
        /**
         * Price of the application. Set to `0` to advertise it as free.
         * Only used with `SoftwareApplication` and `Product`.
         */
        price?: number;
        /**
         * Currency for `price`, as an ISO 4217 code.
         * @default 'USD'
         */
        priceCurrency?: string;
        /**
         * Publisher of the site, emitted as a linked `Organization`.
         *
         * Set `parentOrganization` when the publisher belongs to a larger
         * company: both are emitted and linked, so `publisher` keeps pointing
         * at a single entity.
         */
        organization?: SeoOrganization & {
          parentOrganization?: SeoOrganization;
        };
      };
    };
  }
}

export {};
