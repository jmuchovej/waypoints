<script setup lang="ts">
  import type { ContentTocLink } from "@nuxt/ui";

  import { useSubNavigation } from "#imports";

  defineProps<{
    links?: ContentTocLink[];
  }>();

  const { subNavigationMode, sidebarNavigation, currentSection } = useSubNavigation();

  const contentNavVariants = useUIConfig("contentNavigation");
  const contentTocVariants = useUIConfig("contentToc");

  const menuDrawerOpen = ref(false);
  const tocDrawerOpen = ref(false);
</script>

<template>
  <div
    v-if="subNavigationMode"
    class="bg-default/75 border-default sticky top-(--ui-header-height) z-10 -mx-4 flex justify-between border-b border-dashed p-2 backdrop-blur lg:hidden">
    <UDrawer
      v-model:open="menuDrawerOpen"
      direction="left"
      :title="currentSection?.title"
      :handle="false"
      inset
      side="left"
      :ui="{ content: 'w-full max-w-2/3' }">
      <UButton
        label="Menu"
        icon="i-lucide-text-align-start"
        color="neutral"
        variant="ghost"
        square
        aria-label="Menu" />

      <template #body>
        <UContentNavigation
          :navigation="sidebarNavigation"
          :highlight="contentNavVariants.highlight ?? true"
          :highlight-color="contentNavVariants.highlightColor"
          :variant="contentNavVariants.variant ?? 'link'"
          :color="contentNavVariants.color"
          default-open
          trailing-icon="i-lucide-chevron-right"
          :ui="{ linkTrailingIcon: 'group-data-[state=open]:rotate-90' }" />
      </template>
    </UDrawer>

    <UDrawer
      v-model:open="tocDrawerOpen"
      direction="right"
      :handle="false"
      inset
      side="right"
      no-body-styles
      :ui="{ content: 'w-full max-w-2/3' }">
      <UButton
        label="On this page"
        trailing-icon="i-lucide-chevron-right"
        color="neutral"
        variant="link"
        square
        aria-label="On this page" />

      <template #body>
        <UContentToc
          v-if="links?.length"
          :highlight="contentTocVariants.highlight ?? true"
          :highlight-color="contentTocVariants.highlightColor"
          :highlight-variant="contentTocVariants.highlightVariant ?? 'circuit'"
          :color="contentTocVariants.color"
          :links="links"
          :open="true"
          default-open
          :ui="{
            root: '!mx-0 !px-1 top-0 overflow-visible',
            container: '!pt-0 border-b-0',
            trailingIcon: 'hidden',
            bottom: 'flex flex-col',
          }">
          <template #bottom>
            <DocsAsideRightBottom />
          </template>
        </UContentToc>
      </template>
    </UDrawer>
  </div>
</template>
