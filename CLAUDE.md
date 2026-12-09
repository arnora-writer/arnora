# Kindling — Project Context

Kindling is a **free, open-source, local-first desktop writing app** for plotters and
outliners. It bridges the gap between a story outline and a first draft: scene beats
from an imported outline appear as expandable prompts in a scaffolded writing view.

> This file is the conventions channel for automated agents (e.g. blacksmith) and for
> interactive Claude Code. Blacksmith does **not** read `.claude/settings.json`, so any
> guidance an agent needs must live here.

## Arnora Writer fork (read first)

This repository is **Arnora Writer**, a fork of Kindling v1.4.1 (MIT). Everything below
still applies, with these additions:

- **Identity.** `productName` is `Arnora Writer` and `identifier` is
  `com.arnorawriter.app`, so the app keeps its own data folder and never shares one with
  a Kindling install. Don't change either back.
- **No auto-updater.** The Tauri updater plugin is removed (Rust plugin, Cargo
  dependency, capability, config block and the launch-time check). Kindling's endpoint
  would replace this fork with stock Kindling. Don't re-add it unless it points at
  Arnora Writer's own releases with Arnora Writer's own signing key.
- **Native strings.** `src-tauri/src/brand.rs` renames "kindling" in menu labels (hooked
  once in `menu.rs`), and `ui.showError` runs `brand()` on backend error text, so Kindling's
  string tables stay as they are.
- **No Send Feedback.** Kindling's feedback dialog posted to Kindling's own server, so the
  Help menu item, About button, dialog and `submit_feedback` registration are removed.
  `commands/feedback.rs` is kept only for easier upstream merges. Don't re-register it.
- **No AI, no cloud** still holds. Layout needs neither. Google Docs input is a `.docx`
  download, never the Google API.
- **License.** Keep Josh Smith's MIT copyright line in `LICENSE`.
- **Branding.** Kindling's artwork (Press: `static/brand/`, favicons, app icons) has no
  licence, so the app shows Arnora Writer's own placeholder art from `static/arnora/`
  (generated, original) and its own `src-tauri/icons/`. Never run
  `sync:design-system -- --with-app-icons`: it would put Kindling's icons back. Interface
  copy is renamed by `brand()` (`src/lib/arnora/brand.ts`), hooked once into the i18n
  layer, so don't edit "kindling" out of the locale catalogs. Version numbers are Arnora
  Writer's own, starting at 0.1.0.
- **Scope.** Arnora Writer adds a Publish workspace (print PDF via Typst, retail EPUB 3).
  It does layout only, never prose editing. The full plan, with phases, is `PLAN.md` at
  the repo root. Start a phase with "Implement Phase N from PLAN.md."
- **Goals (v1).** KDP paperback PDF, KDP hardcover / IngramSpark PDF, and a retail EPUB 3
  (KDP, Draft2Digital, Apple, Kobo). Inputs: Kindling projects, Scrivener, Markdown, and
  `.docx` (Word or a Google Docs download). Three generic built-in presets: Stargazer,
  Moonfish, Bitterling (no imprint names; ids are fixed, so renames migrate
  themselves). Pen-name profiles fill copyright, imprint and "Also by" pages.
- **Where new code goes.** Keep fork code in its own folders so upstream merges stay
  clean, and keep edits to existing Kindling files to one-line hooks:
  - `src-tauri/src/commands/publish/`: Book IR (`ir.rs`), publish Tauri commands, and
    later the Typst renderer and retail EPUB writer.
  - `src-tauri/src/db/publish/`: the publish tables (`editions`, `matter_items`,
    `presets`, `pen_name_profiles`, `scene_print_flags`) and their queries. They are
    created by `db::publish::initialize`, called once from `db/schema.rs`. Never alter
    Kindling's own tables for publish features.
  - `src-tauri/resources/platforms/*.toml`: platform rules (trim sizes, margin tables)
    as data, not constants.
  - `src-tauri/resources/typst/book.typ` and `src-tauri/resources/fonts/`: the print
    template and the bundled OFL fonts (each with its licence), compiled into the
    binary. Typst crates are pinned with `=`; all Typst calls live in
    `commands/publish/typst_world.rs` and `print_pdf.rs`. Book text reaches Typst only
    as JSON data, never as markup, so it needs no escaping.
  - `src/lib/components/publish/`: the Publish workspace UI, built from Press components.
  - `src-tauri/src/parsers/docx/`: the Word / Google Docs `.docx` importer (Phase 5), with
    its commands in `commands/publish/docx_import.rs` and the mapping preview in
    `src/lib/components/publish/DocxImportDialog.svelte`. Fixtures: `src-tauri/tests/fixtures/docx/`.
    Markdown manuscripts share it: `parsers/docx/markdown.rs` reads `.md` prose into the same
    paragraphs, `markdown_is_manuscript` tells a manuscript from Kindling's outline format,
    and only outlines keep Kindling's beat import (`parsers/markdown.rs`, left untouched).
  - `commands/publish/preflight.rs` (Phase 6): print and ebook preflight. Errors block
    export, warnings don't. Platform limits come from the platform TOML; page checks read
    invisible `<pf>` markers that `book.typ` places at headings, scene breaks and chapter
    ends. `commands/publish/cover_spec.rs` builds the cover-spec sheet (Markdown plus a
    full-size PDF template from `resources/typst/cover.typ`) from each TOML's `[cover]`.
