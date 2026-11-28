// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/unicode/main.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Unicode tables/properties (D5): uucode-derived generated tables.
//! Mirrors upstream `src/unicode/main.zig` (the module root).

pub mod grapheme;
pub mod lut;
pub mod props;
pub mod props_table;
pub mod props_uucode;
pub mod symbols_table;
pub mod symbols_uucode;

pub use grapheme::{
    graphemeBreak, graphemeWidth, graphemeWidthEffect, GraphemeWidth, GraphemeWidthEffect,
};
pub use props::Properties;

/// `main.zig:4`: the generated properties lookup table.
pub use props_table::TABLE as table;

/// Returns the terminal display width of a codepoint in terminal grid cells:
/// 0, 1 or 2 (main.zig:12-28).
///
/// 0 for controls/combining marks/default-ignorables/surrogates, 2 for wide
/// codepoints (East Asian Wide/Fullwidth, regional indicators, clamped at 2),
/// 1 otherwise. This operates on a single codepoint and cannot account for
/// grapheme-cluster-level width rules (VS16, combining sequences); callers
/// needing cluster-accurate widths should use `graphemeWidth`.
#[inline]
pub fn codepointWidth(cp: u32) -> u8 {
    // The upstream parameter is u21; u32 FFI callers get the same fallback as
    // props_uucode.get for values outside Unicode's range.
    if cp > 0x10FFFF {
        return 1;
    }
    table.get(cp).width()
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "codepointWidth" (main.zig:30-59), cases 1:1.
    #[test]
    fn codepoint_width() {
        // Narrow (width 1)
        assert_eq!(1, codepointWidth('a' as u32));
        assert_eq!(1, codepointWidth(' ' as u32));
        assert_eq!(1, codepointWidth(0x10FFFF)); // max codepoint

        // C0/C1 control characters (width 0)
        assert_eq!(0, codepointWidth(0x00)); // NUL
        assert_eq!(0, codepointWidth(0x07)); // BEL
        assert_eq!(0, codepointWidth(0x1B)); // ESC
        assert_eq!(0, codepointWidth(0x7F)); // DEL
        assert_eq!(0, codepointWidth(0x80)); // C1 PAD

        // Zero-width codepoints
        assert_eq!(0, codepointWidth(0x0301)); // combining acute
        assert_eq!(0, codepointWidth(0x200B)); // zero width space
        assert_eq!(0, codepointWidth(0x200D)); // ZWJ
        assert_eq!(0, codepointWidth(0xFE0F)); // VS16
        assert_eq!(0, codepointWidth(0xD800)); // surrogate

        // Wide (width 2)
        assert_eq!(2, codepointWidth(0x4E00)); // CJK ideograph
        assert_eq!(2, codepointWidth(0xFF21)); // fullwidth A
        assert_eq!(2, codepointWidth(0xAC00)); // Hangul syllable
        assert_eq!(2, codepointWidth(0x1F600)); // emoji
        assert_eq!(2, codepointWidth(0x1F1E6)); // regional indicator
        assert_eq!(2, codepointWidth(0x2E3B)); // three-em dash (clamped)
    }

    // upstream anonymous `test { refAllDecls(@This()); }` (main.zig:61-63).
    // Rust has no refAllDecls: compilation plus this API-surface touch is the
    // equivalent compile-smoke check.
    #[test]
    fn ref_all_decls() {
        let _ = table.get('a' as u32);
        let _ = Properties::eql(table.get(0), table.get(0));
        let mut state = grapheme::BreakState::DEFAULT;
        let _ = graphemeBreak(
            props::GraphemeBreakNoControl::Other,
            props::GraphemeBreakNoControl::Other,
            &mut state,
        );
        let _ = graphemeWidth(&['a' as u32]);
        let _ = graphemeWidthEffect(0x2764, 0xFE0F);
        let _ = props_uucode::get('a' as u32);
        let _ = symbols_uucode::get('a' as u32);
        let _ = lut::block_size;
        let _ = symbols_table::TABLE.get('a' as u32);
        let _: GraphemeWidth = GraphemeWidth { len: 1, width: 1 };
        let _: GraphemeWidthEffect = GraphemeWidthEffect::NoChange;
    }
}
