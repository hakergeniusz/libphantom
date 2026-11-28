// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/c/color.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Mirrors upstream `src/terminal/c/color.zig` (the `ghostty_color_*` C ABI
//! shims over the already-ported `screen::color` algorithms). T-0102 and
//! T-146 waived all 23 upstream test blocks in this file solely because the
//! `c` module was not owned by those cards; this card owns it and ports them
//! 1:1. No screen/page/terminal/stream seam is changed: every function here
//! delegates to an existing `screen::color` / `screen::x11_color` body, with
//! `Option<&..>` standing in for upstream's nullable C pointers (D11 section 1)
//! and `Result` for `ghostty_color_result_t`.

use std::ffi::c_char;

use crate::c::Result;
use crate::screen::color::{self, PaletteC, PaletteMask, Rgb, RgbC};
use crate::screen::x11_color;

/// C: `GhosttyColorRgb`. Upstream uses `color.RGB.C`; the Rust seam already
/// defines the identical `#[repr(C)]` three-byte struct as `RgbC`.
pub type GhosttyColorRgb = RgbC;

/// C: `GhosttyColorPaletteMask` (`bits: [4]u64`). The core keeps its mask
/// field private, so the C-facing struct converts through `set`/`is_set`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct GhosttyColorPaletteMask {
    pub bits: [u64; 4],
}

impl GhosttyColorPaletteMask {
    /// Upstream `PaletteMask.toZig`.
    pub fn to_zig(self) -> PaletteMask {
        let mut result = PaletteMask::empty();
        for i in 0..256 {
            if self.bits[i >> 6] & (1u64 << (i & 63)) != 0 {
                result.set(i);
            }
        }
        result
    }

    /// Upstream test helper `setMaskBit`.
    pub fn set_bit(&mut self, idx: usize) {
        self.bits[idx >> 6] |= 1u64 << (idx & 63);
    }
}

/// C: `GhosttyColorX11Entry`. `name` is NUL-terminated; a null `name` marks
/// the end of the table.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct GhosttyColorX11Entry {
    pub name: *const c_char,
    pub color: RgbC,
}

fn color_enabled() -> bool {
    crate::terminal::build_options::Options::default().features.color
}

/// Upstream `rgb_get`: the `color` feature being off yields all-zero output.
pub fn rgb_get(
    c: Option<&GhosttyColorRgb>,
    r: Option<&mut u8>,
    g: Option<&mut u8>,
    b: Option<&mut u8>,
) {
    let zero = RgbC { r: 0, g: 0, b: 0 };
    let c = if color_enabled() {
        match c {
            Some(c) => c,
            None => return,
        }
    } else {
        &zero
    };
    if let Some(out) = r {
        *out = c.r;
    }
    if let Some(out) = g {
        *out = c.g;
    }
    if let Some(out) = b {
        *out = c.b;
    }
}

/// Upstream `parse_x11`: trim spaces/tabs, case-insensitive X11 name lookup.
pub fn parse_x11(name: Option<&[u8]>, out: Option<&mut RgbC>) -> Result {
    if !color_enabled() {
        return Result::unsupported;
    }
    let out = match out {
        Some(out) => out,
        None => return Result::invalid_value,
    };
    let name = match name {
        Some(name) => name,
        None => return Result::invalid_value,
    };
    let name = match std::str::from_utf8(name) {
        Ok(name) => name,
        Err(_) => return Result::invalid_value,
    };
    let trimmed = name.trim_matches(|c| c == ' ' || c == '\t');
    match x11_color::get(trimmed) {
        Some(rgb) => {
            *out = rgb.cval();
            Result::success
        }
        None => Result::invalid_value,
    }
}

/// Upstream `parse`: the general `RGB.parse` encoder (hex, named, `rgb:`).
pub fn parse(value: Option<&[u8]>, out: Option<&mut RgbC>) -> Result {
    if !color_enabled() {
        return Result::unsupported;
    }
    let out = match out {
        Some(out) => out,
        None => return Result::invalid_value,
    };
    let value = match value {
        Some(value) => value,
        None => return Result::invalid_value,
    };
    let value = match std::str::from_utf8(value) {
        Ok(value) => value,
        Err(_) => return Result::invalid_value,
    };
    match Rgb::parse(value) {
        Ok(rgb) => {
            *out = rgb.cval();
            Result::success
        }
        Err(_) => Result::invalid_value,
    }
}

