// SPDX-License-Identifier: MIT
// Upstream: src/terminal/color.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Color palette and RGB parsing. Mirrors upstream `src/terminal/color.zig`.

use super::fraction;
use super::x11_color;

/// Palette is the 256 color palette.
pub type Palette = [Rgb; 256];

/// The default palette.
pub static DEFAULT: Palette = default_palette();

const fn default_palette() -> Palette {
    let mut result = [Rgb { r: 0, g: 0, b: 0 }; 256];

    // Named values
    let mut i: usize = 0;
    while i < 16 {
        result[i] = NAME_DEFAULTS[i];
        i += 1;
    }

    // Cube
    let mut r: usize = 0;
    while r < 6 {
        let mut g: usize = 0;
        while g < 6 {
            let mut b: usize = 0;
            while b < 6 {
                result[i] = Rgb {
                    r: if r == 0 { 0 } else { (r * 40 + 55) as u8 },
                    g: if g == 0 { 0 } else { (g * 40 + 55) as u8 },
                    b: if b == 0 { 0 } else { (b * 40 + 55) as u8 },
                };
                i += 1;
                b += 1;
            }
            g += 1;
        }
        r += 1;
    }

    // Gray ramp
    while i < 256 {
        let value = ((i - 232) * 10 + 8) as u8;
        result[i] = Rgb { r: value, g: value, b: value };
        i += 1;
    }

    result
}

