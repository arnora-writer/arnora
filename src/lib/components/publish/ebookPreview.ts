/**
 * A plain reflowable HTML rendering of the Book IR plus an edition's matter,
 * for the EPUB preview iframe. This is a stand-in until the retail EPUB
 * writer (Phase 4) supplies the real XHTML and preset CSS.
 */
import type { Edition, IrBlock, IrBook, IrInline, MatterItem, PresetSettings } from "./types";
import { inEdition, matterIn, matterInfo } from "./model";

export function escapeHtml(text: string): string {
  return text
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function inline(node: IrInline): string {
  if (node.type === "line_break") return "<br>";
  let html = escapeHtml(node.text);
  if (node.small_caps) html = `<span class="sc">${html}</span>`;
  if (node.strikethrough) html = `<s>${html}</s>`;
  if (node.underline) html = `<u>${html}</u>`;
  if (node.bold) html = `<strong>${html}</strong>`;
  if (node.italic) html = `<em>${html}</em>`;
  return html;
}

const inlines = (nodes: IrInline[]) => nodes.map(inline).join("");

export function blockHtml(block: IrBlock, glyph: string): string {
  switch (block.type) {
    case "paragraph":
      return `<p${block.indent === "none" ? ' class="flush"' : ""}>${inlines(block.inlines)}</p>`;
    case "heading": {
      const level = Math.min(6, Math.max(2, block.level + 1));
      return `<h${level}>${inlines(block.inlines)}</h${level}>`;
    }
    case "scene_break":
      return `<p class="break" role="separator">${escapeHtml(glyph)}</p>`;
    case "blockquote":
      return `<blockquote>${block.blocks.map((b) => blockHtml(b, glyph)).join("")}</blockquote>`;
    case "list": {
      const tag = block.ordered ? "ol" : "ul";
      const items = block.items
        .map((item) => `<li>${item.map((b) => blockHtml(b, glyph)).join("")}</li>`)
        .join("");
      return `<${tag}>${items}</${tag}>`;
    }
  }
}

/** Strip anything executable from matter HTML; the iframe is sandboxed too. */
export function safeMatterHtml(html: string): string {
  return html
    .replace(/<(script|style|iframe|object|embed)[\s\S]*?<\/\1\s*>/gi, "")
    .replace(/<(script|style|iframe|object|embed)\b[^>]*>/gi, "")
    .replace(/\son\w+\s*=\s*("[^"]*"|'[^']*'|[^\s>]+)/gi, "")
    .replace(/(href|src)\s*=\s*("|')\s*javascript:[^"']*\2/gi, "$1=$2#$2");
}

interface EbookOptions {
  book: IrBook;
  edition: Edition;
  matter: MatterItem[];
  settings: PresetSettings;
  author: string;
}

function matterSection(item: MatterItem, opts: EbookOptions): string {
  const { book, edition, author } = opts;
  const title = edition.title?.trim() || book.title;
  const heading = item.title?.trim();
  switch (item.kind) {
    case "half-title":
      return `<section class="matter center"><h1>${escapeHtml(title)}</h1></section>`;
    case "title": {
      const subtitle = edition.subtitle?.trim();
      return `<section class="matter center title"><h1>${escapeHtml(title)}</h1>${
        subtitle ? `<p class="subtitle">${escapeHtml(subtitle)}</p>` : ""
      }${author ? `<p class="author">${escapeHtml(author)}</p>` : ""}</section>`;
    }
    case "contents": {
      const entries = book.sections
        .map((s) => `<li${s.type === "part" ? ' class="part"' : ""}>${escapeHtml(s.title)}</li>`)
        .join("");
      return `<nav class="matter"><h2>${escapeHtml(heading || "Contents")}</h2><ol class="toc">${entries}</ol></nav>`;
    }
    default: {
      const body = safeMatterHtml(item.content_html).trim();
      const label = heading || (matterInfo(item.kind).fallback ? matterInfo(item.kind).label : "");
      if (!body) {
        return matterInfo(item.kind).fallback
          ? `<section class="matter"><h2>${escapeHtml(label)}</h2><p class="filled">Filled from the pen-name profile when exported.</p></section>`
          : "";
      }
      return `<section class="matter">${label ? `<h2>${escapeHtml(label)}</h2>` : ""}${body}</section>`;
    }
  }
}

const STYLE = `
  html { font-family: Georgia, "Times New Roman", serif; line-height: 1.5; color: #1f1b16; background: #fffdf8; }
  body { margin: 0 auto; padding: 1.5em 1.25em 3em; max-width: 36em; }
  h1, h2, h3, h4 { font-weight: normal; line-height: 1.25; }
  h1 { font-size: 1.8em; }
  h2 { font-size: 1.4em; margin: 2.5em 0 1.5em; }
  p { margin: 0; text-indent: 1.5em; }
  p.flush, .matter p, blockquote p { text-indent: 0; }
  .break { text-indent: 0; text-align: center; margin: 1em 0; }
  .matter { margin: 3em 0; padding-bottom: 2em; border-bottom: 1px solid #e4ddd0; }
  .center { text-align: center; }
  .title .subtitle { font-style: italic; margin-top: .5em; }
  .title .author { margin-top: 2em; font-variant: small-caps; letter-spacing: .05em; }
  .toc { list-style: none; padding: 0; }
  .toc .part { font-variant: small-caps; margin-top: .75em; }
  .filled { color: #7a6f60; font-style: italic; }
  .sc { font-variant: small-caps; }
  .chapter { margin-top: 3em; }
  .chapter-number { text-align: center; text-indent: 0; font-variant: small-caps; letter-spacing: .08em; }
  .part-title { text-align: center; margin: 4em 0; }
  blockquote { margin: 1em 1.5em; }
`;

/** The whole ebook as one HTML document for `srcdoc`. */
export function ebookDocument(opts: EbookOptions): string {
  const { book, edition, matter, settings } = opts;
  const glyph = settings.scene_break_glyph || "* * *";
  const visible = matter.filter((m) => inEdition(m, edition.id));
  const front = matterIn(visible, "front").map((m) => matterSection(m, opts));
  const back = matterIn(visible, "back").map((m) => matterSection(m, opts));
  const align = settings.heading_align === "left" ? "left" : "center";
  const body = book.sections
    .map((section) => {
      if (section.type === "part") {
        return `<section class="part-title"><h1>${escapeHtml(section.title)}</h1></section>`;
      }
      const number =
        settings.chapter_number_style === "numeral"
          ? String(section.number)
          : settings.chapter_number_style === "word"
            ? `Chapter ${section.number}`
            : "";
      return `<section class="chapter">${
        number ? `<p class="chapter-number">${escapeHtml(number)}</p>` : ""
      }<h2 style="text-align:${align}">${escapeHtml(section.title)}</h2>${section.blocks
        .map((b) => blockHtml(b, glyph))
        .join("")}</section>`;
    })
    .join("");
  const title = escapeHtml(edition.title?.trim() || book.title);
  return `<!DOCTYPE html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width"><title>${title}</title><style>${STYLE}</style></head><body>${front.join("")}${body}${back.join("")}</body></html>`;
}
