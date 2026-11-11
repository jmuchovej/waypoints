import { useColorMode } from "#imports";

export function useShortcuts() {
  const { forced: forcedColorMode } = useColorMode();
  const colorMode = useColorMode();

  defineShortcuts({
    "shift+d": {
      handler: () => {
        if (forcedColorMode) return;
        colorMode.preference = colorMode.value === "dark" ? "light" : "dark";
      },
    },
  });
}
