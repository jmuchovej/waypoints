<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-FileCopyrightText: 2024 rahulv.dev
  SPDX-License-Identifier: AGPL-3.0-or-later

  Portions derived from Inspira UI (https://github.com/unovue/inspira-ui, eec920b),
  Copyright (c) 2024 rahulv.dev, licensed MIT; see third-party/LICENSE-inspira-ui.
-->

<script lang="ts" setup>
  import { cn } from "tailwind-variants";
  defineProps({
    count: {
      type: Number,
      default: 20,
    },
    class: String,
  });
</script>

<template>
  <div :class="cn(`h-full`, $props.class)">
    <div class="relative h-full w-full">
      <span
        v-for="index in count"
        :key="`meteor ${index}`"
        :style="{
          top: 0,
          left: `${Math.floor(Math.random() * (400 - -400) + -400)}px`,
          animationDelay: `${Math.random() * (0.8 - 0.2) + 0.2}s`,
          animationDuration: `${Math.floor(Math.random() * (10 - 2) + 2)}s`,
        }"
        :class="
          cn(
            `animate-meteor`,
            `absolute h-0.5 w-0.5 rotate-45 rounded-[9999px]`,
            `bg-slate-500 shadow-[0_0_0_1px_#ffffff10]`,
            `before:absolute before:top-1/2 before:h-px before:w-[50px] before:-translate-y-[50%] before:transform before:bg-linear-to-r before:from-[#64748b] before:to-transparent before:content-['']`,
          )
        " />
    </div>
  </div>
</template>

<style scoped>
  @keyframes meteor {
    0% {
      transform: rotate(215deg) translateX(0);
      opacity: 1;
    }
    70% {
      opacity: 1;
    }
    100% {
      transform: rotate(215deg) translateX(-500px);
      opacity: 0;
    }
  }

  .animate-meteor {
    animation: meteor 5s linear infinite;
  }
</style>
