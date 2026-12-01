<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-License-Identifier: AGPL-3.0-or-later
-->

<script setup lang="ts">
  const { user } = useUserSession();
</script>

<template>
  <UPageHeader
    title="Current Plan"
    description="Manage your current plan, billing information, & see both past and upcoming invoices" />

  <ProseH2>Current Plan</ProseH2>
  <USeparator />

  <ProseH3>Payment details</ProseH3>

  <ProseH2>Invoices</ProseH2>
  <USeparator />
</template>
