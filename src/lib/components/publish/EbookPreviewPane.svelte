<script lang="ts">
  import { TriangleAlert } from "lucide-svelte";
  import type { Edition, IrBook, MatterItem, PresetSettings } from "./types";
  import { publishApi } from "./api";
  import { EBOOK_DEVICES, deviceWidth } from "./model";
  import { ebookDocument } from "./ebookPreview";

  let {
    projectId,
    edition,
    matter,
    settings,
    author,
  }: {
    projectId: string;
    edition: Edition;
    matter: MatterItem[];
    settings: PresetSettings;
    author: string;
  } = $props();

  let device = $state("ereader");
  let book = $state<IrBook | null>(null);
  let error = $state<string | null>(null);

  $effect(() => {
    const id = projectId;
    let current = true;
    publishApi
      .getBookIr(id)
      .then((ir) => {
        if (current) book = ir;
      })
      .catch((e) => {
        if (current) error = String(e);
      });
    return () => {
      current = false;
    };
  });

  const html = $derived(book ? ebookDocument({ book, edition, matter, settings, author }) : "");
</script>

<div class="ep">
  <div class="ep-tools">
    <div class="ka-segment-track" role="group" aria-label="Device width">
      {#each EBOOK_DEVICES as d (d.value)}
        <button
          type="button"
          class="ka-segment"
          class:ka-selected={device === d.value}
          aria-pressed={device === d.value}
          onclick={() => (device = d.value)}>{d.label}</button
        >
      {/each}
    </div>
    <span class="ep-note">A plain reading preview. Retail EPUB styling and export come next.</span>
  </div>
  {#if error}
    <div class="ka-empty od-stack ep-empty" role="alert">
      <TriangleAlert class="w-7 h-7" aria-hidden="true" />
      <h4>The preview couldn't load the book</h4>
      <p>{error}</p>
    </div>
  {:else}
    <div class="ep-desk">
      <iframe
        title="Ebook preview"
        sandbox=""
        srcdoc={html}
        style:width={`${deviceWidth(device)}px`}
      ></iframe>
    </div>
  {/if}
</div>

<style>
  .ep-tools .ka-segment {
    white-space: nowrap;
  }
  .ep {
    flex: 1 1 auto;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
  .ep-tools {
    flex: none;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2xs) var(--space-s);
    padding: 0 var(--space-m) var(--space-s);
  }
  .ep-note {
    font: var(--text-small) / 1.5 var(--font-ui);
    color: var(--color-text-muted);
  }
  .ep-empty {
    flex: 1;
    padding: var(--space-l) var(--space-m);
  }
  .ep-desk {
    flex: 1 1 auto;
    min-height: 0;
    display: flex;
    justify-content: center;
    padding: var(--space-m);
    border-top: var(--border-hair);
    overflow: auto;
  }
  .ep-desk iframe {
    color-scheme: light;
    max-width: 100%;
    height: 100%;
    min-height: 480px;
    border: 0;
    border-radius: var(--radius-l);
    background: var(--color-prose-bg);
    box-shadow: var(--shadow-prose);
  }
</style>
