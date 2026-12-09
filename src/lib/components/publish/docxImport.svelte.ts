/**
 * Word / Google Docs `.docx` import (Arnora Writer). `runImport("docx")` picks
 * the file, then hands its path here; `DocxImportDialog` (mounted once in
 * App.svelte) shows the mapping preview and resolves the request with the new
 * project, or `null` if the writer cancels.
 *
 * Argument names match `src-tauri/src/commands/publish/docx_import.rs`.
 */
import { invoke } from "@tauri-apps/api/core";
import type { Project } from "$lib/types";

export type HeadingRole = "book_title" | "part" | "chapter" | "scene" | "text";

export interface DocxOptions {
  /** Keys are heading levels: "0" is the Title style, "1"–"9" Heading 1–9. */
  heading_roles: Record<string, HeadingRole>;
  /** Empty lines in a row that make a scene break; 0 is off. */
  blank_line_break: number;
  keep_front_matter: boolean;
}

export interface DocxLevel {
  level: number;
  label: string;
  count: number;
  role: HeadingRole;
  examples: string[];
}

export interface DocxChapterSummary {
  title: string;
  is_part: boolean;
  scene_count: number;
  word_count: number;
}

export interface DocxDropped {
  tracked_changes: number;
  comments: number;
  notes: number;
  images: number;
  tables: number;
}

export interface DocxPreview {
  project_name: string;
  part_count: number;
  chapter_count: number;
  scene_count: number;
  word_count: number;
  levels: DocxLevel[];
  headings_from_text: boolean;
  chapters: DocxChapterSummary[];
  front_matter_paragraphs: number;
  front_matter_words: number;
  front_matter_kept: boolean;
  skipped_part_paragraphs: number;
  single_blank_runs: number;
  multi_blank_runs: number;
  dropped: DocxDropped;
  options: DocxOptions;
}

export const docxApi = {
  preview: (path: string, options: DocxOptions | null) =>
    invoke<DocxPreview>("preview_docx_import", { path, options }),
  import: (path: string, options: DocxOptions | null) =>
    invoke<Project>("import_docx", { path, options }),
  /** Kindling's outline import: headings and beats, no prose. */
  importOutline: (path: string) => invoke<Project>("import_markdown", { path }),
};

/** True for a Markdown path, which the same preview reads as a manuscript. */
export function isMarkdownPath(path: string): boolean {
  return /\.(md|markdown|txt)$/i.test(path);
}

/**
 * Whether a Markdown file is a manuscript (prose paragraphs) rather than an
 * outline. Kindling imports Markdown as an outline, making every paragraph a
 * beat; manuscripts come here instead. If the check fails, the outline import
 * runs and reports its own error.
 */
export async function isMarkdownManuscript(path: string): Promise<boolean> {
  try {
    return await invoke<boolean>("markdown_is_manuscript", { path });
  } catch (e) {
    console.error("Couldn't check the Markdown file:", e);
    return false;
  }
}

interface Pending {
  path: string;
  resolve: (project: Project | null) => void;
}

let pending = $state<Pending | null>(null);

export const docxImport = {
  /** The file waiting for the mapping preview, if any. */
  get path(): string | null {
    return pending?.path ?? null;
  },
  /** Show the mapping preview for `path`. A second request cancels the first. */
  request(path: string): Promise<Project | null> {
    pending?.resolve(null);
    return new Promise((resolve) => {
      pending = { path, resolve };
    });
  },
  /** Close the preview with the imported project, or `null` when cancelled. */
  finish(project: Project | null) {
    const current = pending;
    pending = null;
    current?.resolve(project);
  },
};

/** Plain-language notes on what the import leaves out or changes. */
export function droppedNotes(preview: DocxPreview): string[] {
  const d = preview.dropped;
  const plural = (n: number, one: string, many: string) => `${n} ${n === 1 ? one : many}`;
  const notes: string[] = [];
  if (preview.headings_from_text) {
    notes.push(
      "The file has no heading styles, so chapters were found from lines like “Chapter 3” and “Prologue”."
    );
  }
  if (d.tracked_changes > 0) {
    notes.push(
      `${plural(d.tracked_changes, "tracked change was", "tracked changes were")} read as accepted.`
    );
  }
  if (d.comments > 0) notes.push(`${plural(d.comments, "comment is", "comments are")} left out.`);
  if (d.notes > 0) {
    notes.push(
      `${plural(d.notes, "footnote or endnote is", "footnotes and endnotes are")} left out.`
    );
  }
  if (d.images > 0) notes.push(`${plural(d.images, "image is", "images are")} left out.`);
  if (d.tables > 0) {
    notes.push(`${plural(d.tables, "table becomes", "tables become")} plain paragraphs.`);
  }
  if (preview.skipped_part_paragraphs > 0) {
    notes.push(
      `${plural(preview.skipped_part_paragraphs, "paragraph", "paragraphs")} between a part heading and its first chapter ${preview.skipped_part_paragraphs === 1 ? "is" : "are"} skipped.`
    );
  }
  return notes;
}
