// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

import type { TabsItem, NavigationMenuItem } from "@nuxt/ui";
import { upperFirst } from "scule";

import { ChannelSchema } from "#shared/types";

export type ChannelPrefix = "download" | "releases";

export function useChannels(prefix: "download"): { menu: Ref<NavigationMenuItem[]> };
export function useChannels(prefix: "releases"): { menu: Ref<TabsItem[]> };
export function useChannels(prefix: ChannelPrefix) {
  const route = useRoute();

  const channels = ChannelSchema.options;
  const items = channels
    .map((channel) => ({
      label: upperFirst(channel),
      value: channel,
      to: `/${prefix}/${channel}`,
      active: route.path.startsWith(`/${prefix}/${channel}`),
      order: channels.length - channels.indexOf(channel),
    }))
    .sort((a, b) => a.order - b.order)
    .map(({ value, ...rest }) =>
      prefix === "download" ? (rest as NavigationMenuItem) : ({ value, ...rest } as TabsItem),
    )
    .map(({ order, ...rest }) => rest);
  const menu = shallowRef(items);

  return {
    menu,
  };
}