- **Reusing Kindling helpers.** Import from `export.rs` (e.g.
  `transform_text_in_context` for smart quotes and dashes) and `parsers/html.rs`; don't
  change their behaviour. If upstream moves a helper, copy it into `publish/`.
- **Book IR.** Every output reads the same typed tree (`commands/publish/ir.rs`), never
  TipTap HTML directly. Typography cleanup happens once, while building the IR.
- **Upstream.** Track Kindling with an `upstream` remote:
  `git remote add upstream https://github.com/smith-and-web/kindling.git`, then
  `git fetch upstream && git merge upstream/main` every few months.
- **Kindling naming left on purpose.** The Rust crate (`kindling`), `KINDLING_DATA_DIR`,
  and the `.kindling-review` / `.kindling-feedback` file formats keep their names so
  upstream merges stay easy and files stay compatible.

## Product invariants (do not violate)

- **No AI, no cloud, no subscription.** This is the core promise on the website and
  README. Never add AI features, telemetry, network calls for core features, cloud
  sync, accounts, or paid tiers to the product. It works fully offline.
- **Local-first.** Projects are local SQLite files. Don't introduce a server or remote
  storage dependency.
- **Privacy.** No analytics or phone-home in the app.
- **License:** MIT. Keep it that way.

## Tech stack

- **Frontend:** Svelte 5 (runes) + TypeScript + Tailwind CSS v4, built with Vite.
- **Backend:** Rust + Tauri 2.x.
- **Database:** SQLite via `rusqlite` (schema defined in code).
- **Editor:** TipTap.
- **Tests:** Vitest (frontend), `cargo test` (Rust), WebDriverIO (e2e).

## Layout

```
src/                      Svelte 5 + TS frontend
  lib/components/         UI components (*.svelte, co-located *.test.ts)
  lib/stores/            Runed stores (*.svelte.ts)
  lib/utils/             Helpers (theme, import, ...)
  app.css                Tailwind + Press imports, fonts, and app-wide styles
  styles/press/           Generated read-only mirror + Tailwind token bridge
src-tauri/src/           Rust backend
  commands/              Tauri IPC commands (import, export, crud, sync, ...)
  parsers/               Import parsers: plottr, ywriter, scrivener, longform, markdown
  models/                Domain structs (project, chapter, scene, beat, character, ...)
  db/                    SQLite layer; schema.rs is the source of truth for the schema
  lib.rs                 App entry; tauri::generate_context! (embeds frontend dist/)
e2e/                     WebDriverIO end-to-end suite (separate npm package)
```

## Commands

```bash
npm run tauri dev        # run the app in development
npm run tauri build      # production build

npm test                 # frontend unit tests (vitest run)
npm test -- --coverage   # frontend tests with coverage gate
npm run check            # svelte-check (types)
npm run lint             # eslint src/
npm run format:check     # prettier check
npm run sync:design-system   # sync Press from the sibling press repo (../press)
npm run check:design-system  # fail if a synced file or generated bridge drifted
# Arnora Writer: never add -- --with-app-icons (it restores Kindling's icons).

cd src-tauri && cargo test --all-features                                  # Rust tests
cd src-tauri && cargo clippy --all-targets --all-features -- -D warnings   # Rust lint
cd src-tauri && cargo fmt --all -- --check                                 # Rust format

npm run check:all        # everything CI checks (types, format, lint, rust fmt+clippy)
```

