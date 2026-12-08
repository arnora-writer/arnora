use super::*;
use crate::commands::publish::create_edition_in;
use crate::commands::publish::print_layout::{self, PrintBlock, PrintSection};
use crate::db::publish::{
    insert_matter_item, insert_pen_name_profile, set_print_flags, update_edition, AlsoByEntry,
    EditionKind, FlagTarget, MatterItem, MatterKind, PenNameProfile, PrintFlags, PrintOverrides,
};
use crate::db::{initialize_schema, insert_chapter, insert_scene};
use crate::models::{Chapter, EditorMode, Scene};
use rusqlite::params;
use typst::layout::Frame;
use typst::layout::FrameItem;

// ----------------------------------------------------------------------------
// Fixture: a small novel with parts, scene breaks, italics and matter
// ----------------------------------------------------------------------------

const PROSE: &[&str] = &[
    "The lamp in the bakery window had been lit before dawn, as it was every morning, and Wren watched the flour drift through its light like snow that had forgotten which way was down.",
    "She had not meant to stay. She had meant to buy one loaf, ask one question, and be gone before the bell over the door had finished ringing. But the baker had looked at her the way people look at a letter they have been expecting for years, and now the tea was poured and the question had grown teeth.",
    "\"You came about the starlings,\" he said. It was not a question. He set a plate between them, a heel of dark bread and a knob of butter going soft at the edges. \"Everyone does, sooner or later.\"",
    "\"I came about my grandmother,\" Wren said. \"The starlings were her idea.\"",
    "Outside, the first cart rattled over the cobbles toward the market square. A dog barked twice and thought better of a third. The baker turned his cup a quarter-turn on its saucer, then another, as if he could wind the morning back to a place where he had not yet opened the door.",
    "\"Your grandmother,\" he said at last, \"owed the river a favour. Rivers keep better accounts than banks, and they never forgive a debt. They only wait.\"",
    "Wren thought of the ledger in the attic, its pages swollen with damp, every entry written in the same careful brown ink: <em>one feather, one song, one promise kept</em>. She had taken it for a list of birds. She had taken a great many things for something simpler than they were.",
    "The kettle began to mutter again on the stove. Somewhere above them a floorboard settled, and the whole house seemed to lean in to listen.",
];

fn prose_for(chapter: usize, scene: usize, paragraphs: usize) -> String {
    (0..paragraphs)
        .map(|i| {
            let p = PROSE[(chapter * 3 + scene * 2 + i) % PROSE.len()];
            format!("<p>{p}</p>")
        })
        .collect()
}

fn setup() -> (Connection, Uuid) {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch("PRAGMA foreign_keys = ON").unwrap();
    initialize_schema(&conn).unwrap();
    let project_id = Uuid::new_v4();
    conn.execute(
        "INSERT INTO projects (id, name, source_type, created_at, modified_at, author_pen_name)
         VALUES (?1, 'The Starling Ledger', 'Blank', datetime('now'), datetime('now'), 'Freja Skogdahl')",
        params![project_id.to_string()],
    )
    .unwrap();
    (conn, project_id)
}

fn add_chapter(conn: &Connection, project_id: Uuid, title: &str, pos: i32, part: bool) -> Uuid {
    let chapter = Chapter::new(project_id, title.into(), pos).with_is_part(part);
    insert_chapter(conn, &chapter).unwrap();
    chapter.id
}

fn add_scene(conn: &Connection, chapter_id: Uuid, pos: i32, prose: &str) -> Uuid {
    let mut scene = Scene::new(chapter_id, format!("Scene {pos}"), None, pos);
    scene.prose = Some(prose.into());
    scene.editor_mode = EditorMode::Page;
    insert_scene(conn, &scene).unwrap();
    scene.id
}

fn add_matter(conn: &Connection, project_id: Uuid, kind: MatterKind, pos: i32, html: &str) {
    let mut item = MatterItem::new(project_id, kind, kind.default_placement(), pos);
    item.content_html = html.into();
    insert_matter_item(conn, &item).unwrap();
}

