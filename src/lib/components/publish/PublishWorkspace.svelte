<script lang="ts">
  import { onDestroy, onMount, untrack } from "svelte";
  import { revealItemInDir } from "@tauri-apps/plugin-opener";
  import { Button, Field, Notice } from "$press/svelte";
  import { BookOpen, Download, FileText, Loader2, Plus, X } from "lucide-svelte";
  import { save } from "../../utils/nativeDialog";
  import { saveProseBefore } from "../../utils/proseFlush";
  import type {
    CoverSpecReport,
    Edition,
    EditionKind,
    EpubReport,
    MatterItem,
    PenNameProfile,
    PreflightIssue,
    Preset,
    PrintPreview,
    PrintReport,
  } from "./types";
  import { publishApi } from "./api";
  import {
    EDITION_KINDS,
    coverSummary,
    debounce,
    ebookIssues,
    errorCount,
    isPrint,
    kindInfo,
    uniqueEditionName,
  } from "./model";
  import BookSetupSection from "./BookSetupSection.svelte";
  import MatterSection from "./MatterSection.svelte";
  import DesignSection from "./DesignSection.svelte";
  import PageSection from "./PageSection.svelte";
  import PrintPreviewPane from "./PrintPreviewPane.svelte";
  import EbookPreviewPane from "./EbookPreviewPane.svelte";
  import PreflightPanel from "./PreflightPanel.svelte";

  let {
    projectId,
    projectTitle,
    onClose,
  }: {
    projectId: string;
    projectTitle: string;
    /** Kept for callers; the backend resolves the author itself. */
    projectAuthor: string | null;
    onClose: () => void;
  } = $props();

  type SectionId = "setup" | "matter" | "design" | "page";
  const SECTIONS: { id: SectionId; label: string; description: string; printOnly?: boolean }[] = [
    { id: "setup", label: "Book setup", description: "Pen name, title, series, ISBN" },
    { id: "matter", label: "Matter", description: "Front and back pages, in order" },
    { id: "design", label: "Design", description: "Preset, fonts, chapter openers" },
    { id: "page", label: "Page", description: "Trim, paper, margins, text flow", printOnly: true },
  ];

  let loading = $state(true);
  let loadError = $state<string | null>(null);
  let editions = $state<Edition[]>([]);
  let presets = $state<Preset[]>([]);
  let profiles = $state<PenNameProfile[]>([]);
  let matter = $state<MatterItem[]>([]);
  let selectedId = $state<string | null>(null);
  let section = $state<SectionId>("setup");
  let message = $state<{ tone: "error" | "success"; text: string } | null>(null);
  let revision = $state(0);
  let saving = $state(false);
  let facts = $state<PrintPreview | null>(null);
  let previewError = $state<string | null>(null);
  let exporting = $state(false);
  let report = $state<PrintReport | null>(null);
  let epubReport = $state<EpubReport | null>(null);
  let ebookPreflight = $state<PreflightIssue[]>([]);
  let coverReport = $state<CoverSpecReport | null>(null);
  let confirmDelete = $state(false);
  let adding = $state(false);

  const edition = $derived(editions.find((e) => e.id === selectedId) ?? editions[0] ?? null);
  const print = $derived(edition ? isPrint(edition.kind) : false);
  const sections = $derived(SECTIONS.filter((s) => print || !s.printOnly));
  const activeSection = $derived(sections.find((s) => s.id === section) ?? sections[0]);

  function fail(text: string) {
    message = { tone: "error", text };
  }

  async function load() {
    loading = true;
    loadError = null;
    try {
      await saveProseBefore(projectId, "publishing").catch(() => {});
      const [e, p, pr, m] = await Promise.all([
        publishApi.listEditions(projectId),
        publishApi.listPresets(),
        publishApi.listPenNameProfiles(),
        publishApi.listMatterItems(projectId),
      ]);
      editions = e;
      presets = p;
      profiles = pr;
      matter = m;
      selectedId = e[0]?.id ?? null;
    } catch (error) {
      loadError = String(error);
    } finally {
      loading = false;
    }
  }

  onMount(() => {
    void load();
  });

  // ---- Edition edits: apply at once, save after a pause ----

  let edits = 0;
  const saveEdition = debounce(async (id: string) => {
    const draft = editions.find((e) => e.id === id);
    if (!draft) return;
    const started = edits;
    saving = true;
    try {
      const stored = await publishApi.updateEdition($state.snapshot(draft) as Edition);
      // Keep what the writer typed while the save was in flight.
      if (edits === started) editions = editions.map((e) => (e.id === id ? stored : e));
      revision++;
    } catch (error) {
      fail(`Couldn't save ${draft.name}: ${error}`);
    } finally {
      saving = false;
    }
  }, 500);
  onDestroy(() => saveEdition.flush());

  function change(patch: Partial<Edition>) {
    if (!edition) return;
    const id = edition.id;
    edits++;
    report = null;
    epubReport = null;
    coverReport = null;
    editions = editions.map((e) => (e.id === id ? { ...e, ...patch } : e));
    saveEdition(id);
  }

  function select(id: string) {
    if (id === edition?.id) return;
    saveEdition.flush();
    selectedId = id;
    confirmDelete = false;
    report = null;
    epubReport = null;
    coverReport = null;
    ebookPreflight = [];
    facts = null;
    previewError = null;
  }

  async function addEdition(kind: EditionKind) {
    adding = false;
    saveEdition.flush();
    try {
      const created = await publishApi.createEdition(
        projectId,
        uniqueEditionName(kind, editions),
        kind
      );
      editions = [...editions, created];
      select(created.id);
    } catch (error) {
      fail(`Couldn't add the edition: ${error}`);
    }
  }

  async function deleteEdition() {
    if (!edition) return;
    const gone = edition;
    saveEdition.cancel();
    try {
      await publishApi.deleteEdition(gone.id);
      editions = editions.filter((e) => e.id !== gone.id);
      selectedId = editions[0]?.id ?? null;
      confirmDelete = false;
      // Matter shown only in that edition keeps its other editions.
      matter = await publishApi.listMatterItems(projectId);
    } catch (error) {
      fail(`Couldn't delete ${gone.name}: ${error}`);
    }
  }

  function profilesChanged(next: PenNameProfile[], selectId?: string | null) {
    profiles = next;
    if (selectId !== undefined && edition && selectId !== edition.pen_name_profile_id) {
      change({ pen_name_profile_id: selectId });
    } else {
      revision++;
    }
  }

  function matterChanged(items: MatterItem[], saved = false) {
    matter = items;
    if (saved) revision++;
  }

  // ---- Export ----

  function fileName(e: Edition, extension: "pdf" | "epub", suffix = ""): string {
    const title = (e.title?.trim() || projectTitle).replace(/[\\/:*?"<>|]+/g, "").trim();
    return `${title || "Book"} - ${e.name}${suffix}.${extension}`;
  }

  async function exportPdf() {
    if (!edition) return;
    saveEdition.flush();
    message = null;
    try {
      const path = await save({
        defaultPath: fileName(edition, "pdf"),
        filters: [{ name: "PDF", extensions: ["pdf"] }],
      });
      if (!path) return;
      exporting = true;
      report = await publishApi.exportPrintPdf(edition.id, path);
    } catch (error) {
      fail(`Couldn't export the PDF: ${error}`);
    } finally {
      exporting = false;
    }
  }

  async function exportCoverSpec() {
    if (!edition) return;
    saveEdition.flush();
    message = null;
    try {
      const path = await save({
        defaultPath: fileName(edition, "pdf", " - Cover spec"),
        filters: [{ name: "PDF", extensions: ["pdf"] }],
      });
      if (!path) return;
      exporting = true;
      coverReport = await publishApi.exportCoverSpec(edition.id, path);
    } catch (error) {
      fail(`Couldn't export the cover spec: ${error}`);
    } finally {
      exporting = false;
    }
  }

  async function exportEpub() {
    if (!edition) return;
    saveEdition.flush();
    message = null;
    try {
      const path = await save({
        defaultPath: fileName(edition, "epub"),
        filters: [{ name: "EPUB", extensions: ["epub"] }],
      });
      if (!path) return;
      exporting = true;
      epubReport = await publishApi.exportEpub(edition.id, path);
    } catch (error) {
      fail(`Couldn't export the EPUB: ${error}`);
    } finally {
      exporting = false;
    }
  }

  function reveal(path: string) {
    revealItemInDir(path).catch((error) => fail(`Couldn't show the file: ${error}`));
  }

  // ---- Dialog ----

  function mountDialog(node: HTMLDialogElement) {
    const previous = document.activeElement as HTMLElement | null;
    node.showModal();
    return {
      destroy() {
        node.close();
        previous?.focus();
      },
    };
  }

  function close() {
    saveEdition.flush();
    onClose();
  }

  // Live preflight follows the preview; after an export, what it reported.
  const issues = $derived(
    print ? (facts?.preflight ?? report?.preflight ?? []) : ebookIssues(ebookPreflight, epubReport)
  );
  const blocking = $derived(errorCount(print ? (facts?.preflight ?? []) : ebookPreflight));
  const savedPath = $derived(print ? report?.path : epubReport?.path);
  const initialTitle = untrack(() => projectTitle);
</script>

<dialog
  use:mountDialog
  aria-labelledby="publish-workspace-title"
  class="publish-workspace app-dialog-surface"
  data-testid="publish-workspace"
  aria-busy={exporting || undefined}
  oncancel={(event) => {
    event.preventDefault();
    if (!exporting) close();
  }}
>
  <header class="pw-appbar">
    <div class="pw-title">
      <h3 id="publish-workspace-title">Publish</h3>
      <span class="pw-meta">{initialTitle}</span>
    </div>
    {#if editions.length}
      <div class="ka-tablist pw-editions" role="tablist" aria-label="Editions">
        {#each editions as e (e.id)}
          <button
            type="button"
            role="tab"
            aria-selected={e.id === edition?.id}
            tabindex={e.id === edition?.id ? 0 : -1}
            onclick={() => select(e.id)}
            ><span>{e.name}</span>{#if kindInfo(e.kind).label !== e.name}<small
                >{kindInfo(e.kind).label}</small
              >{/if}</button
          >
        {/each}
      </div>
    {/if}
    <div class="pw-appbar-actions">
      {#if editions.length}
        <div class="pw-add">
          <Button variant="ghost" aria-expanded={adding} onclick={() => (adding = !adding)}
            ><Plus class="w-5 h-5" aria-hidden="true" />Add edition</Button
          >
          {#if adding}
            <ul class="pw-menu" aria-label="Edition type">
              {#each EDITION_KINDS as k (k.kind)}
                <li>
                  <button type="button" onclick={() => addEdition(k.kind)}
                    ><span>{k.label}</span><small>{k.description}</small></button
                  >
                </li>
              {/each}
            </ul>
          {/if}
        </div>
      {/if}
      <button
        type="button"
        class="ka-button ka-button--ghost ka-icon-button"
        aria-label="Close Publish"
        disabled={exporting}
        onclick={close}><X class="w-5 h-5" aria-hidden="true" /></button
      >
    </div>
  </header>

  {#if message}
    <div class="pw-message">
      <Notice
        tone={message.tone}
        title={message.tone === "error" ? "Something went wrong" : "Done"}
        message={message.text}
      >
        <div><Button variant="ghost" onclick={() => (message = null)}>Dismiss</Button></div>
      </Notice>
    </div>
  {/if}

  {#if loading}
    <div class="ka-empty od-stack pw-empty" role="status">
      <Loader2 class="w-7 h-7" aria-hidden="true" />
      <h4>Opening Publish</h4>
    </div>
  {:else if loadError}
    <div class="ka-empty od-stack pw-empty" role="alert">
      <h4>Publish couldn't open</h4>
      <p>{loadError}</p>
      <Button variant="secondary" onclick={load}>Try again</Button>
    </div>
  {:else if !edition}
    <div class="ka-empty od-stack pw-empty">
      <BookOpen class="w-7 h-7" aria-hidden="true" />
      <h4>Choose your first edition</h4>
      <p>
        Each edition is one book you upload: a paperback, a hardcover or an ebook. They share the
        manuscript and the front and back matter, and keep their own layout and ISBN.
      </p>
      <div class="pw-kinds">
        {#each EDITION_KINDS as k (k.kind)}
          <button type="button" class="pw-kind" onclick={() => addEdition(k.kind)}
            ><strong>{k.label}</strong><span>{k.description}</span></button
          >
        {/each}
      </div>
    </div>
  {:else}
    <div class="pw-body">
      <aside class="pw-nav">
        <nav class="ka-tree" aria-label="Publish settings">
          <ul class="ka-tree-list">
            {#each sections as s (s.id)}
              <li>
                <button
                  type="button"
                  class:ka-tree-selected={activeSection.id === s.id}
                  aria-current={activeSection.id === s.id ? "page" : undefined}
                  onclick={() => (section = s.id)}
                  ><span class="od-field od-fill"
                    ><span>{s.label}</span><small>{s.description}</small></span
                  ></button
                >
              </li>
            {/each}
          </ul>
        </nav>
        <p class="ka-help pw-nav-note" role="status">
          {saving ? "Saving…" : "Changes save as you go."}
        </p>
      </aside>

      <section class="pw-pane" aria-label={activeSection.label}>
        <div class="pw-pane-head">
          <p class="pw-meta">
            {edition.name}{kindInfo(edition.kind).label !== edition.name
              ? ` · ${kindInfo(edition.kind).label}`
              : ""}
          </p>
          <h3>{activeSection.label}</h3>
        </div>

        {#key edition.id}
          {#if activeSection.id === "setup"}
            <div class="pw-group pw-first">
              <Field
                label="Edition name"
                value={edition.name}
                helper="Only you see this. It names the exported file."
                onChange={(v) => v.trim() && change({ name: v })}
              />
              <div class="pw-row">
                {#if confirmDelete}
                  <Button variant="danger" onclick={deleteEdition}>Delete {edition.name}</Button>
                  <Button variant="ghost" onclick={() => (confirmDelete = false)}>Keep it</Button>
                {:else}
                  <Button variant="ghost" onclick={() => (confirmDelete = true)}
                    >Delete edition…</Button
                  >
                {/if}
              </div>
            </div>
            <BookSetupSection
              {edition}
              {profiles}
              {projectTitle}
              onChange={change}
              onProfilesChanged={profilesChanged}
              onError={fail}
            />
          {:else if activeSection.id === "matter"}
            <MatterSection
              {projectId}
              {edition}
              {editions}
              {matter}
              onMatterChanged={matterChanged}
              onError={fail}
            />
          {:else if activeSection.id === "design"}
            <DesignSection {edition} {presets} onChange={change} />
          {:else if activeSection.id === "page" && edition.kind !== "epub"}
            <PageSection
              edition={edition as Edition & { kind: "paperback" | "hardcover" | "ingram" }}
              preview={facts}
              onChange={change}
            />
          {/if}
        {/key}
      </section>

      <section class="pw-preview" aria-label="Preview">
        <header class="pw-preview-head">
          <span class="pw-label">Preview</span>
          {#if print}
            <span class="pw-meta">
              {#if facts}{facts.trimWidthIn} × {facts.trimHeightIn} in{facts.bleed
                  ? " with bleed"
                  : ""}{/if}
            </span>
          {/if}
        </header>
        {#if print}
          <PrintPreviewPane
            editionId={edition.id}
            {revision}
            onFacts={(f, e) => {
              facts = f;
              previewError = e;
            }}
          />
        {:else}
          <EbookPreviewPane
            editionId={edition.id}
            {revision}
            onPreflight={(w, e) => {
              ebookPreflight = w;
              previewError = e;
            }}
          />
        {/if}

        <footer class="pw-report">
          {#if !previewError}
            <PreflightPanel {issues} checking={print && !facts} />
          {/if}
          {#if print && facts?.cover}
            <p class="ka-help pw-check" data-testid="cover-summary">
              {coverSummary(facts.cover)}.
            </p>
          {/if}
          {#if print && coverReport}
            <div class="pw-done" role="status">
              <span
                >Saved the cover spec to <code>{coverReport.pdfPath}</code> and its Markdown sheet</span
              >
              <Button variant="ghost" onclick={() => reveal(coverReport!.pdfPath)}>Show file</Button
              >
            </div>
          {/if}
          {#if savedPath}
            <div class="pw-done" role="status">
              <span
                >{#if report && print}Saved {report.pageCount} pages to{:else}Saved the EPUB to{/if}
                <code>{savedPath}</code></span
              >
              <Button variant="ghost" onclick={() => reveal(savedPath)}>Show file</Button>
            </div>
          {/if}
          {#if !print && epubReport}
            <p class="ka-help pw-check" data-testid="epubcheck-result">
              {#if epubReport.epubcheck}
                {#if epubReport.epubcheck.errors + epubReport.epubcheck.fatal === 0}
                  EPUBCheck {epubReport.epubcheck.version} found no errors{epubReport.epubcheck
                    .warnings
                    ? `, and ${epubReport.epubcheck.warnings} ${epubReport.epubcheck.warnings === 1 ? "warning" : "warnings"} to look at`
                    : ""}. Stores should accept this file.
                {:else}
                  EPUBCheck {epubReport.epubcheck.version} found {epubReport.epubcheck.errors +
                    epubReport.epubcheck.fatal}
                  {epubReport.epubcheck.errors + epubReport.epubcheck.fatal === 1
                    ? "error"
                    : "errors"}. Stores will reject the file until they're fixed.
                {/if}
              {:else if epubReport.epubcheckHint}
                {epubReport.epubcheckHint}
              {/if}
            </p>
          {/if}
          <div class="pw-export">
            {#if print}
              <Button busy={exporting} disabled={!!previewError || blocking > 0} onclick={exportPdf}
                ><Download class="w-5 h-5" aria-hidden="true" />{exporting
                  ? "Exporting…"
                  : "Export print PDF"}</Button
              >
              <Button
                variant="secondary"
                disabled={exporting || !!previewError || !facts}
                onclick={exportCoverSpec}
                ><FileText class="w-5 h-5" aria-hidden="true" />Export cover spec</Button
              >
              {#if previewError}<span class="ka-help">Fix the preview error first.</span>
              {:else if blocking}<span class="ka-help"
                  >Fix the {blocking === 1 ? "preflight error" : `${blocking} preflight errors`} first.</span
                >{/if}
            {:else}
              <Button
                busy={exporting}
                disabled={!!previewError || blocking > 0}
                onclick={exportEpub}
                ><Download class="w-5 h-5" aria-hidden="true" />{exporting
                  ? "Exporting…"
                  : "Export EPUB"}</Button
              >
              {#if previewError}<span class="ka-help">Fix the preview error first.</span>
              {:else if blocking}<span class="ka-help"
                  >Fix the {blocking === 1 ? "preflight error" : `${blocking} preflight errors`} first.</span
                >{/if}
            {/if}
          </div>
        </footer>
      </section>
    </div>
  {/if}
</dialog>

<style>
  .publish-workspace {
    position: fixed;
    inset: 0;
    z-index: var(--z-modal);
    width: 100%;
    height: 100%;
    max-width: none;
    max-height: none;
    margin: 0;
    padding: 0;
    border: 0;
    border-radius: 0;
    background: var(--color-bg);
    color: var(--color-text);
    overflow: hidden;
    font: var(--text-ui) / 1.5 var(--font-ui);
  }
  .publish-workspace[open] {
    display: flex;
    flex-direction: column;
  }
  .publish-workspace::backdrop {
    background: var(--color-overlay-scrim);
  }

  .pw-meta,
  .publish-workspace :global(.pw-meta) {
    font: var(--text-small) / 1.5 var(--font-ui);
    color: var(--color-text-muted);
  }
  .publish-workspace :global(.pw-label) {
    margin: 0;
    padding: 0;
    font: 500 var(--text-ui) / 1.4 var(--font-ui);
    color: var(--color-text);
  }
  .publish-workspace :global(.pw-group) {
    display: grid;
    gap: var(--space-s);
    min-width: 0;
    padding-top: var(--space-m);
    margin-top: var(--space-m);
    border-top: var(--border-hair);
  }
  .publish-workspace :global(.pw-first) {
    margin-top: 0;
    padding-top: 0;
    border-top: 0;
  }
  .publish-workspace :global(.pw-row) {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2xs);
  }
  .publish-workspace :global(.pw-pair) {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    gap: var(--space-s);
  }

  /* App bar */
  .pw-appbar {
    flex: none;
    display: flex;
    align-items: center;
    gap: var(--space-m);
    min-height: 72px;
    padding: var(--space-xs) var(--space-m);
    border-bottom: var(--border-hair);
  }
  .pw-title {
    display: grid;
  }
  .pw-title h3 {
    margin: 0;
    font: 550 var(--text-h3) / var(--leading-tight) var(--font-display);
    letter-spacing: var(--tracking-tight);
  }
  .pw-editions {
    min-width: 0;
    overflow-x: auto;
  }
  .pw-editions button {
    display: grid;
    justify-items: start;
    text-align: left;
  }
  .pw-editions small {
    font: var(--text-small) / 1.3 var(--font-ui);
    color: var(--color-text-muted);
  }
  .pw-appbar-actions {
    margin-left: auto;
    display: flex;
    align-items: center;
    gap: var(--space-2xs);
  }
  .pw-add {
    position: relative;
  }
  .pw-menu {
    position: absolute;
    right: 0;
    top: calc(100% + var(--space-3xs));
    z-index: var(--z-popover);
    display: grid;
    width: 320px;
    margin: 0;
    padding: var(--space-3xs);
    list-style: none;
    background: var(--color-surface);
    border: var(--border-hair);
    border-radius: var(--radius-m);
    box-shadow: var(--shadow-overlay);
  }
  .pw-menu button,
  .pw-kind {
    display: grid;
    gap: 2px;
    width: 100%;
    min-height: var(--control-target);
    padding: var(--space-2xs) var(--space-xs);
    border: 0;
    border-radius: var(--radius-s);
    background: transparent;
    color: var(--color-text);
    text-align: left;
    cursor: pointer;
    font: var(--text-ui) / 1.4 var(--font-ui);
  }
  .pw-menu small,
  .pw-kind span {
    font: var(--text-small) / 1.4 var(--font-ui);
    color: var(--color-text-muted);
  }
  @media (hover: hover) {
    .pw-menu button:hover,
    .pw-kind:hover {
      background: var(--color-surface-sunken);
    }
  }
  .pw-menu button:focus-visible,
  .pw-kind:focus-visible {
    outline: 2px solid var(--color-accent-text);
    outline-offset: 3px;
  }
  .pw-message {
    flex: none;
    padding: var(--space-s) var(--space-m) 0;
  }

  .pw-empty {
    flex: 1;
    max-width: 640px;
    margin: 0 auto;
    padding: var(--space-xl) var(--space-m);
  }
  .pw-empty h4 {
    margin: 0;
    font: 550 var(--text-h3) / var(--leading-tight) var(--font-display);
  }
  .pw-kinds {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-2xs);
    width: 100%;
  }
  .pw-kind {
    border: var(--border-hair);
  }

  /* Three panes */
  .pw-body {
    flex: 1 1 auto;
    min-height: 0;
    display: grid;
    grid-template-columns: 240px minmax(340px, 1fr) minmax(420px, 1.25fr);
  }
  .pw-nav {
    display: flex;
    flex-direction: column;
    gap: var(--space-s);
    min-width: 0;
    padding: var(--space-s);
    border-right: var(--border-hair);
    overflow: auto;
  }
  .pw-nav .ka-tree small {
    display: block;
  }
  .pw-nav-note {
    margin-top: auto;
  }
  .pw-pane {
    min-width: 0;
    overflow: auto;
    padding: var(--space-l) var(--space-l) var(--space-xl);
  }
  .pw-pane-head {
    display: grid;
    gap: var(--space-3xs);
    margin-bottom: var(--space-l);
  }
  .pw-pane-head h3 {
    margin: 0;
    font: 550 var(--text-h2) / var(--leading-tight) var(--font-display);
    letter-spacing: var(--tracking-tight);
  }
  .pw-preview {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    background: var(--color-surface-sunken);
    border-left: var(--border-hair);
  }
  .pw-preview-head {
    flex: none;
    display: flex;
    align-items: center;
    gap: var(--space-2xs);
    min-height: var(--control-target);
    padding: var(--space-s) var(--space-m) var(--space-2xs);
  }
  .pw-report {
    flex: none;
    display: grid;
    gap: var(--space-s);
    padding: var(--space-s) var(--space-m);
    border-top: var(--border-hair);
    background: var(--color-bg);
  }
  .pw-done {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2xs);
    color: var(--color-success);
  }
  .pw-done code {
    font: var(--text-small) / 1.5 var(--font-mono);
    overflow-wrap: anywhere;
    color: var(--color-text);
  }
  .pw-export {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-s);
  }

  @media (max-width: 1100px) {
    .pw-body {
      grid-template-columns: minmax(320px, 1fr) minmax(360px, 1fr);
    }
    .pw-nav {
      grid-column: 1 / -1;
      flex-direction: row;
      border-right: 0;
      border-bottom: var(--border-hair);
    }
    .pw-nav .ka-tree-list {
      display: flex;
    }
    .pw-nav .ka-tree small,
    .pw-nav-note {
      display: none;
    }
  }
</style>
