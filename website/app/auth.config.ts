// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

import { passkeyClient } from "@better-auth/passkey/client";
import { defineClientAuth } from "@nuxtjs/better-auth/config";
import { twoFactorClient } from "better-auth/client/plugins";

import { navigateTo, useRouter, useRuntimeConfig } from "#imports";

export default defineClientAuth({
  plugins: [
    twoFactorClient({
      onTwoFactorRedirect() {
        const key = useRuntimeConfig().public.auth.redirectQueryKey;
        const redirect = useRouter().currentRoute.value.query[key];
        navigateTo({
          path: "/auth/two-factor",
          query: typeof redirect === "string" ? { [key]: redirect } : {},
        });
      },
    }),
    passkeyClient(),
  ],
});
