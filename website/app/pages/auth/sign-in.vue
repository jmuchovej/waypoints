<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-License-Identifier: AGPL-3.0-or-later
-->

<script setup lang="ts">
  import type { FormSubmitEvent, AuthFormField } from "@nuxt/ui";
  import { z } from "zod";

  const signInEmail = useSignIn("email");
  const signInSocial = useSignIn("social");

  const route = useRoute();
  const isSignUp = computed(() => route.path.includes("signup"));

  const loading = computed(
    () => signInEmail.status.value === "pending" || signInSocial.status.value === "pending",
  );
  const error = computed(
    () => signInEmail.error.value?.message ?? signInSocial.error.value?.message ?? "",
  );

  const fields: AuthFormField[] = [
    {
      name: "email",
      type: "email" as const,
      label: "Email",
      placeholder: "you@example.com",
      required: true,
    },
    {
      name: "password",
      type: "password" as const,
      label: "Password",
      placeholder: "••••••••",
      required: true,
    },
  ];

  const providers = [
    {
      label: "GitHub",
      icon: "i-simple-icons-github",
      onClick: () => signInSocial.execute({ provider: "github" }),
    },
  ];

  const schema = z.object({
    email: z.email("Invalid email"),
    password: z.string("Password is required").min(8, "Must be at least 8 characters"),
  });
  type Schema = z.infer<typeof schema>;

  async function onSubmit(payload: FormSubmitEvent<Schema>) {
    const { email = "", password = "" } = payload.data;
    await signInEmail.execute({ email, password });
  }

  useHead({
    title: "Sign in to Waypoints",
    titleTemplate: "%s",
  });
</script>

<template>
  <UAuthForm
    title="Sign in to Waypoints"
    :fields="fields"
    :providers="providers"
    :schema="schema"
    :loading="loading"
    :submit="{ label: 'Sign in' }"
    @submit="onSubmit">
    <template #description>
      <p class="text-sm">
        Don't have an account?
        <ULink to="/auth/sign-up">Sign up</ULink>
      </p>
    </template>

    <template #validation>
      <p v-if="error" class="text-sm text-red-500">{{ error }}</p>
    </template>

    <template #footer>
      By signing in, you agree to our
      <ULink to="/legal/terms-of-service">Terms of Service</ULink>
      and <ULink to="/legal/privacy-policy">Privacy Policy</ULink>.
    </template>
  </UAuthForm>
</template>
