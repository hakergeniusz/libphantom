// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/unicode/grapheme.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Grapheme segmentation/width kernel. Mirrors upstream
//! `src/unicode/grapheme.zig`, including its 2^13-entry precomputed table.

use super::props::GraphemeBreakNoControl as GB;
use super::props_table::TABLE;

/// Width change requested by a codepoint that continues a grapheme cluster.
/// Upstream names: `ignore`, `no_change`, `wide`, `narrow`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphemeWidthEffect {
    Ignore,
    NoChange,
    Wide,
    Narrow,
}

/// `grapheme.zig:21-28` (upstream fields: `len: usize`, `width: u2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GraphemeWidth {
    pub len: usize,
    pub width: u8,
}

/// `uucode.grapheme.BreakState` (packed u3): `after_linker: bool` in bit 0 and
/// `base: Base` in bits 1..2. Data from the pinned uucode 0.2.0 commit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BreakState {
    pub after_linker: bool,
    pub base: Base,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Base {
    Default,
    ExtendedPictographic,
    RegionalIndicator,
}

impl BreakState {
    pub const TABLE_LEN: usize = 5;
    pub const DEFAULT: Self = Self {
        after_linker: false,
        base: Base::Default,
    };

    #[inline]
    pub const fn table_index(self) -> usize {
        (self.after_linker as usize)
            | ((match self.base {
                Base::Default => 0usize,
                Base::ExtendedPictographic => 1,
                Base::RegionalIndicator => 2,
            }) << 1)
    }

    #[inline]
    pub const fn from_table_index(i: usize) -> Self {
        let bits = (i & 0b111) as u8;
        Self {
            after_linker: bits & 1 != 0,
            base: match (bits >> 1) & 0b11 {
                1 => Base::ExtendedPictographic,
                2 => Base::RegionalIndicator,
                _ => Base::Default,
            },
        }
    }
}

// --- uucode grapheme helpers (pinned data, verbatim rule order) ---

const fn is_indic_conjunct_break_extend(gb: GB) -> bool {
    matches!(gb, GB::IndicConjunctBreakExtend | GB::Zwj)
}

const fn is_indic_conjunct_break_linker(gb: GB) -> bool {
    matches!(
        gb,
        GB::IndicConjunctBreakLinkerExtend | GB::IndicConjunctBreakLinkerOther
    )
}

const fn is_extend(gb: GB) -> bool {
    matches!(
        gb,
        GB::Zwnj | GB::IndicConjunctBreakExtend | GB::IndicConjunctBreakLinkerExtend
    )
}

const fn is_extended_pictographic(gb: GB) -> bool {
    matches!(gb, GB::ExtendedPictographic | GB::EmojiModifierBase)
}

