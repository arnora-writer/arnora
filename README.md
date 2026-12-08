# Arnora Writer

**Free, offline book layout for independent authors.** Arnora Writer turns a finished
manuscript into a print-ready paperback or hardcover PDF and a retail EPUB 3, ready to
upload to KDP, IngramSpark, Draft2Digital, Apple Books and Kobo.

It does layout only. Your words stay exactly as you wrote them.

> **A fork of Kindling.** Arnora Writer is built on
> [Kindling](https://github.com/smith-and-web/kindling) v1.4.1 by Josh Smith, a free,
> open-source writing app for plotters and outliners, used under the MIT License. It keeps
> Kindling's writing tools and adds a Publish workspace. Arnora Writer is not affiliated
> with or supported by the Kindling project, so please report problems
> [here](https://github.com/arnora-writer/arnora/issues), not upstream.

## What it does

| You bring                                                        | You get                                                                            |
| ---------------------------------------------------------------- | ---------------------------------------------------------------------------------- |
| A Word document (`.docx`)                                        | **KDP paperback PDF** at any standard KDP trim, with or without bleed              |
| A Google Doc, downloaded as `.docx`                              | **KDP hardcover / IngramSpark PDF** (PDF/A-1b, fonts embedded, correct page boxes) |
| Markdown (`.md`)                                                 | **Retail EPUB 3** for KDP, Draft2Digital, Apple Books and Kobo                     |
| A Scrivener 3 project, or a project you wrote in Kindling/Arnora | A **cover spec sheet** with spine width and a full-size cover template PDF         |

- **Live previews.** See every print page and the ebook as you change the design.
- **Front and back matter.** Title, copyright, dedication, epigraph, table of contents,
  "Also by", about the author and newsletter pages, filled in from reusable pen-name
  profiles.
- **Word import with a preview.** Arnora Writer shows how it split your `.docx` into
  chapters and scenes before anything is imported, and you can fix the splits.
- **Preflight.** Checks your edition against the platform's rules (page counts, margins,
  trim, cover size). Errors stop the export; warnings don't.
- **Smart typography.** Curly quotes, proper dashes and ellipses, widows and orphans,
  drop caps, small-caps lead-ins and scene-break ornaments, applied once for every
  output.
- **EPUBCheck.** If you have [EPUBCheck](https://www.w3.org/publishing/epubcheck/)
  installed, Arnora Writer finds it and validates every EPUB you export.

## Presets

Three built-in presets give you a finished look in one click. Duplicate one to make it
your own.

| Preset         | Body / headings                  | Character                                                                 |
| -------------- | -------------------------------- | ------------------------------------------------------------------------- |
| **Stargazer**  | EB Garamond / Cormorant Garamond | Classic and literary: centred chapter openings, drop caps, ❦ scene breaks |
| **Moonfish**   | Spectral / Libre Baskerville     | Crisp and modern: numeral chapters, small-caps running heads, — breaks    |
| **Bitterling** | Literata / Literata              | Clean and contemporary: left-aligned headings, ⁂ scene breaks             |

All fonts are bundled under the SIL Open Font License, so nothing is downloaded and
every font is embedded in your PDF and, if you choose, your EPUB.

## Platforms covered

Platform rules live in plain data files in
[`src-tauri/resources/platforms/`](src-tauri/resources/platforms), one per target:

- **KDP paperback**: trims, gutter by page count, bleed and spine width.
- **KDP hardcover**: case-laminate trims and page limits.
- **IngramSpark**: margins, last-page rule and cover template guidance.
- **Retail EPUB**: cover image size and format limits for the major stores.

Always proof with the platform's own free tools before you publish: KDP's Print
Previewer and IngramSpark's eProof.

## Privacy

Arnora Writer has **no AI, no cloud, no account and no subscription**. It has no
analytics or telemetry, never checks for updates, and never sends your manuscript
anywhere. Projects are local SQLite files, and importing, layout and export all work
offline. Links in the About dialog open in your browser.

## Writing tools from Kindling

Everything Kindling 1.4.1 does is still here if you want to draft in the same app: a
scaffolded writing view with your outline's beats beside your prose, imports from
Plottr, Scrivener, yWriter, novelWriter, Obsidian Longform and Markdown, draft history,
editorial review packages, reference panels, writing goals, and Standard Manuscript
Format `.docx` export. See [Kindling's README](https://github.com/smith-and-web/kindling#readme)
for the full tour.

## Download

Releases will be published on the
[Releases page](https://github.com/arnora-writer/arnora/releases) for macOS (Universal),
Windows (x64) and Linux (x64). Each release includes `checksums.sha256`.

Builds are not code-signed yet. On macOS, the first time you open the app, right-click
it and choose **Open**, then confirm. On Windows, choose **More info → Run anyway** in
SmartScreen.

## Build from source

**Prerequisites**

- [Node.js](https://nodejs.org/) 20 or newer
- [Rust](https://rustup.rs/) (stable)
- The [Tauri prerequisites](https://tauri.app/start/prerequisites/) for your platform.
  On Debian or Ubuntu:
  `sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev`

```bash
git clone https://github.com/arnora-writer/arnora.git
cd arnora
npm install

npm run tauri dev        # run the app
npm run tauri build      # build an installer for your platform
```

The installers land in `src-tauri/target/release/bundle/`.

Debug builds honour `KINDLING_DATA_DIR` (the name is kept from Kindling), so you can try
the app against a scratch library:

```bash
KINDLING_DATA_DIR="$(mktemp -d)" npm run tauri dev
```

### Tests

```bash
npm test                 # frontend unit tests
npm run check:all        # types, format, lint, Rust fmt and clippy
cd src-tauri && cargo test --all-features
```

To validate the sample EPUB with a local EPUBCheck:

```bash
cd src-tauri && cargo test --lib epub::tests::the_sample_passes_epubcheck -- --ignored
```

## How it fits together

Every output reads the same typed book tree (`src-tauri/src/commands/publish/ir.rs`).
Print PDFs are typeset by [Typst](https://typst.app/), compiled into the app, from the
template in `src-tauri/resources/typst/book.typ`. Book text reaches Typst only as data,
never as markup. The Publish workspace UI is in `src/lib/components/publish/`.
[`PLAN.md`](PLAN.md) has the full design, and [`CLAUDE.md`](CLAUDE.md) the conventions.

## Contributing

Issues and pull requests are welcome on
[arnora-writer/arnora](https://github.com/arnora-writer/arnora). Commits follow
[Conventional Commits](https://www.conventionalcommits.org/), checked by commitlint.
Please don't send Arnora Writer changes to the Kindling repository.

## License

Arnora Writer's source code is [MIT](LICENSE) licensed, free for personal and commercial
use.

```
Copyright (c) 2025 Josh Smith
Copyright (c) 2026 Arnora Writer contributors
```

The files mirrored from Kindling's Press design system (`src/styles/press/`,
`DESIGN_GUIDE.md`, and Kindling's brand artwork in `static/brand/`, `static/favicon.*` and
`static/app-icon.svg`) are not covered by the MIT licence; see
[Press's rights notice](https://github.com/smith-and-web/press/blob/main/LICENSE.md).
Arnora Writer does not display Kindling's artwork; its own placeholder logo and app icon
are in `static/arnora/` and `src-tauri/icons/`. The bundled fonts are distributed under the SIL Open Font License, with each licence next
to its font in `static/fonts/licenses/` and `src-tauri/resources/fonts/`.

## Acknowledgments

- [Kindling](https://github.com/smith-and-web/kindling) by Josh Smith, the app this is
  built on
- [Typst](https://typst.app/), [Tauri](https://tauri.app/), [Svelte](https://svelte.dev/)
  and [TipTap](https://tiptap.dev/)
- The designers of EB Garamond, Cormorant Garamond, Spectral, Libre Baskerville, Literata,
  Inter, Fraunces and Newsreader
