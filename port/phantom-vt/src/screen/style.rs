// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/style.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Style bit layout, hashing and VT/HTML formatting.
//! Mirrors upstream `src/terminal/style.zig` (all 41 blocks waived by T-0101).
//!
//! The 3 `Set` blocks are NOT ported here: `RefCountedSet` belongs to the
//! `ref_counted_set.zig` module owned by another card.

use super::color::{Palette, Rgb};

/// The unique identifier for a style (upstream `style.Id`).
pub type Id = u16;
pub const default_id: Id = 0;

/// `sgr.Attribute.Underline` (3-bit payload in `Flags`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Underline {
    None,
    Single,
    Double,
    Curly,
    Dotted,
    Dashed,
}

impl Underline {
    const fn bits(self) -> u16 {
        match self {
            Underline::None => 0,
            Underline::Single => 1,
            Underline::Double => 2,
            Underline::Curly => 3,
            Underline::Dotted => 4,
            Underline::Dashed => 5,
        }
    }

    const fn from_bits(bits: u16) -> Underline {
        match bits {
            1 => Underline::Single,
            2 => Underline::Double,
            3 => Underline::Curly,
            4 => Underline::Dotted,
            5 => Underline::Dashed,
            _ => Underline::None,
        }
    }
}

/// The packed `Flags(u16)` layout: 8 bools, 3-bit underline, 5-bit padding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Flags {
    pub bold: bool,
    pub italic: bool,
    pub faint: bool,
    pub blink: bool,
    pub inverse: bool,
    pub invisible: bool,
    pub strikethrough: bool,
    pub overline: bool,
    pub underline: Underline,
    /// Mirrors upstream `Flags._padding` (5 reserved bits at 11..16).
    pub padding: u16,
}

impl Flags {
    pub const fn empty() -> Flags {
        Flags {
            bold: false,
            italic: false,
            faint: false,
            blink: false,
            inverse: false,
            invisible: false,
            strikethrough: false,
            overline: false,
            underline: Underline::None,
            padding: 0,
        }
    }

    pub const fn from_bits(bits: u16) -> Flags {
        Flags {
            bold: bits & (1 << 0) != 0,
            italic: bits & (1 << 1) != 0,
            faint: bits & (1 << 2) != 0,
            blink: bits & (1 << 3) != 0,
            inverse: bits & (1 << 4) != 0,
            invisible: bits & (1 << 5) != 0,
            strikethrough: bits & (1 << 6) != 0,
            overline: bits & (1 << 7) != 0,
            underline: Underline::from_bits((bits >> 8) & 0x7),
            padding: (bits >> 11) & 0x1F,
        }
    }

    pub const fn bits(self) -> u16 {
        let mut v: u16 = 0;
        if self.bold {
            v |= 1 << 0;
        }
        if self.italic {
            v |= 1 << 1;
        }
        if self.faint {
            v |= 1 << 2;
        }
        if self.blink {
            v |= 1 << 3;
        }
        if self.inverse {
            v |= 1 << 4;
        }
        if self.invisible {
            v |= 1 << 5;
        }
        if self.strikethrough {
            v |= 1 << 6;
        }
        if self.overline {
            v |= 1 << 7;
        }
        v |= self.underline.bits() << 8;
        v |= (self.padding & 0x1F) << 11;
        v
    }
}

/// A tagged-union view of `Color`, mirroring `Color.Value`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorValue {
    None,
    Palette(u8),
    Rgb(Rgb),
}

/// `Style.Color`: a `packed struct(u32)` with an 8-bit tag and 24-bit data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color(u32);

impl Color {
    pub const NONE: Color = Color(0);

    pub const fn from_bits(bits: u32) -> Color {
        Color(bits)
    }

    pub const fn bits(self) -> u32 {
        self.0
    }

    pub const fn palette(idx: u8) -> Color {
        Color(1 | ((idx as u32) << 8))
    }

    pub const fn rgb(v: Rgb) -> Color {
        let data = (v.r as u32) | ((v.g as u32) << 8) | ((v.b as u32) << 16);
        Color(2 | (data << 8))
    }

