import type { Client } from "@libsql/client";
import { createClient } from "@tursodatabase/serverless/compat";
import { drizzle } from "drizzle-orm/libsql";
import type { H3Event } from "h3";

import { useRuntimeConfig } from "#imports";

type libSQL = ReturnType<typeof drizzle>;

let cached: libSQL | undefined;

/**
 * The Turso client is built lazily, on first request, rather than at module
 * scope. On Cloudflare Workers module scope runs at isolate startup — before
 * any request exists — so `useRuntimeConfig()` there can only ever see
 * build-time values, never the per-request `env` bindings that hold
 * `wrangler secret` values.
 *
 * Caching in module scope after the first call is still correct: the isolate
 * outlives individual requests and the config does not change between them.
 *
 * The database runs on the Turso engine (`turso://` URL), which
 * `@libsql/client` rejects. The serverless compat client implements the same
 * API over fetch, so the stable `drizzle-orm/libsql` driver stays. Move to
 * `drizzle-orm/tursodatabase-serverless` once drizzle 1.0 and a better-auth
 * that accepts it are both out.
 */
export function useDB(event?: H3Event): libSQL {
  if (cached) return cached;

  const { turso } = useRuntimeConfig(event);
  if (!turso.databaseUrl) {
    throw new Error(
      "turso.databaseUrl is empty — set NUXT_TURSO_DATABASE_URL (a Worker secret in production, secrets.sops.yaml locally).",
    );
  }

  // The compat Row type admits booleans where libsql's does not; the values
  // on the wire are the same.
  const client = createClient({
    url: turso.databaseUrl,
    authToken: turso.authToken || undefined,
  }) as unknown as Client;

  cached = drizzle({ client });
  return cached;
}
