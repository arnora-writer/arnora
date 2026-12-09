//! Word / Google Docs `.docx` import commands (Arnora Writer, Phase 5).
//!
//! `preview_docx_import` reads the file and reports what an import would
//! create, so the mapping preview can show counts and let the writer adjust
//! heading roles and scene-break options. `import_docx` creates the project
//! with the same options. Nothing leaves the machine.
use rusqlite::Connection;
use tauri::State;

use crate::commands::AppState;
use crate::db;
use crate::models::Project;
use crate::parsers::docx::{self, DocxOptions, DocxPreview, ParsedDocx};

/// Insert a parsed `.docx` project in one transaction.
pub(crate) fn insert_docx(conn: &mut Connection, parsed: &ParsedDocx) -> Result<(), String> {
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    db::insert_project(&tx, &parsed.project).map_err(|e| e.to_string())?;
    for chapter in &parsed.chapters {
        db::insert_chapter(&tx, chapter).map_err(|e| e.to_string())?;
    }
    for scene in &parsed.scenes {
        db::insert_scene(&tx, scene).map_err(|e| e.to_string())?;
    }
    tx.commit().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn preview_docx_import(
    path: String,
    options: Option<DocxOptions>,
) -> Result<DocxPreview, String> {
    docx::preview(&path, options.as_ref()).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn import_docx(
    path: String,
    options: Option<DocxOptions>,
    state: State<'_, AppState>,
) -> Result<Project, String> {
    let parsed = docx::parse_manuscript(&path, options.as_ref()).map_err(|e| e.to_string())?;
    let mut conn = state.db.lock().map_err(|e| e.to_string())?;
    insert_docx(&mut conn, &parsed)?;
    Ok(parsed.project)
}

/// Whether a Markdown file is a manuscript (prose) rather than an outline.
/// Manuscripts go through the mapping preview (`preview_docx_import` and
/// `import_docx` read `.md` files too); outlines keep Kindling's beat import.
#[tauri::command]
pub async fn markdown_is_manuscript(path: String) -> Result<bool, String> {
    let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    Ok(docx::looks_like_manuscript(&text))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::publish::ir::{self, Block, Inline, Section};
    use crate::db::initialize_schema;

    fn fixture() -> std::path::PathBuf {
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/docx/word-style.docx")
    }

    #[test]
    fn an_imported_docx_reaches_the_book_ir() {
        let mut conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON").unwrap();
        initialize_schema(&conn).unwrap();
        let parsed = docx::parse_docx(fixture(), None).unwrap();
        insert_docx(&mut conn, &parsed).unwrap();

        let project = db::get_project(&conn, &parsed.project.id).unwrap().unwrap();
        assert_eq!(project.name, "The Lantern Keeper");
        assert_eq!(project.source_type, crate::models::SourceType::Docx);

        let book = ir::build_book(&conn, &parsed.project.id).unwrap();
        let parts = book
            .sections
            .iter()
            .filter(|s| matches!(s, Section::Part { .. }))
            .count();
        let chapters: Vec<&ir::ChapterIr> = book
            .sections
            .iter()
            .filter_map(|s| match s {
                Section::Chapter(c) => Some(c),
                _ => None,
            })
            .collect();
        assert_eq!((parts, chapters.len()), (2, 3));

        let mill = &chapters[0];
        assert_eq!(mill.title, "The Mill");
        let Block::Paragraph { inlines, .. } = &mill.blocks[0] else {
            panic!("expected a paragraph, got {:?}", mill.blocks[0]);
        };
        let styled = |pred: fn(&ir::Run) -> bool| -> Vec<String> {
            inlines
                .iter()
                .filter_map(|i| match i {
                    Inline::Text(r) if pred(r) => Some(r.text.clone()),
                    _ => None,
                })
                .collect()
        };
        assert_eq!(styled(|r| r.italic), vec!["slowly"]);
        assert_eq!(styled(|r| r.small_caps), vec!["Lantern Guild"]);
        assert_eq!(styled(|r| r.bold), vec!["watch"]);
        // Typography runs once in the IR: straight quotes curl.
        let Block::Paragraph { inlines, .. } = &mill.blocks[1] else {
            panic!("expected a paragraph");
        };
        assert_eq!(
            ir::plain_text(inlines),
            "\u{201C}Who\u{2019}s there?\u{201D} she said."
        );
        // The `* * *` became a scene split, and the IR puts one break between.
        let breaks = mill
            .blocks
            .iter()
            .filter(|b| matches!(b, Block::SceneBreak { .. }))
            .count();
        assert_eq!(breaks, 1);
        assert!(mill
            .blocks
            .iter()
            .any(|b| matches!(b, Block::Blockquote { .. })));
        assert!(mill
            .blocks
            .iter()
            .any(|b| matches!(b, Block::List { ordered: true, .. })));
    }

    #[test]
    fn an_imported_markdown_manuscript_reaches_the_book_ir() {
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/markdown/manuscript.md");
        let mut conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON").unwrap();
        initialize_schema(&conn).unwrap();
        let parsed = docx::parse_manuscript(&path, None).unwrap();
        insert_docx(&mut conn, &parsed).unwrap();

        let book = ir::build_book(&conn, &parsed.project.id).unwrap();
        let chapters: Vec<&ir::ChapterIr> = book
            .sections
            .iter()
            .filter_map(|s| match s {
                Section::Chapter(c) => Some(c),
                _ => None,
            })
            .collect();
        assert_eq!(chapters.len(), 2);
        assert_eq!(chapters[0].title, "The Long Street");
        let italic = chapters[0].blocks.iter().any(|b| match b {
            Block::Paragraph { inlines, .. } => inlines
                .iter()
                .any(|i| matches!(i, Inline::Text(r) if r.italic && r.text == "north side first")),
            _ => false,
        });
        assert!(italic);
        assert!(chapters[0]
            .blocks
            .iter()
            .any(|b| matches!(b, Block::SceneBreak { .. })));
        // No beats: the prose is the scene's own text.
        assert!(db::get_beats(&conn, &parsed.scenes[0].id)
            .unwrap()
            .is_empty());

        assert!(tauri::async_runtime::block_on(markdown_is_manuscript(
            path.to_string_lossy().to_string()
        ))
        .unwrap());
        assert!(
            tauri::async_runtime::block_on(markdown_is_manuscript("/no/such.md".into())).is_err()
        );
    }

    #[test]
    fn insert_rolls_back_on_failure() {
        let mut conn = Connection::open_in_memory().unwrap();
        // No schema: the first insert fails and nothing is left behind.
        let parsed = docx::parse_docx(fixture(), None).unwrap();
        assert!(insert_docx(&mut conn, &parsed).is_err());
    }

    /// Write a print PDF, page PNGs and an EPUB from the Word fixture, for a
    /// visual check: `ARNORA_SAMPLE_DIR=dir cargo test --lib
    /// docx_import::tests::write_docx_samples -- --ignored`.
    #[test]
    #[ignore]
    fn write_docx_samples() {
        use crate::commands::publish::{create_edition_in, epub, print_pdf};
        use crate::db::publish::EditionKind;
        use base64::Engine;

        let dir = std::env::var("ARNORA_SAMPLE_DIR").expect("set ARNORA_SAMPLE_DIR");
        let dir = std::path::Path::new(&dir);
        std::fs::create_dir_all(dir).unwrap();
        let mut conn = Connection::open_in_memory().unwrap();
        initialize_schema(&conn).unwrap();
        let parsed = docx::parse_docx(fixture(), None).unwrap();
        std::fs::write(
            dir.join("word-import-preview.json"),
            serde_json::to_string_pretty(&parsed.preview).unwrap(),
        )
        .unwrap();
        insert_docx(&mut conn, &parsed).unwrap();
        let id = parsed.project.id;

        let mut print = create_edition_in(&conn, &id, "Paperback", EditionKind::Paperback).unwrap();
        print.trim_size = Some("6x9".into());
        crate::db::publish::update_edition(&conn, &print).unwrap();
        let inputs = print_pdf::gather_inputs(&conn, &print.id, 2026).unwrap();
        let pdf = dir.join("word-import-paperback-6x9.pdf");
        let report =
            print_pdf::write_print_pdf(&inputs, pdf.to_str().unwrap(), print_pdf::now_datetime())
                .unwrap();
        println!("{report:?}");
        let layout = print_pdf::lay_out_inputs(&inputs).unwrap();
        for page in print_pdf::render_pngs(&layout.document, &[], 1.5).unwrap() {
            let b64 = page.data_url.trim_start_matches("data:image/png;base64,");
            let png = base64::engine::general_purpose::STANDARD
                .decode(b64)
                .unwrap();
            std::fs::write(dir.join(format!("word-import-p{:02}.png", page.page)), png).unwrap();
        }

        let ebook = create_edition_in(&conn, &id, "Ebook", EditionKind::Epub).unwrap();
        let inputs = epub::gather_inputs(&conn, &ebook.id, 2026).unwrap();
        let extras = epub::Extras {
            cover: None,
            ornament_png: None,
        };
        let pkg = epub::build_package(&inputs, extras, "2026-12-08T12:00:00Z").unwrap();
        epub::write_epub(&pkg, dir.join("word-import.epub").to_str().unwrap()).unwrap();
    }
}
