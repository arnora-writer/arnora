<script lang="ts">
  import { Button, Checkbox, Dialog, Notice, Select, StatGroup } from "$press/svelte";
  import {
    docxApi,
    docxImport,
    droppedNotes,
    isMarkdownPath,
    type DocxOptions,
    type DocxPreview,
    type HeadingRole,
  } from "./docxImport.svelte";

  const ROLE_OPTIONS: { value: HeadingRole; label: string }[] = [
    { value: "book_title", label: "Book title (names the project)" },
    { value: "part", label: "Part" },
    { value: "chapter", label: "Chapter" },
    { value: "scene", label: "Scene title" },
    { value: "text", label: "Keep as a subheading in the text" },
  ];

  const BLANK_OPTIONS = [
    { value: "0", label: "No, empty lines are just spacing" },
    { value: "1", label: "Yes, one empty line or more" },
    { value: "2", label: "Yes, two empty lines or more" },
  ];

  let open = $state(false);
  let path = $state<string | null>(null);
  let preview = $state<DocxPreview | null>(null);
  let options = $state<DocxOptions | null>(null);
  let loading = $state(false);
  let importing = $state(false);
  let error = $state("");
  let request = 0;

  const fileName = $derived(path ? (path.split(/[\\/]/).pop() ?? path) : "");
  const markdown = $derived(path ? isMarkdownPath(path) : false);
  const notes = $derived(preview ? droppedNotes(preview) : []);
  const blankHelper = $derived.by(() => {
    if (!preview) return "";
    const { single_blank_runs: one, multi_blank_runs: many } = preview;
    if (markdown) {
      if (one + many === 0)
        return "Paragraphs are separated by one empty line, as usual in Markdown.";
      return `Besides the usual empty line between paragraphs, found ${one} extra empty line${one === 1 ? "" : "s"} and ${many} run${many === 1 ? "" : "s"} of two or more.`;
    }
    if (one + many === 0) return "The file has no empty lines between paragraphs.";
    return `Found ${one} single empty line${one === 1 ? "" : "s"} and ${many} run${many === 1 ? "" : "s"} of two or more between paragraphs.`;
  });

  $effect(() => {
    const next = docxImport.path;
    if (next === path) return;
    path = next;
    preview = null;
    options = null;
    error = "";
    open = next !== null;
    if (next) void load(next, null);
  });

  async function load(file: string, next: DocxOptions | null) {
    const mine = ++request;
    loading = true;
    try {
      const result = await docxApi.preview(file, next);
      if (mine !== request) return;
      preview = result;
      options = result.options;
      error = "";
    } catch (e) {
      if (mine !== request) return;
      error = String(e);
    } finally {
      if (mine === request) loading = false;
    }
  }

  function change(update: Partial<DocxOptions>) {
    if (!path || !options) return;
    const next = { ...options, ...update };
    options = next;
    void load(path, next);
  }

  function setRole(level: number, role: string) {
    if (!options) return;
    change({ heading_roles: { ...options.heading_roles, [level]: role as HeadingRole } });
  }

  async function runImport() {
    if (!path) return;
    importing = true;
    try {
      const project = await docxApi.import(path, options);
      docxImport.finish(project);
    } catch (e) {
      error = `Couldn't import the document: ${e}`;
    } finally {
      importing = false;
    }
  }

  async function runOutlineImport() {
    if (!path) return;
    importing = true;
    try {
      const project = await docxApi.importOutline(path);
      docxImport.finish(project);
    } catch (e) {
      error = `Couldn't import the outline: ${e}`;
    } finally {
      importing = false;
    }
  }

  function cancel() {
    if (docxImport.path) docxImport.finish(null);
  }

  function levelHelper(count: number, examples: string[]) {
    const shown = examples.map((e) => `“${e}”`).join(", ");
    return `${count} found${shown ? `, such as ${shown}` : ""}.`;
  }
</script>

<Dialog
  bind:open
  wide
  title={markdown ? "Import a Markdown manuscript" : "Import a Word document"}
  subtitle={fileName ? `${fileName}. Check how its headings map to your book.` : ""}
  onClose={cancel}
