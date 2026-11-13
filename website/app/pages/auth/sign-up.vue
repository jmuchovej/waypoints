<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-License-Identifier: AGPL-3.0-or-later
-->

<script setup lang="ts">
  import type { FormSubmitEvent, AuthFormField } from "@nuxt/ui";
  import { z } from "zod";

    const signInSocial = useSignIn("social");
    const signUpEmail = useSignUp("email");

    const route = useRoute();

    const loading = computed(
      () => signUpEmail.status.value === "pending" || signInSocial.status.value === "pending",
    );
    const error = computed(
      () => signUpEmail.error.value?.message ?? signInSocial.error.value?.message ?? "",
    );

    const fields: AuthFormField[] = [
      {
        name: "name",
        type: "text" as const,
        label: "Name",
        placeholder: "Your name",
        required: true,
      },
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
      name: z.name("Please provide a name to call you."),
      email: z.email("Invalid email"),
      password: z.string("Password is required").min(8, "Must be at least 8 characters")),
    });
    type Schema = z.infer<typeof schema>;

    async function onSubmit(payload: FormSubmitEvent<Schema>) {
      const { name = "", email = "", password = "" } = payload.data;
      await signUpEmail.execute({ name, email, password });
    }

    useHead({
      title: "Sign up for Waypoints",
      titleTemplate: "%s",
    });
</script>

<template>
  <div class="flex justify-center py-16 sm:py-24">
    <UPageCard class="w-full max-w-md">
      <UAuthForm
        title="Create an account"
        description="Get started with Waypoints."
        :fields="fields"
        :providers="providers"
        :schema="schema"
        :loading="loading"
        :submit="{ label: 'Sign up' }"
        @submit="onSubmit">
        <template #validation>
          <p v-if="error" class="text-sm text-red-500">{{ error }}</p>
        </template>

        <template #footer>
          <p class="text-muted text-center text-sm">
            Already have an account?
            <NuxtLink to="/auth/sign-in" class="text-primary hover:underline">Sign in</NuxtLink>
          </p>
        </template>
      </UAuthForm>
    </UPageCard>
  </div>
</template>