    pub const fn value(self) -> ColorValue {
        match (self.0 & 0xFF) as u8 {
            1 => ColorValue::Palette((self.0 >> 8) as u8),
            2 => ColorValue::Rgb(Rgb {
                r: (self.0 >> 8) as u8,
                g: (self.0 >> 16) as u8,
                b: (self.0 >> 24) as u8,
            }),
            _ => ColorValue::None,
        }
    }
}

/// Minimal mirror of `sgr.Attribute`, covering the variants used by
/// `Style.withAttribute` (upstream `style.zig:139`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Attribute {
    Unknown,
    Unset,
    Bold,
    Faint,
    ResetBold,
    Italic,
    ResetItalic,
    Underline(Underline),
    Overline,
    ResetOverline,
    Blink,
    ResetBlink,
    Inverse,
    ResetInverse,
    Invisible,
    ResetInvisible,
    Strikethrough,
    ResetStrikethrough,
    DirectColorFg(Rgb),
    Fg8(u8),
    Fg8Bright(u8),
    Fg256(u8),
    ResetFg,
    DirectColorBg(Rgb),
    Bg8(u8),
    Bg8Bright(u8),
    Bg256(u8),
    ResetBg,
    UnderlineColor(Rgb),
    UnderlineColor256(u8),
    ResetUnderlineColor,
}

/// `Style`: upstream `packed struct(u128)` kept as a `u128` newtype with the
/// exact field offsets (D11). All unused bits stay zero so `eql`/`hash` agree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Style(u128);

impl Style {
    pub const fn empty() -> Style {
        Style(0)
    }

    pub const fn from_bits(bits: u128) -> Style {
        Style(bits)
    }

    pub const fn bits(self) -> u128 {
        self.0
    }

    pub const fn is_default(self) -> bool {
        self.0 == 0
    }

    pub const fn eql(self, other: Style) -> bool {
        self.0 == other.0
    }

    pub const fn fg(self) -> Color {
        Color::from_bits(self.0 as u32)
    }

    pub const fn bg(self) -> Color {
        Color::from_bits((self.0 >> 32) as u32)
    }

    pub const fn underline_color(self) -> Color {
        Color::from_bits((self.0 >> 64) as u32)
    }

    pub const fn flags(self) -> Flags {
        Flags::from_bits((self.0 >> 96) as u16)
    }

    pub const fn with_fg(mut self, c: Color) -> Style {
        self.0 = (self.0 & !0xFFFF_FFFFu128) | (c.bits() as u128);
        self
    }

    pub const fn with_bg(mut self, c: Color) -> Style {
        self.0 = (self.0 & !(0xFFFF_FFFFu128 << 32)) | ((c.bits() as u128) << 32);
        self
    }

    pub const fn with_underline_color(mut self, c: Color) -> Style {
        self.0 = (self.0 & !(0xFFFF_FFFFu128 << 64)) | ((c.bits() as u128) << 64);
        self
    }

    pub const fn with_flags(mut self, f: Flags) -> Style {
        self.0 = (self.0 & !(0xFFFFu128 << 96)) | ((f.bits() as u128) << 96);
        self
    }

    pub const fn with_padding(mut self, p: u16) -> Style {
        self.0 = (self.0 & !(0xFFFFu128 << 112)) | ((p as u128) << 112);
        self
    }

    /// Port of `std.hash.int` for u64 (Zig 0.17 `std/hash.zig:91-98`), fed the
    /// same wide split and fibonacci multiplier as upstream `Style.hash`.
    pub fn hash(&self) -> u64 {
        const FIBONACCI_MULTIPLIER: u64 = 0x9e3779b97f4a7c15;
        let wide = self.0;
        let input = (wide as u64) ^ ((wide >> 64) as u64).wrapping_mul(FIBONACCI_MULTIPLIER);
        let c: u64 = 0xbea225f9eb34556d;
        let mut x = input;
        x = (x ^ (x >> 32)).wrapping_mul(c);
        x = (x ^ (x >> 29)).wrapping_mul(c);
        x = (x ^ (x >> 32)).wrapping_mul(c);
        x ^ (x >> 29)
    }

