// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

import { Hono } from "hono";

const REPO_PREFIX = "https://github.com/jmuchovej/waypoints";
const DOCS_PREFIX = "https://waypoints.so/docs";

const app = new Hono({
  strict: false,
});

app.get("/repos/:repo", async (ctx) => {
  const { repo } = ctx.req.param();

  const redirects: Record<string, string> = {
    waypoints: "src-tauri",
    bedrock: "crates/bedrock",
    "bedrock-core": "crates/bedrock-core",
    "bedrock-derive": "crates/bedrock-derive",
    cartograph: "crates/cartograph",
    outpost: "crates/outpost",
    "outpost-fabric": "crates/outpost-fabric",
    "outpost-hold": "crates/outpost-hold",
    "outpost-protocol": "crates/outpost-protocol",
    store: "crates/store",
    transload: "crates/transload",
  };
  if (redirects[repo]?.length === 0) {
    return ctx.newResponse(`Repo not found for ${repo}`, 404);
  }

  return ctx.redirect(`${REPO_PREFIX}/tree/main/${redirects[repo]}`, 301);
});

app.get("/docs/:repo", async (ctx) => {
  const { repo } = ctx.req.param();

  const redirects: Record<string, string> = {
    waypoints: "getting-started/",
    bedrock: "internals/bedrock",
    "bedrock-core": "internals/bedrock/",
    "bedrock-derive": "internals/bedrock/",
    cartograph: "internals/cartograph/",
    outpost: "internals/outpost/",
    "outpost-fabric": "internals/outpost/",
    "outpost-hold": "internals/outpost/",
    "outpost-protocol": "internals/outpost/",
    store: "getting-started/",
    transload: "internals/transload/",
  };
  if (redirects[repo]?.length === 0) {
    return ctx.newResponse(`Repo not found for ${repo}`, 404);
  }

  return ctx.redirect(`${DOCS_PREFIX}/${redirects[repo]}`, 301);
});

export default app;
