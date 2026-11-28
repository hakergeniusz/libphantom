// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/c/style.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Frozen 16-byte C style layout. Mirrors upstream `src/terminal/c/style.zig`.
//!
//! The `Style` bit layout is the one ported in `super::style`. This module is
//! deliberately self-contained: it does not touch `Screen`/`PageList` seams.

use super::style::{Color, ColorValue, Flags, Style, Underline};
use super::color::Rgb;

/// C: GhosttyStyleColor (4 bytes: tag byte + 3 payload bytes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct ColorC {
    pub tag: u8,
    pub value: [u8; 3],
}

impl ColorC {
    const NONE: ColorC = ColorC { tag: 0, value: [0, 0, 0] };

    fn from_bits(bits: u32) -> ColorC {
        ColorC {
            tag: bits as u8,
            value: [(bits >> 8) as u8, (bits >> 16) as u8, (bits >> 24) as u8],
        }
    }

    fn to_bits(self) -> u32 {
        (self.tag as u32)
            | ((self.value[0] as u32) << 8)
            | ((self.value[1] as u32) << 16)
            | ((self.value[2] as u32) << 24)
    }

    /// Field-by-field conversion that does not depend on byte order
    /// (upstream `Color.fromColor`).
    fn from_color(c: Color) -> ColorC {
        match c.value() {
            ColorValue::None => ColorC::NONE,
            ColorValue::Palette(idx) => ColorC { tag: 1, value: [idx, 0, 0] },
            ColorValue::Rgb(rgb) => ColorC { tag: 2, value: [rgb.r, rgb.g, rgb.b] },
        }
    }
}

/// C: GhosttyStyleFlags (the internal packed `Flags(u16)` itself).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct FlagsC(pub u16);

/// C: GhosttyStyle - a frozen 16-byte layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct StyleC {
    pub fg_color: ColorC,
    pub bg_color: ColorC,
    pub underline_color: ColorC,
    pub flags: FlagsC,
    pub reserved: u16,
}

/// Reserved bits of the native u128 view: `_padding` (5 bits at 96+11) and
/// `reserved` (16 bits at 112). Upstream `Style.reserved_bits`.
const RESERVED_BITS: u128 = (0x1Fu128 << 107) | (0xFFFFu128 << 112);

impl StyleC {
    /// The default (empty) style: all zero bytes.
    pub const DEFAULT: StyleC = StyleC {
        fg_color: ColorC::NONE,
        bg_color: ColorC::NONE,
        underline_color: ColorC::NONE,
        flags: FlagsC(0),
        reserved: 0,
    };

    fn from_bits(bits: u128) -> StyleC {
        StyleC {
            fg_color: ColorC::from_bits(bits as u32),
            bg_color: ColorC::from_bits((bits >> 32) as u32),
            underline_color: ColorC::from_bits((bits >> 64) as u32),
            flags: FlagsC((bits >> 96) as u16),
            reserved: (bits >> 112) as u16,
        }
    }

    fn to_bits(self) -> u128 {
        (self.fg_color.to_bits() as u128)
            | ((self.bg_color.to_bits() as u128) << 32)
            | ((self.underline_color.to_bits() as u128) << 64)
            | ((self.flags.0 as u128) << 96)
            | ((self.reserved as u128) << 112)
    }

    /// Native little-endian bytes (the test host is little-endian, matching
    /// upstream's `std.mem.toBytes` golden path).
    fn to_bytes(self) -> [u8; 16] {
        self.to_bits().to_le_bytes()
    }

    /// Upstream `Style.write`: mask reserved bits and store the 16 bytes.
    pub fn write(s: Style, out: &mut StyleC) {
        *out = StyleC::from_bits(s.bits() & !RESERVED_BITS);
    }

    /// Upstream `Style.fromStylePortable`: field-by-field, padding cleared.
    pub fn from_style_portable(s: Style) -> StyleC {
        let mut f = s.flags();
        f = Flags::from_bits(f.bits() & !(0x1F << 11));
        StyleC {
            fg_color: ColorC::from_color(s.fg()),
            bg_color: ColorC::from_color(s.bg()),
            underline_color: ColorC::from_color(s.underline_color()),
            flags: FlagsC(f.bits()),
            reserved: 0,
        }
    }
}

/// C: `ghostty_style_default` - writes the all-zero default style.
pub fn default_style(result: Option<&mut StyleC>) {
    if let Some(out) = result {
        *out = StyleC::DEFAULT;
    }
}

