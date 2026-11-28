// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/unicode/props.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Property set per codepoint that Ghostty cares about.
//! Mirrors upstream `src/unicode/props.zig` (packed struct(u16)).

use std::fmt;

/// `uucode.types.GraphemeBreakNoControl` discriminant order from the pinned
/// uucode 0.2.0 data (commit `1fb73433bba5d93366c57f23ff2e9d7939746500`).
/// The order is data, not a redesign: the generated tables store these values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum GraphemeBreakNoControl {
    Other = 0,
    Prepend,
    RegionalIndicator,
    SpacingMark,
    L,
    V,
    T,
    Lv,
    Lvt,
    Zwj,
    Zwnj,
    ExtendedPictographic,
    EmojiModifierBase,
    EmojiModifier,
    IndicConjunctBreakExtend,
    IndicConjunctBreakLinkerExtend,
    IndicConjunctBreakLinkerOther,
    IndicConjunctBreakConsonant,
}

impl GraphemeBreakNoControl {
    pub const fn from_u8(value: u8) -> Self {
        match value {
            0 => Self::Other,
            1 => Self::Prepend,
            2 => Self::RegionalIndicator,
            3 => Self::SpacingMark,
            4 => Self::L,
            5 => Self::V,
            6 => Self::T,
            7 => Self::Lv,
            8 => Self::Lvt,
            9 => Self::Zwj,
            10 => Self::Zwnj,
            11 => Self::ExtendedPictographic,
            12 => Self::EmojiModifierBase,
            13 => Self::EmojiModifier,
            14 => Self::IndicConjunctBreakExtend,
            15 => Self::IndicConjunctBreakLinkerExtend,
            16 => Self::IndicConjunctBreakLinkerOther,
            _ => Self::IndicConjunctBreakConsonant,
        }
    }

    /// Zig `@tagName`, used by `Properties.format` when regenerating tables.
    pub const fn tag_name(self) -> &'static str {
        match self {
            Self::Other => "other",
            Self::Prepend => "prepend",
            Self::RegionalIndicator => "regional_indicator",
            Self::SpacingMark => "spacing_mark",
            Self::L => "l",
            Self::V => "v",
            Self::T => "t",
            Self::Lv => "lv",
            Self::Lvt => "lvt",
            Self::Zwj => "zwj",
            Self::Zwnj => "zwnj",
            Self::ExtendedPictographic => "extended_pictographic",
            Self::EmojiModifierBase => "emoji_modifier_base",
            Self::EmojiModifier => "emoji_modifier",
            Self::IndicConjunctBreakExtend => "indic_conjunct_break_extend",
            Self::IndicConjunctBreakLinkerExtend => "indic_conjunct_break_linker_extend",
            Self::IndicConjunctBreakLinkerOther => "indic_conjunct_break_linker_other",
            Self::IndicConjunctBreakConsonant => "indic_conjunct_break_consonant",
        }
    }
}

/// Mirrors `props.zig:10-35`: width: u2, width_zero_in_grapheme: bool,
/// grapheme_break: GraphemeBreakNoControl (u5), emoji_vs_base: bool,
/// _padding: u7. Stored as its exact u16 backing integer.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Properties(pub u16);

impl Properties {
    pub const fn new(
        width: u8,
        width_zero_in_grapheme: bool,
        grapheme_break: GraphemeBreakNoControl,
        emoji_vs_base: bool,
    ) -> Self {
        let mut bits: u16 = (width as u16) & 0b11;
        if width_zero_in_grapheme {
            bits |= 1 << 2;
        }
        bits |= (grapheme_break as u16) << 3;
        if emoji_vs_base {
            bits |= 1 << 8;
        }
        Self(bits)
    }

    /// Codepoint width, clamped to [0, 2] upstream.
    #[inline]
    pub const fn width(self) -> u8 {
        (self.0 & 0b11) as u8
    }

    #[inline]
    pub const fn width_zero_in_grapheme(self) -> bool {
        self.0 & (1 << 2) != 0
    }

    #[inline]
    pub const fn grapheme_break(self) -> GraphemeBreakNoControl {
        GraphemeBreakNoControl::from_u8(((self.0 >> 3) & 0x1F) as u8)
    }

    #[inline]
    pub const fn emoji_vs_base(self) -> bool {
        self.0 & (1 << 8) != 0
    }

    /// Needed for `lut.Generator` (props.zig:37-42). Unlike a derived `PartialEq`
    /// this ignores `_padding`, exactly like upstream `eql`.
    #[inline]
    pub fn eql(a: Self, b: Self) -> bool {
        a.width() == b.width()
            && a.width_zero_in_grapheme() == b.width_zero_in_grapheme()
            && a.grapheme_break() == b.grapheme_break()
            && a.emoji_vs_base() == b.emoji_vs_base()
    }

    /// Port of `props.zig:45-62`, used by the generator's `writeZig`.
    pub fn format(&self, w: &mut impl fmt::Write) -> fmt::Result {
        write!(
            w,
            ".{{ .width= {}, .width_zero_in_grapheme= {}, .grapheme_break= .{}, .emoji_vs_base= {} }}",
            self.width(),
            self.width_zero_in_grapheme(),
            self.grapheme_break().tag_name(),
            self.emoji_vs_base(),
        )
    }
}
