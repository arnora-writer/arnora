// Arnora Writer: Markdown manuscripts go through the mapping preview; outlines keep
// Kindling's beat import.
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import DocxImportDialog from "./DocxImportDialog.svelte";
import {
  docxImport,
  isMarkdownManuscript,
  isMarkdownPath,
  type DocxPreview,
} from "./docxImport.svelte";
import { closesPublish, publishYields } from "./menuYield";
import { runImport } from "../../utils/import";
import { ui } from "../../stores/ui.svelte";
import type { Project } from "$lib/types";

const PATH = "/books/Still Warm.md";
const project = { id: "p1", name: "STILL WARM" } as Project;
const outline = { id: "p2", name: "Outline" } as Project;

function preview(overrides: Partial<DocxPreview> = {}): DocxPreview {
  return {
    project_name: "STILL WARM",
    part_count: 0,
    chapter_count: 8,
    scene_count: 8,
    word_count: 9180,
    levels: [
      { level: 0, label: "Title line (#)", count: 1, role: "book_title", examples: ["STILL WARM"] },
      { level: 2, label: "## headings", count: 8, role: "chapter", examples: ["Chapter One"] },
    ],
    headings_from_text: false,
    chapters: [{ title: "Before Anyone Comes", is_part: false, scene_count: 1, word_count: 1100 }],
    front_matter_paragraphs: 3,
    front_matter_words: 20,
    front_matter_kept: false,
    skipped_part_paragraphs: 0,
    single_blank_runs: 0,
    multi_blank_runs: 0,
    dropped: { tracked_changes: 0, comments: 0, notes: 0, images: 0, tables: 0 },
    options: {
      heading_roles: { "0": "book_title", "2": "chapter" },
      blank_line_break: 0,
      keep_front_matter: false,
    },
    ...overrides,
  };
}

let calls: string[];
let manuscript: boolean | Error;
let outlineResult: Project | Error;
let current: DocxPreview;

beforeEach(() => {
  calls = [];
  manuscript = true;
  outlineResult = outline;
  current = preview();
  HTMLDialogElement.prototype.showModal = function () {
    this.open = true;
  };
  HTMLDialogElement.prototype.close = function () {
    this.open = false;
    this.dispatchEvent(new Event("close"));
  };
  vi.mocked(open).mockReset();
  vi.mocked(invoke).mockReset();
  vi.mocked(invoke).mockImplementation(async (cmd: string) => {
    calls.push(cmd);
    if (cmd === "markdown_is_manuscript") {
      if (manuscript instanceof Error) throw manuscript;
      return manuscript;
    }
    if (cmd === "preview_docx_import") return current;
    if (cmd === "import_docx") return project;
    if (cmd === "import_markdown") {
      if (outlineResult instanceof Error) throw String(outlineResult.message);
      return outlineResult;
    }
    throw new Error(`unexpected ${cmd}`);
  });
});

afterEach(() => {
  docxImport.finish(null);
  cleanup();
});

describe("Markdown manuscripts", () => {
  it("recognises Markdown paths", () => {
    expect(isMarkdownPath("/a/Book.md")).toBe(true);
    expect(isMarkdownPath("C:\\a\\Book.MARKDOWN")).toBe(true);
    expect(isMarkdownPath("/a/notes.txt")).toBe(true);
    expect(isMarkdownPath("/a/Book.docx")).toBe(false);
  });

  it("asks the backend, and treats a failed check as an outline", async () => {
    expect(await isMarkdownManuscript(PATH)).toBe(true);
    manuscript = false;
    expect(await isMarkdownManuscript(PATH)).toBe(false);
    manuscript = new Error("unreadable");
    const log = vi.spyOn(console, "error").mockImplementation(() => {});
    expect(await isMarkdownManuscript(PATH)).toBe(false);
    log.mockRestore();
  });

  it("opens the mapping preview for a manuscript and imports its prose", async () => {
    vi.mocked(open).mockResolvedValue(PATH);
    render(DocxImportDialog);
    const result = runImport("markdown");
    await screen.findByTestId("docx-summary");
    expect(screen.getByText("Import a Markdown manuscript")).toBeTruthy();
    expect(screen.getByText(/one empty line, as usual in Markdown/)).toBeTruthy();
    expect(screen.getByText(/\*\*\*, ---, # and ⁂/)).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: "Import" }));
    expect(await result).toEqual(project);
    expect(calls).toEqual(["markdown_is_manuscript", "preview_docx_import", "import_docx"]);
  });

  it("counts only the extra empty lines in Markdown", async () => {
    current = preview({ single_blank_runs: 1, multi_blank_runs: 2 });
    render(DocxImportDialog);
    void docxImport.request(PATH);
    expect(await screen.findByText(/found 1 extra empty line and 2 runs/)).toBeTruthy();
  });

  it("can import the file as an outline instead", async () => {
    render(DocxImportDialog);
    const result = docxImport.request(PATH);
    await screen.findByTestId("docx-summary");
    await fireEvent.click(screen.getByTestId("docx-import-outline"));
    expect(await result).toEqual(outline);
    expect(calls).toContain("import_markdown");
  });

  it("shows an outline import error in the dialog", async () => {
    outlineResult = new Error("bad file");
    render(DocxImportDialog);
    void docxImport.request(PATH);
    await screen.findByTestId("docx-summary");
    await fireEvent.click(screen.getByTestId("docx-import-outline"));
    expect(await screen.findByText(/Couldn't import the outline: bad file/)).toBeTruthy();
    expect(docxImport.path).toBe(PATH);
  });

  it("keeps Kindling's outline import for an outline", async () => {
    manuscript = false;
    vi.mocked(open).mockResolvedValue("/plans/outline.md");
    expect(await runImport("markdown")).toEqual(outline);
    expect(calls).toEqual(["markdown_is_manuscript", "import_markdown"]);
    expect(docxImport.path).toBeNull();
  });

  it("has no outline option for a Word file", async () => {
    render(DocxImportDialog);
    void docxImport.request("/books/Book.docx");
    await screen.findByTestId("docx-summary");
    expect(screen.getByText("Import a Word document")).toBeTruthy();
    expect(screen.queryByTestId("docx-import-outline")).toBeNull();
  });
});

describe("Publish workspace and menu commands", () => {
  it("gives way unless an export is running", () => {
    const dialog = document.createElement("dialog");
    dialog.dataset.testid = "publish-workspace";
    expect(publishYields(dialog)).toBe(true);
    dialog.setAttribute("aria-busy", "true");
    expect(publishYields(dialog)).toBe(false);
    expect(publishYields(document.createElement("dialog"))).toBe(false);
  });

  it("closes for every command but Publish itself", () => {
    expect(closesPublish("new_project")).toBe(true);
    expect(closesPublish("close_project")).toBe(true);
    expect(closesPublish("publish")).toBe(false);
  });
});

describe("error toasts", () => {
  it("show Arnora Writer where a backend message says kindling", () => {
    ui.showError("Shortcut commands do not match this version of kindling");
    expect(ui.toast?.message).toBe("Shortcut commands do not match this version of Arnora Writer");
    ui.showError("Could not open kindling.db");
    expect(ui.toast?.message).toBe("Could not open kindling.db");
    ui.clearToast();
  });
});
