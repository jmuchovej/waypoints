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
