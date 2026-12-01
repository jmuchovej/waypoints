// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

import { defineNuxtModule } from "@nuxt/kit";

import { channelOf } from "#shared/utils/releases";

type Release = {
  tag: string;
  prerelease: boolean;
  draft: boolean;
};

// `prerender:routes` is a build hook, so it has to be registered from a
// module; neither an app plugin nor a Nitro plugin ever sees it fire.
export default defineNuxtModule({
  meta: { name: "prerender-releases" },
  setup(_options, nuxt) {
    nuxt.hook("prerender:routes", async (ctx) => {
      const repo = nuxt.options.appConfig.repository as string;
      try {
        const res = await fetch(`https://ungh.cc/repos/${repo}/releases`);
        if (!res.ok) throw new Error(`${res.status} ${res.statusText}`);
        const { releases } = (await res.json()) as { releases: Release[] };
        for (const release of releases) {
          if (release.draft) continue;
          const channel = channelOf(release.tag);
          // Nightlies are ephemeral; only stable and preview get a page per release.
          if (channel === "nightly") continue;
          ctx.routes.add(`/releases/${channel}/${release.tag}`);
        }
      } catch (err) {
        console.warn("[prerender-releases] failed to fetch releases:", err);
      }

      ctx.routes.add("/api/v1/update/stable.json");
      ctx.routes.add("/api/v1/update/preview.json");
      ctx.routes.add("/api/v1/update/nightly.json");
    });
  },
});