    /// Upstream `Style.withAttribute`: apply one SGR attribute, ignoring
    /// unknown attributes.
    pub const fn with_attribute(self, attr: Attribute) -> Style {
        match attr {
            Attribute::Unknown => self,
            Attribute::Unset => Style::empty(),
            Attribute::Bold => {
                let mut f = self.flags();
                f.bold = true;
                self.with_flags(f)
            }
            Attribute::Faint => {
                let mut f = self.flags();
                f.faint = true;
                self.with_flags(f)
            }
            Attribute::ResetBold => {
                let mut f = self.flags();
                f.bold = false;
                f.faint = false;
                self.with_flags(f)
            }
            Attribute::Italic => {
                let mut f = self.flags();
                f.italic = true;
                self.with_flags(f)
            }
            Attribute::ResetItalic => {
                let mut f = self.flags();
                f.italic = false;
                self.with_flags(f)
            }
            Attribute::Underline(v) => {
                let mut f = self.flags();
                f.underline = v;
                self.with_flags(f)
            }
            Attribute::Overline => {
                let mut f = self.flags();
                f.overline = true;
                self.with_flags(f)
            }
            Attribute::ResetOverline => {
                let mut f = self.flags();
                f.overline = false;
                self.with_flags(f)
            }
            Attribute::Blink => {
                let mut f = self.flags();
                f.blink = true;
                self.with_flags(f)
            }
            Attribute::ResetBlink => {
                let mut f = self.flags();
                f.blink = false;
                self.with_flags(f)
            }
            Attribute::Inverse => {
                let mut f = self.flags();
                f.inverse = true;
                self.with_flags(f)
            }
            Attribute::ResetInverse => {
                let mut f = self.flags();
                f.inverse = false;
                self.with_flags(f)
            }
            Attribute::Invisible => {
                let mut f = self.flags();
                f.invisible = true;
                self.with_flags(f)
            }
            Attribute::ResetInvisible => {
                let mut f = self.flags();
                f.invisible = false;
                self.with_flags(f)
            }
            Attribute::Strikethrough => {
                let mut f = self.flags();
                f.strikethrough = true;
                self.with_flags(f)
            }
            Attribute::ResetStrikethrough => {
                let mut f = self.flags();
                f.strikethrough = false;
                self.with_flags(f)
            }
            Attribute::DirectColorFg(rgb) => self.with_fg(Color::rgb(rgb)),
            Attribute::Fg8(n) | Attribute::Fg8Bright(n) | Attribute::Fg256(n) => {
                self.with_fg(Color::palette(n))
            }
            Attribute::ResetFg => self.with_fg(Color::NONE),
            Attribute::DirectColorBg(rgb) => self.with_bg(Color::rgb(rgb)),
            Attribute::Bg8(n) | Attribute::Bg8Bright(n) | Attribute::Bg256(n) => {
                self.with_bg(Color::palette(n))
            }
            Attribute::ResetBg => self.with_bg(Color::NONE),
            Attribute::UnderlineColor(rgb) => self.with_underline_color(Color::rgb(rgb)),
            Attribute::UnderlineColor256(n) => self.with_underline_color(Color::palette(n)),
            Attribute::ResetUnderlineColor => self.with_underline_color(Color::NONE),
        }
    }

    /// Upstream `Style.formatterVt()`: always resets, then one SGR per
    /// attribute. `Some(palette)` mirrors `VTFormatter.palette`.
    pub fn formatter_vt(&self, palette: Option<&Palette>) -> String {
        let mut out = String::from("\x1b[0m");
        let f = self.flags();
        if f.bold {
            out.push_str("\x1b[1m");
        }
        if f.faint {
            out.push_str("\x1b[2m");
        }
        if f.italic {
            out.push_str("\x1b[3m");
        }
        if f.blink {
            out.push_str("\x1b[5m");
        }
        if f.inverse {
            out.push_str("\x1b[7m");
        }
        if f.invisible {
            out.push_str("\x1b[8m");
        }
        if f.strikethrough {
            out.push_str("\x1b[9m");
        }
        if f.overline {
            out.push_str("\x1b[53m");
        }
        match f.underline {
            Underline::None => {}
            Underline::Single => out.push_str("\x1b[4m"),
            Underline::Double => out.push_str("\x1b[4:2m"),
            Underline::Curly => out.push_str("\x1b[4:3m"),
            Underline::Dotted => out.push_str("\x1b[4:4m"),
            Underline::Dashed => out.push_str("\x1b[4:5m"),
        }
        append_color(&mut out, 38, self.fg(), palette);
        append_color(&mut out, 48, self.bg(), palette);
        append_color(&mut out, 58, self.underline_color(), palette);
        out
    }

