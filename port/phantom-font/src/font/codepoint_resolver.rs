// SPDX-License-Identifier: MIT
// Upstream: src/font/CodepointResolver.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-29
//! Codepoint-to-face resolver. Faithful translation of the sprite-special,
//! disabled-style, presentation-mode and collection-search chain from
//! src/font/CodepointResolver.zig. The discovery/fallback branch is inert
//! because the Rust port has no fontconfig backend yet; the box-glyph test
//! exercises only the sprite-special path.

use super::collection::{Collection, Index, Special};
use super::Style;
use super::metrics::FaceMetrics;
use super::sprite;

/// The per-style enable flags (simplified from the upstream StyleSet).
#[derive(Debug, Clone, Copy)]
pub struct StyleSet {
    pub regular: bool,
    pub bold: bool,
    pub italic: bool,
    pub bold_italic: bool,
}

impl StyleSet {
    pub fn all() -> StyleSet {
        StyleSet { regular: true, bold: true, italic: true, bold_italic: true }
    }
    pub fn get(self, style: Style) -> bool {
        match style {
            Style::Regular => self.regular,
            Style::Bold => self.bold,
            Style::Italic => self.italic,
            Style::BoldItalic => self.bold_italic,
        }
    }
}

/// CodepointResolver (CodepointResolver.zig:40).
#[derive(Debug)]
pub struct CodepointResolver {
    pub collection: Collection,
    pub sprite: Option<sprite::face::Face>,
    pub styles: StyleSet,
}

/// Default emoji presentation (UCD subset used by the resolver). Box drawing
/// and other sprite ranges are text by default.
fn is_emoji_presentation(cp: u32) -> bool {
    (0x1F300..=0x1FAFF).contains(&cp)
        || (0x2600..=0x27BF).contains(&cp)
        || (0x1F000..=0x1F2FF).contains(&cp)
}

/// PresentationMode (Collection.zig), the form used before face lookup.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PresentationMode {
    Any,
    Explicit(super::Presentation),
    Default(super::Presentation),
}

impl CodepointResolver {
    /// CodepointResolver.getIndex (CodepointResolver.zig:117).
    pub fn get_index(
        &mut self,
        cp: u32,
        style: Style,
        p: Option<super::Presentation>,
    ) -> Option<Index> {
        if style != Style::Regular && !self.styles.get(style) {
            return self.get_index(cp, Style::Regular, p);
        }

        // Codepoint overrides: none in the Rust seam (no config map attached).
        if let Some(sprite) = &self.sprite {
            if sprite.has_codepoint(cp, p) {
                return Some(Index::init_special(Special::Sprite));
            }
        }

        let p_mode = match p {
            Some(v) => PresentationMode::Explicit(v),
            None => PresentationMode::Default(if is_emoji_presentation(cp) {
                super::Presentation::Emoji
            } else {
                super::Presentation::Text
            }),
        };

        let collection_mode = match p_mode {
            PresentationMode::Any => super::collection::PresentationMode::Any,
            PresentationMode::Default(v) => super::collection::PresentationMode::Default(v),
            PresentationMode::Explicit(v) => super::collection::PresentationMode::Explicit(v),
        };
        if let Some(value) = self.collection_get_index(cp, style, collection_mode) {
            return Some(value);
        }

        if style != Style::Regular {
            if let Some(value) = self.get_index(cp, Style::Regular, p) {
                return Some(value);
            }
        }

        // Discovery is not wired in the Rust port; the final ANY-presentation
        // pass finds nothing for the descriptor-only seam faces.
        None
    }

    /// Collection.getIndex (Collection.zig:264) over the native face seam.
    fn collection_get_index(&self, cp: u32, style: Style, p: super::collection::PresentationMode) -> Option<Index> {
        self.collection.get_index(cp, style, p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::metrics::calc;

    // upstream: test getIndex box glyph (CodepointResolver.zig:535)
    #[test]
    fn codepoint_resolver_box_glyph() {
        let c = Collection::init();
        let face_metrics = FaceMetrics {
            px_per_em: 30.0,
            cell_width: 18.0,
            ascent: 30.0,
            descent: -6.0,
            line_gap: 0.0,
            underline_position: None,
            underline_thickness: None,
            strikethrough_position: None,
            strikethrough_thickness: None,
            cap_height: None,
            ex_height: None,
            ascii_height: None,
            ic_width: None,
        };
        let mut r = CodepointResolver {
            collection: c,
            sprite: Some(sprite::face::Face { metrics: calc(face_metrics) }),
            styles: StyleSet::all(),
        };
        let idx = r.get_index(0x2500, Style::Regular, None).unwrap();
        assert_eq!(Style::Regular, idx.style());
        assert_eq!(Special::START, idx.idx());
        assert_eq!(8191, idx.idx());
    }

    // upstream: test "getIndex disabled font style" (CodepointResolver.zig:467)
    #[test]
    fn codepoint_resolver_disabled_font_style() {
        use super::super::collection::{AddOptions, LoadOptions, SizeAdjustment};
        use super::super::embedded;
        use super::super::face::{freetype::{Face, Library}, DesiredSize, FreetypeLoadFlags, Options};

        let lib = Library::init().unwrap();
        let mut c = Collection::init();
        c.load_options = Some(LoadOptions {
            size: DesiredSize { points: 12.0, xdpi: 96, ydpi: 96 },
        });
        for style in [Style::Regular, Style::Bold, Style::Italic] {
            let face = Face::init(
                &lib,
                embedded::regular,
                Options {
                    size: DesiredSize { points: 12.0, xdpi: 96, ydpi: 96 },
                    freetype_load_flags: FreetypeLoadFlags {},
                },
            )
            .unwrap();
            c.add(face, AddOptions {
                style,
                size_adjustment: SizeAdjustment::None,
                fallback: false,
            })
            .unwrap();
        }
        let mut r = CodepointResolver {
            collection: c,
            sprite: None,
            styles: StyleSet { bold: false, ..StyleSet::all() },
        };
        let a = 'A' as u32;
        let idx = r.get_index(a, Style::Regular, None).unwrap();
        assert_eq!(Style::Regular, idx.style());
        assert_eq!(0, idx.idx());
        let idx = r.get_index(a, Style::Bold, None).unwrap();
        assert_eq!(Style::Regular, idx.style());
        assert_eq!(0, idx.idx());
        let idx = r.get_index(a, Style::Italic, None).unwrap();
        assert_eq!(Style::Italic, idx.style());
        assert_eq!(0, idx.idx());
        lib.deinit();
    }
}
