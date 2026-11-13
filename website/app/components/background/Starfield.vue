<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-FileCopyrightText: 2024 rahulv.dev
  SPDX-License-Identifier: AGPL-3.0-or-later

  Portions derived from Inspira UI (https://github.com/unovue/inspira-ui, eec920b),
  Copyright (c) 2024 rahulv.dev, licensed MIT; see third-party/LICENSE-inspira-ui.
-->

<script lang="ts">
  import type { AppConfig } from "@nuxt/schema";
  import type { SpringOptions } from "motion-v";

  export type StarfieldColor = Exclude<keyof AppConfig["ui"]["colors"], "neutral">;

  export interface StarfieldProps {
    /** Stars across all three layers, split 5:2:1 from the far layer to the near one. */
    count?: number;
    /** Seconds for the near layer to drift one field height; the others take 2× and 3×. */
    speed?: number;
    /** The Nuxt UI semantic colour the layers are mixed from. */
    color?:
      | StarfieldColor
      | {
          layer1: StarfieldColor;
          layer2: StarfieldColor;
          layer3: StarfieldColor;
        };
    /** Cursor parallax factor; `false` turns it off. */
    parallax?: number | false;
    transition?: SpringOptions;
    /** Fixes the star positions; defaults to the route path so server and client agree. */
    seed?: string;
    class?: string;
  }
</script>

<script setup lang="ts">
  import { motion, useMotionValue, useSpring } from "motion-v";
  import seedrandom from "seedrandom";
  import { cn } from "tailwind-variants";

  const props = withDefaults(defineProps<StarfieldProps>(), {
    count: 1600,
    speed: 50,
    color: "primary" as StarfieldColor,
    parallax: 0.05,
    transition: () => ({ stiffness: 50, damping: 20 }),
    seed: undefined,
    class: undefined,
  });

  defineSlots<{ default?: () => unknown }>();

  const route = useRoute();
  const seed = computed(() => props.seed ?? route.path);

  const layers = computed(() => {
    const rng = seedrandom(seed.value);

    // set the starfield in a `${FIELD}px` div that repeats itself, so it loops
    // without a seam. this will spread them `±${FIELD}px` around a centerline.
    const FIELD = 2000;

    // layered from far-to-near. farther layers mix more background and move
    // more slowly.
    const LAYERS = [
      { share: 5 / 8, size: 1, drift: 3, mix: 60 },
      { share: 2 / 8, size: 2, drift: 2, mix: 35 },
      { share: 1 / 8, size: 3, drift: 1, mix: 0 },
    ];

    return LAYERS.map((layer, index) => {
      const stars = Math.round(props.count * layer.share);
      const shadows: string[] = [];
      for (let i = 0; i < stars; i++) {
        const x = Math.floor(rng() * 2 * FIELD) - FIELD;
        const y = Math.floor(rng() * FIELD);
        shadows.push(`${x}px ${y}px var(--layer-color)`);
      }
      let color = props.color[`layer${index + 1}`] ?? props.color;
      return {
        key: index,
        style: {
          "--layer-size": `${layer.size}px`,
          "--layer-drift": `${props.speed * layer.drift}s`,
          "--layer-shadow": shadows.join(", "),
          "--layer-color": `color-mix(in oklch, var(--ui-${color}), var(--ui-bg) ${layer.mix}%)`,
        },
      };
    });
  });

  const offsetX = useMotionValue(0);
  const offsetY = useMotionValue(0);
  const springX = useSpring(offsetX, props.transition);
  const springY = useSpring(offsetY, props.transition);

  function onPointerMove(event: PointerEvent) {
    if (props.parallax === false) return;
    offsetX.set(-(event.clientX - window.innerWidth / 2) * props.parallax);
    offsetY.set(-(event.clientY - window.innerHeight / 2) * props.parallax);
  }
</script>

<template>
  <div :class="cn('relative h-full overflow-hidden', props.class)" @pointermove="onPointerMove">
    <motion.div class="star-sky absolute inset-0" :style="{ x: springX, y: springY }">
      <div
        v-for="layer in layers"
        :key="layer.key"
        class="star-layer absolute top-0 left-1/2 h-[2000px] w-0"
        :style="layer.style">
        <div class="star-field absolute rounded-full" />
        <div class="star-field absolute top-[2000px] rounded-full" />
      </div>
    </motion.div>

    <slot />
  </div>
</template>

<style scoped>
  .star-layer {
    animation: starfield-drift var(--layer-drift) linear infinite;
    will-change: transform;
  }

  .star-field {
    width: var(--layer-size);
    height: var(--layer-size);
    box-shadow: var(--layer-shadow);
  }

  /* Only the sky fades at the edges; slot content is outside this element. */
  .star-sky {
    mask-image: linear-gradient(to bottom, transparent, black 12%, black 88%, transparent);
  }

  @keyframes starfield-drift {
    to {
      transform: translateY(-2000px);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .star-layer {
      animation: none;
    }
  }
</style>
