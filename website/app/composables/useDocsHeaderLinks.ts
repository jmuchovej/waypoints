// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-FileCopyrightText: 2020 NuxtLabs
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// Portions derived from docus (https://github.com/nuxt-content/docus, 7efc5aa),
// Copyright (c) 2020 NuxtLabs, licensed MIT; see third-party/LICENSE-docus.

import { useClipboard } from "@vueuse/core";
import { joinURL, withTrailingSlash } from "ufo";

import { useRuntimeConfig } from "#imports";

export function useDocsHeaderLinks() {
  const route = useRoute();
  const toast = useToast();
  const runtimeConfig = useRuntimeConfig();
  const appBaseURL = runtimeConfig.app?.baseURL || "/";
  const mcpRoute = (runtimeConfig.public.mcp as { route?: string } | undefined)?.route || "/mcp";

  const clipboard = useClipboard();

  const markdownLink = computed(
    () => `${window?.location?.origin}${withTrailingSlash(appBaseURL)}raw${route.path}.md`,
  );
  const mcpServerUrl = computed(
    () => `${window?.location?.origin}${joinURL(appBaseURL, mcpRoute)}`,
  );
  const mcpDeeplink = computed(
    () => `${window?.location?.origin}${joinURL(appBaseURL, mcpRoute, "deeplink")}`,
  );
  const items = computed(() => [
    [
      {
        label: "Copy Markdown page",
        icon: "i-lucide-link",
        onSelect() {
          clipboard.copy(markdownLink.value);
        },
      },
      {
        label: "View as Markdown",
        icon: "i-simple-icons:markdown",
        target: "_blank",
        to: markdownLink.value,
      },
      {
        label: "Open in ChatGPT",
        icon: "i-simple-icons:openai",
        target: "_blank",
        to: `https://chatgpt.com/?hints=search&q=${encodeURIComponent(`Read ${markdownLink.value} so I can ask questions about it.`)}`,
      },
      {
        label: "Open in Claude",
        icon: "i-simple-icons:anthropic",
        target: "_blank",
        to: `https://claude.ai/new?q=${encodeURIComponent(`Read ${markdownLink.value} so I can ask questions about it.`)}`,
      },
    ],
    [
      {
        label: "Copy MCP Server URL",
        icon: "i-lucide-link",
        onSelect() {
          clipboard.copy(mcpServerUrl.value);
          toast.add({
            title: "Copied to clipboard",
            icon: "i-lucide-check-circle",
          });
        },
      },
      {
        label: "Add MCP Server",
        icon: "i-simple-icons:cursor",
        target: "_blank",
        to: mcpDeeplink.value,
      },
    ],
  ]);

  async function copy() {
    const page = await $fetch<string>(`/raw${route.path}.md`);
    clipboard.copy(page);
  }

  return {
    items,
    copy,
    copied: clipboard.copied,
  };
}
