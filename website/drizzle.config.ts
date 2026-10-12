/// <reference types="node" />
import { defineConfig } from "drizzle-kit";

// drizzle-kit 0.31 only drives @libsql/client, which rejects the `turso:`
// scheme but speaks the same Hrana protocol over https. Drop the rewrite once
// drizzle-kit 1.0 (which picks @tursodatabase/serverless itself) is in.
const url = (process.env.NUXT_TURSO_DATABASE_URL ?? "").replace(/^turso:\/\//, "https://");

export default defineConfig({
  out: "./drizzle",
  schema: "./server/database/schema.ts",
  dialect: "turso",
  // `push` drops any table the schema doesn't declare; the Turso engine's
  // MVCC bookkeeping table is not droppable and not ours.
  tablesFilter: ["!__turso_internal_*"],
  dbCredentials: {
    url,
    authToken: process.env.NUXT_TURSO_AUTH_TOKEN as string,
  },
});
