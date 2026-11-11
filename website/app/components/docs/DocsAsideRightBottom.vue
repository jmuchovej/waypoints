<script setup lang="ts">
  const route = useRoute();
  const appConfig = useAppConfig();
</script>

<template>
  <div v-if="appConfig.toc?.bottom?.links?.length" class="space-y-6">
    <USeparator type="dashed" />

    <UPageLinks
      v-if="appConfig.toc?.bottom?.links?.length"
      :title="appConfig.toc?.bottom?.title || 'Community'"
      :links="appConfig.toc?.bottom?.links" />
  </div>
</template>