/// A book with `chapters` chapters of `scenes` scenes, `paragraphs` each.
fn seed_book(
    conn: &Connection,
    project_id: Uuid,
    chapters: usize,
    scenes: usize,
    paragraphs: usize,
) {
    let mut pos = 0;
    add_chapter(conn, project_id, "Part One: The River", pos, true);
    for c in 0..chapters {
        pos += 1;
        if c == chapters / 2 && chapters > 2 {
            add_chapter(conn, project_id, "Part Two: The Sea", pos, true);
            pos += 1;
        }
        let title = if c % 2 == 0 {
            format!("Chapter {}", c + 1)
        } else {
            "The Baker's Question".to_string()
        };
        let ch = add_chapter(conn, project_id, &title, pos, false);
        for s in 0..scenes {
            add_scene(conn, ch, s as i32, &prose_for(c, s, paragraphs));
        }
    }
}

fn seed_matter(conn: &Connection, project_id: Uuid) {
    add_matter(conn, project_id, MatterKind::HalfTitle, 0, "");
    add_matter(conn, project_id, MatterKind::AlsoBy, 1, "");
    add_matter(conn, project_id, MatterKind::Title, 2, "");
    add_matter(conn, project_id, MatterKind::Copyright, 3, "");
    add_matter(
        conn,
        project_id,
        MatterKind::Dedication,
        4,
        "<p>For my grandmother,</p><p>who kept better accounts than any river.</p>",
    );
    add_matter(conn, project_id, MatterKind::Contents, 5, "");
    add_matter(
        conn,
        project_id,
        MatterKind::Acknowledgments,
        0,
        "<p>Thanks to everyone who read the early drafts, and to the starlings, who were patient.</p>",
    );
    add_matter(conn, project_id, MatterKind::AboutAuthor, 1, "");
}

fn seed_profile(conn: &Connection) -> Uuid {
    let mut profile = PenNameProfile::new("Freja Skogdahl".into());
    profile.imprint = Some("Starling Perch Books".into());
    profile.also_by = vec![
        AlsoByEntry {
            title: "The Sword She Put Down".into(),
            series: Some("Vinland, Book One".into()),
            url: None,
        },
        AlsoByEntry {
            title: "A Thread Kept".into(),
            series: None,
            url: None,
        },
    ];
    profile.bio_html = Some(
        "<p>Freja Skogdahl writes cozy fantasy from a house with too many windows.</p>".into(),
    );
    insert_pen_name_profile(conn, &profile).unwrap();
    profile.id
}

/// A paperback edition, optionally adjusted before saving.
fn edition(
    conn: &Connection,
    project_id: Uuid,
    kind: EditionKind,
    adjust: impl FnOnce(&mut crate::db::publish::Edition),
) -> Uuid {
    let mut e = create_edition_in(conn, &project_id, "Print", kind).unwrap();
    e.trim_size = Some("6x9".into());
    adjust(&mut e);
    update_edition(conn, &e).unwrap();
    e.id
}

const YEAR: i32 = 2026;

fn fixed_time() -> Datetime {
    Datetime::from_ymd_hms(2026, 12, 8, 12, 0, 0).unwrap()
}

/// The sample: front matter, two parts, eight chapters, back matter.
fn sample(kind: EditionKind, adjust: impl FnOnce(&mut crate::db::publish::Edition)) -> PrintInputs {
    let (conn, project_id) = setup();
    seed_book(&conn, project_id, 8, 3, 6);
    seed_matter(&conn, project_id);
    let profile = seed_profile(&conn);
    let id = edition(&conn, project_id, kind, |e| {
        e.pen_name_profile_id = Some(profile);
        e.subtitle = Some("A Starling Perch Tale".into());
        e.isbn = Some("978-1-23456-789-7".into());
        adjust(e);
    });
    gather_inputs(&conn, &id, YEAR).unwrap()
}

// ----------------------------------------------------------------------------
// PDF inspection helpers
// ----------------------------------------------------------------------------

fn count(haystack: &[u8], needle: &[u8]) -> usize {
    haystack
        .windows(needle.len())
        .filter(|w| *w == needle)
        .count()
}

