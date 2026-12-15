<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-License-Identifier: AGPL-3.0-or-later
-->

<script setup lang="ts">
  import { Block } from "#components";
  import {
    BlockOrchestratorKey,
    type OrchestratorContext,
    type ContentNode,
  } from "#imports";

  defineOptions({ inheritAttrs: false });

  const props = defineProps<{ block: ContentNode<"blockquote"> }>();

  const orchestrator = inject<OrchestratorContext>(BlockOrchestratorKey);

  const isGroupActive = computed(() => {
    if (!orchestrator) return false;
    return orchestrator.focus.groupID.value === props.block.id;
  });

  provide("group-active", isGroupActive);
  const compoundDepth = computed(() => props.block.depth);
  provide("compound-parent-depth", compoundDepth);

  /**
   * All descendants of this compound block — rendered flat with depth-based
   * indentation, matching the same pattern DocumentBody uses at the root
   * level.
   */
  const childBlocks = computed(() => {
    if (!orchestrator) return [];
    const allBlocks = orchestrator.blocks.value;
    const descendants = new Set<string>();

    // Collect all descendants by propagating through parent chains
    for (const b of allBlocks) {
      if (b.parent_id === props.block.id) {
        descendants.add(b.id);
      } else if (descendants.has(b.parent_id ?? "")) {
        descendants.add(b.id);
      }
    }

    return allBlocks.filter((b) => descendants.has(b.id));
  });
</script>

<template>
  <div class="prefix" />
  <div class="body">
    <Block v-for="child in childBlocks" :key="child.id" :block="child" />
    <p v-if="childBlocks.length === 0" class="text-dimmed text-sm italic"
      >Empty quote</p
    >
  </div>
</template>
