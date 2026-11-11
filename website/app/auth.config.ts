// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

import { passkeyClient } from "@better-auth/passkey/client";
import { defineClientAuth } from "@nuxtjs/better-auth/config";
import { twoFactorClient } from "better-auth/client/plugins";

export default defineClientAuth({
  plugins: [
    twoFactorClient({
      twoFactorPage: "/auth/2fa",
    }),
    passkeyClient(),
  ],
});