/// Upstream `palette_default`.
pub fn palette_default(out: Option<&mut PaletteC>) {
    let out = match out {
        Some(out) => out,
        None => return,
    };
    if !color_enabled() {
        *out = [RgbC { r: 0, g: 0, b: 0 }; 256];
        return;
    }
    *out = color::palette_cval(&color::DEFAULT);
}

/// Upstream `palette_generate`. The output may alias the base input.
pub fn palette_generate(
    base: Option<&PaletteC>,
    skip: Option<&GhosttyColorPaletteMask>,
    bg: Option<&RgbC>,
    fg: Option<&RgbC>,
    harmonious: bool,
    out: Option<&mut PaletteC>,
) {
    let out = match out {
        Some(out) => out,
        None => return,
    };
    if !color_enabled() {
        *out = [RgbC { r: 0, g: 0, b: 0 }; 256];
        return;
    }
    let bg = match bg {
        Some(bg) => *bg,
        None => return,
    };
    let fg = match fg {
        Some(fg) => *fg,
        None => return,
    };
    let base_palette = match base {
        Some(base) => color::palette_zval(base),
        None => color::DEFAULT,
    };
    let skip_mask = match skip {
        Some(skip) => skip.to_zig(),
        None => PaletteMask::empty(),
    };
    let generated = color::generate_256_color(
        base_palette,
        skip_mask,
        Rgb::from_c(bg),
        Rgb::from_c(fg),
        harmonious,
    );
    *out = color::palette_cval(&generated);
}

/// Upstream `x11_names`: a comptime-built static table, terminated by a
/// null-name entry. `OnceLock` gives the two calls the same static pointer,
/// matching the upstream `x11_names static` test.
pub fn x11_names() -> &'static [GhosttyColorX11Entry] {
    // The name pointers refer to `&'static [u8]` tables embedded in the
    // binary, so the table is logically Sync even though a raw pointer is
    // not. `X11Table` is private and only ever exposes `&GhosttyColorX11Entry`.
    struct X11Table(Vec<GhosttyColorX11Entry>);
    unsafe impl Send for X11Table {}
    unsafe impl Sync for X11Table {}
    static ENTRIES: std::sync::OnceLock<X11Table> = std::sync::OnceLock::new();
    let table = ENTRIES.get_or_init(|| {
        let mut entries: Vec<GhosttyColorX11Entry> = if color_enabled() {
            x11_color::entries()
                .iter()
                .map(|entry| GhosttyColorX11Entry {
                    name: entry.name_z.as_ptr() as *const c_char,
                    color: entry.color.cval(),
                })
                .collect()
        } else {
            Vec::new()
        };
        entries.push(GhosttyColorX11Entry {
            name: std::ptr::null(),
            color: RgbC { r: 0, g: 0, b: 0 },
        });
        X11Table(entries)
    });
    &table.0
}

/// Upstream `x11_name_count`.
pub fn x11_name_count() -> usize {
    if !color_enabled() {
        return 0;
    }
    x11_color::entries().len()
}

/// Upstream `parse_palette_entry`.
pub fn parse_palette_entry(
    value: Option<&[u8]>,
    out_index: Option<&mut u8>,
    out_rgb: Option<&mut RgbC>,
) -> Result {
    if !color_enabled() {
        return Result::unsupported;
    }
    let out_index = match out_index {
        Some(out) => out,
        None => return Result::invalid_value,
    };
    let out_rgb = match out_rgb {
        Some(out) => out,
        None => return Result::invalid_value,
    };
    let value = match value {
        Some(value) => value,
        None => return Result::invalid_value,
    };
    let value = match std::str::from_utf8(value) {
        Ok(value) => value,
        Err(_) => return Result::invalid_value,
    };
    match color::parse_palette_entry(value) {
        Ok(entry) => {
            *out_index = entry.index;
            *out_rgb = entry.color.cval();
            Result::success
        }
        Err(_) => Result::invalid_value,
    }
}

/// Upstream `luminance`.
pub fn luminance(c: Option<&RgbC>) -> f64 {
    if !color_enabled() {
        return 0.0;
    }
    match c {
        Some(c) => Rgb::from_c(*c).luminance(),
        None => 0.0,
    }
}

/// Upstream `perceived_luminance`.
pub fn perceived_luminance(c: Option<&RgbC>) -> f64 {
    if !color_enabled() {
        return 0.0;
    }
    match c {
        Some(c) => Rgb::from_c(*c).perceived_luminance(),
        None => 0.0,
    }
}

