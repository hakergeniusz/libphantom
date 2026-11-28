// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/Terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/style.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! `Terminal.printAttributes` (Terminal.zig:4793-4882), the SGR payload of a
//! DECRQSS/DECRPSS response.
//!
//! T-0184 (DECRQSS lifetime decision): the returned slice is tied to the
//! caller-owned `buf` with an explicit lifetime, not to `&mut self`. Upstream
//! reads the active cursor pen; this seam has no pen field, so the pending
//! style interned by `Screen::setAttribute(s)` at the cursor cell is used as
//! the faithful stand-in (documented in T-0173).

use super::{Error, Terminal};
use crate::screen::style::{Color, ColorValue, Flags, Underline};

/// Upstream `Terminal.printAttributes` (Terminal.zig:4793).
pub(super) fn print_attributes<'a>(
    terminal: &Terminal,
    buf: &'a mut [u8],
) -> Result<&'a [u8], Error> {
    let mut end = 0usize;
    put(buf, &mut end, b'0')?;

    let style = terminal
        .screens
        .activeScreen()
        .and_then(|s| s.pages.pages.last())
        .and_then(|p| {
            let x = s_cursor_x(terminal) as usize;
            let y = s_cursor_y(terminal) as usize;
            // A `Terminal` that has only seen SGR (no print yet) has no cell
            // backing on this seam. The most recently interned style is the
            // faithful stand-in for upstream's cursor pen in that case.
            if let Some(cell) = p.cells.get(y * p.size.cols as usize + x) {
                p.styles
                    .items
                    .get(cell.styleId() as usize)
                    .map(|s| crate::screen::style::Style::from_bits(s.0))
            } else {
                p.styles
                    .items
                    .last()
                    .map(|s| crate::screen::style::Style::from_bits(s.0))
            }
        })
        .unwrap_or(crate::screen::style::Style::empty());
    let flags: Flags = style.flags();

    let mut attrs: [u8; 9] = [0; 9];
    let mut i = 0;
    if flags.bold {
        attrs[i] = 1;
        i += 1;
    }
    if flags.faint {
        attrs[i] = 2;
        i += 1;
    }
    if flags.italic {
        attrs[i] = 3;
        i += 1;
    }
    if flags.underline != Underline::None {
        attrs[i] = 4;
        i += 1;
    }
    if flags.overline {
        attrs[i] = 53;
        i += 1;
    }
    if flags.blink {
        attrs[i] = 5;
        i += 1;
    }
    if flags.inverse {
        attrs[i] = 7;
        i += 1;
    }
    if flags.invisible {
        attrs[i] = 8;
        i += 1;
    }
    if flags.strikethrough {
        attrs[i] = 9;
        i += 1;
    }

    for &attr in &attrs[..i] {
        if attr == 4 && flags.underline != Underline::Single {
            put_str(buf, &mut end, b";4:")?;
            put_num(buf, &mut end, underline_backing(flags.underline) as u32)?;
        } else {
            put(buf, &mut end, b';')?;
            put_num(buf, &mut end, attr as u32)?;
        }
    }

    put_color(buf, &mut end, style.fg(), false)?;
    put_color(buf, &mut end, style.bg(), true)?;
    Ok(&buf[..end])
}

/// Upstream `@backingInt(Flags.underline)` (style.zig:29-49).
fn underline_backing(u: Underline) -> u16 {
    match u {
        Underline::None => 0,
        Underline::Single => 1,
        Underline::Double => 2,
        Underline::Curly => 3,
        Underline::Dotted => 4,
        Underline::Dashed => 5,
    }
}

fn s_cursor_x(t: &Terminal) -> crate::page::CellCountInt {
    t.screens.activeScreen().map_or(0, |s| s.cursor.x)
}

fn s_cursor_y(t: &Terminal) -> u32 {
    t.screens.activeScreen().map_or(0, |s| s.cursor.y)
}

