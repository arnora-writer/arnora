use std::path::PathBuf;

use super::super::{
    looks_like_manuscript, parse_manuscript, parse_markdown_manuscript_text,
    refuse_manuscript_reimport, DocxOptions, HeadingRole,
};
use super::*;
use crate::models::{EditorMode, SourceType};

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

fn manuscript_path() -> PathBuf {
    fixtures().join("markdown/manuscript.md")
}

fn pieces(text: &str) -> Vec<Piece> {
    inline_pieces(text, &mut Dropped::default())
}

fn plain(text: &str) -> Piece {
    Piece::Text(text.to_string(), Marks::default())
}

fn marked(text: &str, f: fn(&mut Marks)) -> Piece {
    let mut marks = Marks::default();
    f(&mut marks);
    Piece::Text(text.to_string(), marks)
}

fn kinds(text: &str) -> Vec<ParaKind> {
    read_markdown(text)
        .document
        .paragraphs
        .iter()
        .map(|p| p.kind)
        .collect()
}

#[test]
fn a_markdown_manuscript_becomes_chapters_of_prose_not_beats() {
    let parsed = parse_manuscript(manuscript_path(), None).unwrap();
    assert_eq!(parsed.project.name, "THE LAMPLIGHTER'S APPRENTICE");
    assert_eq!(parsed.project.source_type, SourceType::Markdown);
    let titles: Vec<&str> = parsed.chapters.iter().map(|c| c.title.as_str()).collect();
    assert_eq!(titles, ["The Long Street", "Weather"]);

    // `* * *` splits chapter one into two scenes; chapter two is one scene.
    assert_eq!(parsed.scenes.len(), 3);
    assert!(parsed
        .scenes
        .iter()
        .all(|s| s.editor_mode == EditorMode::Page));
    assert_eq!(parsed.scenes[2].title, "Weather");
    let first = parsed.scenes[0].prose.as_deref().unwrap();
    assert!(first.starts_with("<p>The lamps on Harrow Street were lit by hand,"));
    assert!(first.contains("<em>north side first</em>"));
    assert!(first.contains("<strong>already lit</strong>"));
    let second = parsed.scenes[2].prose.as_deref().unwrap();
    assert!(second.contains("<blockquote><p>Never trust a lamp"));

    // Word counts come from the prose, and every prose word is counted once.
    let preview = &parsed.preview;
    assert_eq!(preview.chapter_count, 2);
    assert_eq!(preview.scene_count, 3);
    let from_html: i64 = parsed
        .scenes
        .iter()
        .map(|s| crate::db::writing::count_words(s.prose.as_deref().unwrap()))
        .sum();
    assert_eq!(i64::from(preview.word_count), from_html);
    assert!(preview.word_count > 300, "{}", preview.word_count);

    // Title page lines before chapter one are front matter, left out by default.
    assert_eq!(preview.front_matter_paragraphs, 3);
    assert!(!preview.front_matter_kept);
    let labels: Vec<(&str, HeadingRole)> = preview
        .levels
        .iter()
        .map(|l| (l.label.as_str(), l.role))
        .collect();
    assert_eq!(
        labels,
        [
            ("Title line (#)", HeadingRole::BookTitle),
            ("## headings", HeadingRole::Chapter),
            ("### headings", HeadingRole::Scene),
        ]
    );
}

#[test]
fn the_mapping_options_apply_to_markdown_too() {
    let options = DocxOptions {
        keep_front_matter: true,
        ..DocxOptions::default()
    };
    let parsed = parse_manuscript(manuscript_path(), Some(&options)).unwrap();
    assert_eq!(parsed.chapters[0].title, "Front Matter");
    assert!(parsed.scenes[0]
        .prose
        .as_deref()
        .unwrap()
        .contains("<strong>A. N. Author</strong>"));
}

#[test]
fn front_matter_names_the_project_and_author() {
    let text = "---\ntitle: Salt Roads\nauthor: ' Jo Penn '\n---\n## One\n\nText here.\n";
    let parsed = parse_markdown_manuscript_text(text, "file", None, None);
    assert_eq!(parsed.project.name, "Salt Roads");
    assert_eq!(parsed.project.author_pen_name.as_deref(), Some("Jo Penn"));
    assert_eq!(parsed.chapters[0].title, "One");

    // Front matter with no closing line is just text and a scene break.
    let (front, body) = split_front_matter("---\ntitle: x\n");
    assert_eq!(front, FrontMatter::default());
    assert_eq!(body, "---\ntitle: x\n");
    // A byte order mark does not hide the front matter.
    let parsed = parse_markdown_manuscript_text(&format!("\u{feff}{text}"), "f", None, None);
    assert_eq!(parsed.project.name, "Salt Roads");
}