fn page_boxes(pdf: &[u8], name: &str) -> Vec<Vec<f32>> {
    let text = String::from_utf8_lossy(pdf);
    let key = format!("/{name}[");
    text.match_indices(&key)
        .map(|(i, _)| {
            let rest = &text[i + key.len()..];
            let end = rest.find(']').unwrap();
            rest[..end]
                .split_whitespace()
                .map(|n| n.parse::<f32>().unwrap())
                .collect()
        })
        .collect()
}

fn frame_text(frame: &Frame, out: &mut String) {
    for (_, item) in frame.items() {
        match item {
            FrameItem::Group(group) => frame_text(&group.frame, out),
            FrameItem::Text(text) => {
                out.push_str(&text.text);
                out.push(' ');
            }
            _ => {}
        }
    }
}

fn page_text(document: &PagedDocument, page: usize) -> String {
    let mut out = String::new();
    frame_text(&document.pages()[page].frame, &mut out);
    out
}

fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join("")
}

// ----------------------------------------------------------------------------
// Golden tests on the sample book
// ----------------------------------------------------------------------------

#[test]
fn paperback_sample_lays_out_and_exports() {
    let inputs = sample(EditionKind::Paperback, |_| {});
    let layout = lay_out_inputs(&inputs).unwrap();
    assert!(
        layout.warnings.iter().all(|w| !w.contains("font")),
        "{:?}",
        layout.warnings
    );
    assert_eq!(layout.page_count % 2, 0, "page count is even");
    assert!(layout.page_count >= 24, "{} pages", layout.page_count);

    // 6x9in = 432x648pt on every page.
    for page in layout.document.pages() {
        assert!((page.frame.width().to_pt() - 432.0).abs() < 0.01);
        assert!((page.frame.height().to_pt() - 648.0).abs() < 0.01);
    }

    let pdf = export_pdf(&layout, fixed_time()).unwrap();
    assert!(pdf.starts_with(b"%PDF-1.4"));
    // PDF/A-1b identification in the XMP metadata.
    assert!(count(&pdf, b"pdfaid:part") > 0);
    // Every font is embedded, as subsets of the bundled families.
    assert!(count(&pdf, b"EBGaramond-Regular") > 0);
    assert!(count(&pdf, b"EBGaramond-Italic") > 0);
    assert!(count(&pdf, b"CormorantGaramond") > 0);
    assert!(count(&pdf, b"/FontFile2") > 0);
    assert_eq!(
        count(&pdf, b"/FontFile2"),
        count(&pdf, b"/Type/FontDescriptor")
    );
    // No bleed: no TrimBox needed, MediaBox is the trim.
    assert!(page_boxes(&pdf, "TrimBox").is_empty());
    let media = page_boxes(&pdf, "MediaBox");
    assert_eq!(media.len(), layout.page_count);
    assert!(media
        .iter()
        .all(|b| (b[2] - 432.0).abs() < 0.01 && (b[3] - 648.0).abs() < 0.01));
}

#[test]
fn sample_pages_follow_book_conventions() {
    let inputs = sample(EditionKind::Paperback, |_| {});
    let layout = lay_out_inputs(&inputs).unwrap();
    let doc = &layout.document;
    let texts: Vec<String> = (0..layout.page_count).map(|p| page_text(doc, p)).collect();

    // Page 1 is the half-title, page 2 the also-by list, page 3 the title.
    assert!(squash(&texts[0]).contains("TheStarlingLedger"));
    assert!(texts[1].contains("Also by"));
    assert!(squash(&texts[1]).contains("ThreadKept"));
    assert!(squash(&texts[2]).contains("StarlingPerchTale"));
    // Copyright on the back of the title page, filled from the profile.
    assert!(texts[3].contains("2026"));
    assert!(texts[3].contains("978-1-23456-789-7"));
    assert!(squash(&texts[3]).contains("PublishedbyStarlingPerchBooks"));

    // The contents page lists chapters with arabic page numbers.
    let contents = texts.iter().position(|t| t.contains("Contents")).unwrap();
    assert!(squash(&texts[contents]).contains("TheBaker"));

    // Part pages are recto (odd page numbers, so even 0-based indexes).
    let part_one = texts.iter().position(|t| t.contains("Part One")).unwrap();
    assert_eq!(part_one % 2, 0, "part page is a recto");
    // The page after a part page is blank, and the first chapter is recto.
    assert!(
        squash(&texts[part_one + 1]).is_empty(),
        "{:?}",
        texts[part_one + 1]
    );
    assert!(
        squash(&texts[part_one + 2]).contains("CHAPTER") || texts[part_one + 2].contains("Chapter")
    );

    // Folios: the first chapter's second page shows arabic 2... somewhere at
    // the bottom. Running heads: author on versos, title on rectos.
    let second = part_one + 3;
    let t = squash(&texts[second]);
    assert!(
        t.contains("FrejaSkogdahl") || t.contains("TheStarlingLedger"),
        "running head on page {}: {t}",
        second + 1
    );
    // Chapter openers carry no running head.
    assert!(!squash(&texts[part_one + 2]).contains("FrejaSkogdahl"));
}