>
  <div class="dx-body" data-testid="docx-import">
    {#if error}
      <Notice tone="error" title="Something went wrong" message={error} />
    {/if}
    {#if !preview && loading}
      <p class="ka-help">Reading the document…</p>
    {/if}
    {#if preview && options}
      <StatGroup
        items={[
          { label: "Parts", value: preview.part_count },
          { label: "Chapters", value: preview.chapter_count },
          { label: "Scenes", value: preview.scene_count },
          { label: "Words", value: preview.word_count },
        ]}
      />
      <p class="ka-help" data-testid="docx-summary">
        This file has {preview.chapter_count} chapter{preview.chapter_count === 1 ? "" : "s"} and {preview.scene_count}
        scene{preview.scene_count === 1 ? "" : "s"}. The project will be called “{preview.project_name}”.
      </p>

      <div class="dx-grid">
        {#each preview.levels as level (level.level)}
          <Select
            label={level.label}
            value={options.heading_roles[level.level] ?? level.role}
            options={ROLE_OPTIONS}
            helper={levelHelper(level.count, level.examples)}
            disabled={importing}
            onChange={(v) => setRole(level.level, v)}
          />
        {/each}
        <Select
          label="Do empty lines mark scene breaks?"
          value={String(options.blank_line_break)}
          options={BLANK_OPTIONS}
          helper={blankHelper}
          disabled={importing}
          onChange={(v) => change({ blank_line_break: Number(v) })}
        />
      </div>
      <p class="ka-help">
        {#if markdown}
          Lines such as ***, ---, # and ⁂ always start a new scene.
        {:else}
          Lines such as ***, # and ⁂, and paragraphs styled as a scene break, always start a new
          scene.
        {/if}
      </p>

      {#if preview.front_matter_paragraphs > 0}
        <Checkbox
          label="Keep the text before the first chapter"
          checked={options.keep_front_matter}
          disabled={importing}
          helper={`${preview.front_matter_paragraphs} paragraph${preview.front_matter_paragraphs === 1 ? "" : "s"} (${preview.front_matter_words} words), such as a title page or dedication. Arnora Writer builds front matter for each edition, so this is usually left off.`}
          onChange={(v) => change({ keep_front_matter: v })}
        />
      {/if}

      {#if notes.length > 0}
        <ul class="dx-notes" aria-label="What the import leaves out">
          {#each notes as note (note)}<li class="ka-help">{note}</li>{/each}
        </ul>
      {/if}

      <ol class="dx-chapters" aria-label="Chapters to import">
        {#each preview.chapters as chapter, i (i)}
          <li class:dx-part={chapter.is_part}>
            <span class="dx-title">{chapter.title}</span>
            {#if !chapter.is_part}
              <span class="dx-meta"
                >{chapter.scene_count} scene{chapter.scene_count === 1 ? "" : "s"} · {chapter.word_count.toLocaleString()}
                words</span
              >
            {/if}
          </li>
        {/each}
      </ol>
    {/if}
  </div>
  {#snippet footer()}
    <Button variant="ghost" disabled={importing} onclick={() => (open = false)}>Cancel</Button>
    {#if markdown}
      <Button
        variant="ghost"
        disabled={importing}
        onclick={runOutlineImport}
        data-testid="docx-import-outline"
      >
        Import as an outline instead
      </Button>
    {/if}
    <Button
      busy={importing}
      disabled={!preview || loading || preview.chapter_count === 0}
      onclick={runImport}
    >
      Import
    </Button>
  {/snippet}
</Dialog>

<style>
  .dx-body {
    display: grid;
    gap: var(--space-s);
  }
  .dx-grid {
    display: grid;
    gap: var(--space-s);
  }
  .dx-notes {
    margin: 0;
    padding-inline-start: var(--space-m);
  }
  .dx-chapters {
    margin: 0;
    padding: 0;
    list-style: none;
    max-height: 16rem;
    overflow-y: auto;
    border-block: 1px solid var(--color-border);
  }
  .dx-chapters li {
    display: flex;
    justify-content: space-between;
    gap: var(--space-s);
    padding-block: var(--space-2xs);
    padding-inline-start: var(--space-m);
  }
  .dx-chapters li.dx-part {
    padding-inline-start: 0;
    font-weight: 600;
  }
  .dx-meta {
    color: var(--color-text-muted);
    white-space: nowrap;
  }
</style>
