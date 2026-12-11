<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-License-Identifier: AGPL-3.0-or-later
-->

<script setup lang="ts">
  import { useClipboard } from "@vueuse/core";
  import { renderSVG } from "uqr";

  import { runWithSessionRefresh, useAction, useAuthClient, useUserSession } from "#imports";

  const { user } = useUserSession();
  const enabled = computed(() => user.value?.twoFactorEnabled === true);
  const client = () => useAuthClient()!;

  const dialog = ref<"enable" | "disable" | "regenerate">("enable");
  const open = ref(false);
  const password = ref("");
  const code = ref<string[]>([]);
  const setup = ref<{ totpURI: string; backupCodes: string[] } | null>(null);
  const backupCodes = ref<string[] | null>(null);
  const qr = computed(() => (setup.value ? renderSVG(setup.value.totpURI) : ""));

  function show(kind: typeof dialog.value) {
    dialog.value = kind;
    password.value = "";
    code.value = [];
    setup.value = null;
    open.value = true;
  }
  function close() {
    open.value = false;
  }

  const enable = useAction(async () => {
    const result = await client().twoFactor.enable({ password: password.value });
    if (result.data && "totpURI" in result.data) setup.value = result.data;
    return result;
  });
  const confirm = useAction(() =>
    runWithSessionRefresh(async () => {
      const result = await client().twoFactor.verifyTotp({ code: code.value.join("") });
      if (!result.error) {
        backupCodes.value = setup.value?.backupCodes ?? null;
        close();
      }
      return result;
    }),
  );
  const disable = useAction(() =>
    runWithSessionRefresh(async () => {
      const result = await client().twoFactor.disable({ password: password.value });
      if (!result.error) {
        backupCodes.value = null;
        close();
      }
      return result;
    }),
  );
  const regenerate = useAction(async () => {
    const result = await client().twoFactor.generateBackupCodes({ password: password.value });
    if (result.data) {
      backupCodes.value = result.data.backupCodes;
      close();
    }
    return result;
  });

  const passwordAction = computed(() =>
    dialog.value === "disable" ? disable : dialog.value === "regenerate" ? regenerate : enable,
  );
  const dialogTitle = computed(() =>
    dialog.value === "disable"
      ? "Disable two-factor authentication"
      : dialog.value === "regenerate"
        ? "Regenerate backup codes"
        : "Enable two-factor authentication",
  );

  const { copy, copied } = useClipboard();

  type Passkey = { id: string; name?: string | null; createdAt: Date | string };
  const passkeys = ref<Passkey[]>([]);
  const passkeyName = ref("");

  async function loadPasskeys() {
    const result = await client().passkey.listUserPasskeys();
    passkeys.value = result.data ?? [];
  }
  const addPasskey = useAction(async () => {
    const result = await client().passkey.addPasskey({ name: passkeyName.value || undefined });
    if (!result?.error) {
      passkeyName.value = "";
      await loadPasskeys();
    }
    return result;
  });
  const removePasskey = useAction(async (id: string) => {
    const result = await client().passkey.deletePasskey({ id });
    if (!result.error) await loadPasskeys();
    return result;
  });
  onMounted(loadPasskeys);

  const date = (value: Date | string) =>
    new Date(value).toLocaleDateString("en-US", {
      year: "numeric",
      month: "short",
      day: "numeric",
    });
</script>

<template>
  <UPageHeader title="Security" description="Two-factor authentication and passkeys" />

  <ProseH2>Two-factor authentication</ProseH2>
  <USeparator />
  <AccountSetting
    :title="enabled ? 'Enabled' : 'Off'"
    description="A code from your authenticator app is required at every new sign-in.">
    <UButton
      v-if="enabled"
      variant="subtle"
      color="error"
      icon="i-lucide-shield-off"
      label="Disable"
      @click="show('disable')" />
    <UButton
      v-else
      variant="subtle"
      color="neutral"
      icon="i-lucide-shield-check"
      label="Enable"
      @click="show('enable')" />
  </AccountSetting>
  <AccountSetting
    v-if="enabled"
    title="Backup codes"
    description="Each code signs you in once if you lose the authenticator. Regenerating replaces them all.">
    <UButton
      variant="subtle"
      color="neutral"
      icon="i-lucide-refresh-cw"
      label="Regenerate"
      @click="show('regenerate')" />
  </AccountSetting>

  <UAlert
    v-if="backupCodes"
    color="warning"
    variant="subtle"
    icon="i-lucide-key-round"
    title="Save these backup codes"
    :actions="[
      {
        label: copied ? 'Copied' : 'Copy',
        icon: 'i-lucide-copy',
        onClick: () => copy(backupCodes!.join('\n')),
      },
      { label: 'Done', variant: 'ghost', onClick: () => (backupCodes = null) },
    ]">
    <template #description>
      <p>They are shown once. Keep them somewhere safe.</p>
      <pre class="mt-2 font-mono text-sm">{{ backupCodes.join("\n") }}</pre>
    </template>
  </UAlert>

  <UModal :open="open" :title="dialogTitle" @update:open="(value) => !value && close()">
    <template #body>
      <div v-if="dialog === 'enable' && setup" class="flex flex-col items-center gap-4">
        <p class="text-muted text-sm">
          Scan this with your authenticator app, then enter the code it shows.
        </p>
        <!-- An SVG rendered locally from the secret our server just issued. -->
        <div class="size-48 [&>svg]:size-full" v-html="qr" />
        <UPinInput v-model="code" :length="6" otp />
        <p v-if="confirm.error.value" class="text-error text-sm">
          {{ confirm.error.value.message }}
        </p>
        <UButton
          label="Confirm"
          :loading="confirm.status.value === 'pending'"
          :disabled="code.join('').length < 6"
          @click="confirm.execute()" />
      </div>
      <div v-else class="flex flex-col gap-4">
        <UFormField label="Password" description="Confirm it's you.">
          <UInput v-model="password" type="password" autocomplete="current-password" />
        </UFormField>
        <p v-if="passwordAction.error.value" class="text-error text-sm">
          {{ passwordAction.error.value.message }}
        </p>
        <UButton
          :label="dialog === 'disable' ? 'Disable' : 'Continue'"
          :color="dialog === 'disable' ? 'error' : 'primary'"
          :loading="passwordAction.status.value === 'pending'"
          :disabled="!password"
          @click="passwordAction.execute()" />
      </div>
    </template>
  </UModal>

  <ProseH2>Passkeys</ProseH2>
  <USeparator />
  <AccountSetting
    title="Add a passkey"
    description="Sign in with Touch ID, Windows Hello, or a security key.">
    <UFieldGroup>
      <UInput v-model="passkeyName" placeholder="Name (optional)" />
      <UButton
        variant="subtle"
        color="neutral"
        icon="i-lucide-fingerprint"
        label="Add"
        :loading="addPasskey.status.value === 'pending'"
        @click="addPasskey.execute()" />
    </UFieldGroup>
  </AccountSetting>
  <p v-if="addPasskey.error.value" class="text-error text-sm">
    {{ addPasskey.error.value.message }}
  </p>
  <AccountSetting
    v-for="passkey in passkeys"
    :key="passkey.id"
    :title="passkey.name || 'Passkey'"
    :description="`Added ${date(passkey.createdAt)}`">
    <UButton
      variant="ghost"
      color="error"
      icon="i-lucide-trash"
      aria-label="Remove passkey"
      :loading="removePasskey.status.value === 'pending'"
      @click="removePasskey.execute(passkey.id)" />
  </AccountSetting>
</template>
