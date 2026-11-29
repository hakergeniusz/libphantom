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

    // upstream anonymous test (sprite/Face.zig:660): refAllDecls(@This()).
    #[test]
    fn ref_all_decls() {
        let _ = std::mem::size_of::<Face>();
        let _ = RANGES.len();
        let _ = has_draw_fn(0x2500);
    }
}