#[test]
fn bleed_widens_the_media_box_and_writes_a_trim_box() {
    let inputs = sample(EditionKind::Paperback, |e| e.settings.bleed = true);
    let layout = lay_out_inputs(&inputs).unwrap();
    let pdf = export_pdf(&layout, fixed_time()).unwrap();
    let media = page_boxes(&pdf, "MediaBox");
    let trim = page_boxes(&pdf, "TrimBox");
    assert_eq!(trim.len(), layout.page_count);
    for (m, t) in media.iter().zip(&trim) {
        // 6.125 x 9.25in media, 6 x 9in trim.
        assert!((m[2] - m[0] - 441.0).abs() < 0.01, "{m:?}");
        assert!((m[3] - m[1] - 666.0).abs() < 0.01, "{m:?}");
        assert!((t[2] - t[0] - 432.0).abs() < 0.01, "{t:?}");
        assert!((t[3] - t[1] - 648.0).abs() < 0.01, "{t:?}");
    }
    // Recto bleed is on the right (trim starts at 0); verso on the left.
    assert!(trim[0][0].abs() < 0.01);
    assert!((trim[1][0] - 9.0).abs() < 0.01);
}

#[test]
fn ingram_editions_end_on_a_blank_page() {
    let inputs = sample(EditionKind::Ingram, |_| {});
    let layout = lay_out_inputs(&inputs).unwrap();
    assert_eq!(layout.page_count % 2, 0);
    let last = page_text(&layout.document, layout.page_count - 1);
    assert!(squash(&last).is_empty(), "{last:?}");
    // IngramSpark keeps 0.5in on every side.
    let m = layout.doc.settings.margins_in;
    assert!(m.top >= 0.5 && m.bottom >= 0.5 && m.outside >= 0.5 && m.inside >= 0.5);
}

#[test]
fn long_books_get_a_wider_gutter_in_a_second_pass() {
    let (conn, project_id) = setup();
    seed_book(&conn, project_id, 40, 4, 10);
    let id = edition(&conn, project_id, EditionKind::Paperback, |_| {});
    let inputs = gather_inputs(&conn, &id, YEAR).unwrap();
    let layout = lay_out_inputs(&inputs).unwrap();
    assert!(layout.page_count > 150, "{} pages", layout.page_count);
    assert!(layout.passes >= 2);
    let platform = platform_for(EditionKind::Paperback).unwrap();
    let expected = platform.default_margins(layout.page_count, false);
    assert_eq!(layout.doc.settings.margins_in.inside, expected.inside);
    assert!(layout.warnings.is_empty(), "{:?}", layout.warnings);
}

#[test]
fn custom_margins_compile_once_and_warn_below_the_minimum() {
    let inputs = sample(EditionKind::Paperback, |e| {
        e.settings.custom_margins_in = Some(MarginsIn {
            top: 0.2,
            bottom: 0.6,
            inside: 0.3,
            outside: 0.5,
        })
    });
    let layout = lay_out_inputs(&inputs).unwrap();
    assert_eq!(layout.passes, 1);
    assert_eq!(layout.doc.settings.margins_in.top, 0.2);
    assert!(layout.warnings.iter().any(|w| w.contains("top margin")));
    assert!(layout
        .warnings
        .iter()
        .any(|w| w.contains("inside (gutter)")));
}