/// C: `ghostty_style_is_default` - reserved bits are ignored.
pub fn style_is_default(s: Option<&StyleC>) -> bool {
    match s {
        Some(s) => s.to_bits() & !RESERVED_BITS == 0,
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_style() {
        let mut s = StyleC::from_bits(u128::MAX);
        super::default_style(Some(&mut s));
        assert!(style_is_default(Some(&s)));
        assert_eq!([0u8; 16], s.to_bytes());
    }

    #[test]
    fn style_write_produces_the_frozen_byte_layout() {
        // Every padding bit set, plus bold so the flags are not empty.
        let with_padding = (0x1Fu128 << 107) | (0xFFFFu128 << 112) | (1u128 << 96);
        let only_padding = (0x1Fu128 << 107) | (0xFFFFu128 << 112);

        let cases: [(u128, [u8; 16]); 22] = [
            (0, [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            (Color::palette(42).bits() as u128, [1, 42, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            (Color::palette(255).bits() as u128, [1, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            (Color::rgb(Rgb { r: 1, g: 2, b: 3 }).bits() as u128, [2, 1, 2, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            ((Color::palette(7).bits() as u128) << 32, [0, 0, 0, 0, 1, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            ((Color::rgb(Rgb { r: 255, g: 128, b: 64 }).bits() as u128) << 32, [0, 0, 0, 0, 2, 255, 128, 64, 0, 0, 0, 0, 0, 0, 0, 0]),
            ((Color::palette(9).bits() as u128) << 64, [0, 0, 0, 0, 0, 0, 0, 0, 1, 9, 0, 0, 0, 0, 0, 0]),
            ((Color::rgb(Rgb { r: 10, g: 20, b: 30 }).bits() as u128) << 64, [0, 0, 0, 0, 0, 0, 0, 0, 2, 10, 20, 30, 0, 0, 0, 0]),
            ((Flags { bold: true, ..Flags::empty() }.bits() as u128) << 96, [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0]),
            ((Flags { italic: true, ..Flags::empty() }.bits() as u128) << 96, [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0]),
            ((Flags { faint: true, ..Flags::empty() }.bits() as u128) << 96, [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0]),
            ((Flags { blink: true, ..Flags::empty() }.bits() as u128) << 96, [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 8, 0, 0, 0]),
            ((Flags { inverse: true, ..Flags::empty() }.bits() as u128) << 96, [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 16, 0, 0, 0]),
            ((Flags { invisible: true, ..Flags::empty() }.bits() as u128) << 96, [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 32, 0, 0, 0]),
            ((Flags { strikethrough: true, ..Flags::empty() }.bits() as u128) << 96, [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 64, 0, 0, 0]),
            ((Flags { overline: true, ..Flags::empty() }.bits() as u128) << 96, [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128, 0, 0, 0]),
            ((Flags { underline: Underline::Single, ..Flags::empty() }.bits() as u128) << 96, [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0]),
            ((Flags { underline: Underline::Double, ..Flags::empty() }.bits() as u128) << 96, [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0]),
            ((Flags { underline: Underline::Curly, ..Flags::empty() }.bits() as u128) << 96, [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0]),
            ((Flags { underline: Underline::Dotted, ..Flags::empty() }.bits() as u128) << 96, [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0]),
            ((Flags { underline: Underline::Dashed, ..Flags::empty() }.bits() as u128) << 96, [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 0, 0]),
            (
                Style::empty()
                    .with_fg(Color::rgb(Rgb { r: 0xAA, g: 0xBB, b: 0xCC }))
                    .with_bg(Color::palette(200))
                    .with_underline_color(Color::rgb(Rgb { r: 0xFF, g: 0xFF, b: 0xFF }))
                    .with_flags(Flags::from_bits(0xFF | (5 << 8)))
                    .bits(),
                [2, 0xAA, 0xBB, 0xCC, 1, 200, 0, 0, 2, 0xFF, 0xFF, 0xFF, 0xFF, 5, 0, 0],
            ),
        ];

        for (bits, expected) in cases {
            let s = Style::from_bits(bits);
            let mut out = StyleC::from_bits(u128::MAX);
            StyleC::write(s, &mut out);
            assert_eq!(expected, out.to_bytes());
            assert_eq!(expected, StyleC::from_style_portable(s).to_bytes());
            assert_eq!(expected.iter().all(|&b| b == 0), style_is_default(Some(&out)));
        }

        // Internal padding bits never reach C.
        let mut out = StyleC::from_bits(u128::MAX);
        StyleC::write(Style::from_bits(with_padding), &mut out);
        assert_eq!([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0], out.to_bytes());
        StyleC::write(Style::from_bits(only_padding), &mut out);
        assert_eq!([0u8; 16], out.to_bytes());
    }

    #[test]
    fn style_is_default_ignores_reserved_bits() {
        let mut s = StyleC::DEFAULT;
        s.reserved = 0xFFFF;
        s.flags.0 = 0x1F << 11;
        assert!(style_is_default(Some(&s)));
        s.flags.0 |= 1 << 7; // overline
        assert!(!style_is_default(Some(&s)));
    }
}
