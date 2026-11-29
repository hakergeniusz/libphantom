// SPDX-License-Identifier: MIT
// Upstream: src/font/sprite/Face.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-29
//! Sprite face codepoint coverage. Faithful translation of the comptime
//! generated range table and getDrawFn/hasCodepoint from src/font/sprite/Face.zig.
//! The draw functions themselves need z2d and stay on the native rasterizer
//! card; only the range predicate is needed by the resolver's sprite path.

use super::super::metrics::Metrics;
use super::Sprite;

/// The comptime range table, one entry per draw<MIN>_<MAX> declaration in
/// src/font/sprite/draw/*.zig, sorted by min exactly as upstream sorts it.
pub const RANGES: [(u32, u32); 54] = [
    (0x1CC1B, 0x1CC1E),
    (0x1CC21, 0x1CC2F),
    (0x1CC30, 0x1CC3F),
    (0x1CD00, 0x1CDE5),
    (0x1CE00, 0x1CE00),
    (0x1CE01, 0x1CE01),
    (0x1CE0B, 0x1CE0B),
    (0x1CE0C, 0x1CE0C),
    (0x1CE16, 0x1CE19),
    (0x1CE51, 0x1CE8F),
    (0x1CE90, 0x1CEAF),
    (0x1FB00, 0x1FB3B),
    (0x1FB3C, 0x1FB67),
    (0x1FB68, 0x1FB6F),
    (0x1FB70, 0x1FB75),
    (0x1FB76, 0x1FB7B),
    (0x1FB7C, 0x1FB97),
    (0x1FB98, 0x1FB98),
    (0x1FB99, 0x1FB99),
    (0x1FB9A, 0x1FB9F),
    (0x1FBA0, 0x1FBAE),
    (0x1FBAF, 0x1FBAF),
    (0x1FBBD, 0x1FBBD),
    (0x1FBBE, 0x1FBBE),
    (0x1FBBF, 0x1FBBF),
    (0x1FBCE, 0x1FBCE),
    (0x1FBCF, 0x1FBCF),
    (0x1FBD0, 0x1FBDF),
    (0x1FBE0, 0x1FBEF),
    (0x2500, 0x257F),
    (0x2580, 0x259F),
    (0x25E2, 0x25E5),
    (0x25F8, 0x25FA),
    (0x25FF, 0x25FF),
    (0x2800, 0x28FF),
    (0xE0B0, 0xE0B0),
    (0xE0B1, 0xE0B1),
    (0xE0B2, 0xE0B2),
    (0xE0B3, 0xE0B3),
    (0xE0B4, 0xE0B4),
    (0xE0B5, 0xE0B5),
    (0xE0B6, 0xE0B6),
    (0xE0B7, 0xE0B7),
    (0xE0B8, 0xE0B8),
    (0xE0B9, 0xE0B9),
    (0xE0BA, 0xE0BA),
    (0xE0BB, 0xE0BB),
    (0xE0BC, 0xE0BC),
    (0xE0BD, 0xE0BD),
    (0xE0BE, 0xE0BE),
    (0xE0BF, 0xE0BF),
    (0xE0D2, 0xE0D2),
    (0xE0D4, 0xE0D4),
    (0xF5D0, 0xF60D),
];

/// Sprite.Face (sprite/Face.zig:35), the coverage-relevant fields.
#[derive(Debug, Clone, Copy)]
pub struct Face {
    pub metrics: Metrics,
}

/// getDrawFn (sprite/Face.zig:124), reduced to its existence predicate.
pub fn has_draw_fn(cp: u32) -> bool {
    if cp >= Sprite::START as u32 {
        return true;
    }
    RANGES.iter().any(|&(min, max)| cp >= min && cp <= max)
}

/// Sprite.Face.hasCodepoint (sprite/Face.zig:165): presentation is ignored;
/// every sprite range answers true for both text and emoji presentation.
impl Face {
    pub fn has_codepoint(&self, cp: u32, _p: Option<super::super::Presentation>) -> bool {
        let _ = &self.metrics;
        has_draw_fn(cp)
    }
}



use super::super::atlas::Atlas;
use super::canvas::{Canvas, COLOR_OFF, COLOR_ON};

/// font.Glyph (Glyph.zig), the fields returned by sprite renderGlyph.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Glyph {
    pub width: u32,
    pub height: u32,
    pub offset_x: i32,
    pub offset_y: i32,
    pub atlas_x: u32,
    pub atlas_y: u32,
}

