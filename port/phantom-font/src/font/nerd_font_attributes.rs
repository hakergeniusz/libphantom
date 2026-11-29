// SPDX-License-Identifier: MIT
// Upstream: src/font/nerd_font_attributes.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-29
//! Nerd Font glyph constraints: 3-level codepoint lookup, translated from
//! `src/font/nerd_font_attributes.zig` and the pinned generated table.

use super::glyph::Constraint;
use super::nerd_font_tables::{STAGE1, STAGE2, STAGE3};

/// lut.zig pages are 256 codepoints; the generator stores the all-null
/// page at stage2 offset 0 and stage3 index 0 is null.
const empty_block: u16 = 0;

/// `getConstraint` (nerd_font_attributes.zig:31).
pub fn get_constraint(cp: u32) -> Option<Constraint> {
    let high = (cp >> 8) as usize;
    if high >= STAGE1.len() {
        return None;
    }
    if STAGE1[high] == empty_block {
        return None;
    }
    let block = STAGE1[high] as usize + (cp & 0xFF) as usize;
    if block >= STAGE2.len() {
        return None;
    }
    STAGE3[STAGE2[block] as usize]
}

// upstream: test "Constraints lookup table" (nerd_font_attributes.zig:41).
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constraints_lookup_table() {
        assert!(get_constraint(b'A' as u32).is_none());
        assert!(get_constraint(0x30A2).is_none()); // katakana
        assert!(get_constraint(0xFF66).is_none()); // halfwidth katakana
        assert!(get_constraint(0x2630).is_some());
        assert!(get_constraint(0x110000).is_none());
        assert!(get_constraint(0x1F_FFFF).is_none());

        let mut cp: u32 = 0;
        while cp <= 0x10FFFF {
            let scalar = cp;
            if STAGE1[(scalar >> 8) as usize] == empty_block {
                assert!(get_constraint(scalar).is_none());
                cp = (cp & !0xFF) + 256;
                continue;
            }
            let block = STAGE1[(scalar >> 8) as usize] as usize + (scalar & 0xFF) as usize;
            let full = STAGE3[STAGE2[block] as usize];
            let fast = get_constraint(scalar);
            match full {
                Some(value) => assert_eq!(Some(value), fast),
                None => assert!(fast.is_none()),
            }
            cp += 1;
        }
    }
}