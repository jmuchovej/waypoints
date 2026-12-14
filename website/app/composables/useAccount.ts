// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

import { toValue } from "vue";

import { useUserSession, useSignOut } from "#imports";

export function useAccount() {
  const session = useUserSession();
  const signOut = useSignOut();

  const menu = [
    [{ to: "/account", label: "Account", icon: "i-lucide-user" }],
    [
      {
        label: "Sign out",
        icon: "i-lucide-log-out",
        color: "error",
        kbds: ["shift", "meta", "q"],
        onSelect() {
          signOut.execute();
        },
      },
    ],
  ];

  const isLoggedIn = computed(() => toValue(session.loggedIn));
  const isPendingSignOut = computed(() => toValue(signOut.status) === "pending");

  defineShortcuts(extractShortcuts(menu));

  return {
    menu,
    user: session.user,
    isLoggedIn,
    isPendingSignOut,
  };
}
