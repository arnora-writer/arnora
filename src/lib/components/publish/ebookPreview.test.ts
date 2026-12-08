import { describe, expect, it } from "vitest";
import { blockHtml, ebookDocument, escapeHtml, safeMatterHtml } from "./ebookPreview";
import { book, edition, matterItem, presetSettings } from "../../../test/publishFixtures";

describe("ebook preview", () => {
  it("escapes text", () => {
    expect(escapeHtml(`<a href="x">&</a>`)).toBe("&lt;a href=&quot;x&quot;&gt;&amp;&lt;/a&gt;");
  });

  it("strips scripts, handlers and javascript links from matter", () => {
    const cleaned = safeMatterHtml(
      `<p onclick="x()">Hi</p><script>bad()</script><iframe src="y"><a href="javascript:alert(1)">l</a><style>p{}</style>`
    );
    expect(cleaned).not.toMatch(/script|onclick|iframe|javascript|style/);
    expect(cleaned).toContain("<p>Hi</p>");
  });

  it("renders every block type", () => {
    const chapter = book.sections[1];
    if (chapter.type !== "chapter") throw new Error("fixture");
    const html = chapter.blocks.map((b) => blockHtml(b, "❦")).join("");
    expect(html).toContain(
      '<p class="flush"><em><strong><u><s><span class="sc">Flour &amp; &lt;light&gt;</span></s></u></strong></em><br></p>'
    );
    expect(html).toContain('<p class="break" role="separator">❦</p>');
    expect(html).toContain("<p>Plain</p>");
    expect(html).toContain("<h2></h2>");
    expect(html).toContain("<h6></h6>");
    expect(html).toContain('<blockquote><p class="break"');
    expect(html).toContain("<ol><li>");
    expect(html).toContain("<ul></ul>");
  });

  it("builds the book with this edition's matter", () => {
    const ed = edition({ id: "e1", title: "Ledger", subtitle: "A Tale" });
    const matter = [
      matterItem({ id: "t", kind: "title", position: 1 }),
      matterItem({ id: "h", kind: "half-title", position: 0 }),
      matterItem({ id: "toc", kind: "contents", position: 2 }),
      matterItem({ id: "c", kind: "copyright", position: 3 }),
      matterItem({ id: "d", kind: "dedication", position: 4 }),
      matterItem({ id: "dd", kind: "dedication", position: 5, content_html: "<p>For Ann</p>" }),
      matterItem({
        id: "x",
        kind: "custom",
        position: 6,
        all_editions: false,
        edition_ids: ["other"],
        content_html: "<p>Hidden</p>",
      }),
      matterItem({
        id: "a",
        kind: "acknowledgments",
        placement: "back",
        title: "Thanks",
        content_html: "<p>Ta</p>",
      }),
    ];
    const html = ebookDocument({
      book,
      edition: ed,
      matter,
      settings: presetSettings({ heading_align: "left", scene_break_glyph: "" }),
      author: "Freja",
    });
    expect(html.indexOf("<h1>Ledger</h1>")).toBeLessThan(
      html.indexOf('class="matter center title"')
    );
    expect(html).toContain('<p class="subtitle">A Tale</p><p class="author">Freja</p>');
    expect(html).toContain('<li class="part">Part One</li><li>The Bakery</li>');
    expect(html).toContain('<h2>Copyright</h2><p class="filled">');
    expect(html).toContain("For Ann");
    expect(html).not.toContain("Hidden");
    expect(html).toContain("<h2>Thanks</h2><p>Ta</p>");
    expect(html).toContain('<p class="chapter-number">Chapter 1</p><h2 style="text-align:left">');
    expect(html).toContain("* * *");
    expect(html).toContain("<title>Ledger</title>");
    expect(html.indexOf("Thanks")).toBeGreaterThan(html.indexOf("The Bakery</h2>"));
  });

  it("follows the chapter number style and falls back to the book title", () => {
    const base = { book, edition: edition(), matter: [], author: "" };
    expect(
      ebookDocument({ ...base, settings: presetSettings({ chapter_number_style: "numeral" }) })
    ).toContain('<p class="chapter-number">1</p><h2 style="text-align:center">');
    const none = ebookDocument({
      ...base,
      matter: [matterItem({ kind: "title" })],
      settings: presetSettings({ chapter_number_style: "none" }),
    });
    expect(none).not.toContain('chapter-number">');
    expect(none).toContain("<title>The Starling Ledger</title>");
    expect(none).not.toContain('class="author"');
  });
});