#[test]
fn short_books_warn_about_the_page_minimum() {
    let (conn, project_id) = setup();
    seed_book(&conn, project_id, 1, 1, 2);
    let id = edition(&conn, project_id, EditionKind::Hardcover, |_| {});
    let layout = lay_out_inputs(&gather_inputs(&conn, &id, YEAR).unwrap()).unwrap();
    assert!(
        layout
            .warnings
            .iter()
            .any(|w| w.contains("at least 75 pages")),
        "{:?}",
        layout.warnings
    );
}

#[test]
fn print_flags_reach_the_layout() {
    let (conn, project_id) = setup();
    let ch = add_chapter(&conn, project_id, "Opening", 0, false);
    add_scene(&conn, ch, 0, &prose_for(0, 0, 3));
    let second = add_scene(&conn, ch, 1, &prose_for(0, 1, 3));
    set_print_flags(
        &conn,
        &PrintFlags {
            target: FlagTarget::Chapter,
            target_id: ch,
            overrides: PrintOverrides {
                start_on_recto: Some(true),
                drop_cap: Some(false),
                ornament: None,
            },
        },
    )
    .unwrap();
    set_print_flags(
        &conn,
        &PrintFlags {
            target: FlagTarget::Scene,
            target_id: second,
            overrides: PrintOverrides {
                start_on_recto: None,
                drop_cap: Some(true),
                ornament: Some(false),
            },
        },
    )
    .unwrap();
    let id = edition(&conn, project_id, EditionKind::Paperback, |_| {});
    let inputs = gather_inputs(&conn, &id, YEAR).unwrap();
    let layout = lay_out_inputs(&inputs).unwrap();
    let PrintSection::Chapter { recto, blocks, .. } = &layout.doc.sections[0] else {
        panic!("expected a chapter");
    };
    assert!(recto);
    // Chapter drop cap turned off: the opener has a lead-in but no initial.
    assert!(matches!(&blocks[0], PrintBlock::P { drop: None, runs, .. } if runs[0].sc));
    // The scene break is blank (no ornament) and the next scene opens with a
    // drop cap.
    let brk = blocks
        .iter()
        .position(|b| matches!(b, PrintBlock::Break { .. }))
        .unwrap();
    assert_eq!(blocks[brk], PrintBlock::Break { ornament: false });
    assert!(matches!(
        &blocks[brk + 1],
        PrintBlock::P { drop: Some(_), .. }
    ));
}

// ----------------------------------------------------------------------------
// Text safety: book text never reaches Typst as markup
// ----------------------------------------------------------------------------

/// Deterministic xorshift so the "random" strings are the same every run.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

/// Characters that are syntax in Typst markup or code, plus letters.
const NASTY: &[char] = &[
    '#', '*', '_', '$', '@', '<', '>', '\\', '[', ']', '{', '}', '(', ')', '`', '~', '=', '-', '+',
    '/', '\'', '"', ';', ':', '.', ',', '%', '&', '|', '!', '?', '^', 'a', 'b', 'Z', '1', '0', 'é',
    '\u{2014}', '\u{2019}',
];

fn random_text(rng: &mut Rng) -> String {
    let len = 1 + (rng.next() % 24) as usize;
    let mut s = String::new();
    for _ in 0..len {
        let c = NASTY[(rng.next() % NASTY.len() as u64) as usize];
        s.push(c);
        if rng.next().is_multiple_of(5) {
            s.push(' ');
        }
    }
    s
}

#[test]
fn any_text_passes_through_typst_unchanged() {
    let inputs = sample(EditionKind::Paperback, |_| {});
    let mut doc = build_print_doc(&inputs, false);
    let mut rng = Rng(0x5eed_1234_abcd_9876);
    let cases: Vec<String> = (0..300).map(|_| random_text(&mut rng)).collect();
    // One matter page per case, so each case's text can be read back from
    // its own page.
    doc.sections = cases
        .iter()
        .map(|text| PrintSection::Matter {
            kind: crate::db::publish::MatterKind::Custom,
            layout: print_layout::MatterLayout::Flow,
            start: print_layout::Start::Next,
            heads: false,
            folio: false,
            folios: "1".into(),
            reset_folio: false,
            title: String::new(),
            heading: None,
            subtitle: None,
            imprint: None,
            blocks: vec![PrintBlock::P {
                runs: vec![print_layout::PrintRun::plain(text.clone())],
                indent: false,
                align: print_layout::Align::Start,
                drop: None,
                words: Vec::new(),
            }],
        })
        .collect();
    doc.settings.hyphenate = false;
    doc.settings.justify = false;
    let platform = platform_for(EditionKind::Paperback).unwrap();
    let layout = lay_out(doc, platform, None).unwrap();
    for (i, text) in cases.iter().enumerate() {
        assert_eq!(
            squash(&page_text(&layout.document, i)),
            squash(text),
            "case {i}: {text:?}"
        );
    }
}

