<script setup lang="ts">
  import type { DocsCollectionItem } from "@nuxt/content";

  import { useSubNavigation } from "#imports";

  const props = defineProps<{
    page?: DocsCollectionItem | null;
  }>();

  const links = computed(() => props.page?.body?.toc?.links || []);

  const { subNavigationMode } = useSubNavigation();
  const route = useRoute();
  const appConfig = useAppConfig();

  const contentTocVariants = useUIConfig("contentToc");
</script>

<template>
  <div>
    <UContentToc
      v-if="links.length"
      :highlight="contentTocVariants.highlight ?? true"
      :highlight-color="contentTocVariants.highlightColor"
      :highlight-variant="contentTocVariants.highlightVariant ?? 'circuit'"
      :color="contentTocVariants.color"
      :title="appConfig.toc?.title || 'On this page'"
      :links="links"
      :class="{ 'hidden lg:block': subNavigationMode }">
      <template #bottom>
        <div v-if="appConfig.toc?.bottom?.links?.length" class="space-y-6">
          <USeparator type="dashed" />

          <UPageLinks
            v-if="appConfig.toc?.bottom?.links?.length"
            :title="appConfig.toc?.bottom?.title || 'Community'"
            :links="appConfig.toc?.bottom?.links" />
        </div>
      </template>
    </UContentToc>

    <DocsAsideMobileBar :links="links" />
  </div>
</template>
