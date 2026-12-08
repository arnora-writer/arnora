import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { invoke } from "@tauri-apps/api/core";
import DocxImportDialog from "./DocxImportDialog.svelte";
import { docxImport, droppedNotes, type DocxOptions, type DocxPreview } from "./docxImport.svelte";
import type { Project } from "$lib/types";

const PATH = "/books/The Lantern Keeper.docx";

function makePreview(overrides: Partial<DocxPreview> = {}): DocxPreview {
  return {
    project_name: "The Lantern Keeper",
    part_count: 1,
    chapter_count: 2,
    scene_count: 3,
    word_count: 1200,
    levels: [
      { level: 1, label: "Heading 1", count: 1, role: "part", examples: ["Part One"] },
      {
        level: 2,
        label: "Heading 2",
        count: 2,
        role: "chapter",
        examples: ["Chapter 1", "Chapter 2"],
      },
    ],
    headings_from_text: false,
    chapters: [
      { title: "Part One", is_part: true, scene_count: 0, word_count: 0 },
      { title: "Chapter 1", is_part: false, scene_count: 2, word_count: 700 },
      { title: "Chapter 2", is_part: false, scene_count: 1, word_count: 500 },
    ],
    front_matter_paragraphs: 2,
    front_matter_words: 12,
    front_matter_kept: false,
    skipped_part_paragraphs: 0,
    single_blank_runs: 0,
    multi_blank_runs: 0,
    dropped: { tracked_changes: 0, comments: 0, notes: 0, images: 0, tables: 0 },
    options: {
      heading_roles: { "1": "part", "2": "chapter" },
      blank_line_break: 0,
      keep_front_matter: false,
    },
    ...overrides,
  };
}

const project = { id: "p1", name: "The Lantern Keeper" } as Project;
let calls: [string, Record<string, unknown>][];
let previewFor: (options: DocxOptions | null) => DocxPreview;

beforeEach(() => {
  calls = [];
  previewFor = (options) =>
    makePreview(options ? { options, front_matter_kept: options.keep_front_matter } : {});
  HTMLDialogElement.prototype.showModal = function () {
    this.open = true;
  };
  HTMLDialogElement.prototype.close = function () {
    this.open = false;
    this.dispatchEvent(new Event("close"));
  };
  vi.mocked(invoke).mockReset();
  vi.mocked(invoke).mockImplementation(async (cmd: string, args?: unknown) => {
    const a = (args ?? {}) as Record<string, unknown>;
    calls.push([cmd, a]);
    if (cmd === "preview_docx_import") return previewFor(a.options as DocxOptions | null);
    if (cmd === "import_docx") return project;
    throw new Error(`unexpected ${cmd}`);
  });
});

afterEach(() => {
  docxImport.finish(null);
  cleanup();
});

async function openDialog() {
  render(DocxImportDialog);
  const result = docxImport.request(PATH);
  await screen.findByTestId("docx-summary");
  return result;
}

