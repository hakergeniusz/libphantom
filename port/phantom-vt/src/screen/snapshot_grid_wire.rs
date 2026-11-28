// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/snapshot/grid.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! The self-contained wire layout registry for snapshot grid cells
//! (upstream `src/terminal/snapshot/grid.zig`). These bit positions and the
//! cell-width transport are part of the snapshot format. The page-body
//! encode/decode paths (which need a resident native page) stay waived.

/// Upstream `grid.Cell` bit positions (snapshot v1 registry).
pub const KIND_OFFSET: u32 = 0;
pub const CONTENT_OFFSET: u32 = 2;
pub const STYLE_ID_OFFSET: u32 = 26;
pub const WIDTH_OFFSET: u32 = 42;
pub const PROTECTED_OFFSET: u32 = 44;
pub const HYPERLINK_OFFSET: u32 = 45;
pub const SEMANTIC_CONTENT_OFFSET: u32 = 46;
pub const HYPERLINK_ID_OFFSET: u32 = 48;

/// Upstream `grid.Cell.EncodedWidth`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodedWidth {
    One,
    Two,
    Four,
    Eight,
}

impl EncodedWidth {
    pub fn size(self) -> usize {
        match self {
            EncodedWidth::One => 1,
            EncodedWidth::Two => 2,
            EncodedWidth::Four => 4,
            EncodedWidth::Eight => 8,
        }
    }

    /// Truncate a cell word to its transported value.
    pub fn truncate(self, word: u64) -> u64 {
        match self {
            EncodedWidth::One => (word >> CONTENT_OFFSET) & 0xff,
            EncodedWidth::Two => (word >> CONTENT_OFFSET) & 0xffff,
            EncodedWidth::Four => word & 0xffff_ffff,
            EncodedWidth::Eight => word,
        }
    }

    /// Widen a transported value back to a cell word.
    pub fn extend(self, value: u64) -> u64 {
        match self {
            EncodedWidth::One | EncodedWidth::Two => value << CONTENT_OFFSET,
            EncodedWidth::Four | EncodedWidth::Eight => value,
        }
    }

    /// The word bits a cell may use and still round-trip through this width.
    pub fn mask(self) -> u64 {
        match self {
            EncodedWidth::One | EncodedWidth::Two => self.extend((1u64 << (8 * self.size())) - 1),
            EncodedWidth::Four => (1u64 << 32) - 1,
            EncodedWidth::Eight => u64::MAX,
        }
    }

    /// The smallest width admitting the word, as upstream `EncodedWidth.select`.
    pub fn select(word: u64) -> EncodedWidth {
        for width in [EncodedWidth::One, EncodedWidth::Two, EncodedWidth::Four] {
            if word & !width.mask() == 0 {
                return width;
            }
        }
        EncodedWidth::Eight
    }
}

/// Build a wire cell word from its registry fields (upstream `@bitCast(Cell{...})`).
fn word(kind: u64, content: u64, style_id: u64, width: u64, hyperlink: bool, hyperlink_id: u64) -> u64 {
    (kind << KIND_OFFSET)
        | (content << CONTENT_OFFSET)
        | (style_id << STYLE_ID_OFFSET)
        | (width << WIDTH_OFFSET)
        | if hyperlink { 1 << HYPERLINK_OFFSET } else { 0 }
        | (hyperlink_id << HYPERLINK_ID_OFFSET)
}

#[cfg(test)]
#[allow(non_snake_case)]
mod tests {
    use super::*;

    // Upstream test: "cell wire layout registry" (grid.zig:1567).
    #[test]
    fn cell_wire_layout_registry() {
        assert_eq!(0, KIND_OFFSET);
        assert_eq!(2, CONTENT_OFFSET);
        assert_eq!(26, STYLE_ID_OFFSET);
        assert_eq!(42, WIDTH_OFFSET);
        assert_eq!(44, PROTECTED_OFFSET);
        assert_eq!(45, HYPERLINK_OFFSET);
        assert_eq!(46, SEMANTIC_CONTENT_OFFSET);
        assert_eq!(48, HYPERLINK_ID_OFFSET);
    }

    // Upstream test: "encoded cell width transport registry" (grid.zig:1588).
    #[test]
    fn encoded_cell_width_transport_registry() {
        let w = word(1, 0xABCDEF, 0x1234, 0, false, 0x5678);
        assert_eq!(0xEF, EncodedWidth::One.truncate(w));
        assert_eq!(0xCDEF, EncodedWidth::Two.truncate(w));
        assert_eq!(w as u32 as u64, EncodedWidth::Four.truncate(w));
        assert_eq!(w, EncodedWidth::Eight.truncate(w));

        assert_eq!(0x0000_0000_0000_03FC, EncodedWidth::One.mask());
        assert_eq!(0x0000_0000_0003_FFFC, EncodedWidth::Two.mask());
        assert_eq!(0x0000_0000_FFFF_FFFF, EncodedWidth::Four.mask());
        assert_eq!(u64::MAX, EncodedWidth::Eight.mask());

        let cases: [(u64, EncodedWidth); 12] = [
            (word(0, 0, 0, 0, false, 0), EncodedWidth::One),
            (word(0, 0xFF, 0, 0, false, 0), EncodedWidth::One),
            (word(0, 0x100, 0, 0, false, 0), EncodedWidth::Two),
            (word(0, 0xFFFF, 0, 0, false, 0), EncodedWidth::Two),
            (word(0, 0x1_0000, 0, 0, false, 0), EncodedWidth::Four),
            (word(2, 7, 0, 0, false, 0), EncodedWidth::Four),
            (word(0, 'a' as u64, 63, 0, false, 0), EncodedWidth::Four),
            (word(0, 'a' as u64, 64, 0, false, 0), EncodedWidth::Eight),
            (word(0, 'a' as u64, 0, 1, false, 0), EncodedWidth::Eight),
            (word(0, 0, 0, 0, false, 0) | (1 << PROTECTED_OFFSET), EncodedWidth::Eight),
            (word(0, 0, 0, 0, false, 0) | (1 << SEMANTIC_CONTENT_OFFSET), EncodedWidth::Eight),
            (word(0, 0, 0, 0, true, 1), EncodedWidth::Eight),
        ];
        for (case_word, expected) in cases {
            assert_eq!(expected, EncodedWidth::select(case_word));
            assert_eq!(case_word, expected.extend(expected.truncate(case_word)));
        }
    }
}