    /// Upstream `Style.formatterHtml()`: inline CSS properties. `Some(palette)`
    /// mirrors `HtmlFormatter.palette`.
    pub fn formatter_html(&self, palette: Option<&Palette>) -> String {
        let mut out = String::new();
        format_color(&mut out, "color", self.fg(), palette);
        format_color(&mut out, "background-color", self.bg(), palette);
        format_color(&mut out, "text-decoration-color", self.underline_color(), palette);

        let f = self.flags();
        let has_line = f.underline != Underline::None || f.strikethrough || f.overline || f.blink;
        if has_line {
            out.push_str("text-decoration-line:");
            if f.underline != Underline::None {
                out.push_str(" underline");
            }
            if f.strikethrough {
                out.push_str(" line-through");
            }
            if f.overline {
                out.push_str(" overline");
            }
            if f.blink {
                out.push_str(" blink");
            }
            out.push(';');
        }
        match f.underline {
            Underline::None => {}
            Underline::Single => out.push_str("text-decoration-style: solid;"),
            Underline::Double => out.push_str("text-decoration-style: double;"),
            Underline::Curly => out.push_str("text-decoration-style: wavy;"),
            Underline::Dotted => out.push_str("text-decoration-style: dotted;"),
            Underline::Dashed => out.push_str("text-decoration-style: dashed;"),
        }
        if f.bold {
            out.push_str("font-weight: bold;");
        }
        if f.italic {
            out.push_str("font-style: italic;");
        }
        if f.faint {
            out.push_str("opacity: 0.5;");
        }
        if f.invisible {
            out.push_str("visibility: hidden;");
        }
        if f.inverse {
            out.push_str("filter: invert(100%);");
        }
        out
    }
}

fn append_color(out: &mut String, prefix: u8, c: Color, palette: Option<&Palette>) {
    match c.value() {
        ColorValue::None => {}
        ColorValue::Palette(idx) => match palette {
            Some(p) => append_color_rgb(out, prefix, p[idx as usize]),
            None => out.push_str(&format!("\x1b[{};5;{}m", prefix, idx)),
        },
        ColorValue::Rgb(rgb) => append_color_rgb(out, prefix, rgb),
    }
}

fn append_color_rgb(out: &mut String, prefix: u8, rgb: Rgb) {
    out.push_str(&format!("\x1b[{};2;{};{};{}m", prefix, rgb.r, rgb.g, rgb.b));
}

fn format_rgb(rgb: Rgb) -> String {
    format!(": rgb({}, {}, {});", rgb.r, rgb.g, rgb.b)
}

