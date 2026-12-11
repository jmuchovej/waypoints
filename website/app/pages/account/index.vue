<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-License-Identifier: AGPL-3.0-or-later
-->

<script setup lang="ts">
  const { user } = useUserSession();
</script>

<template>
  <UPageHeader title="Account" description="Manage your profile, login information, & devices" />

  <ProseH2>Profile</ProseH2>
  <USeparator />

  <ProseH2>Managing your data</ProseH2>
  <USeparator />
  <AccountSetting
    title="Export your data"
    description="Request an export of your data. This takes some time, so you'll receive an email when its ready.">
    <UButton variant="subtle" color="neutral" icon="i-lucide-cloud-download" label="Export" />
  </AccountSetting>
  <AccountSetting title="Delete your account" description="This is unreversible.">
    <UButton variant="subtle" color="error" icon="i-lucide-trash" label="Delete" />
  </AccountSetting>
</template>