#[test]
fn inline_marks_follow_markdown() {
    assert_eq!(
        pieces("a *b* **c** ***d*** ~~e~~ <u>f</u>"),
        [
            plain("a "),
            marked("b", |m| m.italic = true),
            plain(" "),
            marked("c", |m| m.bold = true),
            plain(" "),
            marked("d", |m| {
                m.bold = true;
                m.italic = true
            }),
            plain(" "),
            marked("e", |m| m.strike = true),
            plain(" "),
            marked("f", |m| m.underline = true),
        ]
    );
    assert_eq!(
        pieces("_a_ __b__ <em>c</em> <b>d</b> <s>e</s>"),
        [
            marked("a", |m| m.italic = true),
            plain(" "),
            marked("b", |m| m.bold = true),
            plain(" "),
            marked("c", |m| m.italic = true),
            plain(" "),
            marked("d", |m| m.bold = true),
            plain(" "),
            marked("e", |m| m.strike = true),
        ]
    );
}

#[test]
fn text_that_only_looks_like_markup_stays_as_typed() {
    for kept in [
        "snake_case_name",
        "2 * 3 = 6",
        "a lone * star",
        "an *unclosed emphasis",
        "four ****stars",
        "a ~single~ tilde",
        "x < y > z",
        "<span>tag</span>",
        "[not a link] (here)",
    ] {
        assert_eq!(pieces(kept), [plain(kept)], "{kept}");
    }
    assert_eq!(pieces(r"\*not italic\*"), [plain("*not italic*")]);
    assert_eq!(pieces("say `*this*` please"), [plain("say *this* please")]);
    assert_eq!(pieces("open `tick"), [plain("open `tick")]);
    assert_eq!(pieces(r"back\slash"), [plain(r"back\slash")]);
}

#[test]
fn links_keep_their_text_and_images_and_notes_are_counted() {
    let mut dropped = Dropped::default();
    let got = inline_pieces(
        "See [the *map*](https://example.com) ![pic](a.png) here[^1] and [^2](x) [^open",
        &mut dropped,
    );
    assert_eq!(
        got,
        [
            plain("See the "),
            marked("map", |m| m.italic = true),
            plain("  here and  [^open"),
        ]
    );
    assert_eq!((dropped.images, dropped.notes), (1, 2));
    assert_eq!(
        pieces("[unclosed](link"),
        [plain("[unclosed](link")],
        "no closing parenthesis"
    );
    assert_eq!(pieces("[nested [brackets"), [plain("[nested [brackets")]);
}

#[test]
fn line_breaks_and_wrapped_lines() {
    let doc = read_markdown("One line  \nnext line\\\nlast<br>after\nsoft\nwrap\n");
    let p = &doc.document.paragraphs[0];
    assert_eq!(
        p.pieces,
        [
            plain("One line"),
            Piece::Break,
            plain("next line"),
            Piece::Break,
            plain("last"),
            Piece::Break,
            plain("after soft wrap"),
        ]
    );
}

#[test]
fn blocks_are_classified() {
    let text = "Title\n=====\n\n# Head #\n\n## Chapter\n\nBody one\ncontinued.\n\n> Quote one\n> still one\n>\n> Quote two\n\n- item\n  wrapped\n* star\n+ plus\n1. first\n2) second\n\n***\n\n#\n\n___\n\n```\n*code*\n```\n\n| a | b |\n|---|---|\n| c | d |\n\n[^1]: A note.\n\n<!-- hidden\ncomment -->\n\n    indented code\n\n#hashtag\n\n";
    let doc = read_markdown(text);
    let kinds: Vec<ParaKind> = doc.document.paragraphs.iter().map(|p| p.kind).collect();
    assert_eq!(
        kinds,
        [
            ParaKind::Heading(1),
            ParaKind::Heading(1),
            ParaKind::Heading(2),
            ParaKind::Body,
            ParaKind::Quote,
            ParaKind::Quote,
            ParaKind::ListItem { ordered: false },
            ParaKind::ListItem { ordered: false },
            ParaKind::ListItem { ordered: false },
            ParaKind::ListItem { ordered: true },
            ParaKind::ListItem { ordered: true },
            ParaKind::SceneBreak,
            ParaKind::SceneBreak,
            ParaKind::SceneBreak,
            ParaKind::Body,
            ParaKind::Body,
            ParaKind::Body,
            ParaKind::Body,
            ParaKind::Body,
        ]
    );
    let texts: Vec<String> = doc.document.paragraphs.iter().map(|p| p.text()).collect();
    assert_eq!(texts[1], "Head");
    assert_eq!(texts[3], "Body one continued.");
    assert_eq!(texts[4], "Quote one still one");
    assert_eq!(texts[6], "item wrapped");
    assert_eq!(texts[14], "*code*", "fenced code is kept literally");
    assert_eq!(texts[15], "a b");
    assert_eq!(texts[16], "c d");
    assert_eq!(texts[17], "indented code");
    assert_eq!(texts[18], "#hashtag");
    assert_eq!(
        (
            doc.document.dropped.tables,
            doc.document.dropped.notes,
            doc.document.dropped.comments
        ),
        (1, 1, 1)
    );
}