fn format_color(out: &mut String, property: &str, c: Color, palette: Option<&Palette>) {
    match c.value() {
        ColorValue::None => {}
        ColorValue::Palette(idx) => {
            out.push_str(property);
            match palette {
                Some(p) => out.push_str(&format_rgb(p[idx as usize])),
                None => out.push_str(&format!(": var(--vt-palette-{});", idx)),
            }
        }
        ColorValue::Rgb(rgb) => {
            out.push_str(property);
            out.push_str(&format_rgb(rgb));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen::color::DEFAULT as DEFAULT_PALETTE;

    fn flags(f: Flags) -> Style {
        Style::empty().with_flags(f)
    }

    fn vt(s: Style) -> String {
        s.formatter_vt(None)
    }

    fn vt_palette(s: Style) -> String {
        s.formatter_vt(Some(&DEFAULT_PALETTE))
    }

    fn html(s: Style) -> String {
        s.formatter_html(None)
    }

    fn html_palette(s: Style) -> String {
        s.formatter_html(Some(&DEFAULT_PALETTE))
    }

    #[test]
    fn Style_Color_constructors_leave_unused_bits_zero() {
        assert_eq!(0, Color::NONE.bits());
        assert_eq!(0x0000_2A01, Color::palette(42).bits());
        assert_eq!(
            0x0302_0102,
            Color::rgb(Rgb { r: 1, g: 2, b: 3 }).bits()
        );
    }

    #[test]
    fn Style_hash_distinguishes_the_same_value_in_different_fields() {
        let styles = [
            Style::empty(),
            Style::empty().with_fg(Color::palette(1)),
            Style::empty().with_bg(Color::palette(1)),
            Style::empty().with_underline_color(Color::palette(1)),
            Style::empty().with_fg(Color::rgb(Rgb { r: 1, g: 2, b: 3 })),
            Style::empty().with_underline_color(Color::rgb(Rgb { r: 1, g: 2, b: 3 })),
            flags(Flags { bold: true, ..Flags::empty() }),
            flags(Flags { underline: Underline::Single, ..Flags::empty() }),
            Style::empty()
                .with_fg(Color::palette(1))
                .with_underline_color(Color::palette(1)),
            Style::empty()
                .with_bg(Color::palette(0))
                .with_flags(Flags { bold: true, ..Flags::empty() }),
        ];
        for (i, a) in styles.iter().enumerate() {
            assert_eq!(a.hash(), a.hash());
            assert!(a.eql(*a));
            for b in &styles[i + 1..] {
                assert!(!a.eql(*b));
                assert_ne!(a.hash(), b.hash());
            }
        }
    }

    #[test]
    fn Style_withAttribute_reset_bold_clears_bold_and_faint_only() {
        let s = flags(Flags { bold: true, faint: true, italic: true, ..Flags::empty() });
        let expected = flags(Flags { italic: true, ..Flags::empty() });
        assert_eq!(expected.bits(), s.with_attribute(Attribute::ResetBold).bits());
    }

    // ---- VT formatting (27 upstream blocks) ----

    #[test]
    fn Style_VT_formatting_empty() {
        assert_eq!("\x1b[0m", vt(Style::empty()));
    }
    #[test]
    fn Style_VT_formatting_bold() {
        assert_eq!("\x1b[0m\x1b[1m", vt(flags(Flags { bold: true, ..Flags::empty() })));
    }
    #[test]
    fn Style_VT_formatting_faint() {
        assert_eq!("\x1b[0m\x1b[2m", vt(flags(Flags { faint: true, ..Flags::empty() })));
    }
    #[test]
    fn Style_VT_formatting_italic() {
        assert_eq!("\x1b[0m\x1b[3m", vt(flags(Flags { italic: true, ..Flags::empty() })));
    }
    #[test]
    fn Style_VT_formatting_blink() {
        assert_eq!("\x1b[0m\x1b[5m", vt(flags(Flags { blink: true, ..Flags::empty() })));
    }
    #[test]
    fn Style_VT_formatting_inverse() {
        assert_eq!("\x1b[0m\x1b[7m", vt(flags(Flags { inverse: true, ..Flags::empty() })));
    }
    #[test]
    fn Style_VT_formatting_invisible() {
        assert_eq!("\x1b[0m\x1b[8m", vt(flags(Flags { invisible: true, ..Flags::empty() })));
    }
    #[test]
    fn Style_VT_formatting_strikethrough() {
        assert_eq!("\x1b[0m\x1b[9m", vt(flags(Flags { strikethrough: true, ..Flags::empty() })));
    }
    #[test]
    fn Style_VT_formatting_overline() {
        assert_eq!("\x1b[0m\x1b[53m", vt(flags(Flags { overline: true, ..Flags::empty() })));
    }
    #[test]
    fn Style_VT_formatting_underline_single() {
        assert_eq!(
            "\x1b[0m\x1b[4m",
            vt(flags(Flags { underline: Underline::Single, ..Flags::empty() }))
        );
    }
    #[test]
    fn Style_VT_formatting_underline_double() {
        assert_eq!(
            "\x1b[0m\x1b[4:2m",
            vt(flags(Flags { underline: Underline::Double, ..Flags::empty() }))
        );
    }
    #[test]
    fn Style_VT_formatting_underline_curly() {
        assert_eq!(
            "\x1b[0m\x1b[4:3m",
            vt(flags(Flags { underline: Underline::Curly, ..Flags::empty() }))
        );
    }
    #[test]
    fn Style_VT_formatting_underline_dotted() {
        assert_eq!(
            "\x1b[0m\x1b[4:4m",
            vt(flags(Flags { underline: Underline::Dotted, ..Flags::empty() }))
        );
    }
    #[test]
    fn Style_VT_formatting_underline_dashed() {
        assert_eq!(
            "\x1b[0m\x1b[4:5m",
            vt(flags(Flags { underline: Underline::Dashed, ..Flags::empty() }))
        );
    }
    #[test]
    fn Style_VT_formatting_fg_palette() {
        assert_eq!(
            "\x1b[0m\x1b[38;5;42m",
            vt(Style::empty().with_fg(Color::palette(42)))
        );
    }
    #[test]
    fn Style_VT_formatting_fg_rgb() {
        assert_eq!(
            "\x1b[0m\x1b[38;2;255;128;64m",
            vt(Style::empty().with_fg(Color::rgb(Rgb { r: 255, g: 128, b: 64 })))
        );
    }
    #[test]
    fn Style_VT_formatting_bg_palette() {
        assert_eq!(
            "\x1b[0m\x1b[48;5;7m",
            vt(Style::empty().with_bg(Color::palette(7)))
        );
    }
    #[test]
    fn Style_VT_formatting_bg_rgb() {
        assert_eq!(
            "\x1b[0m\x1b[48;2;32;64;96m",
            vt(Style::empty().with_bg(Color::rgb(Rgb { r: 32, g: 64, b: 96 })))
        );
    }
    #[test]
    fn Style_VT_formatting_underline_color_palette() {
        assert_eq!(
            "\x1b[0m\x1b[58;5;15m",
            vt(Style::empty().with_underline_color(Color::palette(15)))
        );
    }
    #[test]
    fn Style_VT_formatting_underline_color_rgb() {
        assert_eq!(
            "\x1b[0m\x1b[58;2;200;100;50m",
            vt(Style::empty().with_underline_color(Color::rgb(Rgb { r: 200, g: 100, b: 50 })))
        );
    }
    #[test]
    fn Style_VT_formatting_multiple_flags() {
        let s = flags(Flags {
            bold: true,
            italic: true,
            underline: Underline::Single,
            ..Flags::empty()
        });
        assert_eq!("\x1b[0m\x1b[1m\x1b[3m\x1b[4m", vt(s));
    }
    #[test]
    fn Style_VT_formatting_all_flags() {
        let s = flags(Flags {
            bold: true,
            faint: true,
            italic: true,
            blink: true,
            inverse: true,
            invisible: true,
            strikethrough: true,
            overline: true,
            underline: Underline::Curly,
            ..Flags::empty()
        });
        assert_eq!(
            "\x1b[0m\x1b[1m\x1b[2m\x1b[3m\x1b[5m\x1b[7m\x1b[8m\x1b[9m\x1b[53m\x1b[4:3m",
            vt(s)
        );
    }
    #[test]
    fn Style_VT_formatting_combined_colors_and_flags() {
        let s = Style::empty()
            .with_fg(Color::rgb(Rgb { r: 255, g: 0, b: 0 }))
            .with_bg(Color::palette(8))
            .with_underline_color(Color::rgb(Rgb { r: 0, g: 255, b: 0 }))
            .with_flags(Flags {
                bold: true,
                italic: true,
                underline: Underline::Double,
                ..Flags::empty()
            });
        assert_eq!(
            "\x1b[0m\x1b[1m\x1b[3m\x1b[4:2m\x1b[38;2;255;0;0m\x1b[48;5;8m\x1b[58;2;0;255;0m",
            vt(s)
        );
    }
    #[test]
    fn Style_VT_formatting_all_colors_rgb() {
        let s = Style::empty()
            .with_fg(Color::rgb(Rgb { r: 10, g: 20, b: 30 }))
            .with_bg(Color::rgb(Rgb { r: 40, g: 50, b: 60 }))
            .with_underline_color(Color::rgb(Rgb { r: 70, g: 80, b: 90 }));
        assert_eq!(
            "\x1b[0m\x1b[38;2;10;20;30m\x1b[48;2;40;50;60m\x1b[58;2;70;80;90m",
            vt(s)
        );
    }
    #[test]
    fn Style_VT_formatting_all_colors_palette() {
        let s = Style::empty()
            .with_fg(Color::palette(1))
            .with_bg(Color::palette(2))
            .with_underline_color(Color::palette(3));
        assert_eq!("\x1b[0m\x1b[38;5;1m\x1b[48;5;2m\x1b[58;5;3m", vt(s));
    }
    #[test]
    fn Style_VT_formatting_palette_with_palette_set_emits_rgb() {
        let s = Style::empty().with_fg(Color::palette(1));
        assert_eq!("\x1b[0m\x1b[38;2;204;102;102m", vt_palette(s));
    }
    #[test]
    fn Style_VT_formatting_all_palette_colors_with_palette_set() {
        let s = Style::empty()
            .with_fg(Color::palette(1))
            .with_bg(Color::palette(2))
            .with_underline_color(Color::palette(3));
        assert_eq!(
            "\x1b[0m\x1b[38;2;204;102;102m\x1b[48;2;181;189;104m\x1b[58;2;240;198;116m",
            vt_palette(s)
        );
    }

    // ---- HTML formatting (8 upstream blocks) ----

    #[test]
    fn Style_HTML_formatting_basic_bold() {
        assert_eq!(
            "font-weight: bold;",
            html(flags(Flags { bold: true, ..Flags::empty() }))
        );
    }
    #[test]
    fn Style_HTML_formatting_fg_color_rgb() {
        let s = Style::empty().with_fg(Color::rgb(Rgb { r: 255, g: 128, b: 64 }));
        assert_eq!("color: rgb(255, 128, 64);", html(s));
    }
    #[test]
    fn Style_HTML_formatting_bg_color_palette() {
        let s = Style::empty().with_bg(Color::palette(7));
        assert_eq!("background-color: var(--vt-palette-7);", html(s));
    }
    #[test]
    fn Style_HTML_formatting_combined_colors_and_flags() {
        let s = Style::empty()
            .with_fg(Color::rgb(Rgb { r: 255, g: 0, b: 0 }))
            .with_bg(Color::rgb(Rgb { r: 0, g: 0, b: 255 }))
            .with_flags(Flags { bold: true, italic: true, ..Flags::empty() });
        let result = html(s);
        assert!(result.contains("color: rgb(255, 0, 0);"));
        assert!(result.contains("background-color: rgb(0, 0, 255);"));
        assert!(result.contains("font-weight: bold;"));
        assert!(result.contains("font-style: italic;"));
    }
    #[test]
    fn Style_HTML_formatting_single_decoration_line() {
        let s = flags(Flags { underline: Underline::Single, ..Flags::empty() });
        let result = html(s);
        assert!(result.contains("text-decoration-line: underline;"));
        assert!(result.contains("text-decoration-style: solid;"));
    }
    #[test]
    fn Style_HTML_formatting_multiple_decoration_lines() {
        let s = flags(Flags {
            underline: Underline::Curly,
            strikethrough: true,
            overline: true,
            ..Flags::empty()
        });
        let result = html(s);
        assert!(result.contains("text-decoration-line: underline line-through overline;"));
        assert!(result.contains("text-decoration-style: wavy;"));
    }
    #[test]
    fn Style_HTML_formatting_palette_with_palette_set_emits_rgb() {
        let s = Style::empty().with_bg(Color::palette(7));
        assert_eq!("background-color: rgb(197, 200, 198);", html_palette(s));
    }
    #[test]
    fn Style_HTML_formatting_all_palette_colors_with_palette_set() {
        let s = Style::empty()
            .with_fg(Color::palette(1))
            .with_bg(Color::palette(2))
            .with_underline_color(Color::palette(3));
        assert_eq!(
            "color: rgb(204, 102, 102);background-color: rgb(181, 189, 104);text-decoration-color: rgb(240, 198, 116);",
            html_palette(s)
        );
    }
}