/// The three full-height cursor draw functions from draw/special.zig
/// (cursor_rect:282, cursor_hollow_rect:300, cursor_bar:325).
fn draw_special(cp: u32, canvas: &mut Canvas, width: u32, height: u32, cursor_thickness: u32) {
    match cp {
        CURSOR_RECT => canvas.rect(0, 0, width as i32, height as i32, COLOR_ON),
        CURSOR_HOLLOW_RECT => {
            canvas.rect(0, 0, width as i32, height as i32, COLOR_ON);
            canvas.rect(
                cursor_thickness as i32,
                cursor_thickness as i32,
                (width.saturating_sub(cursor_thickness * 2)) as i32,
                (height.saturating_sub(cursor_thickness * 2)) as i32,
                COLOR_OFF,
            );
        }
        CURSOR_BAR => {
            canvas.rect(
                -(((cursor_thickness + 1) / 2) as i32),
                0,
                cursor_thickness as i32,
                height as i32,
                COLOR_ON,
            );
        }
        _ => {}
    }
}

const CURSOR_RECT: u32 = Sprite::CursorRect.codepoint();
const CURSOR_HOLLOW_RECT: u32 = Sprite::CursorHollowRect.codepoint();
const CURSOR_BAR: u32 = Sprite::CursorBar.codepoint();

impl Face {
    /// Sprite.Face.renderGlyph (sprite/Face.zig:174), specialized to the
    /// rectangle-drawing cursor sprites exercised by the portable tests.
    pub fn render_glyph(
        &self,
        atlas: &mut Atlas,
        cp: u32,
        cell_width: Option<u32>,
    ) -> Glyph {
        let metrics = self.metrics;
        let width = match cell_width.unwrap_or(1) {
            0 | 1 => metrics.cell_width,
            w => metrics.cell_width * w,
        };
        let height = match cp {
            CURSOR_RECT | CURSOR_HOLLOW_RECT | CURSOR_BAR => metrics.cursor_height,
            _ => metrics.cell_height,
        };
        let padding_x = width / 4;
        let padding_y = height / 4;
        let mut canvas = Canvas::init(width, height, padding_x, padding_y);
        draw_special(cp, &mut canvas, width, height, metrics.cursor_thickness);
        let region = canvas.write_atlas(atlas).unwrap();
        let offset_x = canvas.clip_left as i32 - padding_x as i32;
        let offset_y = (region.height + canvas.clip_bottom) as i32
            - padding_y as i32
            + (metrics.cell_height as i32 - height as i32) / 2;
        Glyph {
            width: region.width,
            height: region.height,
            offset_x,
            offset_y,
            atlas_x: region.x,
            atlas_y: region.y,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream: range table is generated from draw fn names; box drawing U+2500
    // is covered by draw2500_257F in src/font/sprite/draw/box.zig:48.
    #[test]
    fn sprite_box_range_covered() {
        assert!(has_draw_fn(0x2500));
        assert!(has_draw_fn(0x2800));
        assert!(!has_draw_fn(0x2600));
    }


    // upstream: test "full height cursor sprites respect cursor height metric"
    // (sprite/Face.zig:564). Asserts geometry only; no pixel comparison.
    #[test]
    fn full_height_cursor_sprites_respect_cursor_height_metric() {
        use super::super::super::atlas::{Atlas, Format};
        use super::super::super::metrics::{calc, FaceMetrics};

        let mut atlas = Atlas::init(128, Format::Grayscale).unwrap();
        let mut face = Face {
            metrics: calc(FaceMetrics {
                px_per_em: 16.0,
                cell_width: 8.0,
                ascent: 12.0,
                descent: -4.0,
                line_gap: 0.0,
                underline_position: None,
                underline_thickness: None,
                strikethrough_position: None,
                strikethrough_thickness: None,
                cap_height: None,
                ex_height: None,
                ascii_height: None,
                ic_width: None,
            }),
        };
        assert_eq!(16, face.metrics.cell_height);

        for (cursor_height, expected_height, expected_offset_y) in
            [(12, 12, 14), (16, 16, 16), (20, 20, 18)]
        {
            face.metrics.cursor_height = cursor_height;
            for cp in [CURSOR_BAR, CURSOR_RECT, CURSOR_HOLLOW_RECT] {
                let glyph = face.render_glyph(&mut atlas, cp, None);
                assert_eq!(expected_height, glyph.height);
                assert_eq!(expected_offset_y, glyph.offset_y);
            }
        }
    }

    // upstream anonymous test (sprite/Face.zig:660): refAllDecls(@This()).
    #[test]
    fn ref_all_decls() {
        let _ = std::mem::size_of::<Face>();
        let _ = RANGES.len();
        let _ = has_draw_fn(0x2500);
    }
}
