<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-License-Identifier: AGPL-3.0-or-later
-->

<script setup lang="ts">
  import type { AuthFormField, FormSubmitEvent } from "@nuxt/ui";
  import { z } from "zod";

  import { runWithSessionRefresh, useAction, useAuthClient } from "#imports";

  const route = useRoute();
  const config = useRuntimeConfig().public.auth;

  const useBackupCode = ref(false);

  const verify = useAction((input: { code: string; trustDevice: boolean }) =>
    runWithSessionRefresh(() => {
      const client = useAuthClient()!;
      return useBackupCode.value
        ? client.twoFactor.verifyBackupCode(input)
        : client.twoFactor.verifyTotp(input);
    }),
  );

  const expired = computed(() => verify.error.value?.code === "INVALID_TWO_FACTOR_COOKIE");
  const error = computed(() => (expired.value ? "" : (verify.error.value?.message ?? "")));

  const fields = computed<AuthFormField[]>(() => [
    useBackupCode.value
      ? {
          name: "code",
          type: "text" as const,
          label: "Backup code",
          placeholder: "xxxxx-xxxxx",
          required: true,
        }
      : {
          name: "code",
          type: "otp" as const,
          label: "Authenticator code",
          length: 6,
          otp: true,
          required: true,
        },
    { name: "trustDevice", type: "checkbox" as const, label: "Trust this device for 30 days" },
  ]);

  const schema = computed(() =>
    z.object({
      code: useBackupCode.value
        ? z.string("Enter a backup code").min(1, "Enter a backup code")
        : z.array(z.string()).length(6, "Enter the 6-digit code"),
      trustDevice: z.boolean().optional(),
    }),
  );
  type Schema = z.infer<typeof schema>;

  const destination = computed(() => {
    const redirect = route.query[config.redirectQueryKey];
    const safe =
      typeof redirect === "string" && redirect.startsWith("/") && !redirect.startsWith("//");
    return safe ? redirect : (config.redirects.authenticated ?? "/");
  });

  async function onSubmit(payload: FormSubmitEvent<Schema>) {
    const { code, trustDevice = false } = payload.data;
    await verify.execute({ code: Array.isArray(code) ? code.join("") : code, trustDevice });
    if (verify.status.value === "success") {
      await navigateTo(destination.value);
    }
  }

  useHead({
    title: "Two-factor authentication",
    titleTemplate: "%s",
  });
</script>

<template>
  <UAuthForm
    title="Two-factor authentication"
    :description="
      useBackupCode
        ? 'Enter one of your backup codes.'
        : 'Enter the code from your authenticator app.'
    "
    :fields="fields"
    :schema="schema"
    :loading="verify.status.value === 'pending'"
    :submit="{ label: 'Continue' }"
    @submit="onSubmit">
    <template #validation>
      <UAlert
        v-if="expired"
        color="warning"
        variant="subtle"
        title="Your sign-in expired"
        description="Sign in again to get a new code."
        :actions="[{ label: 'Sign in', to: { path: '/auth/sign-in', query: route.query } }]" />
      <p v-else-if="error" class="text-sm text-red-500">{{ error }}</p>
    </template>

    <template #footer>
      <UButton
        variant="link"
        :label="useBackupCode ? 'Use your authenticator app instead' : 'Use a backup code instead'"
        @click="useBackupCode = !useBackupCode" />
    </template>
  </UAuthForm>
</template>
