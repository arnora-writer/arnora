//! Platform rules (page limits, minimum margins) loaded from
//! `resources/platforms/*.toml`. They are data so they can be checked against
//! the platforms' help pages and updated without touching layout code.

use crate::db::publish::{EditionKind, MarginsIn};
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct GutterBand {
    /// Inclusive upper page count for this band.
    pub max_pages: u32,
    pub inside_min_in: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Platform {
    pub name: String,
    pub min_pages: u32,
    pub max_pages: u32,
    pub top_min_in: f32,
    pub bottom_min_in: f32,
    pub outside_min_in: f32,
    pub outside_min_bleed_in: f32,
    /// The printer wants the last page blank (IngramSpark).
    pub blank_last_page: bool,
    pub gutter: Vec<GutterBand>,
}

/// Room added above each platform minimum for the default margins, so a
/// trimming variance never brings text close to the edge.
const COMFORT_IN: f32 = 0.25;
const DEFAULT_TOP_IN: f32 = 0.75;
const DEFAULT_BOTTOM_IN: f32 = 0.75;
const DEFAULT_OUTSIDE_IN: f32 = 0.625;

impl Platform {
    pub fn parse(toml_text: &str) -> Result<Self, String> {
        let platform: Platform = toml::from_str(toml_text).map_err(|e| e.to_string())?;
        if platform.gutter.is_empty() {
            return Err(format!("{}: no gutter bands", platform.name));
        }
        if platform
            .gutter
            .windows(2)
            .any(|w| w[0].max_pages >= w[1].max_pages)
        {
            return Err(format!(
                "{}: gutter bands must be in page order",
                platform.name
            ));
        }
        Ok(platform)
    }

    /// The band index for a page count. Counts past the last band use it.
    pub fn band(&self, pages: usize) -> usize {
        self.gutter
            .iter()
            .position(|b| pages <= b.max_pages as usize)
            .unwrap_or(self.gutter.len() - 1)
    }

    pub fn min_gutter_in(&self, pages: usize) -> f32 {
        self.gutter[self.band(pages)].inside_min_in
    }

    pub fn min_outside_in(&self, bleed: bool) -> f32 {
        if bleed {
            self.outside_min_bleed_in
        } else {
            self.outside_min_in
        }
    }

    /// Arnora Writer's default margins for a book of `pages` pages: roomy,
    /// and never below the platform minimum.
    pub fn default_margins(&self, pages: usize, bleed: bool) -> MarginsIn {
        MarginsIn {
            top: DEFAULT_TOP_IN.max(self.top_min_in),
            bottom: DEFAULT_BOTTOM_IN.max(self.bottom_min_in),
            inside: self.min_gutter_in(pages) + COMFORT_IN,
            outside: DEFAULT_OUTSIDE_IN.max(self.min_outside_in(bleed)),
        }
    }

    /// Plain-language problems with a set of margins for this page count.
    pub fn margin_warnings(&self, m: &MarginsIn, pages: usize, bleed: bool) -> Vec<String> {
        let mut out = Vec::new();
        let mut check = |what: &str, value: f32, min: f32| {
            if value + 1e-4 < min {
                out.push(format!(
                    "The {what} margin ({value}in) is below {}'s minimum of {min}in.",
                    self.name
                ));
            }
        };
        check("top", m.top, self.top_min_in);
        check("bottom", m.bottom, self.bottom_min_in);
        check("outside", m.outside, self.min_outside_in(bleed));
        check(
            &format!("inside (gutter) for {pages} pages"),
            m.inside,
            self.min_gutter_in(pages),
        );
        out
    }

    pub fn page_count_warnings(&self, pages: usize) -> Vec<String> {
        let mut out = Vec::new();
        if pages < self.min_pages as usize {
            out.push(format!(
                "{} needs at least {} pages; this book has {pages}.",
                self.name, self.min_pages
            ));
        }
        if pages > self.max_pages as usize {
            out.push(format!(
                "{} allows at most {} pages; this book has {pages}.",
                self.name, self.max_pages
            ));
        }
        out
    }
}

const KDP_PAPERBACK: &str = include_str!("../../../resources/platforms/kdp-paperback.toml");
const KDP_HARDCOVER: &str = include_str!("../../../resources/platforms/kdp-hardcover.toml");
const INGRAM: &str = include_str!("../../../resources/platforms/ingram.toml");

fn parsed(cell: &'static OnceLock<Platform>, text: &str) -> &'static Platform {
    // The files ship inside the binary and are parsed in tests, so a parse
    // failure here is a build defect, not a user error.
    cell.get_or_init(|| Platform::parse(text).expect("bundled platform file parses"))
}

/// The rules for a print edition kind. `None` for EPUB.
pub fn platform_for(kind: EditionKind) -> Option<&'static Platform> {
    static PAPERBACK: OnceLock<Platform> = OnceLock::new();
    static HARDCOVER: OnceLock<Platform> = OnceLock::new();
    static INGRAM_CELL: OnceLock<Platform> = OnceLock::new();
    match kind {
        EditionKind::Paperback => Some(parsed(&PAPERBACK, KDP_PAPERBACK)),
        EditionKind::Hardcover => Some(parsed(&HARDCOVER, KDP_HARDCOVER)),
        EditionKind::Ingram => Some(parsed(&INGRAM_CELL, INGRAM)),
        EditionKind::Epub => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_platform_files_parse() {
        for kind in [
            EditionKind::Paperback,
            EditionKind::Hardcover,
            EditionKind::Ingram,
        ] {
            let p = platform_for(kind).unwrap();
            assert!(!p.gutter.is_empty());
            assert!(p.min_pages < p.max_pages);
        }
        assert!(platform_for(EditionKind::Epub).is_none());
        assert!(platform_for(EditionKind::Ingram).unwrap().blank_last_page);
    }

    #[test]
    fn kdp_gutter_follows_the_page_count_table() {
        let p = platform_for(EditionKind::Paperback).unwrap();
        for (pages, gutter) in [
            (24, 0.375),
            (150, 0.375),
            (151, 0.5),
            (300, 0.5),
            (301, 0.625),
            (501, 0.75),
            (828, 0.875),
            (2000, 0.875),
        ] {
            assert_eq!(p.min_gutter_in(pages), gutter, "{pages} pages");
        }
        assert_eq!(p.min_outside_in(false), 0.25);
        assert_eq!(p.min_outside_in(true), 0.375);
    }

    #[test]
    fn default_margins_sit_above_the_minimums() {
        let p = platform_for(EditionKind::Paperback).unwrap();
        let m = p.default_margins(320, false);
        assert_eq!(m.inside, 0.875);
        assert_eq!((m.top, m.bottom, m.outside), (0.75, 0.75, 0.625));
        assert!(p.margin_warnings(&m, 320, false).is_empty());
        let ingram = platform_for(EditionKind::Ingram).unwrap();
        let m = ingram.default_margins(100, true);
        assert!(m.outside >= 0.5 && m.inside >= 0.75);
    }

    #[test]
    fn warnings_name_the_margin_and_page_limits() {
        let p = platform_for(EditionKind::Hardcover).unwrap();
        let tight = MarginsIn {
            top: 0.1,
            bottom: 0.1,
            inside: 0.3,
            outside: 0.3,
        };
        let w = p.margin_warnings(&tight, 200, true);
        assert_eq!(w.len(), 4, "{w:?}");
        assert!(w[0].contains("top margin (0.1in)") && w[0].contains("KDP hardcover"));
        assert!(w[2].contains("outside") && w[2].contains("0.375in"));
        assert!(w[3].contains("for 200 pages"));
        assert!(p.page_count_warnings(74)[0].contains("at least 75"));
        assert!(p.page_count_warnings(551)[0].contains("at most 550"));
        assert!(p.page_count_warnings(200).is_empty());
    }

    #[test]
    fn bad_platform_files_are_rejected() {
        let head = "name = \"X\"\nmin_pages = 1\nmax_pages = 9\ntop_min_in = 0.1\nbottom_min_in = 0.1\noutside_min_in = 0.1\noutside_min_bleed_in = 0.1\nblank_last_page = false\n";
        assert!(Platform::parse("name = 3").is_err());
        assert!(Platform::parse(&format!("{head}gutter = []"))
            .unwrap_err()
            .contains("no gutter bands"));
        let unordered = format!(
            "{head}[[gutter]]\nmax_pages = 9\ninside_min_in = 0.5\n[[gutter]]\nmax_pages = 5\ninside_min_in = 0.6\n"
        );
        assert!(Platform::parse(&unordered)
            .unwrap_err()
            .contains("page order"));
    }
}
