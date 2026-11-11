// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

import { passkey } from "@better-auth/passkey";
import { defineServerAuth, type ServerAuthContext } from "@nuxtjs/better-auth/config";
import { twoFactor } from "better-auth/plugins";

export default defineServerAuth((ctx: ServerAuthContext) => {
  const config = ctx.runtimeConfig;
  return {
    appName: config.public.siteUrl ? "Waypoints" : "Waypoints Dev",

    emailAndPassword: { enabled: true },

    socialProviders: {
      github: {
        clientId: config.github.clientId,
        clientSecret: config.github.clientSecret,
      },
    },

    plugins: [
      twoFactor({
        issuer: "Waypoints",
      }),
      passkey({
        rpName: "Waypoints",
      }),
    ],

    session: {
      expiresIn: 60 * 60 * 24 * 30, // 30 days
      updateAge: 60 * 60 * 24, // refresh every 24h
    },

    advanced: {
      database: {
        generateId: () => crypto.randomUUID(),
      },
    },
  };
});