#[test]
fn a_rule_right_under_a_paragraph_is_a_scene_break() {
    assert_eq!(
        kinds("Last line of a scene.\n---\nFirst of the next.\n"),
        [ParaKind::Body, ParaKind::SceneBreak, ParaKind::Body]
    );
    // So is "===" under a paragraph of several lines; under one line it is a title.
    assert_eq!(
        kinds("one\ntwo\n===\n"),
        [ParaKind::Body, ParaKind::SceneBreak]
    );
}

#[test]
fn extra_empty_lines_are_empty_paragraphs() {
    assert_eq!(
        kinds("One.\n\nTwo.\n\n\n\nThree.\n"),
        [
            ParaKind::Body,
            ParaKind::Body,
            ParaKind::Blank,
            ParaKind::Blank,
            ParaKind::Body
        ]
    );
    let text = "## One\n\nA.\n\n\nB.\n\nC.\n";
    let options = DocxOptions {
        blank_line_break: 1,
        ..DocxOptions::default()
    };
    let parsed = parse_markdown_manuscript_text(text, "f", None, Some(&options));
    assert_eq!(
        parsed.scenes.len(),
        2,
        "the extra empty line splits A from B"
    );
    assert_eq!(parsed.preview.single_blank_runs, 1);
}

#[test]
fn an_unclosed_comment_or_fence_keeps_its_text() {
    assert_eq!(
        read_markdown("Before <!-- never closed\n")
            .document
            .paragraphs[0]
            .text(),
        "Before <!-- never closed"
    );
    assert_eq!(
        read_markdown("```\nstill text\n").document.paragraphs[0].text(),
        "still text"
    );
}

#[test]
fn a_paragraph_of_only_an_image_is_left_out() {
    let doc = read_markdown("![cover](cover.png)\n\nText.\n");
    assert_eq!(doc.document.paragraphs.len(), 1);
    assert_eq!(doc.document.dropped.images, 1);
}

#[test]
fn the_book_title_is_only_a_lone_first_h1_over_lower_headings() {
    assert_eq!(
        kinds("# Book\n\n## One\n\nText.\n")[0],
        ParaKind::Heading(0)
    );
    // Several H1s are chapters.
    assert_eq!(
        kinds("# One\n\nText.\n\n# Two\n\nMore.\n")[0],
        ParaKind::Heading(1)
    );
    // One H1 with nothing under it is a chapter too.
    assert_eq!(kinds("# Only\n\nText.\n")[0], ParaKind::Heading(1));
    // An H1 that is not the first heading stays an H1.
    assert_eq!(
        kinds("## Intro\n\n# Later\n\nText.\n")[1],
        ParaKind::Heading(1)
    );
}

#[test]
fn chapter_lines_are_found_when_there_are_no_headings() {
    let text = "Chapter 1\n\nIt began.\n\nChapter 2\n\nIt went on.\n";
    let parsed = parse_markdown_manuscript_text(text, "Plain", None, None);
    assert!(parsed.preview.headings_from_text);
    assert_eq!(parsed.chapters.len(), 2);
    assert_eq!(parsed.project.name, "Plain");
    // Labels stay those of text-found chapters.
    assert_eq!(parsed.preview.levels[0].label, "Chapter lines");
}

#[test]
fn manuscripts_and_outlines_are_told_apart() {
    let manuscript = std::fs::read_to_string(manuscript_path()).unwrap();
    assert!(looks_like_manuscript(&manuscript));
    for outline in [
        "hamlet.md",
        "paragraph-beats.md",
        "beats-only.md",
        "nested-content.md",
        "frontmatter.md",
        "special-characters.md",
        "empty.md",
    ] {
        let text = std::fs::read_to_string(fixtures().join(outline)).unwrap();
        assert!(!looks_like_manuscript(&text), "{outline}");
    }
    // Long paragraphs under a list-heavy plan stay an outline.
    let plan = format!("{}\n\n{}", "word ".repeat(300), "- beat\n".repeat(2));
    assert!(!looks_like_manuscript(&plan));
    // Many short lines are beats, however many words they add up to.
    assert!(!looks_like_manuscript(
        &"Short beat line here.\n\n".repeat(100)
    ));
}

#[test]
fn sync_refuses_a_manuscript_but_not_an_outline() {
    let err = refuse_manuscript_reimport(manuscript_path()).unwrap_err();
    assert!(err.contains("isn't available yet"));
    assert!(refuse_manuscript_reimport(fixtures().join("hamlet.md")).is_ok());
    assert!(refuse_manuscript_reimport(fixtures().join("missing.md")).is_ok());
}

#[test]
fn word_files_still_go_to_the_word_reader() {
    let parsed = parse_manuscript(fixtures().join("docx/word-style.docx"), None).unwrap();
    assert_eq!(parsed.project.source_type, SourceType::Docx);
    assert!(parse_manuscript(fixtures().join("missing.md"), None).is_err());
}