// ----------------------------------------------------------------------------
// Inputs and errors
// ----------------------------------------------------------------------------

#[test]
fn gather_inputs_rejects_what_cant_be_printed() {
    let (conn, project_id) = setup();
    assert!(gather_inputs(&conn, &Uuid::new_v4(), YEAR)
        .unwrap_err()
        .contains("Edition not found"));
    let epub = create_edition_in(&conn, &project_id, "Ebook", EditionKind::Epub).unwrap();
    assert!(gather_inputs(&conn, &epub.id, YEAR)
        .unwrap_err()
        .contains("ebook"));
    let no_trim = create_edition_in(&conn, &project_id, "Paper", EditionKind::Paperback).unwrap();
    conn.execute(
        "UPDATE editions SET trim_size = NULL WHERE id = ?1",
        params![no_trim.id.to_string()],
    )
    .unwrap();
    assert!(gather_inputs(&conn, &no_trim.id, YEAR)
        .unwrap_err()
        .contains("trim size"));
    conn.execute(
        "UPDATE editions SET trim_size = 'big' WHERE id = ?1",
        params![no_trim.id.to_string()],
    )
    .unwrap();
    assert!(gather_inputs(&conn, &no_trim.id, YEAR)
        .unwrap_err()
        .contains("should look like"));
    // No preset chosen: Starling Perch.
    let default_preset = edition(&conn, project_id, EditionKind::Paperback, |e| {
        e.preset_id = None
    });
    let inputs = gather_inputs(&conn, &default_preset, YEAR).unwrap();
    assert_eq!(inputs.preset.heading_font, "Cormorant Garamond");
}

#[test]
fn presets_with_fonts_not_bundled_say_so() {
    let (conn, project_id) = setup();
    seed_book(&conn, project_id, 1, 1, 2);
    let greyfin = Uuid::parse_str(crate::db::publish::GREYFIN_PRESET_ID).unwrap();
    let id = edition(&conn, project_id, EditionKind::Paperback, |e| {
        e.preset_id = Some(greyfin)
    });
    let err = lay_out_inputs(&gather_inputs(&conn, &id, YEAR).unwrap())
        .err()
        .unwrap();
    assert!(err.contains("Crimson Pro"), "{err}");
}

#[test]
fn edition_title_and_profile_override_the_project() {
    let inputs = sample(EditionKind::Paperback, |e| {
        e.title = Some("  The Ledger  ".into())
    });
    assert_eq!(inputs.title(), "The Ledger");
    assert_eq!(inputs.author(), "Freja Skogdahl");
    let mut bare = inputs.clone();
    bare.edition.title = Some("   ".into());
    bare.profile = None;
    assert_eq!(bare.title(), "The Starling Ledger");
    assert_eq!(bare.author(), "Freja Skogdahl");
    bare.book.author = None;
    assert_eq!(bare.author(), "");
}

// ----------------------------------------------------------------------------
// Preview and file output
// ----------------------------------------------------------------------------

#[test]
fn previews_render_requested_pages_as_png() {
    let inputs = sample(EditionKind::Paperback, |_| {});
    let layout = lay_out_inputs(&inputs).unwrap();
    let pages = render_pngs(&layout.document, &[3, 999, 0], 0.5).unwrap();
    assert_eq!(pages.len(), 1, "out-of-range pages are skipped");
    assert_eq!(pages[0].page, 3);
    assert_eq!((pages[0].width_px, pages[0].height_px), (216, 324));
    assert!(pages[0].data_url.starts_with("data:image/png;base64,iVBOR"));
    let all = render_pngs(&layout.document, &[], 0.1).unwrap();
    assert_eq!(all.len(), layout.page_count);
}