/// Port of uucode's `computeGraphemeBreakNoControl` (the function used by
/// `grapheme.zig:194` to build the precomputed table).
const fn compute_break(gb1: GB, gb2: GB, state: &mut BreakState) -> bool {
    let after_linker = is_indic_conjunct_break_linker(gb1)
        || (state.after_linker && is_indic_conjunct_break_extend(gb1));
    state.after_linker = after_linker && is_indic_conjunct_break_extend(gb2);

    match state.base {
        Base::RegionalIndicator => {
            if gb1 as u8 != GB::RegionalIndicator as u8 || gb2 as u8 != GB::RegionalIndicator as u8 {
                state.base = Base::Default;
            }
        }
        Base::ExtendedPictographic => {
            const KEEP: [GB; 7] = [
                GB::IndicConjunctBreakExtend,
                GB::IndicConjunctBreakLinkerExtend,
                GB::Zwnj,
                GB::Zwj,
                GB::ExtendedPictographic,
                GB::EmojiModifierBase,
                GB::EmojiModifier,
            ];
            let mut keep_gb1 = false;
            let mut keep_gb2 = false;
            let mut i = 0;
            while i < KEEP.len() {
                if gb1 as u8 == KEEP[i] as u8 {
                    keep_gb1 = true;
                }
                if gb2 as u8 == KEEP[i] as u8 {
                    keep_gb2 = true;
                }
                i += 1;
            }
            if !keep_gb1 {
                state.base = Base::Default;
            }
            if !keep_gb2 {
                state.base = Base::Default;
            }
        }
        Base::Default => {}
    }

    // GB6: L x (L | V | LV | LVT)
    if gb1 as u8 == GB::L as u8
        && (gb2 as u8 == GB::L as u8
            || gb2 as u8 == GB::V as u8
            || gb2 as u8 == GB::Lv as u8
            || gb2 as u8 == GB::Lvt as u8)
    {
        return false;
    }

    // GB7: (LV | V) x (V | T)
    if (gb1 as u8 == GB::Lv as u8 || gb1 as u8 == GB::V as u8)
        && (gb2 as u8 == GB::V as u8 || gb2 as u8 == GB::T as u8)
    {
        return false;
    }

    // GB8: (LVT | T) x T
    if (gb1 as u8 == GB::Lvt as u8 || gb1 as u8 == GB::T as u8) && gb2 as u8 == GB::T as u8 {
        return false;
    }

    // GB9a: SpacingMark
    if gb2 as u8 == GB::SpacingMark as u8 {
        return false;
    }

    // GB9b: Prepend
    if gb1 as u8 == GB::Prepend as u8 {
        return false;
    }

    // GB9c: InCB=Linker InCB=Extend* x InCB=Consonant
    if after_linker && gb2 as u8 == GB::IndicConjunctBreakConsonant as u8 {
        state.base = Base::Default;
        return false;
    }

    // GB11: Emoji ZWJ sequence and Emoji modifier sequence
    if is_extended_pictographic(gb1) {
        if is_extend(gb2) || gb2 as u8 == GB::Zwj as u8 {
            state.base = Base::ExtendedPictographic;
            return false;
        }
        if gb1 as u8 == GB::EmojiModifierBase as u8 && gb2 as u8 == GB::EmojiModifier as u8 {
            state.base = Base::ExtendedPictographic;
            return false;
        }
    } else if state.base as u8 == Base::ExtendedPictographic as u8 {
        if (is_extend(gb1) || gb1 as u8 == GB::EmojiModifier as u8)
            && (is_extend(gb2) || gb2 as u8 == GB::Zwj as u8)
        {
            return false;
        } else if gb1 as u8 == GB::Zwj as u8 && is_extended_pictographic(gb2) {
            state.base = Base::Default;
            return false;
        } else {
            state.base = Base::Default;
        }
    }

    // GB12 and GB13: Regional Indicator
    if gb1 as u8 == GB::RegionalIndicator as u8 && gb2 as u8 == GB::RegionalIndicator as u8 {
        if state.base as u8 == Base::Default as u8 {
            state.base = Base::RegionalIndicator;
            return false;
        } else {
            state.base = Base::Default;
            return true;
        }
    }

    // GB9: x (Extend | ZWJ)
    if is_extend(gb2) || gb2 as u8 == GB::Zwj as u8 {
        return false;
    }

    // GB999: Otherwise, break everywhere
    true
}

/// `grapheme.zig:157-207`: all 2^13 keys, each stored in one byte
/// (`result` in bit 0, `BreakState` in bits 1..3, `_padding` in 4..7).
/// Only states 0..BreakState.table_len are populated upstream.
const PRECOMPUTE: [u8; 8192] = precompute();

const fn precompute() -> [u8; 8192] {
    let mut result = [0u8; 8192];
    let mut state_int = 0usize;
    while state_int < BreakState::TABLE_LEN {
        let mut gb1 = 0u8;
        while gb1 < 18 {
            let mut gb2 = 0u8;
            while gb2 < 18 {
                let mut state = BreakState::from_table_index(state_int);
                let v = compute_break(GB::from_u8(gb1), GB::from_u8(gb2), &mut state);
                // The key uses the state BEFORE `compute_break` mutates it.
                let key = state_int | ((gb1 as usize) << 3) | ((gb2 as usize) << 8);
                result[key] = (if v { 1 } else { 0 }) | ((state.table_index() as u8) << 1);
                gb2 += 1;
            }
            gb1 += 1;
        }
        state_int += 1;
    }
    result
}