const NAME_DEFAULTS: [Rgb; 16] = [
    Rgb { r: 0x1D, g: 0x1F, b: 0x21 },
    Rgb { r: 0xCC, g: 0x66, b: 0x66 },
    Rgb { r: 0xB5, g: 0xBD, b: 0x68 },
    Rgb { r: 0xF0, g: 0xC6, b: 0x74 },
    Rgb { r: 0x81, g: 0xA2, b: 0xBE },
    Rgb { r: 0xB2, g: 0x94, b: 0xBB },
    Rgb { r: 0x8A, g: 0xBE, b: 0xB7 },
    Rgb { r: 0xC5, g: 0xC8, b: 0xC6 },
    Rgb { r: 0x66, g: 0x66, b: 0x66 },
    Rgb { r: 0xD5, g: 0x4E, b: 0x53 },
    Rgb { r: 0xB9, g: 0xCA, b: 0x4A },
    Rgb { r: 0xE7, g: 0xC5, b: 0x47 },
    Rgb { r: 0x7A, g: 0xA6, b: 0xDA },
    Rgb { r: 0xC3, g: 0x97, b: 0xD8 },
    Rgb { r: 0x70, g: 0xC0, b: 0xB1 },
    Rgb { r: 0xEA, g: 0xEA, b: 0xEA },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

/// Parsed palette entry from Ghostty's config "N=COLOR" syntax.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaletteEntry {
    pub index: u8,
    pub color: Rgb,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParsePaletteError {
    InvalidFormat,
    Overflow,
}

/// Parse a palette entry in Ghostty config syntax: "N=COLOR".
pub fn parse_palette_entry(value: &str) -> Result<PaletteEntry, ParsePaletteError> {
    let eql_idx = value.find('=').ok_or(ParsePaletteError::InvalidFormat)?;
    let index_str = value[..eql_idx].trim_matches(|c| c == ' ' || c == '\t');
    let index = parse_base0_u8(index_str)?;
    let rgb = Rgb::parse(&value[eql_idx + 1..]).map_err(|_| ParsePaletteError::InvalidFormat)?;
    Ok(PaletteEntry { index, color: rgb })
}

fn parse_base0_u8(value: &str) -> Result<u8, ParsePaletteError> {
    let (radix, digits) = if let Some(rest) = value.strip_prefix("0x") {
        (16, rest)
    } else if let Some(rest) = value.strip_prefix("0o") {
        (8, rest)
    } else if let Some(rest) = value.strip_prefix("0b") {
        (2, rest)
    } else {
        (10, value)
    };
    if digits.is_empty() {
        return Err(ParsePaletteError::InvalidFormat);
    }
    match u16::from_str_radix(digits, radix) {
        Ok(v) if v <= u8::MAX as u16 => Ok(v as u8),
        Ok(_) => Err(ParsePaletteError::Overflow),
        Err(_) => Err(ParsePaletteError::InvalidFormat),
    }
}

impl Rgb {
    pub fn from_c(c: RgbC) -> Rgb {
        Rgb { r: c.r, g: c.g, b: c.b }
    }

    pub fn cval(self) -> RgbC {
        RgbC { r: self.r, g: self.g, b: self.b }
    }

    pub fn eql(self, other: Rgb) -> bool {
        self.r == other.r && self.g == other.g && self.b == other.b
    }

    /// Encode as `rgb:rr/gg/bb` (8-bit form).
    pub fn encode_rgb8(self, out: &mut String) {
        out.push_str(&format!("rgb:{:02x}/{:02x}/{:02x}", self.r, self.g, self.b));
    }

    /// Encode as `rgb:rrrr/gggg/bbbb` (16-bit form).
    pub fn encode_rgb16(self, out: &mut String) {
        out.push_str(&format!(
            "rgb:{:04x}/{:04x}/{:04x}",
            self.r as u16 * 257,
            self.g as u16 * 257,
            self.b as u16 * 257
        ));
    }

    /// Calculates the contrast ratio between two colors.
    pub fn contrast(self, other: Rgb) -> f64 {
        let self_lum = self.luminance();
        let other_lum = other.luminance();
        let pair = if self_lum > other_lum {
            (self_lum, other_lum)
        } else {
            (other_lum, self_lum)
        };
        (pair.0 + 0.05) / (pair.1 + 0.05)
    }

    /// W3C relative luminance, normalized between 0 and 1.
    pub fn luminance(self) -> f64 {
        0.2126 * component_luminance(self.r)
            + 0.7152 * component_luminance(self.g)
            + 0.0722 * component_luminance(self.b)
    }

    /// "Perceived luminance", better for determining light vs dark.
    pub fn perceived_luminance(self) -> f64 {
        0.299 * (self.r as f64 / 255.0)
            + 0.587 * (self.g as f64 / 255.0)
            + 0.114 * (self.b as f64 / 255.0)
    }

    fn from_intensity(value: &[u8]) -> Result<u8, ParseError> {
        let i = fraction::parse(value).ok_or(ParseError::InvalidFormat)?;
        Ok((i * u8::MAX as f64) as u8)
    }

    fn from_hex(value: &[u8]) -> Result<u8, ParseError> {
        if value.is_empty() || value.len() > 4 {
            return Err(ParseError::InvalidFormat);
        }
        let text = core::str::from_utf8(value).map_err(|_| ParseError::InvalidFormat)?;
        let color = u16::from_str_radix(text, 16).map_err(|_| ParseError::InvalidFormat)?;
        let divisor: usize = match value.len() {
            1 => 0xf,
            2 => 0xff,
            3 => 0xfff,
            4 => 0xffff,
            _ => unreachable!(),
        };
        Ok((color as usize * u8::MAX as usize / divisor) as u8)
    }

    /// Parse a color specification. See upstream `RGB.parse`.
    pub fn parse(value: &str) -> Result<Rgb, ParseError> {
        let input = value.trim_matches(|c| c == ' ' || c == '\t');
        if input.is_empty() {
            return Err(ParseError::InvalidFormat);
        }
        let bytes = input.as_bytes();

        if bytes[0] == b'#' {
            return match bytes.len() {
                4 => Ok(Rgb {
                    r: Rgb::from_hex(&bytes[1..2])?,
                    g: Rgb::from_hex(&bytes[2..3])?,
                    b: Rgb::from_hex(&bytes[3..4])?,
                }),
                7 => Ok(Rgb {
                    r: Rgb::from_hex(&bytes[1..3])?,
                    g: Rgb::from_hex(&bytes[3..5])?,
                    b: Rgb::from_hex(&bytes[5..7])?,
                }),
                10 => Ok(Rgb {
                    r: Rgb::from_hex(&bytes[1..4])?,
                    g: Rgb::from_hex(&bytes[4..7])?,
                    b: Rgb::from_hex(&bytes[7..10])?,
                }),
                13 => Ok(Rgb {
                    r: Rgb::from_hex(&bytes[1..5])?,
                    g: Rgb::from_hex(&bytes[5..9])?,
                    b: Rgb::from_hex(&bytes[9..13])?,
                }),
                _ => Err(ParseError::InvalidFormat),
            };
        }

        // Check for X11 named colors. We allow whitespace around the edges.
        if let Some(rgb) = x11_color::get(input) {
            return Ok(rgb);
        }

        match bytes.len() {
            3 => {
                return Ok(Rgb {
                    r: Rgb::from_hex(&bytes[0..1])?,
                    g: Rgb::from_hex(&bytes[1..2])?,
                    b: Rgb::from_hex(&bytes[2..3])?,
                });
            }
            6 => {
                return Ok(Rgb {
                    r: Rgb::from_hex(&bytes[0..2])?,
                    g: Rgb::from_hex(&bytes[2..4])?,
                    b: Rgb::from_hex(&bytes[4..6])?,
                });
            }
            _ => {}
        }

        if bytes.len() < "rgb:a/a/a".len() || &bytes[0..3] != b"rgb" {
            return Err(ParseError::InvalidFormat);
        }

        let mut i: usize = 3;
        let use_intensity = if bytes[i] == b'i' {
            i += 1;
            true
        } else {
            false
        };

        if bytes[i] != b':' {
            return Err(ParseError::InvalidFormat);
        }
        i += 1;

        let r = {
            let end = bytes[i..]
                .iter()
                .position(|&c| c == b'/')
                .ok_or(ParseError::InvalidFormat)?
                + i;
            let slice = &bytes[i..end];
            i = end + 1;
            if use_intensity {
                Rgb::from_intensity(slice)?
            } else {
                Rgb::from_hex(slice)?
            }
        };

        let g = {
            let end = bytes[i..]
                .iter()
                .position(|&c| c == b'/')
                .ok_or(ParseError::InvalidFormat)?
                + i;
            let slice = &bytes[i..end];
            i = end + 1;
            if use_intensity {
                Rgb::from_intensity(slice)?
            } else {
                Rgb::from_hex(slice)?
            }
        };

        let b = if use_intensity {
            Rgb::from_intensity(&bytes[i..])?
        } else {
            Rgb::from_hex(&bytes[i..])?
        };

        Ok(Rgb { r, g, b })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    InvalidFormat,
}

fn component_luminance(c: u8) -> f64 {
    let normalized = c as f64 / 255.0;
    if normalized <= 0.03928 {
        normalized / 12.92
    } else {
        ((normalized + 0.055) / 1.055).powf(2.4)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct RgbC {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

pub type PaletteC = [RgbC; 256];

/// Convert a Palette to a PaletteC.
pub fn palette_cval(palette: &Palette) -> PaletteC {
    let mut result = [RgbC { r: 0, g: 0, b: 0 }; 256];
    palette_cval_slice(&palette[..], &mut result[..]);
    result
}

/// Convert a slice of palette entries to their C representation.
pub fn palette_cval_slice(src: &[Rgb], dst: &mut [RgbC]) {
    assert_eq!(src.len(), dst.len());
    // Scalar port: D8 keeps the vt core scalar-first; the upstream
    // vectorized 4-to-3 shuffle produces identical bytes.
    for (entry, out) in src.iter().zip(dst.iter_mut()) {
        *out = entry.cval();
    }
}

/// Convert a PaletteC to a Palette.
pub fn palette_zval(palette: &PaletteC) -> Palette {
    let mut result = [Rgb { r: 0, g: 0, b: 0 }; 256];
    for (dst, src) in result.iter_mut().zip(palette.iter()) {
        *dst = Rgb::from_c(*src);
    }
    result
}

/// Mask over the 256 palette indexes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaletteMask([u64; 4]);

impl PaletteMask {
    pub const fn empty() -> PaletteMask {
        PaletteMask([0; 4])
    }
    pub fn is_set(&self, idx: usize) -> bool {
        self.0[idx / 64] & (1u64 << (idx % 64)) != 0
    }
    pub fn set(&mut self, idx: usize) {
        self.0[idx / 64] |= 1u64 << (idx % 64);
    }
    pub fn unset(&mut self, idx: usize) {
        self.0[idx / 64] &= !(1u64 << (idx % 64));
    }
    pub fn count(&self) -> usize {
        self.0.iter().map(|w| w.count_ones() as usize).sum()
    }
    pub fn iter_set(&self) -> impl Iterator<Item = usize> + '_ {
        (0..256).filter(move |&i| self.is_set(i))
    }
}

/// Color names in the standard 8 or 16 color palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Name {
    Black = 0,
    Red = 1,
    Green = 2,
    Yellow = 3,
    Blue = 4,
    Magenta = 5,
    Cyan = 6,
    White = 7,
    BrightBlack = 8,
    BrightRed = 9,
    BrightGreen = 10,
    BrightYellow = 11,
    BrightBlue = 12,
    BrightMagenta = 13,
    BrightCyan = 14,
    BrightWhite = 15,
}

impl Name {
    pub fn cval(self) -> u8 {
        self as u8
    }

    /// Default colors for tagged values.
    pub fn default(self) -> Result<Rgb, NoDefaultValue> {
        NAME_DEFAULTS.get(self as usize).copied().ok_or(NoDefaultValue)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoDefaultValue;

/// The "special colors" as denoted by xterm (OSC 5 / OSC 4 + 256).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Special {
    Bold = 0,
    Underline = 1,
    Blink = 2,
    Reverse = 3,
    Italic = 4,
}

impl Special {
    pub fn osc4(self) -> u16 {
        self as u16 + 256
    }
}

/// The "dynamic colors" as denoted by xterm (OSC 10 through 19).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Dynamic {
    Foreground = 10,
    Background = 11,
    Cursor = 12,
    PointerForeground = 13,
    PointerBackground = 14,
    TektronixForeground = 15,
    TektronixBackground = 16,
    HighlightBackground = 17,
    TektronixCursor = 18,
    HighlightForeground = 19,
}

impl Dynamic {
    /// The next dynamic color sequentially.
    pub fn next(self) -> Option<Dynamic> {
        match self as u8 + 1 {
            11 => Some(Dynamic::Background),
            12 => Some(Dynamic::Cursor),
            13 => Some(Dynamic::PointerForeground),
            14 => Some(Dynamic::PointerBackground),
            15 => Some(Dynamic::TektronixForeground),
            16 => Some(Dynamic::TektronixBackground),
            17 => Some(Dynamic::HighlightBackground),
            18 => Some(Dynamic::TektronixCursor),
            19 => Some(Dynamic::HighlightForeground),
            _ => None,
        }
    }
}

/// A palette that can have its colors changed and reset.
#[derive(Debug, Clone)]
pub struct DynamicPalette {
    pub current: Palette,
    original: Palette,
    /// Whether the original is the shared built-in default palette.
    owned: bool,
    pub mask: PaletteMask,
}

impl Default for DynamicPalette {
    fn default() -> DynamicPalette {
        DynamicPalette {
            current: DEFAULT,
            original: DEFAULT,
            owned: false,
            mask: PaletteMask::empty(),
        }
    }
}

impl DynamicPalette {
    pub fn init(def: Palette) -> DynamicPalette {
        let mut result = DynamicPalette::default();
        result.change_default(def);
        result
    }

    pub fn set(&mut self, idx: u8, color: Rgb) {
        self.current[idx as usize] = color;
        self.mask.set(idx as usize);
    }

    pub fn reset(&mut self, idx: u8) {
        self.current[idx as usize] = self.original[idx as usize];
        self.mask.unset(idx as usize);
    }

    pub fn reset_all(&mut self) {
        self.current = self.original;
        self.mask = PaletteMask::empty();
    }

    /// Change the default palette, but preserve the changed values.
    pub fn change_default(&mut self, def: Palette) {
        if def == DEFAULT {
            self.reset_default();
            return;
        }
        self.original = def;
        self.owned = true;
        self.apply_default(def);
    }

    /// Change the default palette back to the built-in default palette,
    /// preserving the changed values. Never allocates.
    pub fn reset_default(&mut self) {
        self.original = DEFAULT;
        self.owned = false;
        self.apply_default(DEFAULT);
    }

    /// Rebuild the current palette from a new default, preserving changes.
    fn apply_default(&mut self, def: Palette) {
        if self.mask.count() == 0 {
            self.current = def;
            return;
        }
        let mut current = def;
        for idx in self.mask.iter_set() {
            current[idx] = self.current[idx];
        }
        self.current = current;
    }

    pub fn original(&self) -> &Palette {
        &self.original
    }

    pub fn is_owned(&self) -> bool {
        self.owned
    }
}

/// CIELAB color space.
#[derive(Debug, Clone, Copy)]
struct Lab {
    l: f32,
    a: f32,
    b: f32,
}

impl Lab {
    /// RGB to LAB.
    fn from_rgb(rgb: Rgb) -> Lab {
        let mut r: f32 = rgb.r as f32 / 255.0;
        let mut g: f32 = rgb.g as f32 / 255.0;
        let mut b: f32 = rgb.b as f32 / 255.0;

        r = if r > 0.04045 { ((r + 0.055) / 1.055).powf(2.4) } else { r / 12.92 };
        g = if g > 0.04045 { ((g + 0.055) / 1.055).powf(2.4) } else { g / 12.92 };
        b = if b > 0.04045 { ((b + 0.055) / 1.055).powf(2.4) } else { b / 12.92 };

        let mut x = (r * 0.4124564 + g * 0.3575761 + b * 0.1804375) / 0.95047;
        let mut y = r * 0.2126729 + g * 0.7151522 + b * 0.0721750;
        let mut z = (r * 0.0193339 + g * 0.1191920 + b * 0.9503041) / 1.08883;

        x = if x > 0.008856 { x.cbrt() } else { 7.787 * x + 16.0 / 116.0 };
        y = if y > 0.008856 { y.cbrt() } else { 7.787 * y + 16.0 / 116.0 };
        z = if z > 0.008856 { z.cbrt() } else { 7.787 * z + 16.0 / 116.0 };

        Lab {
            l: 116.0 * y - 16.0,
            a: 500.0 * (x - y),
            b: 200.0 * (y - z),
        }
    }

    /// LAB to RGB.
    fn to_rgb(self) -> Rgb {
        let y = (self.l + 16.0) / 116.0;
        let x = self.a / 500.0 + y;
        let z = y - self.b / 200.0;

        let x3 = x * x * x;
        let y3 = y * y * y;
        let z3 = z * z * z;
        let xf = (if x3 > 0.008856 { x3 } else { (x - 16.0 / 116.0) / 7.787 }) * 0.95047;
        let yf = if y3 > 0.008856 { y3 } else { (y - 16.0 / 116.0) / 7.787 };
        let zf = (if z3 > 0.008856 { z3 } else { (z - 16.0 / 116.0) / 7.787 }) * 1.08883;

        let mut r = xf * 3.2404542 - yf * 1.5371385 - zf * 0.4985314;
        let mut g = -xf * 0.9692660 + yf * 1.8760108 + zf * 0.0415560;
        let mut b = xf * 0.0556434 - yf * 0.2040259 + zf * 1.0572252;

        r = if r > 0.0031308 { 1.055 * r.powf(1.0 / 2.4) - 0.055 } else { 12.92 * r };
        g = if g > 0.0031308 { 1.055 * g.powf(1.0 / 2.4) - 0.055 } else { 12.92 * g };
        b = if b > 0.0031308 { 1.055 * b.powf(1.0 / 2.4) - 0.055 } else { 12.92 * b };

        Rgb {
            r: (r.min(1.0).max(0.0) * 255.0 + 0.5) as u8,
            g: (g.min(1.0).max(0.0) * 255.0 + 0.5) as u8,
            b: (b.min(1.0).max(0.0) * 255.0 + 0.5) as u8,
        }
    }

    fn lerp(t: f32, a: Lab, b: Lab) -> Lab {
        Lab {
            l: a.l + t * (b.l - a.l),
            a: a.a + t * (b.a - a.a),
            b: a.b + t * (b.b - a.b),
        }
    }
}

/// Generate the 256-color palette from base16 theme colors, bg and fg.
pub fn generate_256_color(base: Palette, skip: PaletteMask, bg: Rgb, fg: Rgb, harmonious: bool) -> Palette {
    let mut base8_lab = [
        Lab::from_rgb(bg),
        Lab::from_rgb(base[1]),
        Lab::from_rgb(base[2]),
        Lab::from_rgb(base[3]),
        Lab::from_rgb(base[4]),
        Lab::from_rgb(base[5]),
        Lab::from_rgb(base[6]),
        Lab::from_rgb(fg),
    ];

    let is_light_theme = base8_lab[7].l < base8_lab[0].l;
    let invert = is_light_theme && !harmonious;
    if invert {
        base8_lab.swap(0, 7);
    }

    let mut result = base;
    let mut idx: usize = 16;
    for ri in 0..6 {
        let tr = ri as f32 / 5.0;
        let c0 = Lab::lerp(tr, base8_lab[0], base8_lab[1]);
        let c1 = Lab::lerp(tr, base8_lab[2], base8_lab[3]);
        let c2 = Lab::lerp(tr, base8_lab[4], base8_lab[5]);
        let c3 = Lab::lerp(tr, base8_lab[6], base8_lab[7]);
        for gi in 0..6 {
            let tg = gi as f32 / 5.0;
            let c4 = Lab::lerp(tg, c0, c1);
            let c5 = Lab::lerp(tg, c2, c3);
            for bi in 0..6 {
                if !skip.is_set(idx) {
                    let c6 = Lab::lerp(bi as f32 / 5.0, c4, c5);
                    result[idx] = c6.to_rgb();
                }
                idx += 1;
            }
        }
    }

    for i in 0..24 {
        let t = (i + 1) as f32 / 25.0;
        if !skip.is_set(idx) {
            let c = Lab::lerp(t, base8_lab[0], base8_lab[7]);
            result[idx] = c.to_rgb();
        }
        idx += 1;
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "parsePaletteEntry"
    #[test]
    fn parse_palette_entry() {
        {
            let entry = super::parse_palette_entry("0=#AABBCC").unwrap();
            assert_eq!(0, entry.index);
            assert_eq!(Rgb { r: 170, g: 187, b: 204 }, entry.color);
        }
        {
            let entry = super::parse_palette_entry("0b1=#014589").unwrap();
            assert_eq!(1, entry.index);
            assert_eq!(Rgb { r: 1, g: 69, b: 137 }, entry.color);
        }
        {
            let entry = super::parse_palette_entry("0o7=#234567").unwrap();
            assert_eq!(7, entry.index);
            assert_eq!(Rgb { r: 35, g: 69, b: 103 }, entry.color);
        }
        {
            let entry = super::parse_palette_entry("0xF=#ABCDEF").unwrap();
            assert_eq!(15, entry.index);
            assert_eq!(Rgb { r: 171, g: 205, b: 239 }, entry.color);
        }
        {
            let entry = super::parse_palette_entry("0 =  #AABBCC").unwrap();
            assert_eq!(0, entry.index);
            assert_eq!(Rgb { r: 170, g: 187, b: 204 }, entry.color);
        }
        {
            let entry = super::parse_palette_entry(" 1= #DDEEFF    ").unwrap();
            assert_eq!(1, entry.index);
            assert_eq!(Rgb { r: 221, g: 238, b: 255 }, entry.color);
        }
        {
            let entry = super::parse_palette_entry("  2  =  #123456 ").unwrap();
            assert_eq!(2, entry.index);
            assert_eq!(Rgb { r: 18, g: 52, b: 86 }, entry.color);
        }
        {
            let entry = super::parse_palette_entry("1=black").unwrap();
            assert_eq!(1, entry.index);
            assert_eq!(Rgb { r: 0, g: 0, b: 0 }, entry.color);
        }

        assert_eq!(Err(ParsePaletteError::InvalidFormat), super::parse_palette_entry(" "));
        assert_eq!(Err(ParsePaletteError::InvalidFormat), super::parse_palette_entry("a"));
        assert_eq!(Err(ParsePaletteError::Overflow), super::parse_palette_entry("256=#AABBCC"));
        assert_eq!(Err(ParsePaletteError::InvalidFormat), super::parse_palette_entry("1=notacolor"));
    }

    // upstream test (nested in Special): "osc4"
    #[test]
    fn special_osc4() {
        assert_eq!(256, Special::Bold.osc4());
        assert_eq!(257, Special::Underline.osc4());
        assert_eq!(258, Special::Blink.osc4());
        assert_eq!(259, Special::Reverse.osc4());
        assert_eq!(260, Special::Italic.osc4());
    }

    // upstream test: `test Special { _ = Special; }`
    #[test]
    fn special() {
        let _ = Special::Bold;
    }

    // upstream test (nested in Dynamic): "next"
    #[test]
    fn dynamic_next() {
        assert_eq!(Some(Dynamic::Background), Dynamic::Foreground.next());
        assert_eq!(Some(Dynamic::Cursor), Dynamic::Background.next());
        assert_eq!(Some(Dynamic::PointerForeground), Dynamic::Cursor.next());
        assert_eq!(Some(Dynamic::PointerBackground), Dynamic::PointerForeground.next());
        assert_eq!(Some(Dynamic::TektronixForeground), Dynamic::PointerBackground.next());
        assert_eq!(Some(Dynamic::TektronixBackground), Dynamic::TektronixForeground.next());
        assert_eq!(Some(Dynamic::HighlightBackground), Dynamic::TektronixBackground.next());
        assert_eq!(Some(Dynamic::TektronixCursor), Dynamic::HighlightBackground.next());
        assert_eq!(Some(Dynamic::HighlightForeground), Dynamic::TektronixCursor.next());
        assert_eq!(None, Dynamic::HighlightForeground.next());
    }

    // upstream test: `test Dynamic { _ = Dynamic; }`
    #[test]
    fn dynamic() {
        let _ = Dynamic::Foreground;
    }

    // upstream test: "palette: default"
    #[test]
    fn palette_default() {
        for i in 0..16 {
            assert_eq!(Name::default_from_index(i), DEFAULT[i]);
        }
    }

    // upstream test: "RGB.parse"
    #[test]
    fn rgb_parse() {
        assert_eq!(Rgb { r: 255, g: 0, b: 0 }, Rgb::parse("rgbi:1.0/0/0").unwrap());
        assert_eq!(Rgb { r: 127, g: 160, b: 0 }, Rgb::parse("rgb:7f/a0a0/0").unwrap());
        assert_eq!(Rgb { r: 255, g: 255, b: 255 }, Rgb::parse("rgb:f/ff/fff").unwrap());
        assert_eq!(Rgb { r: 255, g: 255, b: 255 }, Rgb::parse("#ffffff").unwrap());
        assert_eq!(Rgb { r: 255, g: 255, b: 255 }, Rgb::parse("#fff").unwrap());
        assert_eq!(Rgb { r: 255, g: 255, b: 255 }, Rgb::parse("#fffffffff").unwrap());
        assert_eq!(Rgb { r: 255, g: 255, b: 255 }, Rgb::parse("#ffffffffffff").unwrap());
        assert_eq!(Rgb { r: 255, g: 0, b: 16 }, Rgb::parse("#ff0010").unwrap());
        assert_eq!(Rgb { r: 10, g: 11, b: 12 }, Rgb::parse("0A0B0C").unwrap());
        assert_eq!(Rgb { r: 255, g: 255, b: 255 }, Rgb::parse("FFFFFF").unwrap());
        assert_eq!(Rgb { r: 255, g: 255, b: 255 }, Rgb::parse("FFF").unwrap());
        assert_eq!(Rgb { r: 51, g: 68, b: 85 }, Rgb::parse("#345").unwrap());
        assert_eq!(Rgb { r: 170, g: 187, b: 204 }, Rgb::parse(" #AABBCC   ").unwrap());

        assert_eq!(Rgb { r: 0, g: 0, b: 0 }, Rgb::parse("black").unwrap());
        assert_eq!(Rgb { r: 255, g: 0, b: 0 }, Rgb::parse("red").unwrap());
        assert_eq!(Rgb { r: 0, g: 255, b: 0 }, Rgb::parse("green").unwrap());
        assert_eq!(Rgb { r: 0, g: 0, b: 255 }, Rgb::parse("blue").unwrap());
        assert_eq!(Rgb { r: 255, g: 255, b: 255 }, Rgb::parse("white").unwrap());

        assert_eq!(Rgb { r: 124, g: 252, b: 0 }, Rgb::parse("LawnGreen").unwrap());
        assert_eq!(Rgb { r: 0, g: 250, b: 154 }, Rgb::parse("medium spring green").unwrap());
        assert_eq!(Rgb { r: 34, g: 139, b: 34 }, Rgb::parse(" Forest Green ").unwrap());
        assert_eq!(Rgb { r: 34, g: 139, b: 34 }, Rgb::parse("\tForestGreen\t").unwrap());

        for invalid in [
            "", "  ", "rgb;", "rgb:", ":a/a/a", "a/a/a", "rgb:a/a/a/",
            "rgb:00000///", "rgb:000/", "rgbi:a/a/a", "rgb:0.5/0.0/1.0",
            "rgb:not/hex/zz", "#", "#ff", "#ffff", "#fffff", "#gggggg",
            "#12345", "12345", "nosuchcolor",
        ] {
            assert_eq!(Err(ParseError::InvalidFormat), Rgb::parse(invalid), "input: {:?}", invalid);
        }
    }

    // upstream test: "RGB.parse rejects digit separators"
    #[test]
    fn rgb_parse_rejects_digit_separators() {
        assert_eq!(Err(ParseError::InvalidFormat), Rgb::parse("rgb:f_f/0/0"));
        assert_eq!(Err(ParseError::InvalidFormat), Rgb::parse("#f_f000000"));
    }

    // upstream test: "RGB: encode"
    #[test]
    fn rgb_encode() {
        let rgb = Rgb { r: 0x01, g: 0x23, b: 0xff };
        let mut out = String::new();
        rgb.encode_rgb8(&mut out);
        assert_eq!("rgb:01/23/ff", out);

        out.clear();
        rgb.encode_rgb16(&mut out);
        assert_eq!("rgb:0101/2323/ffff", out);
    }

    // upstream test: "DynamicPalette: init"
    #[test]
    fn dynamic_palette_init() {
        let p = DynamicPalette::default();
        assert_eq!(DEFAULT, p.current);
        assert_eq!(DEFAULT, *p.original());
        assert_eq!(0, p.mask.count());
        assert!(!p.is_owned());
    }

    // upstream test: "DynamicPalette: set"
    #[test]
    fn dynamic_palette_set() {
        let mut p = DynamicPalette::default();
        let new_color = Rgb { r: 255, g: 0, b: 0 };
        p.set(0, new_color);
        assert_eq!(new_color, p.current[0]);
        assert!(p.mask.is_set(0));
        assert_eq!(1, p.mask.count());
        assert_eq!(DEFAULT[0], p.original()[0]);
    }

    // upstream test: "DynamicPalette: reset"
    #[test]
    fn dynamic_palette_reset() {
        let mut p = DynamicPalette::default();
        let new_color = Rgb { r: 255, g: 0, b: 0 };
        p.set(0, new_color);
        assert!(p.mask.is_set(0));
        p.reset(0);
        assert_eq!(DEFAULT[0], p.current[0]);
        assert!(!p.mask.is_set(0));
        assert_eq!(0, p.mask.count());
    }

    // upstream test: "DynamicPalette: resetAll"
    #[test]
    fn dynamic_palette_reset_all() {
        let mut p = DynamicPalette::default();
        let new_color = Rgb { r: 255, g: 0, b: 0 };
        p.set(0, new_color);
        p.set(5, new_color);
        p.set(10, new_color);
        assert_eq!(3, p.mask.count());
        p.reset_all();
        assert_eq!(DEFAULT, p.current);
        assert_eq!(DEFAULT, *p.original());
        assert_eq!(0, p.mask.count());
    }

    // upstream test: "DynamicPalette: changeDefault with no changes"
    #[test]
    fn dynamic_palette_change_default_with_no_changes() {
        let mut p = DynamicPalette::default();
        let mut new_palette = DEFAULT;
        new_palette[0] = Rgb { r: 100, g: 100, b: 100 };
        p.change_default(new_palette);
        assert_eq!(new_palette, *p.original());
        assert_eq!(new_palette, p.current);
        assert_eq!(0, p.mask.count());
    }

    // upstream test: "DynamicPalette: changeDefault shares the built-in default"
    #[test]
    fn dynamic_palette_change_default_shares_builtin() {
        let mut new_palette = DEFAULT;
        new_palette[0] = Rgb { r: 100, g: 100, b: 100 };

        let mut p = DynamicPalette::init(new_palette);
        assert!(p.is_owned());
        assert_eq!(new_palette, *p.original());

        // Changing the custom default reuses the copy.
        new_palette[1] = Rgb { r: 101, g: 101, b: 101 };
        p.change_default(new_palette);
        assert!(p.is_owned());
        assert_eq!(new_palette, *p.original());

        // Changing back to the built-in default releases the copy.
        p.change_default(DEFAULT);
        assert!(!p.is_owned());
        assert_eq!(DEFAULT, p.current);

        // resetDefault does the same directly, preserving changed values.
        p.change_default(new_palette);
        p.set(2, Rgb { r: 1, g: 2, b: 3 });
        p.reset_default();
        assert!(!p.is_owned());
        assert_eq!(DEFAULT[0], p.current[0]);
        assert_eq!(Rgb { r: 1, g: 2, b: 3 }, p.current[2]);
        assert!(p.mask.is_set(2));

        let q = DynamicPalette::init(DEFAULT);
        assert!(!q.is_owned());
    }

    // upstream test: "DynamicPalette: changeDefault preserves changes"
    #[test]
    fn dynamic_palette_change_default_preserves_changes() {
        let mut p = DynamicPalette::default();
        let custom_color = Rgb { r: 255, g: 0, b: 0 };
        p.set(5, custom_color);
        assert!(p.mask.is_set(5));

        let mut new_palette = DEFAULT;
        new_palette[0] = Rgb { r: 100, g: 100, b: 100 };
        new_palette[5] = Rgb { r: 50, g: 50, b: 50 };
        p.change_default(new_palette);

        assert_eq!(new_palette, *p.original());
        assert_eq!(new_palette[0], p.current[0]);
        assert_eq!(custom_color, p.current[5]);
        assert!(p.mask.is_set(5));
        assert_eq!(1, p.mask.count());
    }

    // upstream test: "DynamicPalette: changeDefault with multiple changes"
    #[test]
    fn dynamic_palette_change_default_multiple_changes() {
        let mut p = DynamicPalette::default();
        let red = Rgb { r: 255, g: 0, b: 0 };
        let green = Rgb { r: 0, g: 255, b: 0 };
        let blue = Rgb { r: 0, g: 0, b: 255 };
        p.set(1, red);
        p.set(2, green);
        p.set(3, blue);

        let mut new_palette = DEFAULT;
        new_palette[0] = Rgb { r: 50, g: 50, b: 50 };
        new_palette[1] = Rgb { r: 60, g: 60, b: 60 };
        p.change_default(new_palette);

        assert_eq!(new_palette[0], p.current[0]);
        assert_eq!(red, p.current[1]);
        assert_eq!(green, p.current[2]);
        assert_eq!(blue, p.current[3]);
        assert_eq!(3, p.mask.count());
    }

    // upstream test: "LAB.fromRgb"
    #[test]
    fn lab_from_rgb() {
        const EPSILON: f32 = 0.5;
        let white = Lab::from_rgb(Rgb { r: 255, g: 255, b: 255 });
        assert!((100.0 - white.l).abs() <= EPSILON);
        assert!(white.a.abs() <= EPSILON);
        assert!(white.b.abs() <= EPSILON);

        let black = Lab::from_rgb(Rgb { r: 0, g: 0, b: 0 });
        assert!(black.l.abs() <= EPSILON);
        assert!(black.a.abs() <= EPSILON);
        assert!(black.b.abs() <= EPSILON);

        let red = Lab::from_rgb(Rgb { r: 255, g: 0, b: 0 });
        assert!((53.23 - red.l).abs() <= EPSILON);
        assert!((80.11 - red.a).abs() <= EPSILON);
        assert!((67.22 - red.b).abs() <= EPSILON);

        let green = Lab::from_rgb(Rgb { r: 0, g: 128, b: 0 });
        assert!((46.23 - green.l).abs() <= EPSILON);
        assert!((-51.70 - green.a).abs() <= EPSILON);
        assert!((49.90 - green.b).abs() <= EPSILON);

        let blue = Lab::from_rgb(Rgb { r: 0, g: 0, b: 255 });
        assert!((32.30 - blue.l).abs() <= EPSILON);
        assert!((79.20 - blue.a).abs() <= EPSILON);
        assert!((-107.86 - blue.b).abs() <= EPSILON);
    }

    // upstream test: "generate256Color: base16 preserved"
    #[test]
    fn generate256_color_base16_preserved() {
        let bg = Rgb { r: 0, g: 0, b: 0 };
        let fg = Rgb { r: 255, g: 255, b: 255 };
        let palette = generate_256_color(DEFAULT, PaletteMask::empty(), bg, fg, false);
        for i in 0..16 {
            assert_eq!(DEFAULT[i], palette[i]);
        }
    }

    // upstream test: "generate256Color: cube corners match base colors"
    #[test]
    fn generate256_color_cube_corners_match_base_colors() {
        let bg = Rgb { r: 0, g: 0, b: 0 };
        let fg = Rgb { r: 255, g: 255, b: 255 };
        let palette = generate_256_color(DEFAULT, PaletteMask::empty(), bg, fg, false);
        assert_eq!(bg, palette[16]);
        assert_eq!(fg, palette[231]);
    }

    // upstream test: "generate256Color: cube corners black/white with harmonious=false"
    #[test]
    fn generate256_color_cube_corners_harmonious_false() {
        let black = Rgb { r: 0, g: 0, b: 0 };
        let white = Rgb { r: 255, g: 255, b: 255 };
        let dark = generate_256_color(DEFAULT, PaletteMask::empty(), black, white, false);
        assert_eq!(black, dark[16]);
        assert_eq!(white, dark[231]);
        let light = generate_256_color(DEFAULT, PaletteMask::empty(), white, black, false);
        assert_eq!(black, light[16]);
        assert_eq!(white, light[231]);
    }

    // upstream test: "generate256Color: light theme cube corners with harmonious=true"
    #[test]
    fn generate256_color_light_theme_harmonious_true() {
        let white = Rgb { r: 255, g: 255, b: 255 };
        let black = Rgb { r: 0, g: 0, b: 0 };
        let palette = generate_256_color(DEFAULT, PaletteMask::empty(), white, black, true);
        assert_eq!(white, palette[16]);
        assert_eq!(black, palette[231]);
    }

    // upstream test: "generate256Color: grayscale ramp monotonic luminance"
    #[test]
    fn generate256_color_grayscale_ramp_monotonic() {
        let bg = Rgb { r: 0, g: 0, b: 0 };
        let fg = Rgb { r: 255, g: 255, b: 255 };
        let palette = generate_256_color(DEFAULT, PaletteMask::empty(), bg, fg, false);
        let mut prev_lum: f64 = 0.0;
        for i in 232..256 {
            let lum = palette[i].luminance();
            assert!(lum >= prev_lum);
            prev_lum = lum;
        }
    }

    // upstream test: "generate256Color: skip mask preserves original colors"
    #[test]
    fn generate256_color_skip_mask_preserves_original() {
        let bg = Rgb { r: 0, g: 0, b: 0 };
        let fg = Rgb { r: 255, g: 255, b: 255 };
        let mut skip = PaletteMask::empty();
        skip.set(20);
        skip.set(100);
        skip.set(240);
        let palette = generate_256_color(DEFAULT, skip, bg, fg, false);
        assert_eq!(DEFAULT[20], palette[20]);
        assert_eq!(DEFAULT[100], palette[100]);
        assert_eq!(DEFAULT[240], palette[240]);
        assert!(!palette[21].eql(DEFAULT[21]));
    }

    // upstream test: "generate256Color: dark theme harmonious has no effect"
    #[test]
    fn generate256_color_dark_harmonious_no_effect() {
        let bg = Rgb { r: 0, g: 0, b: 0 };
        let fg = Rgb { r: 255, g: 255, b: 255 };
        let normal = generate_256_color(DEFAULT, PaletteMask::empty(), bg, fg, false);
        let harmonious = generate_256_color(DEFAULT, PaletteMask::empty(), bg, fg, true);
        for i in 16..256 {
            assert_eq!(normal[i], harmonious[i]);
        }
    }

    // upstream test: "generate256Color: light theme harmonious skips inversion"
    #[test]
    fn generate256_color_light_harmonious_skips_inversion() {
        let bg = Rgb { r: 255, g: 255, b: 255 };
        let fg = Rgb { r: 0, g: 0, b: 0 };
        let inverted = generate_256_color(DEFAULT, PaletteMask::empty(), bg, fg, false);
        let harmonious = generate_256_color(DEFAULT, PaletteMask::empty(), bg, fg, true);
        assert_eq!(bg, harmonious[16]);
        assert!(!inverted[16].eql(bg));
        let differ = (16..232).filter(|&i| !inverted[i].eql(harmonious[i])).count();
        assert!(differ > 0);
    }

    // upstream test: "generate256Color: light theme harmonious grayscale ramp"
    #[test]
    fn generate256_color_light_harmonious_grayscale_ramp() {
        let bg = Rgb { r: 255, g: 255, b: 255 };
        let fg = Rgb { r: 0, g: 0, b: 0 };
        {
            let palette = generate_256_color(DEFAULT, PaletteMask::empty(), bg, fg, false);
            let mut prev_lum: f64 = 0.0;
            for i in 232..256 {
                let lum = palette[i].luminance();
                assert!(lum >= prev_lum);
                prev_lum = lum;
            }
        }
        {
            let palette = generate_256_color(DEFAULT, PaletteMask::empty(), bg, fg, true);
            let mut prev_lum: f64 = 1.0;
            for i in 232..256 {
                let lum = palette[i].luminance();
                assert!(lum <= prev_lum);
                prev_lum = lum;
            }
        }
    }

    // upstream test: "LAB.toRgb"
    #[test]
    fn lab_to_rgb() {
        let cases = [
            Rgb { r: 255, g: 255, b: 255 },
            Rgb { r: 0, g: 0, b: 0 },
            Rgb { r: 255, g: 0, b: 0 },
            Rgb { r: 0, g: 128, b: 0 },
            Rgb { r: 0, g: 0, b: 255 },
            Rgb { r: 128, g: 128, b: 128 },
            Rgb { r: 64, g: 224, b: 208 },
        ];
        for expected in cases {
            let actual = Lab::from_rgb(expected).to_rgb();
            assert_eq!(expected.r, actual.r);
            assert_eq!(expected.g, actual.g);
            assert_eq!(expected.b, actual.b);
        }
    }

    // upstream test: `test paletteCvalSlice { ... }`
    #[test]
    fn palette_cval_slice() {
        let mut src = [Rgb { r: 0, g: 0, b: 0 }; 256];
        for (i, rgb) in src.iter_mut().enumerate() {
            *rgb = Rgb {
                r: (i % 256) as u8,
                g: ((i * 7 + 1) % 256) as u8,
                b: ((i * 13 + 2) % 256) as u8,
            };
        }
        let mut dst = [RgbC { r: 0xAA, g: 0xAA, b: 0xAA }; 256];
        for len in 0..=src.len() {
            // Poison the destination so unwritten bytes are detected.
            dst.fill(RgbC { r: 0xAA, g: 0xAA, b: 0xAA });
            super::palette_cval_slice(&src[..len], &mut dst[..len]);
            for (rgb, c) in src[..len].iter().zip(dst[..len].iter()) {
                assert_eq!(rgb.r, c.r);
                assert_eq!(rgb.g, c.g);
                assert_eq!(rgb.b, c.b);
            }
            for c in dst[len..].iter() {
                assert_eq!(RgbC { r: 0xAA, g: 0xAA, b: 0xAA }, *c);
            }
        }
    }
}

impl Name {
    fn default_from_index(i: usize) -> Rgb {
        NAME_DEFAULTS[i]
    }
}