fn put_color(buf: &mut [u8], end: &mut usize, color: Color, background: bool) -> Result<(), Error> {
    match color.value() {
        ColorValue::None => Ok(()),
        ColorValue::Palette(idx) => {
            if idx >= 16 {
                put_str(buf, end, if background { b";48:5:" } else { b";38:5:" })?;
                put_num(buf, end, idx as u32)
            } else if idx >= 8 {
                put(buf, end, b';')?;
                put(buf, end, if background { b'1' } else { b'9' })?;
                put_num(buf, end, (idx - 8) as u32)
            } else {
                put(buf, end, b';')?;
                put(buf, end, if background { b'4' } else { b'3' })?;
                put_num(buf, end, idx as u32)
            }
        }
        ColorValue::Rgb(rgb) => {
            put_str(buf, end, if background { b";48:2::" } else { b";38:2::" })?;
            put_num(buf, end, rgb.r as u32)?;
            put(buf, end, b':')?;
            put_num(buf, end, rgb.g as u32)?;
            put(buf, end, b':')?;
            put_num(buf, end, rgb.b as u32)
        }
    }
}

fn put(buf: &mut [u8], end: &mut usize, byte: u8) -> Result<(), Error> {
    if *end >= buf.len() {
        return Err(Error::OutOfMemory);
    }
    buf[*end] = byte;
    *end += 1;
    Ok(())
}

fn put_str(buf: &mut [u8], end: &mut usize, bytes: &[u8]) -> Result<(), Error> {
    for &b in bytes {
        put(buf, end, b)?;
    }
    Ok(())
}

fn put_num(buf: &mut [u8], end: &mut usize, mut n: u32) -> Result<(), Error> {
    let mut digits = [0u8; 10];
    let mut len = 0;
    loop {
        digits[len] = b'0' + (n % 10) as u8;
        len += 1;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    while len > 0 {
        len -= 1;
        put(buf, end, digits[len])?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stream::{Attribute, Underline as SgrUnderline};

    // upstream test: "Terminal: printAttributes" (Terminal.zig:17104)
    #[test]
    fn Terminal_printAttributes() {
        let mut t = Terminal::init(crate::terminal::Options {
            rows: 5,
            cols: 5,
            ..crate::terminal::Options::default()
        })
        .unwrap();
        let mut storage = [0u8; 64];

        t.setAttribute(Attribute::DirectColorFg(crate::stream::sgr::Rgb {
            r: 1,
            g: 2,
            b: 3,
        }))
        .unwrap();
        let buf = print_attributes(&t, &mut storage).unwrap();
        assert_eq!(std::str::from_utf8(buf).unwrap(), "0;38:2::1:2:3");
        t.setAttribute(Attribute::Unset).unwrap();

        t.setAttribute(Attribute::Bold).unwrap();
        t.setAttribute(Attribute::DirectColorBg(crate::stream::sgr::Rgb {
            r: 1,
            g: 2,
            b: 3,
        }))
        .unwrap();
        let buf = print_attributes(&t, &mut storage).unwrap();
        assert_eq!(std::str::from_utf8(buf).unwrap(), "0;1;48:2::1:2:3");
        t.setAttribute(Attribute::Unset).unwrap();

        for attr in [
            Attribute::Bold,
            Attribute::Faint,
            Attribute::Italic,
            Attribute::Underline(SgrUnderline::Single),
            Attribute::Blink,
            Attribute::Inverse,
            Attribute::Invisible,
            Attribute::Strikethrough,
            Attribute::Overline,
            Attribute::DirectColorFg(crate::stream::sgr::Rgb {
                r: 100,
                g: 200,
                b: 255,
            }),
            Attribute::DirectColorBg(crate::stream::sgr::Rgb {
                r: 101,
                g: 102,
                b: 103,
            }),
        ] {
            t.setAttribute(attr).unwrap();
        }
        let buf = print_attributes(&t, &mut storage).unwrap();
        assert_eq!(
            std::str::from_utf8(buf).unwrap(),
            "0;1;2;3;4;53;5;7;8;9;38:2::100:200:255;48:2::101:102:103"
        );
        t.setAttribute(Attribute::Unset).unwrap();

        let cases = [
            (SgrUnderline::Single, "0;4"),
            (SgrUnderline::Double, "0;4:2"),
            (SgrUnderline::Curly, "0;4:3"),
            (SgrUnderline::Dotted, "0;4:4"),
            (SgrUnderline::Dashed, "0;4:5"),
        ];
        for (underline, expected) in cases {
            t.setAttribute(Attribute::Underline(underline)).unwrap();
            let buf = print_attributes(&t, &mut storage).unwrap();
            assert_eq!(std::str::from_utf8(buf).unwrap(), expected);
        }

        t.setAttribute(Attribute::Unset).unwrap();
        let buf = print_attributes(&t, &mut storage).unwrap();
        assert_eq!(std::str::from_utf8(buf).unwrap(), "0");
    }
}