/// `grapheme.zig:40-54`. Callers maintain `state` across sequential calls;
/// controls/CR/LF must be filtered out before calling.
#[inline]
pub fn graphemeBreak(gb1: GB, gb2: GB, state: &mut BreakState) -> bool {
    let index = state.table_index() | ((gb1 as usize) << 3) | ((gb2 as usize) << 8);
    let value = PRECOMPUTE[index];
    *state = BreakState::from_table_index(((value >> 1) & 0b111) as usize);
    value & 1 != 0
}

/// `grapheme.zig:66-89`. Assumes the caller already decided there is no break.
#[inline]
pub fn graphemeWidthEffect(prev: u32, cp: u32) -> GraphemeWidthEffect {
    // Emoji variation selectors modify the width of a valid base.
    if cp == 0xFE0F || cp == 0xFE0E {
        let prev_props = TABLE.get(prev);
        if !prev_props.emoji_vs_base() {
            return GraphemeWidthEffect::Ignore;
        }
        return if cp == 0xFE0F {
            GraphemeWidthEffect::Wide
        } else {
            GraphemeWidthEffect::Narrow
        };
    }

    if !TABLE.get(cp).width_zero_in_grapheme() {
        return GraphemeWidthEffect::Wide;
    }
    GraphemeWidthEffect::NoChange
}

#[inline]
fn invalidCodepoint(cp: u32) -> bool {
    cp > 0x10FFFF
}