## Press design system

`../press` ([smith-and-web/press](https://github.com/smith-and-web/press), the
`@kindling/design-system` package) is the canonical source for the app's colours,
typography, spacing, states, elevation, controls and brand artwork. The old
`../brand-assets` repo is retired; never sync from it. Read `DESIGN_GUIDE.md`
(a mirror of Press `DESIGN.md`) before changing UI, and
`../press/docs/APPLICATION_COMPONENTS.md` for component APIs. Never define a
token locally or hand-edit anything the sync writes; change Press upstream, then
run `npm run sync:design-system` here. `npm run check:design-system` fails if a
mirrored byte drifts from `src/styles/press/MANIFEST.json`.

The mirror is `src/styles/press/`: `tokens.css` / `tokens.json`,
`application.css` (the `ka-*` control layer, imported in `layer(components)`),
`fonts.css` (Press WOFF2 faces bundled in `static/fonts/`), `svelte/` (the 22
Press Svelte 5 components plus the editor entry, importable as
`import { Button, Field } from "$press/svelte"`), and the generated Tailwind
bridge `tailwind.css`. Brand SVGs live in `static/brand/`.

The application surface is `.press-app` (set on `#app`): Inter controls,
Fraunces headings, Newsreader manuscript; light, dark and system chrome, with
the manuscript staying light paper (`--color-prose-*`) in dark mode. One
implementation per control role: use the Press component or its `ka-*` class
before writing a control by hand. Standalone controls are 44px
(`min-h-press-target`). Focus is a 2px accent-text outline offset 3px.
Disabled is a token pair, never opacity. Hairlines separate in-flow groups;
shadows are for floating layers and the mounted manuscript sheet only.

Use token-backed utilities from the generated Tailwind bridge. Never free-hand a
hex, font family, font size, z-index or reduced text opacity in app UI. The
brand name is always lowercase `kindling` in Kindling's catalogs; in this fork
`brand()` shows it as `Arnora Writer`, and new fork copy writes `Arnora Writer`. Verify shared-style
changes through computed styles in both themes because component-scoped Svelte
CSS can win the cascade.

## Conventions

- **Commits:** [Conventional Commits](https://www.conventionalcommits.org/), enforced by
  commitlint (`commitlint.config.js`) via the `.githooks/commit-msg` hook **and** the CI
  "Commit Messages" check. Format is `type(scope): subject` (subject case is not
  enforced); valid types are `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`,
  `build`,
  `ci`, `chore`, `revert` (e.g. `feat(export): ...`, `fix(scrivener): ...`). A bare
  `<word>: ...` (no valid type) is rejected.
- **Formatting:** Prettier (frontend) and `cargo fmt` (Rust) — run before committing.
- **Linting:** ESLint (frontend) and `clippy -D warnings` (Rust) must be clean.
- **Svelte 5:** use runes (`$state`, `$derived`, `$props`, etc.); stores live in
  `*.svelte.ts` files. Co-locate component tests as `*.test.ts`.
- **Tests are required for new code.** Coverage thresholds are CI-enforced
  (statements ≥95%, branches ≥65%, functions ≥98%, lines ≥95%). Add tests with any
  behavior change.
- **DOCX export** follows Standard Manuscript Format — don't change those rules casually.

### Commit type and scope feed the release notes

Release notes are generated from commit messages —
`npm run changelog` runs `conventional-changelog -p conventionalcommits -i
CHANGELOG.md -s`. The commit message _is_ the release note, so two things are
worth getting right at commit time because they are tedious to fix afterwards.

**Type decides whether users see it.** In practice this preset renders only
`feat` (Features) and `fix` (Bug Fixes) sections; `chore`, `docs`, `style`,
`refactor`, `test`, `ci` and `build` are hidden. So pick the type by asking
whether a _writer using Kindling_ would care. Work on the toolchain, CI, git
hooks or the blacksmith orchestrator is `chore` or `ci` even when it fixes
something — `fix(blacksmith): ...` puts an automation detail in front of end
users, and the 1.1.0 notes already carry `fix(dev)` and `fix(mock)` entries
that mean nothing to a novelist.

**Scope should name a product area, not a work item.** Good: `export`,
`scrivener`, `plottr`, `editor`, `import`, `db`, `ui`. Not a PRD id, work-unit
id, branch name or ticket number — `feat(wu-01): ...` renders as a headline
feature scoped to a label no reader can interpret. If a work unit spans one
product area, use that area; if it spans several, split the commit.

Neither rule is machine-enforced. Commitlint checks the type is in its
`type-enum` and that the scope is kebab-case — `wu-01` passes both, and scope
is optional. The CI "Commit Messages" check will not catch a mis-typed `fix` or
a meaningless scope.

**Two gotchas when actually cutting the notes.** `npm run changelog` emits only
the _unreleased_ section and takes the version from `package.json`, so while
`package.json` still matches the latest tag it outputs nothing — bump the
version first, then generate. And CHANGELOG.md is currently stale: its newest
entry is `0.2.0-alpha`, so 1.0.0-beta through 1.2.0 were never appended.
`npm run changelog:all` (`-r 0`) regenerates the whole file from history and
will overwrite any hand-edited prose in it — check the diff rather than
trusting it.

The release workflow does not generate notes. It reads the `## [x.y.z]` section
for the pushed tag from the committed CHANGELOG.md and fails if that section is
missing, so bump, generate, hand-edit and commit the section before tagging.

## The IPC boundary (Rust ↔ TypeScript)

Rust and TypeScript are maintained independently and **nothing checks their
agreement at build time**. Currently 199 `#[tauri::command]` functions, 198
registered (`submit_feedback` is left unregistered on purpose). Three things must line
up for every command:

1. The function is annotated `#[tauri::command]` (in `src-tauri/src/commands/`).
2. It is listed in `tauri::generate_handler![...]` in `src-tauri/src/lib.rs`.
   **A command that exists but isn't registered compiles fine and fails only at
   runtime** — check the count matches after adding or renaming one.
3. The frontend `invoke("name", { args })` matches the command name and its
   argument names exactly.

Two conversions that hide mismatches:

- **Tauri maps Rust `snake_case` parameters to `camelCase` on the JS side.** A
  mismatch here arrives as a missing or `null` argument, not an error.
- **A Rust `Err` becomes a rejected promise.** With no `catch` at the call site
  the failure is silent and the UI simply does nothing. Every `invoke` needs
  error handling; a missing one is a real defect, not a style nit.

Also: a Tauri plugin or filesystem/shell capability the frontend calls must be
permitted in `src-tauri/capabilities/default.json`, or it fails at runtime with a
misleading message.

`npm run dev` runs Vite **without** the Rust backend, so every `invoke` fails
there. Verify anything touching the boundary with `npm run tauri dev`.

## Sensitive areas (touch only with explicit intent)

- `src-tauri/src/db/schema.rs` — the SQLite schema. Changes affect existing user files.
- `../press/design-system/` — canonical Press tokens, controls and components.
  `src/styles/press/`, `static/fonts/`, `static/brand/` and `DESIGN_GUIDE.md` are
  generated mirrors and must not be hand-edited.
- `Cargo.lock` / `package-lock.json` — don't add or bump dependencies unsupervised.

## Automation: blacksmith

This repo is onboarded to [blacksmith](https://github.com/smith-and-web/blacksmith), a
PRD-driven agentic orchestrator. PRDs live in `prds/`; see `prds/TEMPLATE.prd.md`.
Toolchain gates are in `blacksmith.toml`; runtime config in `blacksmith.config.toml`.

```bash
blacksmith validate prds/<feature>.prd.md   # offline contract check (no spend)
blacksmith prds/<feature>.prd.md            # run a PRD (needs BLACKSMITH_ANTHROPIC_API_KEY in .env)
```

### Working under blacksmith (required for automated runs)

Before completing **any** work unit, run the formatters with their tools — do **not**
hand-format to match rustfmt/Prettier. Blacksmith's `auto_fix` stage also runs each
layer's `fix_cmd` (in `blacksmith.toml`) on your commit as a backstop, but format anyway:

- Rust changes: `cd src-tauri && cargo fmt --all`
- Frontend changes: `npm run format`

Then run the relevant tests and linters before finishing: `cargo test --all-features` /
`cargo clippy --all-targets --all-features -- -D warnings` for Rust, and `npm test` /
`npm run check` / `npm run lint` for the frontend. CI checks formatting with `--check`
and the pre-push hook rejects unformatted code, which surfaces only as
`open_pr: push not observed`.
