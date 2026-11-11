<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-License-Identifier: AGPL-3.0-or-later
-->

<script setup lang="ts">
  const { user } = useUserSession();
</script>

<template>
  <UPageHeader title="Explore plans" description="Compare all of Waypoints’ plans" />

  <ProseH2>Your current plan</ProseH2>
  <USeparator />

  <ProseH2>Compare all plans</ProseH2>
  <USeparator />
</template>