/// `grapheme.zig:104-147`. `T` wider than u21 enables the invalid-codepoint
/// guard for u32 FFI callers (upstream `check_invalid` at comptime).
pub fn graphemeWidth<T: Copy + Into<u32>>(cps: &[T]) -> GraphemeWidth {
    let check_invalid = std::mem::size_of::<T>() * 8 > 21;

    if cps.is_empty() {
        return GraphemeWidth { len: 0, width: 0 };
    }

    let first: u32 = cps[0].into();
    if check_invalid && invalidCodepoint(first) {
        return GraphemeWidth { len: 1, width: 1 };
    }

    let mut len: usize = 1;
    let mut width = TABLE.get(first).width();
    let mut prev: u32 = first;
    let mut state = BreakState::DEFAULT;

    while len < cps.len() {
        let cp: u32 = cps[len].into();
        if check_invalid && invalidCodepoint(cp) {
            break;
        }

        let state_before = state;
        if graphemeBreak(
            TABLE.get(prev).grapheme_break(),
            TABLE.get(cp).grapheme_break(),
            &mut state,
        ) {
            break;
        }

        match graphemeWidthEffect(prev, cp) {
            GraphemeWidthEffect::Ignore => state = state_before,
            GraphemeWidthEffect::NoChange => prev = cp,
            GraphemeWidthEffect::Wide => {
                width = 2;
                prev = cp;
            }
            GraphemeWidthEffect::Narrow => {
                width = 1;
                prev = cp;
            }
        }
        len += 1;
    }

    GraphemeWidth { len, width }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gb(cp: u32) -> GB {
        TABLE.get(cp).grapheme_break()
    }

    // upstream test: "grapheme break: emoji modifier"
    #[test]
    fn grapheme_break_emoji_modifier() {
        // Emoji and modifier
        {
            let mut state = BreakState::DEFAULT;
            assert!(!graphemeBreak(gb(0x261D), gb(0x1F3FF), &mut state));
        }

        // Non-emoji and emoji modifier
        {
            let mut state = BreakState::DEFAULT;
            assert!(graphemeBreak(gb(0x22), gb(0x1F3FF), &mut state));
        }
    }

    // upstream test: "long emoji zwj sequences"
    #[test]
    fn long_emoji_zwj_sequences() {
        let mut state = BreakState::DEFAULT;
        // 👩‍👩‍👧‍👦 (family: woman, woman, girl, boy)
        let mut it = "\u{1F469}\u{200D}\u{1F469}\u{200D}\u{1F467}\u{200D}\u{1F466}_".chars();
        let mut cp1 = it.next().unwrap() as u32;
        let mut cp2 = it.next().unwrap() as u32;
        assert_eq!(cp1, 0x1F469); // 👩
        assert!(!graphemeBreak(gb(cp1), gb(cp2), &mut state));

        cp1 = cp2;
        cp2 = it.next().unwrap() as u32;
        assert_eq!(cp1, 0x200D);
        assert!(!graphemeBreak(gb(cp1), gb(cp2), &mut state));

        cp1 = cp2;
        cp2 = it.next().unwrap() as u32;
        assert_eq!(cp1, 0x1F469); // 👩
        assert!(!graphemeBreak(gb(cp1), gb(cp2), &mut state));

        cp1 = cp2;
        cp2 = it.next().unwrap() as u32;
        assert_eq!(cp1, 0x200D);
        assert!(!graphemeBreak(gb(cp1), gb(cp2), &mut state));

        cp1 = cp2;
        cp2 = it.next().unwrap() as u32;
        assert_eq!(cp1, 0x1F467); // 👧
        assert!(!graphemeBreak(gb(cp1), gb(cp2), &mut state));

        cp1 = cp2;
        cp2 = it.next().unwrap() as u32;
        assert_eq!(cp1, 0x200D);
        assert!(!graphemeBreak(gb(cp1), gb(cp2), &mut state));

        cp1 = cp2;
        cp2 = it.next().unwrap() as u32;
        assert_eq!(cp1, 0x1F466); // 👦
        assert!(graphemeBreak(gb(cp1), gb(cp2), &mut state)); // break
    }

    // upstream test: "grapheme width: variation selectors"
    #[test]
    fn grapheme_width_variation_selectors() {
        assert_eq!(
            graphemeWidthEffect(0x2764, 0xFE0F),
            GraphemeWidthEffect::Wide
        );
        assert_eq!(
            graphemeWidthEffect(0x23, 0xFE0E),
            GraphemeWidthEffect::Narrow
        );
        assert_eq!(
            graphemeWidthEffect('x' as u32, 0xFE0F),
            GraphemeWidthEffect::Ignore
        );

        assert_eq!(
            graphemeWidth(&[0x2764u32, 0xFE0F]),
            GraphemeWidth { len: 2, width: 2 }
        );
        assert_eq!(
            graphemeWidth(&[0x23u32, 0xFE0F]),
            GraphemeWidth { len: 2, width: 2 }
        );
        assert_eq!(
            graphemeWidth(&['x' as u32, 0xFE0F]),
            GraphemeWidth { len: 2, width: 1 }
        );
        assert_eq!(
            graphemeWidth(&['x' as u32, 0xFE0F, 0xFE0F]),
            GraphemeWidth { len: 3, width: 1 }
        );
        assert_eq!(
            graphemeWidth(&[0x23u32, 0xFE0E]),
            GraphemeWidth { len: 2, width: 1 }
        );
        assert_eq!(
            graphemeWidth(&[0x231Au32, 0xFE0E]),
            GraphemeWidth { len: 2, width: 1 }
        );
        assert_eq!(
            graphemeWidth(&[0x231Au32, 0xFE0E, 0xFE0F]),
            GraphemeWidth { len: 3, width: 1 }
        );
        assert_eq!(
            graphemeWidth(&[0x1F3F4u32, 0x200D, 0x2620, 0xFE0F]),
            GraphemeWidth { len: 4, width: 2 }
        );
    }

    // upstream test: "grapheme width: emoji sequences"
    #[test]
    fn grapheme_width_emoji_sequences() {
        assert_eq!(
            graphemeWidth(&[0x1F468u32, 0x200D, 0x1F469, 0x200D, 0x1F467]),
            GraphemeWidth { len: 5, width: 2 }
        );
        assert_eq!(
            graphemeWidth(&[0x23u32, 0xFE0F, 0x20E3]),
            GraphemeWidth { len: 3, width: 2 }
        );
        assert_eq!(
            graphemeWidth(&['1' as u32, 0x20E3]),
            GraphemeWidth { len: 2, width: 1 }
        );
        assert_eq!(
            graphemeWidth(&[0x1F44Bu32, 0x1F3FF]),
            GraphemeWidth { len: 2, width: 2 }
        );
    }

    // upstream test: "grapheme width: emoji modifiers widen text-default bases"
    #[test]
    fn grapheme_width_emoji_modifiers_widen_text_default_bases() {
        let bases: [u32; 9] = [
            0x261D, 0x26F9, 0x270C, 0x270D, 0x1F3CB, 0x1F3CC, 0x1F574, 0x1F575, 0x1F590,
        ];
        for base in bases {
            assert_eq!(
                graphemeWidth(&[base]),
                GraphemeWidth { len: 1, width: 1 }
            );
            for modifier in 0x1F3FB..0x1F400u32 {
                assert_eq!(graphemeWidthEffect(base, modifier), GraphemeWidthEffect::Wide);
                assert_eq!(
                    graphemeWidth(&[base, modifier]),
                    GraphemeWidth { len: 2, width: 2 }
                );
            }
        }

        assert_eq!(
            graphemeWidth(&['a' as u32, 0x1F3FB]),
            GraphemeWidth { len: 1, width: 1 }
        );
        assert_eq!(
            graphemeWidth(&[0x1F3FBu32]),
            GraphemeWidth { len: 1, width: 2 }
        );

        assert_eq!(
            graphemeWidth(&[0x0600u32, 'a' as u32]),
            GraphemeWidth { len: 2, width: 2 }
        );
        assert_eq!(
            graphemeWidth(&[0x0600u32, 0x1F3FB]),
            GraphemeWidth { len: 2, width: 2 }
        );
    }

    // upstream test: "grapheme width: spacing marks can widen narrow clusters"
    #[test]
    fn grapheme_width_spacing_marks_can_widen_narrow_clusters() {
        let mut mark: Option<u32> = None;
        for cp in 0..0x110000u32 {
            let props = TABLE.get(cp);
            if props.width() != 1 || props.width_zero_in_grapheme() {
                continue;
            }

            let mut state = BreakState::DEFAULT;
            if !graphemeBreak(gb('a' as u32), gb(cp), &mut state) {
                mark = Some(cp);
                break;
            }
        }

        assert!(mark.is_some());
        let cp = mark.unwrap();
        assert_eq!(TABLE.get(cp).width(), 1);
        assert!(!TABLE.get(cp).width_zero_in_grapheme());
        assert_eq!(
            graphemeWidth(&['a' as u32, cp]),
            GraphemeWidth { len: 2, width: 2 }
        );
    }

    // upstream test: "grapheme width: segmentation"
    #[test]
    fn grapheme_width_segmentation() {
        assert_eq!(
            graphemeWidth(&['a' as u32]),
            GraphemeWidth { len: 1, width: 1 }
        );
        assert_eq!(
            graphemeWidth(&['a' as u32, 'b' as u32]),
            GraphemeWidth { len: 1, width: 1 }
        );
        assert_eq!(
            graphemeWidth(&[0x1F1E6u32, 0x1F1E7, 0x1F1E8]),
            GraphemeWidth { len: 2, width: 2 }
        );
        assert_eq!(
            graphemeWidth(&[0x1F1E8u32]),
            GraphemeWidth { len: 1, width: 2 }
        );
        assert_eq!(
            graphemeWidth(&[] as &[u32]),
            GraphemeWidth { len: 0, width: 0 }
        );
        assert_eq!(
            graphemeWidth(&[0x0301u32, 0x0302]),
            GraphemeWidth { len: 2, width: 0 }
        );
    }

    // upstream test: "grapheme width: u32 invalid codepoints stand alone"
    #[test]
    fn grapheme_width_u32_invalid_codepoints_stand_alone() {
        assert_eq!(
            graphemeWidth(&[0x110000u32, 0x0301]),
            GraphemeWidth { len: 1, width: 1 }
        );
        assert_eq!(
            graphemeWidth(&['a' as u32, 0x110000]),
            GraphemeWidth { len: 1, width: 1 }
        );
    }

    // Parity check beyond the upstream 12 blocks: the Rust const precompute
    // must match the bytes produced by the pinned uucode oracle helper.
    #[test]
    fn precompute_matches_pinned_uucode_fixture() {
        for i in 0..PRECOMPUTE.len() {
            assert_eq!(
                PRECOMPUTE[i],
                crate::unicode::props_uucode::fixture::precompute(i),
                "precompute mismatch at key {i}"
            );
        }
    }
}
