# Arnora Writer: a Kindling fork for print and ebook production

*Working name. Plan for building a formatting tool on top of [smith-and-web/kindling](https://github.com/smith-and-web/kindling) v1.4.1 with Claude Code.*

**Decisions made**

- Fork Kindling and add a separate **Publish** workspace. Kindling's drafting, editorial and import features stay as they are.
- Inputs: Word `.docx`, Google Docs (exported as `.docx`), Markdown, and Kindling or Scrivener projects.
- Outputs for v1: KDP paperback PDF, KDP hardcover and IngramSpark PDF, and a retail EPUB 3 file for KDP, Draft2Digital, Apple and Kobo.
- The tool only does layout, plus three generic one-click presets (Stargazer, Moonfish, Bitterling). It does no prose editing or checking.

---

## 1. What Kindling gives you already

| Area | What exists | What it means for Arnora Writer |
|---|---|---|
| **Stack** | Tauri 2 (Rust backend) + Svelte 5 + TypeScript + Tailwind v4, built with Vite | A desktop app for macOS, Windows and Linux. Rust lets you embed a real typesetting engine. |
| **Data** | One local SQLite database; schema in `src-tauri/src/db/schema.rs` | Book editions, front/back matter and presets become new tables next to the existing ones |
| **Prose storage** | Scene prose stored as **HTML** from the TipTap editor (StarterKit + Underline + TextAlign) | Every output is a conversion of this HTML. There is no image support yet. |
| **Structure** | Project → Parts → Chapters → Scenes → Beats | This maps directly to book structure: parts, chapter openers and scene breaks |
| **Imports** | Scrivener 3, Plottr, yWriter, novelWriter, Obsidian Longform, Markdown (`src-tauri/src/parsers/`) | Scrivener and Markdown are covered. **`.docx` import is missing**, so it's the main new input to build. |
| **Exports** | `commands/export.rs` (~9,000 lines): DOCX in Standard Manuscript Format and a basic EPUB 3 (three themes: Classic, Modern, Minimal; cover; nav + NCX). `commands/workspace_export.rs`: profile-based exports with a live preview. | The EPUB writer is a starting point but is not retail-ready. The export workspace UI pattern (profiles, settings sidebar, live preview) is worth copying for Publish. |
| **Text cleanup** | `smartify_quotes`, `normalize_punctuation` in `export.rs` | Reuse these for typographic cleanup on every output |
| **Missing** | No PDF output, trim sizes, mirrored margins, running heads, front/back-matter system, drop caps, ornaments, font embedding or print preflight | **This is what Arnora Writer adds** |
| **Dev tooling** | A `CLAUDE.md` already exists, with conventions, commands, and CI checks (clippy `-D warnings`, test coverage targets ≥95% lines) | Claude Code already has its instructions. Keep the file and add an Arnora Writer section to it. |
| **License** | MIT | Forking, renaming and changing it are all allowed. Keep the original copyright notice. |

**Three fork hazards to fix first:**

1. **Auto-updater.** `tauri.conf.json` points the updater at Kindling's GitHub releases. If you leave it, the first upstream update **replaces your fork with stock Kindling**. Turn it off or point it at your own releases.
2. **App identity.** Change `identifier` (`com.kindlingwriter.app`) and `productName` so your app doesn't share a data folder with a regular Kindling install.
3. **Upstream rule "No AI, no cloud".** This stays true for Arnora Writer, since layout needs neither. The Google Docs path uses a `.docx` download, so no Google API is involved.

---

## 2. Architecture

```
┌──────────────── Inputs ────────────────┐
│ Kindling project (native)              │
│ Scrivener / Markdown  (existing parsers)│
│ .docx / Google Docs→.docx  (NEW parser) │
└───────────────┬────────────────────────┘
                ▼
   Kindling DB: parts / chapters / scenes (HTML prose)
                +  NEW: editions, matter, presets
                ▼
   ┌─────── Book IR (NEW, Rust) ───────┐
   │ normalized blocks: para, scene    │
   │ break, epigraph, letter, image,   │
   │ small caps, no-indent, etc.       │
   └──────┬───────────────────┬────────┘
          ▼                   ▼
  Typst renderer (NEW)   EPUB 3 renderer (upgraded)
  → PDF (KDP / Ingram)   → retail .epub
          ▼                   ▼
  Preflight checks       EPUBCheck validation
  (page size, margins,   (bundled or external)
   fonts, page count)
```

### 2.1 The Book IR (intermediate representation)

This is the most important design decision. Don't convert TipTap HTML straight to Typst and straight to EPUB as two separate paths. Parse it **once** into a small typed tree in Rust, and have both renderers read that tree.

```rust
enum Block {
    Paragraph { runs: Vec<Run>, indent: IndentRule },   // FirstLine | None
    SceneBreak,                                          // rendered per preset
    Heading { level, text },
    Epigraph { text: Vec<Run>, attribution: Option<String> },
    Blockquote(Vec<Block>),
    Letter(Vec<Block>),          // in-world documents, texts, notes
    List { ordered, items },
    Image { path, alt, width_pct, bleed: bool },
    PageBreak,
}
struct Run { text: String, italic, bold, small_caps, underline }
```

Benefits: one place to apply smart quotes and dashes, an easy place to write tests, and both outputs stay consistent with each other.

### 2.2 Print engine: Typst, embedded as a Rust library

| Option | Verdict |
|---|---|
| **Typst (Rust crates `typst` + `typst-pdf`)** | **Recommended.** Written in Rust and Apache-2.0 licensed, so it compiles straight into the Tauri backend with no external install. It does real typesetting (justification, hyphenation, widow/orphan control, mirrored margins via `binding`, running headers, OpenType features). Typst 0.14 rewrote PDF export and added character-level justification, which visibly improves justified text. It can output standards-compliant PDF/A and PDF/UA. |
| Paged.js / webview "print to PDF" | Output differs by platform (Safari's engine on macOS, Edge's on Windows) and gives weak control over hyphenation and fonts. Rejected. |
| LaTeX | Produces excellent output, but it's a ~GB external install and hard to template. Rejected. |
| Generate DOCX for KDP | Already possible, but you get no control over the final layout. Keep it only as a fallback. |

**The one gap is PDF/X.** Typst's PDF reference lists PDF 1.4–2.0, PDF/A and PDF/UA-1, but no PDF/X. That doesn't matter for KDP, which accepts standard PDFs. IngramSpark recommends PDF/X-1a:2001 or PDF/X-3:2002 and requires every font to be embedded. Plan:

- **v1:** Typst outputs PDF/A-1b, with fonts embedded and a PDF 1.4 baseline. For a black-and-white novel interior with embedded fonts, this usually passes IngramSpark. Arnora Writer also writes correct **TrimBox/BleedBox** values (post-processed with the `lopdf` crate).
- **v1.1:** An optional **"Convert to PDF/X-1a"** button that calls Ghostscript if you've installed it. Don't bundle Ghostscript: it's AGPL-licensed. Calling it externally keeps your fork MIT.

### 2.3 Margins depend on page count (two-pass compile)

KDP's minimum gutter grows with page count, so the layout has to compile, count the pages, and recompile if the count crossed a threshold:

| Pages | Min. inside (gutter) | Min. outside (no bleed) |
|---|---|---|
| 24–150 | 0.375″ | 0.25″ |
| 151–300 | 0.5″ | 0.25″ |
| 301–500 | 0.625″ | 0.25″ |
| 501–700 | 0.75″ | 0.25″ |
| 701–828 | 0.875″ | 0.25″ |

*Check this table against KDP's "Set Trim Size, Bleed, and Margins" page before coding it. Store it as a data file, not hard-coded constants, so you can update it.*

These numbers are only the minimums. Presets should use roomier, professional values (top and bottom around 0.75–1″, gutter 0.75–0.9″ for a 300-page novel) and **check them against the platform minimum** as a preflight rule. Store IngramSpark rules as a separate platform profile, since its margin minimums are stricter.

### 2.4 Platform profiles (data files, not code)

`src-tauri/resources/platforms/*.toml`:

- `kdp-paperback.toml`: trim sizes, page-count ranges, margin table, bleed 0.125″, minimum 24 pages, page count rounded up to an even number
- `kdp-hardcover.toml`: the hardcover trim subset (e.g. 6×9 at 75–550 pages), case-laminate only
- `ingramspark.toml`: margin minimums, PDF/X preference, no crop marks, single pages (no spreads)
- `epub-retail.toml`: EPUB 3, image pixel limits, required metadata

Specs change, so editing a TOML file should be enough to update them without rebuilding logic.

---

## 3. New data model (SQLite)

Add a migration in `db/schema.rs`. Don't edit existing tables.

| Table | Purpose |
|---|---|
| `editions` | One row per output for a project: `kind` (paperback / hardcover / ingram / epub), trim size, paper (white / cream), preset, ISBN, settings JSON |
| `matter_items` | Front and back matter: `kind` (half-title, title, copyright, dedication, epigraph, contents, also-by, acknowledgments, about-author, newsletter CTA, custom), `position` (front/back), order, HTML content, and which editions include it |
| `presets` | Imprint styles: fonts, sizes, leading, chapter opener style, drop cap, scene-break ornament, running heads. Built-in presets plus user copies. |
| `pen_name_profiles` | Reusable author and imprint details per pen name: name, imprint, logo, copyright template, "also by" list, bio, website. Fill once and every book uses it. |
| `scene_print_flags` | Per-scene or per-chapter overrides: start on recto, no drop cap, ornament off |

Pen-name profiles matter because you publish under 12 names across three imprints. A new book's copyright page and "Also by" page should fill themselves in.

---

## 4. Feature scope for v1

### 4.1 Publish workspace (UI)

Copy the layout of `ExportWorkspace.svelte`: **settings sidebar on the left, live preview on the right.**

- **Edition switcher**: Paperback · Hardcover · IngramSpark · EPUB
- **Book setup**: pen-name profile, title, subtitle, series and number, ISBN for each edition
- **Matter**: front and back matter list you can drag to reorder, with templates
- **Design**: preset picker (built-in presets) and overrides (body font and size, leading, chapter opener, drop cap on/off, ornament)
- **Page** (print only): trim size, paper colour, margins (auto from platform or custom), widow/orphan strictness, hyphenation on/off
- **Preview**: print shows rendered pages from Typst as PNG pages with facing spreads. EPUB shows a reflowable preview in an iframe with a device-width toggle (phone, e-reader, tablet).
- **Preflight panel**: errors and warnings before export (section 4.5)
- **Export**: the PDF or EPUB, plus a **cover-spec sheet** (trim, page count, spine width, full wrap dimensions with bleed) for your cover designer

### 4.2 Print layout features

- Mirrored margins, recto chapter starts (optional per preset), blank versos where needed
- Running heads (verso: author / recto: title; or recto: chapter title), none on chapter-opener pages
- Folio styles: roman numerals for front matter, arabic from chapter 1, or unnumbered front matter
- Chapter openers: sink (drop from the top), number style (word / numeral / ornament), title, optional epigraph
- Drop caps or small-caps lead-in for the first line after a chapter or scene break
- First paragraph after a heading or break is flush left; later paragraphs indent
- Scene-break ornament (glyph or SVG per preset). If the break lands at a page bottom, use the ornament instead of a blank line so readers can still see the break.
- Widow/orphan control and hyphenation (Typst supports both; Swedish and English hyphenation dictionaries are built in)
- Real small caps, old-style figures, ligatures (OpenType features from the preset)
- Bundled **OFL-licensed fonts only**, so embedding in PDF and EPUB is legal everywhere (e.g. EB Garamond, Crimson Pro, Libre Baskerville, Cormorant Garamond, Spectral, Literata, Alegreya)

### 4.3 EPUB upgrades (from Kindling's existing writer)

Kindling's EPUB is a valid start (EPUB 3, nav + NCX, cover). For retail it needs:

- One XHTML file per chapter (already true), plus `epub:type` semantics (`chapter`, `frontmatter`, `backmatter`, `copyright-page`, `dedication`, `epigraph`) and **landmarks** in `nav.xhtml`
- Preset-driven CSS that stays restrained: no forced fonts by default, an optional embedded font, `text-indent`, scene-break ornaments as images with alt text, drop caps that degrade safely on Kindle
- Metadata: series (`belongs-to-collection`), ISBN, publisher (imprint), rights, subjects, and **accessibility metadata** (`schema:accessMode`, `accessibilityFeature`, `accessibilitySummary`). The EU Accessibility Act has applied to ebooks sold in the EU since June 2025, and you're based in Sweden. Small publishers may be exempt, but adding the metadata costs almost nothing.
- Images: resize and compress, respect platform pixel limits, alt text is required
- Edition-specific matter: e.g. a clickable newsletter link in the EPUB, a QR code or URL in print, and an "Also by" page with store links only in the ebook
- **Validation**: run EPUBCheck on export. It's Java, so either detect an installed copy or document the one-line install. Show its messages in the preflight panel.

### 4.4 Importers

| Source | Approach |
|---|---|
| Kindling project | Native, nothing to build |
| Scrivener, Markdown | Existing Kindling parsers, nothing to build |
| **Word `.docx`** | **New Rust parser.** Read `word/document.xml` with `quick-xml` (already a dependency). Map Heading 1/2 to Part and Chapter, your scene-break marker (`***`, `#`, a centred ornament, or an empty "Scene Break" style) to scene splits, and italic/bold/small caps to runs. Show a mapping preview ("I found 32 chapters, 87 scenes") before committing, like Kindling's sync preview. |
| **Google Docs** | v1: *File → Download → Microsoft Word* in Google Docs, then use the `.docx` importer. No API, no OAuth, and it fits the offline promise. |
| Re-import | After an edit in Word or Docs, **replace prose in place** while keeping editions, matter and per-chapter overrides. Kindling's sync code (`commands/sync.rs`) has the pattern to copy. |

### 4.5 Preflight checks (layout only, no prose checks)

Errors block export; warnings don't.

- **Errors:** page size doesn't equal trim (+ bleed); gutter or outside margin below the platform minimum for the final page count; page count outside the trim's range; a font isn't embedded; an image extends past the margin without bleed enabled; EPUB fails EPUBCheck; ISBN missing for an edition that needs one
- **Warnings:** image under 300 DPI at print size; a chapter title on a different page from its first line; a scene break at the bottom of a page; a very short last line on a chapter's final page (a "runt"); an odd page count (padded automatically); body text below 10 pt

---

## 5. Built-in presets (starting points to refine with real samples)

These are **placeholders**. Tune each one by exporting a real chapter from that imprint and comparing it to books on the shelf in the same genre.

| Preset | Direction | Possible fonts | Details |
|---|---|---|---|
| **Stargazer** (cozy fantasy, retellings) | Warm, airy, storybook | EB Garamond body, Cormorant Garamond headings | Drop cap, ❦ scene ornament, generous chapter sink, small-caps lead-in |
| **Moonfish** (paranormal, gothic, urban fantasy) | Darker, higher contrast, dramatic | Spectral body, Libre Baskerville headings | Large chapter numerals, em-dash breaks, running heads in small caps |
| **Bitterling** (solarpunk, hopepunk, contemporary) | Clean, modern, open | Literata body and headings | Left-aligned chapter heads, ⁂ ornament, slightly looser leading |

The presets are generic and carry no imprint name; the imprint comes from the pen-name profile. Built-in preset ids never change, so a renamed built-in keeps every edition that uses it.

Store each preset as a Typst template plus matching EPUB CSS, kept together so they don't drift apart. A fourth preset for large-format (8×10″) non-fiction could follow later.

---

## 6. Build plan with Claude Code

Each phase ends with something you can run. Run phases in order; each depends on the one before.

### Phase 0: Fork and environment (half a day)

1. Fork `smith-and-web/kindling` on GitHub, clone it, and install the Tauri 2 prerequisites (Rust, Node 20+, and the platform's native build tools).
2. `npm install`, `npm run tauri dev`. Confirm the stock app runs before changing anything.
3. Rename the app (`productName`, `identifier`), **disable or redirect the updater**, and add an `upstream` git remote.
4. Add an **"Arnora Writer fork"** section to `CLAUDE.md`: goals, the rule that new code goes in `commands/publish/`, `src/lib/components/publish/` and `db/publish/` with minimal edits to existing files, and the new feature list.

> **Claude Code prompt:** "Read CLAUDE.md, docs/ARCHITECTURE.md and src-tauri/src/commands/export.rs. Rename the app to Arnora Writer (identifier com.YOURNAME.arnorawriter), disable the auto-updater, and add a 'Arnora Writer fork' section to CLAUDE.md describing the module layout in this plan. Don't change any other behaviour. Run npm run check:all and cargo test."

### Phase 1: Book IR + data model (2–3 days)

- `db/publish/`: migration with `editions`, `matter_items`, `presets`, `pen_name_profiles`, `scene_print_flags`, with tests
- `commands/publish/ir.rs`: TipTap HTML → `Block` tree, reusing `smartify_quotes` and `normalize_punctuation`; unit tests with HTML fixtures from the sample project
- Tauri commands for creating, reading, updating and deleting editions, matter and profiles

### Phase 2: Typst PDF pipeline (4–6 days, the biggest phase)

- Add the `typst`, `typst-pdf`, `typst-render` (for PNG previews) and `typst-assets` crates. Implement a minimal Typst `World` that serves the generated source plus bundled fonts from `resources/fonts/`.
- `commands/publish/typst_render.rs`: IR → Typst markup with **strict escaping**, because characters like `#`, `*`, `_`, `$`, `@`, `<` and `\` are Typst syntax. Write a property test that passes random text through and checks the output text matches.
- Two-pass compile for margins; even page count; TrimBox/BleedBox written with `lopdf`
- One preset (Stargazer) done well before adding the others
- **Golden tests:** render the sample project and check page count, page size and fonts embedded. Do snapshot-diffs of selected PNG pages, reusing Kindling's `qa/visual` harness.

> **Claude Code prompt:** "Implement Phase 2 from PLAN.md. Start with a spike: a Rust test that compiles a hard-coded 3-page Typst document with an embedded OFL font to PDF using the typst crates. Once that passes, build the IR→Typst renderer with escaping tests."

### Phase 3: Publish workspace UI (3–4 days)

- `PublishWorkspace.svelte` built from Press components, following `DESIGN_GUIDE.md`
- Edition switcher, settings sections, matter editor (reuse the TipTap editor for matter content)
- Preview: Typst → PNG pages for print, with a debounced re-render and a "spreads" view; a sandboxed iframe for EPUB
- Menu entry: **File → Publish…**

### Phase 4: Retail EPUB (2–3 days)

- New `commands/publish/epub.rs` that reads the IR. Reuse the zip and OPF helpers from `export.rs`, but don't change the old exporter, so upstream merges stay clean.
- Semantics, landmarks, series and accessibility metadata, preset CSS, edition-specific matter
- EPUBCheck integration and messages in the preflight panel

### Phase 5: `.docx` import (2–3 days)

- `parsers/docx.rs` with a mapping preview dialog
- Test with a Google Docs `.docx` export **and** a Word `.docx`. The two produce slightly different XML (Google Docs uses fewer named styles and more direct formatting).

### Phase 6: Preflight, cover-spec sheet, remaining presets (2–3 days)

- All the preflight rules in 4.5, driven by the platform TOML files
- Cover-spec sheet: spine width (KDP: page count × 0.002252″ for white paper, × 0.0025″ for cream), full wrap size with 0.125″ bleed, barcode area. Export it as Markdown or PDF to send to your cover artist.
- Moonfish and Bitterling presets (fonts bundled: Spectral, Libre Baskerville, Literata)

### Phase 7: Hardening and release (ongoing)

- Run one finished book from each imprint end to end and upload to KDP's **Print Previewer** and IngramSpark's eProof (both free before publishing). Fix what they flag.
- Build releases with GitHub Actions. Kindling's workflow in `.github/workflows/` already builds for macOS, Windows and Linux.
- Every few months: `git fetch upstream && git merge upstream/main`. Because new code lives in separate folders, conflicts should be rare.

**Rough total:** about 3–4 weeks of focused part-time sessions to reach a usable v1 for your own books.

---

## 7. Working with Claude Code on this repo

- **Run it in the repo root.** It reads `CLAUDE.md` automatically.
- Put this plan in the repo as `PLAN.md` and start each phase with *"Implement Phase N from PLAN.md."* Ask for a short design note before code on Phases 2 and 5.
- **Keep the CI checks on.** Clippy `-D warnings`, rustfmt, svelte-check and tests catch mistakes early. Kindling's coverage targets (≥95% lines and statements) are strict. Keep them for `commands/publish/` and relax them for UI only if they slow you down.
- One branch per phase, Conventional Commit messages (`feat(publish): …`). Commitlint enforces them.
- Ask Claude Code to **run the app and look at the output**: Kindling's `qa/visual` harness can take screenshots, and Typst can render PNG pages for Claude to check.
- Use your own back catalog as test fixtures, in a git-ignored folder, so tests reflect real books.

---

## 8. Risks and how to handle them

| Risk | Mitigation |
|---|---|
| IngramSpark rejects non-PDF/X files | PDF/A-1b + embedded fonts + correct boxes in v1; optional Ghostscript PDF/X-1a step; test with the free eProof before release day |
| Typst API changes between versions | Pin the exact crate version; isolate all Typst calls in one module |
| Upstream Kindling refactors `export.rs` | Don't edit it; only import helpers. If a helper moves, copy it into `publish/`. |
| `.docx` files vary a lot | Mapping preview plus manual "split here / merge" fixes before import is committed |
| Scope creep (cover design, editing tools) | Keep v1 to layout only, as decided. Cover design stays in your current tools; Arnora Writer only produces the spec sheet. |

---

## 9. Later ideas (v2+)

- Large print and special-edition presets (e.g. a 16 pt body for large print)
- Images and maps in the interior, with full-bleed support
- Batch rebuild: one command regenerates every edition of every book after a preset change, useful when you refresh an imprint's look
- Box sets: combine several projects into one EPUB with a shared table of contents
- Export Typst source for hand-tweaking an edge case

---

### Sources

- Kindling source code and `CLAUDE.md`, v1.4.1 — https://github.com/smith-and-web/kindling
- Kindling website — https://kindlingwriter.com/
- KDP: Set Trim Size, Bleed, and Margins — https://kdp.amazon.com/en_US/help/topic/GVBQ3CMEQW3W2VL6
- KDP: Paperback submission and spine guidelines — https://kdp.amazon.com/en_US/help/topic/G201857950
- IngramSpark: Interior File Creation — https://help.ingramspark.com/hc/en-us/articles/35306907207821-Interior-File-Creation
- Typst PDF export reference — https://typst.app/docs/reference/pdf/
- Typst 0.14 changelog — https://typst.app/docs/changelog/0.14.0/
