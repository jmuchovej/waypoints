// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-FileCopyrightText: 2020 NuxtLabs
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// Portions derived from docus (https://github.com/nuxt-content/docus, 7efc5aa),
// Copyright (c) 2020 NuxtLabs, licensed MIT; see third-party/LICENSE-docus.

import { useColorMode } from "#imports";

export function useShortcuts() {
  const { forced: forcedColorMode } = useColorMode();
  const colorMode = useColorMode();

  defineShortcuts({
    d: {
      handler: () => {
        if (forcedColorMode) return;
        colorMode.preference = colorMode.value === "dark" ? "light" : "dark";
      },
    },
    "meta+k": {
      handler: () => {},
    },
  });
}
