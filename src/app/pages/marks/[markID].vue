<!--
  SPDX-FileCopyrightText: 2026 John Muchovej
  SPDX-License-Identifier: AGPL-3.0-or-later
-->

<script setup lang="ts">
  import type {
    Mark,
    Landmark,
    FeatureID,
    Reading,
    RichText,
    Chart,
  } from "@waypoints/domain";

  import { Document, RichTextEditor, DocumentReadingsTable } from "#components";
  import { ipc, listen } from "#imports";

  definePageMeta({ layout: "app" });

  const log = createLogger("marks:[markID]");

  const route = useRoute();
  const markID = route.params.markID as string;

  const loading = ref(true);
  const error = ref<string | null>(null);
  const rawMark = ref<Mark | null>(null);
  const showDebug = ref(false);

  const landmark = computed<Landmark | null>(() => {
    const data = rawMark.value?.data;
    if (!data || data.mark !== "landmark") return null;
    return data;
  });

  const titleRichText = computed<RichText>(() => {
    return landmark.value?.title ?? { plain_text: "", segments: [] };
  });

  const titlePlaceholder = computed(() => {
    const chartId = landmark.value?.chart;
    if (!chartId) return "Untitled";
    // ChartID is like "builtin.page" — extract the display name and capitalize
    const name = chartId.replace(/^builtin\./, "");
    return `Untitled ${name.charAt(0).toUpperCase()}${name.slice(1)}`;
  });

  const chart = ref<Chart | null>(null);

  async function loadChart(chartId: string) {
    try {
      chart.value = await ipc.charts.get(chartId);
    } catch (e) {
      log.error("chart_get failed:", e);
      chart.value = null;
    }
  }

  watch(
    () => landmark.value?.chart,
    (chartId) => {
      if (chartId) loadChart(chartId);
      else chart.value = null;
    },
    { immediate: true },
  );

  async function onReadingUpdate(featureId: FeatureID, reading: Reading) {
    log.info("onReadingUpdate", { featureId, reading });
    try {
      rawMark.value = await ipc.editor.updateReading(
        markID,
        featureId,
        reading,
      );
      log.info("onReadingUpdate → rawMark updated", rawMark.value);
    } catch (e) {
      log.error("editor_update_mark_reading failed:", e);
    }
  }

  async function load() {
    loading.value = true;
    error.value = null;

    try {
      const marks = await ipc.editor.listMarks();
      const mark = marks.find((m) => m.id === markID);
      if (!mark) {
        error.value = `Mark "${markID}" not found`;
        return;
      }

      rawMark.value = mark;
      await setNativeTitle(titleRichText.value.plain_text);
    } catch (e) {
      error.value = e instanceof Error ? e.message : String(e);
    } finally {
      loading.value = false;
    }
  }

  onMounted(load);

  function onTitleUpdate(richText: RichText) {
    ipc.editor.updateTitle(markID, richText).catch((e) => {
      log.error("editor_update_mark_title failed:", e);
    });
  }

  const docBodyRef = ref<InstanceType<typeof Document> | null>(null);

  /** Title → Document: Enter, ArrowDown, ArrowRight at end */
  function onTitleKeyDown(e: KeyboardEvent): boolean {
    if (e.key === "Enter" || e.key === "ArrowDown") {
      e.preventDefault();
      focusFirstBlockOrCreate();
      return true;
    }
    return false;
  }

  async function focusFirstBlockOrCreate() {
    const doc = docBodyRef.value;
    if (!doc) return;
    const blocks = doc.blocks;
    if (blocks.length > 0) {
      doc.orchestrator.focus.focusBlock(blocks[0]!.id, "start");
    } else {
      await doc.orchestrator.onCreateFirstBlock();
    }
  }

  /** Document → Title: ArrowLeft at start, ArrowUp on first line */
  function onDocExitTop() {
    // Focus the title editor's ProseMirror at the end
    const titleEl = document.querySelector(
      ".landmark-title .ProseMirror",
    ) as HTMLElement | null;
    if (titleEl) {
      titleEl.focus();
      // Move cursor to end
      const sel = window.getSelection();
      if (sel) {
        sel.selectAllChildren(titleEl);
        sel.collapseToEnd();
      }
    }
  }

  const uiPanel = {
    body: "p-0 sm:p-0",
  };
</script>

<template>
  <AppHeader :tabs="[]" :title="titleRichText" />

  <div class="editor-layout flex-1 overflow-y-auto pt-8">
    <div class="editor-content landmark-title text-3xl font-bold">
      <USkeleton v-if="loading" class="min-h-8 w-full" />
      <RichTextEditor
        v-else-if="landmark"
        :rich-text="titleRichText"
        :on-update="onTitleUpdate"
        :placeholder="titlePlaceholder"
        :on-key-down="onTitleKeyDown" />
    </div>

    <div v-if="landmark && chart" class="editor-content">
      <DocumentReadingsTable
        :chart="chart"
        :readings="landmark.readings"
        :on-update="onReadingUpdate" />
    </div>

    <USeparator class="editor-content border-default my-4" />

    <div class="editor-content">
      <Document
        ref="docBodyRef"
        :landmark-id="markID"
        :on-exit-top="onDocExitTop" />
    </div>
  </div>
</template>