describe("DocxImportDialog", () => {
  it("previews the mapping and imports with the chosen options", async () => {
    const result = openDialog();
    const dialog = await screen.findByTestId("docx-import");
    expect(screen.getByTestId("docx-summary").textContent).toContain("2 chapters and 3");
    expect(screen.getByText("The Lantern Keeper.docx. Check how its headings map to your book."));
    expect(within(dialog).getByText("Chapter 1")).toBeTruthy();
    expect(within(dialog).getByText(/2 scenes · 700/)).toBeTruthy();
    expect(within(dialog).getByText(/2 found, such as “Chapter 1”, “Chapter 2”/)).toBeTruthy();
    expect(within(dialog).getByText(/no empty lines/)).toBeTruthy();
    expect(calls[0]).toEqual(["preview_docx_import", { path: PATH, options: null }]);

    // Heading 1 as chapters: the preview reloads with the new role.
    const heading1 = within(dialog).getByLabelText("Heading 1") as HTMLSelectElement;
    await fireEvent.change(heading1, { target: { value: "chapter" } });
    await waitFor(() => expect(calls).toHaveLength(2));
    expect((calls[1][1].options as DocxOptions).heading_roles).toEqual({
      "1": "chapter",
      "2": "chapter",
    });

    const blanks = within(dialog).getByLabelText(
      "Do empty lines mark scene breaks?"
    ) as HTMLSelectElement;
    await fireEvent.change(blanks, { target: { value: "2" } });
    await waitFor(() => expect(calls).toHaveLength(3));
    expect((calls[2][1].options as DocxOptions).blank_line_break).toBe(2);

    await fireEvent.click(within(dialog).getByLabelText("Keep the text before the first chapter"));
    await waitFor(() => expect(calls).toHaveLength(4));
    expect((calls[3][1].options as DocxOptions).keep_front_matter).toBe(true);

    await fireEvent.click(screen.getByRole("button", { name: "Import" }));
    expect(await result).toEqual(project);
    expect(calls[4][0]).toBe("import_docx");
    expect((calls[4][1].options as DocxOptions).keep_front_matter).toBe(true);
    expect(docxImport.path).toBeNull();
  });

  it("resolves null when cancelled", async () => {
    const result = openDialog();
    await screen.findByTestId("docx-summary");
    await fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
    expect(await result).toBeNull();
    expect(calls.some(([cmd]) => cmd === "import_docx")).toBe(false);
  });

  it("shows preview and import errors", async () => {
    vi.mocked(invoke).mockImplementation(async (cmd: string) => {
      if (cmd === "preview_docx_import") throw "This file isn't a Word document (.docx).";
      return project;
    });
    render(DocxImportDialog);
    void docxImport.request(PATH);
    expect(await screen.findByText(/isn't a Word document/)).toBeTruthy();
    expect((screen.getByRole("button", { name: "Import" }) as HTMLButtonElement).disabled).toBe(
      true
    );
    docxImport.finish(null);
    cleanup();

    vi.mocked(invoke).mockImplementation(async (cmd: string) => {
      if (cmd === "preview_docx_import")
        return makePreview({
          front_matter_paragraphs: 0,
          single_blank_runs: 1,
          multi_blank_runs: 2,
        });
      throw "disk full";
    });
    render(DocxImportDialog);
    void docxImport.request(PATH);
    await screen.findByTestId("docx-summary");
    expect(screen.queryByLabelText("Keep the text before the first chapter")).toBeNull();
    expect(
      screen.getByText("Found 1 single empty line and 2 runs of two or more between paragraphs.")
    );
    await fireEvent.click(screen.getByRole("button", { name: "Import" }));
    expect(await screen.findByText(/Couldn't import the document: disk full/)).toBeTruthy();
  });

  it("ignores a stale preview when a newer one was asked for", async () => {
    let release: (value: DocxPreview) => void = () => {};
    let first = true;
    vi.mocked(invoke).mockImplementation(async (cmd: string, args?: unknown) => {
      const a = (args ?? {}) as Record<string, unknown>;
      calls.push([cmd, a]);
      if (first) {
        first = false;
        return makePreview();
      }
      if (calls.length === 2) return new Promise<DocxPreview>((r) => (release = r));
      return makePreview({ project_name: "Newest" });
    });
    void openDialog();
    const dialog = await screen.findByTestId("docx-import");
    await screen.findByTestId("docx-summary");
    const heading1 = within(dialog).getByLabelText("Heading 1") as HTMLSelectElement;
    await fireEvent.change(heading1, { target: { value: "chapter" } });
    await fireEvent.change(heading1, { target: { value: "text" } });
    await waitFor(() => expect(screen.getByTestId("docx-summary").textContent).toContain("Newest"));
    release(makePreview({ project_name: "Stale" }));
    await Promise.resolve();
    expect(screen.getByTestId("docx-summary").textContent).toContain("Newest");
  });
});

describe("docxImport", () => {
  it("cancels an earlier request when a new one arrives", async () => {
    const first = docxImport.request("/a.docx");
    const second = docxImport.request("/b.docx");
    expect(await first).toBeNull();
    expect(docxImport.path).toBe("/b.docx");
    docxImport.finish(project);
    expect(await second).toEqual(project);
    docxImport.finish(null); // nothing pending: no-op
  });

  it("describes what the import leaves out", () => {
    expect(droppedNotes(makePreview())).toEqual([]);
    const many = droppedNotes(
      makePreview({
        headings_from_text: true,
        skipped_part_paragraphs: 2,
        dropped: { tracked_changes: 3, comments: 2, notes: 4, images: 2, tables: 2 },
      })
    );
    expect(many).toEqual([
      "The file has no heading styles, so chapters were found from lines like “Chapter 3” and “Prologue”.",
      "3 tracked changes were read as accepted.",
      "2 comments are left out.",
      "4 footnotes and endnotes are left out.",
      "2 images are left out.",
      "2 tables become plain paragraphs.",
      "2 paragraphs between a part heading and its first chapter are skipped.",
    ]);
    const one = droppedNotes(
      makePreview({
        skipped_part_paragraphs: 1,
        dropped: { tracked_changes: 1, comments: 1, notes: 1, images: 1, tables: 1 },
      })
    );
    expect(one).toEqual([
      "1 tracked change was read as accepted.",
      "1 comment is left out.",
      "1 footnote or endnote is left out.",
      "1 image is left out.",
      "1 table becomes plain paragraphs.",
      "1 paragraph between a part heading and its first chapter is skipped.",
    ]);
  });

  it("calls the import commands with camelCase-free arguments", async () => {
    await import("./docxImport.svelte").then(({ docxApi }) =>
      Promise.all([docxApi.preview(PATH, null), docxApi.import(PATH, null)])
    );
    expect(calls).toEqual([
      ["preview_docx_import", { path: PATH, options: null }],
      ["import_docx", { path: PATH, options: null }],
    ]);
  });
});