/// Upstream `contrast`.
pub fn contrast(a: Option<&RgbC>, b: Option<&RgbC>) -> f64 {
    if !color_enabled() {
        return 0.0;
    }
    let (a, b) = match (a, b) {
        (Some(a), Some(b)) => (a, b),
        _ => return 0.0,
    };
    Rgb::from_c(*a).contrast(Rgb::from_c(*b))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expect_rgb(expected: Rgb, actual: RgbC) {
        assert_eq!(expected, Rgb::from_c(actual));
    }

    fn expect_palette_c(expected: &PaletteC, actual: &PaletteC) {
        for (expected_rgb, actual_rgb) in expected.iter().zip(actual.iter()) {
            expect_rgb(Rgb::from_c(*expected_rgb), *actual_rgb);
        }
    }

    // Upstream test helper `generatePalette`.
    fn generate_palette(
        base: Option<&PaletteC>,
        skip: Option<&GhosttyColorPaletteMask>,
        bg: Rgb,
        fg: Rgb,
        harmonious: bool,
    ) -> PaletteC {
        let bg_c = bg.cval();
        let fg_c = fg.cval();
        let mut out = [RgbC { r: 0, g: 0, b: 0 }; 256];
        palette_generate(base, skip, Some(&bg_c), Some(&fg_c), harmonious, Some(&mut out));
        out
    }

    fn mask_with(indices: &[usize]) -> GhosttyColorPaletteMask {
        let mut mask = GhosttyColorPaletteMask { bits: [0, 0, 0, 0] };
        for &idx in indices {
            mask.set_bit(idx);
        }
        mask
    }

    // upstream test: "color: parse_x11 valid"
    #[test]
    fn color_parse_x11_valid() {
        let cases: [(&[u8], Rgb); 6] = [
            (b"white", Rgb { r: 255, g: 255, b: 255 }),
            (
                b"medium spring green",
                Rgb { r: 0, g: 250, b: 154 },
            ),
            (b"ForestGreen", Rgb { r: 34, g: 139, b: 34 }),
            (b"FoReStGReen", Rgb { r: 34, g: 139, b: 34 }),
            (b" Forest Green ", Rgb { r: 34, g: 139, b: 34 }),
            (b"\tblack\t", Rgb { r: 0, g: 0, b: 0 }),
        ];
        for (input, expected) in cases {
            let mut out = RgbC { r: 0, g: 0, b: 0 };
            assert_eq!(Result::success, parse_x11(Some(input), Some(&mut out)));
            expect_rgb(expected, out);
        }
    }

    // upstream test: "color: parse_x11 invalid"
    #[test]
    fn color_parse_x11_invalid() {
        let cases: [&[u8]; 4] = [b"nosuchcolor", b"", b"   ", b"#ffffff"];
        for case in cases {
            let mut out = RgbC { r: 0, g: 0, b: 0 };
            assert_eq!(Result::invalid_value, parse_x11(Some(case), Some(&mut out)));
        }
        let mut out = RgbC { r: 0, g: 0, b: 0 };
        assert_eq!(Result::invalid_value, parse_x11(None, Some(&mut out)));
    }

    // upstream test: "color: parse valid"
    #[test]
    fn color_parse_valid() {
        let cases: [(&[u8], Rgb); 8] = [
            (b"black", Rgb { r: 0, g: 0, b: 0 }),
            (b"#AABBCC", Rgb { r: 170, g: 187, b: 204 }),
            (b"0A0B0C", Rgb { r: 10, g: 11, b: 12 }),
            (b"FFF", Rgb { r: 255, g: 255, b: 255 }),
            (b"#345", Rgb { r: 51, g: 68, b: 85 }),
            (b"rgb:1/2/3", Rgb { r: 17, g: 34, b: 51 }),
            (b"  black ", Rgb { r: 0, g: 0, b: 0 }),
            (b" #AABBCC   ", Rgb { r: 170, g: 187, b: 204 }),
        ];
        for (input, expected) in cases {
            let mut out = RgbC { r: 0, g: 0, b: 0 };
            assert_eq!(Result::success, parse(Some(input), Some(&mut out)));
            expect_rgb(expected, out);
        }
    }

    // upstream test: "color: parse invalid"
    #[test]
    fn color_parse_invalid() {
        let cases: [&[u8]; 3] = [b"", b"notacolor", b"#12345"];
        for case in cases {
            let mut out = RgbC { r: 0, g: 0, b: 0 };
            assert_eq!(Result::invalid_value, parse(Some(case), Some(&mut out)));
        }
        let mut out = RgbC { r: 0, g: 0, b: 0 };
        assert_eq!(Result::invalid_value, parse(None, Some(&mut out)));
    }

    // upstream test: "color: parse_palette_entry valid"
    #[test]
    fn color_parse_palette_entry_valid() {
        let cases: [(&[u8], u8, Rgb); 6] = [
            (b"0=#AABBCC", 0, Rgb { r: 170, g: 187, b: 204 }),
            (b"0xF=#ABCDEF", 15, Rgb { r: 171, g: 205, b: 239 }),
            (b"0b1=#014589", 1, Rgb { r: 1, g: 69, b: 137 }),
            (b"0o7=#234567", 7, Rgb { r: 35, g: 69, b: 103 }),
            (b" 1= #DDEEFF    ", 1, Rgb { r: 221, g: 238, b: 255 }),
            (b"1=black", 1, Rgb { r: 0, g: 0, b: 0 }),
        ];
        for (input, index, expected) in cases {
            let mut idx = 0u8;
            let mut rgb = RgbC { r: 0, g: 0, b: 0 };
            assert_eq!(
                Result::success,
                parse_palette_entry(Some(input), Some(&mut idx), Some(&mut rgb))
            );
            assert_eq!(index, idx);
            expect_rgb(expected, rgb);
        }
    }

    // upstream test: "color: parse_palette_entry invalid"
    #[test]
    fn color_parse_palette_entry_invalid() {
        let cases: [&[u8]; 4] = [b"256=#AABBCC", b"a", b"", b"1=notacolor"];
        for case in cases {
            let mut idx = 0u8;
            let mut rgb = RgbC { r: 0, g: 0, b: 0 };
            assert_eq!(
                Result::invalid_value,
                parse_palette_entry(Some(case), Some(&mut idx), Some(&mut rgb))
            );
        }
        let mut idx = 0u8;
        let mut rgb = RgbC { r: 0, g: 0, b: 0 };
        assert_eq!(
            Result::invalid_value,
            parse_palette_entry(None, Some(&mut idx), Some(&mut rgb))
        );
    }

    // upstream test: "color: palette_default"
    #[test]
    fn color_palette_default() {
        let mut out = [RgbC { r: 0, g: 0, b: 0 }; 256];
        palette_default(Some(&mut out));
        let expected = color::palette_cval(&color::DEFAULT);
        expect_palette_c(&expected, &out);
        expect_rgb(Rgb { r: 0x1D, g: 0x1F, b: 0x21 }, out[0]);
        expect_rgb(Rgb { r: 0, g: 0, b: 0 }, out[16]);
        expect_rgb(Rgb { r: 255, g: 255, b: 255 }, out[231]);
        expect_rgb(Rgb { r: 8, g: 8, b: 8 }, out[232]);
        expect_rgb(Rgb { r: 238, g: 238, b: 238 }, out[255]);
    }

    // upstream test: "color: palette_generate base16 preserved"
    #[test]
    fn color_palette_generate_base16_preserved() {
        let base = color::palette_cval(&color::DEFAULT);
        let palette = generate_palette(
            Some(&base),
            None,
            Rgb { r: 0, g: 0, b: 0 },
            Rgb { r: 255, g: 255, b: 255 },
            false,
        );
        for i in 0..16 {
            assert_eq!(Rgb::from_c(base[i]), Rgb::from_c(palette[i]));
        }
    }

    // upstream test: "color: palette_generate cube corners"
    #[test]
    fn color_palette_generate_cube_corners() {
        let bg = Rgb { r: 0, g: 0, b: 0 };
        let fg = Rgb { r: 255, g: 255, b: 255 };
        let palette = generate_palette(None, None, bg, fg, false);
        expect_rgb(bg, palette[16]);
        expect_rgb(fg, palette[231]);
    }

    // upstream test: "color: palette_generate light theme harmonious=false"
    #[test]
    fn color_palette_generate_light_theme_harmonious_false() {
        let white = Rgb { r: 255, g: 255, b: 255 };
        let black = Rgb { r: 0, g: 0, b: 0 };
        let normal = generate_palette(None, None, white, black, false);
        expect_rgb(black, normal[16]);
        expect_rgb(white, normal[231]);
        let harmonious = generate_palette(None, None, white, black, true);
        expect_rgb(white, harmonious[16]);
        expect_rgb(black, harmonious[231]);
    }

    // upstream test: "color: palette_generate grayscale monotonic"
    #[test]
    fn color_palette_generate_grayscale_monotonic() {
        let palette = generate_palette(
            None,
            None,
            Rgb { r: 0, g: 0, b: 0 },
            Rgb { r: 255, g: 255, b: 255 },
            false,
        );
        let mut prev_lum = 0.0f64;
        for i in 232..256 {
            let lum = Rgb::from_c(palette[i]).luminance();
            assert!(lum >= prev_lum);
            prev_lum = lum;
        }
    }

    // upstream test: "color: palette_generate skip mask"
    #[test]
    fn color_palette_generate_skip_mask() {
        let base = color::palette_cval(&color::DEFAULT);
        let skip = mask_with(&[20, 100, 240]);
        let palette = generate_palette(
            Some(&base),
            Some(&skip),
            Rgb { r: 0, g: 0, b: 0 },
            Rgb { r: 255, g: 255, b: 255 },
            false,
        );
        assert_eq!(Rgb::from_c(base[20]), Rgb::from_c(palette[20]));
        assert_eq!(Rgb::from_c(base[100]), Rgb::from_c(palette[100]));
        assert_eq!(Rgb::from_c(base[240]), Rgb::from_c(palette[240]));
        assert!(!Rgb::from_c(palette[21]).eql(Rgb::from_c(base[21])));
    }

    // upstream test: "color: palette_generate dark harmonious no-op"
    #[test]
    fn color_palette_generate_dark_harmonious_no_op() {
        let bg = Rgb { r: 0, g: 0, b: 0 };
        let fg = Rgb { r: 255, g: 255, b: 255 };
        let normal = generate_palette(None, None, bg, fg, false);
        let harmonious = generate_palette(None, None, bg, fg, true);
        for i in 16..256 {
            assert_eq!(Rgb::from_c(normal[i]), Rgb::from_c(harmonious[i]));
        }
    }

    // upstream test: "color: palette_generate light harmonious ramp"
    #[test]
    fn color_palette_generate_light_harmonious_ramp() {
        let bg = Rgb { r: 255, g: 255, b: 255 };
        let fg = Rgb { r: 0, g: 0, b: 0 };
        {
            let palette = generate_palette(None, None, bg, fg, false);
            let mut prev_lum = 0.0f64;
            for i in 232..256 {
                let lum = Rgb::from_c(palette[i]).luminance();
                assert!(lum >= prev_lum);
                prev_lum = lum;
            }
        }
        {
            let palette = generate_palette(None, None, bg, fg, true);
            let mut prev_lum = 1.0f64;
            for i in 232..256 {
                let lum = Rgb::from_c(palette[i]).luminance();
                assert!(lum <= prev_lum);
                prev_lum = lum;
            }
        }
    }

    // upstream test: "color: palette_generate NULL base uses default"
    #[test]
    fn color_palette_generate_null_base_uses_default() {
        let base = color::palette_cval(&color::DEFAULT);
        let bg = Rgb { r: 5, g: 10, b: 15 };
        let fg = Rgb { r: 245, g: 250, b: 255 };
        let null_base = generate_palette(None, None, bg, fg, false);
        let explicit = generate_palette(Some(&base), None, bg, fg, false);
        expect_palette_c(&explicit, &null_base);
    }

    // upstream test: "color: palette_generate NULL skip"
    #[test]
    fn color_palette_generate_null_skip() {
        let base = color::palette_cval(&color::DEFAULT);
        let bg = Rgb { r: 5, g: 10, b: 15 };
        let fg = Rgb { r: 245, g: 250, b: 255 };
        let skip = GhosttyColorPaletteMask { bits: [0, 0, 0, 0] };
        let null_skip = generate_palette(Some(&base), None, bg, fg, false);
        let explicit = generate_palette(Some(&base), Some(&skip), bg, fg, false);
        expect_palette_c(&explicit, &null_skip);
    }

    // upstream test: "color: palette_generate matches generate256Color"
    #[test]
    fn color_palette_generate_matches_generate256_color() {
        let base_c = color::palette_cval(&color::DEFAULT);
        let bg = Rgb { r: 16, g: 32, b: 48 };
        let fg = Rgb { r: 240, g: 224, b: 208 };
        let skip_c = mask_with(&[20, 100, 240]);
        let actual = generate_palette(Some(&base_c), Some(&skip_c), bg, fg, true);
        let expected_z = color::generate_256_color(
            color::palette_zval(&base_c),
            skip_c.to_zig(),
            bg,
            fg,
            true,
        );
        let expected = color::palette_cval(&expected_z);
        expect_palette_c(&expected, &actual);
    }

    // upstream test: "color: palette_generate in-place"
    #[test]
    fn color_palette_generate_in_place() {
        let mut base = color::palette_cval(&color::DEFAULT);
        let bg = Rgb { r: 0, g: 0, b: 0 };
        let fg = Rgb { r: 255, g: 255, b: 255 };
        let expected = generate_palette(Some(&base), None, bg, fg, false);
        let base_snapshot = base;
        let bg_c = bg.cval();
        let fg_c = fg.cval();
        palette_generate(
            Some(&base_snapshot),
            None,
            Some(&bg_c),
            Some(&fg_c),
            false,
            Some(&mut base),
        );
        expect_palette_c(&expected, &base);
    }

    // upstream test: "color: luminance"
    #[test]
    fn color_luminance() {
        let black = Rgb { r: 0, g: 0, b: 0 }.cval();
        let white = Rgb { r: 255, g: 255, b: 255 }.cval();
        assert!((0.0f64 - luminance(Some(&black))).abs() <= 0.000001);
        assert!((1.0f64 - luminance(Some(&white))).abs() <= 0.000001);
        let samples = [
            Rgb { r: 40, g: 44, b: 52 },
            Rgb { r: 171, g: 205, b: 239 },
            Rgb { r: 12, g: 34, b: 56 },
        ];
        for sample in samples {
            let sample_c = sample.cval();
            assert!((sample.luminance() - luminance(Some(&sample_c))).abs() <= 0.000001);
        }
    }

    // upstream test: "color: perceived_luminance"
    #[test]
    fn color_perceived_luminance() {
        let black = Rgb { r: 0, g: 0, b: 0 }.cval();
        let white = Rgb { r: 255, g: 255, b: 255 }.cval();
        let dark = Rgb { r: 0x28, g: 0x2C, b: 0x34 };
        let dark_c = dark.cval();
        assert!((0.0f64 - perceived_luminance(Some(&black))).abs() <= 0.000001);
        assert!((1.0f64 - perceived_luminance(Some(&white))).abs() <= 0.000001);
        assert!(perceived_luminance(Some(&dark_c)) < 0.5);
        assert!(perceived_luminance(Some(&white)) > 0.5);
        let samples = [dark, Rgb { r: 171, g: 205, b: 239 }, Rgb { r: 12, g: 34, b: 56 }];
        for sample in samples {
            let sample_c = sample.cval();
            assert!((sample.perceived_luminance() - perceived_luminance(Some(&sample_c))).abs()
                <= 0.000001);
        }
    }

    // upstream test: "color: contrast"
    #[test]
    fn color_contrast() {
        let black = Rgb { r: 0, g: 0, b: 0 }.cval();
        let white = Rgb { r: 255, g: 255, b: 255 }.cval();
        let gray = Rgb { r: 128, g: 128, b: 128 }.cval();
        assert!((21.0f64 - contrast(Some(&white), Some(&black))).abs() <= 0.000001);
        assert!(
            (contrast(Some(&black), Some(&white)) - contrast(Some(&white), Some(&black))).abs()
                <= 0.000001
        );
        assert!((1.0f64 - contrast(Some(&gray), Some(&gray))).abs() <= 0.000001);
    }

    // upstream test: "color: x11_names"
    #[test]
    fn color_x11_names() {
        let names = x11_names();
        let count = x11_name_count();
        assert_eq!(x11_color::entries().len(), count);
        assert!(count > 700);
        let mut walked = 0usize;
        while !names[walked].name.is_null() {
            let name = unsafe { std::ffi::CStr::from_ptr(names[walked].name) };
            let name = name.to_str().unwrap();
            let expected = x11_color::get(name).unwrap();
            expect_rgb(expected, names[walked].color);
            walked += 1;
        }
        assert_eq!(count, walked);
        assert!(names[count].name.is_null());
    }

    // upstream test: "color: x11_names static"
    #[test]
    fn color_x11_names_static() {
        assert_eq!(x11_names().as_ptr(), x11_names().as_ptr());
    }
}