/// Snapshot of the first chapter opener at 0.5 px/pt. Typst's renderer is
/// pure Rust, so the image is the same on every machine; a small tolerance
/// absorbs anti-aliasing differences. Regenerate with
/// `UPDATE_PRINT_SNAPSHOTS=1 cargo test print_tests::chapter_opener`.
#[test]
fn chapter_opener_matches_its_snapshot() {
    let inputs = sample(EditionKind::Paperback, |_| {});
    let layout = lay_out_inputs(&inputs).unwrap();
    let opener = (0..layout.page_count)
        .find(|&p| page_text(&layout.document, p).contains("Chapter"))
        .unwrap();
    let options = typst_render::RenderOptions {
        pixel_per_pt: typst::utils::Scalar::new(0.5),
        ..Default::default()
    };
    let pixmap = typst_render::render(&layout.document.pages()[opener], &options);
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/publish/chapter-opener.png");
    if std::env::var_os("UPDATE_PRINT_SNAPSHOTS").is_some() || !path.exists() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        pixmap.save_png(&path).unwrap();
    }
    let expected = tiny_skia_load(&path);
    assert_eq!(
        (expected.width(), expected.height()),
        (pixmap.width(), pixmap.height())
    );
    let differing = expected
        .data()
        .chunks(4)
        .zip(pixmap.data().chunks(4))
        .filter(|(a, b)| a.iter().zip(b.iter()).any(|(x, y)| x.abs_diff(*y) > 48))
        .count();
    let total = (pixmap.width() * pixmap.height()) as usize;
    assert!(
        differing * 200 < total,
        "{differing} of {total} pixels differ from {}",
        path.display()
    );
}

fn tiny_skia_load(path: &std::path::Path) -> tiny_skia::Pixmap {
    tiny_skia::Pixmap::load_png(path).unwrap()
}

#[test]
fn write_print_pdf_writes_the_file_and_reports() {
    let inputs = sample(EditionKind::Paperback, |_| {});
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book.pdf");
    let report = write_print_pdf(&inputs, path.to_str().unwrap(), fixed_time()).unwrap();
    assert_eq!(report.trim_width_in, 6.0);
    assert!(!report.bleed);
    assert!(std::fs::read(&path).unwrap().len() > 1000);
    assert!(report.page_count > 0 && report.passes >= 1);
    let bad = write_print_pdf(&inputs, "/nonexistent-dir/x/book.pdf", fixed_time()).unwrap_err();
    assert!(bad.contains("Couldn't write"));
    assert!(now_datetime().year().is_some());
}

/// Writes sample PDFs for review: `ARNORA_SAMPLE_DIR=/some/dir cargo test
/// print_tests::write_samples -- --ignored`.
#[test]
#[ignore]
fn write_samples() {
    let dir = std::env::var("ARNORA_SAMPLE_DIR").expect("set ARNORA_SAMPLE_DIR");
    let dir = std::path::Path::new(&dir);
    std::fs::create_dir_all(dir).unwrap();
    for (name, kind, bleed) in [
        (
            "starling-perch-kdp-paperback-6x9.pdf",
            EditionKind::Paperback,
            false,
        ),
        (
            "starling-perch-ingram-6x9-bleed.pdf",
            EditionKind::Ingram,
            true,
        ),
    ] {
        let inputs = sample(kind, |e| e.settings.bleed = bleed);
        let report =
            write_print_pdf(&inputs, dir.join(name).to_str().unwrap(), now_datetime()).unwrap();
        println!("{name}: {report:?}");
        let layout = lay_out_inputs(&inputs).unwrap();
        for page in render_pngs(&layout.document, &[], 1.5).unwrap() {
            if page.page > 16 {
                break;
            }
            let b64 = page.data_url.trim_start_matches("data:image/png;base64,");
            let png = base64::engine::general_purpose::STANDARD
                .decode(b64)
                .unwrap();
            std::fs::write(dir.join(format!("{name}-p{:02}.png", page.page)), png).unwrap();
        }
    }
}
