/**
 * Publish workspace types, mirroring the Rust structs in
 * `src-tauri/src/db/publish/models.rs`, `commands/publish/ir.rs` and
 * `commands/publish/preview.rs`, `commands/publish/epubcheck.rs` and the EPUB
 * commands in `commands/publish/mod.rs`. Database rows keep Rust's snake_case field
 * names; the preview structs are camelCase. Nothing checks these at build
 * time, so change both sides together.
 */

export type EditionKind = "paperback" | "hardcover" | "ingram" | "epub";
export type Paper = "white" | "cream";
export type FrontMatterFolios = "roman" | "unnumbered";

export interface MarginsIn {
  top: number;
  bottom: number;
  inside: number;
  outside: number;
}

export interface EditionSettings {
  custom_margins_in: MarginsIn | null;
  bleed: boolean;
  front_matter_folios: FrontMatterFolios;
  strict_widows: boolean;
  /** `null` follows the preset. */
  hyphenation: boolean | null;
  /** Preset fields this edition changes, by `PresetSettings` key. */
  preset_overrides: Partial<PresetSettings>;
  /** BCP 47 tag such as "en" or "en-GB"; `null` is English. */
  language?: string | null;
  /** Ebook-only settings; print editions ignore them. */
  ebook?: EbookSettings;
}

export interface EbookSettings {
  description: string | null;
  subjects: string[];
  rights: string | null;
  cover_image_path: string | null;
  embed_fonts: boolean;
  accessibility_summary: string | null;
}

export interface Edition {
  id: string;
  project_id: string;
  name: string;
  kind: EditionKind;
  trim_size: string | null;
  paper: Paper | null;
  preset_id: string | null;
  pen_name_profile_id: string | null;
  title: string | null;
  subtitle: string | null;
  series_name: string | null;
  series_number: string | null;
  isbn: string | null;
  settings: EditionSettings;
  position: number;
  created_at: string;
  modified_at: string;
}

export type MatterKind =
  | "half-title"
  | "title"
  | "copyright"
  | "dedication"
  | "epigraph"
  | "contents"
  | "also-by"
  | "acknowledgments"
  | "about-author"
  | "newsletter"
  | "custom";

export type Placement = "front" | "back";

export interface MatterItem {
  id: string;
  project_id: string;
  kind: MatterKind;
  placement: Placement;
  position: number;
  title: string | null;
  content_html: string;
  all_editions: boolean;
  edition_ids: string[];
  created_at: string;
  modified_at: string;
}

export type ChapterNumberStyle = "word" | "numeral" | "ornament" | "none";
export type HeadingAlign = "center" | "left";
export type RunningHeads = "author_title" | "title_chapter" | "none";

export interface PresetSettings {
  body_font: string;
  heading_font: string;
  body_size_pt: number;
  leading_pt: number;
  justify: boolean;
  hyphenation: boolean;
  chapter_sink_in: number;
  chapter_number_style: ChapterNumberStyle;
  heading_align: HeadingAlign;
  drop_cap: boolean;
  small_caps_lead_in: boolean;
  scene_break_glyph: string;
  running_heads: RunningHeads;
  small_caps_running_heads: boolean;
  chapters_start_recto: boolean;
}

export interface Preset {
  id: string;
  name: string;
  imprint: string | null;
  builtin: boolean;
  based_on: string | null;
  settings: PresetSettings;
  created_at: string;
  modified_at: string;
}

export interface AlsoByEntry {
  title: string;
  series: string | null;
  url: string | null;
}

export interface PenNameProfile {
  id: string;
  pen_name: string;
  imprint: string | null;
  logo_path: string | null;
  copyright_template: string | null;
  also_by: AlsoByEntry[];
  bio_html: string | null;
  website: string | null;
  newsletter_url: string | null;
  created_at: string;
  modified_at: string;
}

export interface PreviewPage {
  /** 1-based page number. */
  page: number;
  widthPx: number;
  heightPx: number;
  dataUrl: string;
}

export interface PrintPreview {
  pageCount: number;
  trimWidthIn: number;
  trimHeightIn: number;
  bleed: boolean;
  marginsIn: MarginsIn;
  passes: number;
  warnings: string[];
  pages: PreviewPage[];
}

export interface PrintReport {
  path: string;
  pageCount: number;
  trimWidthIn: number;
  trimHeightIn: number;
  bleed: boolean;
  marginsIn: MarginsIn;
  passes: number;
  warnings: string[];
}

// Retail EPUB (commands/publish/mod.rs, epubcheck.rs)

export interface EpubPreview {
  /** One HTML page: the EPUB's documents and stylesheet, images inlined. */
  html: string;
  warnings: string[];
  documentCount: number;
}

export interface EpubCheckMessage {
  severity: "FATAL" | "ERROR" | "WARNING";
  id: string;
  message: string;
  location: string | null;
}

export interface EpubCheckReport {
  version: string;
  fatal: number;
  errors: number;
  warnings: number;
  messages: EpubCheckMessage[];
}

export interface EpubReport {
  path: string;
  documentCount: number;
  /** Export warnings followed by one line per EPUBCheck message. */
  warnings: string[];
  /** `null` when EPUBCheck isn't installed or couldn't run. */
  epubcheck: EpubCheckReport | null;
  /** How to install EPUBCheck, when it isn't installed. */
  epubcheckHint: string | null;
}

export interface EpubCheckStatus {
  found: boolean;
  path: string | null;
  installHint: string;
}

// Book IR (commands/publish/ir.rs)

export interface IrRun {
  text: string;
  italic: boolean;
  bold: boolean;
  underline: boolean;
  strikethrough: boolean;
  small_caps: boolean;
}

export type IrInline = ({ type: "text" } & IrRun) | { type: "line_break" };

export type IrBlock =
  | { type: "paragraph"; inlines: IrInline[]; indent: "first_line" | "none" }
  | { type: "heading"; level: number; inlines: IrInline[] }
  | { type: "scene_break" }
  | { type: "blockquote"; blocks: IrBlock[] }
  | { type: "list"; ordered: boolean; items: IrBlock[][] };

export type IrSection =
  | { type: "part"; id: string; title: string }
  | { type: "chapter"; id: string; number: number; title: string; blocks: IrBlock[] };

export interface IrBook {
  project_id: string;
  title: string;
  author: string | null;
  sections: IrSection[];
}
