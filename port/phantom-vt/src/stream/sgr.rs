// SPDX-License-Identifier: MIT
// Upstream: src/terminal/sgr.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! SGR attribute parsing, ported 1:1 from `sgr.zig`.

use super::parser::SepList;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb { pub r: u8, pub g: u8, pub b: u8 }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ColorName {
    Black = 0, Red = 1, Green = 2, Yellow = 3, Blue = 4, Magenta = 5, Cyan = 6, White = 7,
    BrightBlack = 8, BrightRed = 9, BrightGreen = 10, BrightYellow = 11, BrightBlue = 12,
    BrightMagenta = 13, BrightCyan = 14, BrightWhite = 15,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownAttribute {
    pub full: Vec<u16>,
    pub partial: Vec<u16>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Underline { None = 0, Single = 1, Double = 2, Curly = 3, Dotted = 4, Dashed = 5 }

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Attribute {
    Unset,
    Unknown(UnknownAttribute),
    Bold,
    ResetBold,
    Italic,
    ResetItalic,
    Faint,
    Underline(Underline),
    UnderlineColor(Rgb),
    Underline256(u8),
    ResetUnderlineColor,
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
    DirectColorBg(Rgb),
    Bg8(ColorName),
    Fg8(ColorName),
    ResetFg,
    ResetBg,
    BrightBg8(ColorName),
    BrightFg8(ColorName),
    Bg256(u8),
    Fg256(u8),
}

#[derive(Debug, Clone, Copy)]
enum ColorKind { FgBg(bool), Underline }

#[derive(Debug, Clone)]
pub struct SgrParser {
    pub params: Vec<u16>,
    pub params_sep: SepList,
    pub idx: usize,
}

impl SgrParser {
    pub const EMPTY: SgrParser = SgrParser { params: Vec::new(), params_sep: SepList::EMPTY, idx: 0 };

    pub fn next(&mut self) -> Option<Attribute> {
        if self.idx >= self.params.len() {
            self.idx += 1;
            return if self.idx == 1 { Some(Attribute::Unset) } else { None };
        }
        // Own the remaining parameters so methods that advance `self.idx`
        // (consumeUnknownColon, parseDirectColor) can borrow `self` mutably.
        let owned_slice = self.params[self.idx..].to_vec();
        let slice = owned_slice.as_slice();
        let colon = self.params_sep.is_set(self.idx);
        self.idx += 1;

        if colon && !matches!(slice[0], 4 | 38 | 48 | 58) {
            let start = self.idx;
            while self.idx < self.params.len() && self.params_sep.is_set(self.idx) { self.idx += 1; }
            self.idx += 1;
            let end = (self.idx - start + 1).min(slice.len());
            return Some(Attribute::Unknown(UnknownAttribute {
                full: self.params.clone(),
                partial: slice[..end].to_vec(),
            }));
        }

        let v = slice[0];
        match v {
            0 => Some(Attribute::Unset),
            1 => Some(Attribute::Bold),
            2 => Some(Attribute::Faint),
            3 => Some(Attribute::Italic),
            4 => {
                if colon {
                    if slice.len() < 2 { return self.unknown(slice); }
                    if self.is_colon() { self.consume_unknown_colon(); return self.unknown(slice); }
                    self.idx += 1;
                    let style = match slice[1] {
                        0 => Underline::None, 1 => Underline::Single, 2 => Underline::Double,
                        3 => Underline::Curly, 4 => Underline::Dotted, 5 => Underline::Dashed,
                        _ => Underline::Single,
                    };
                    Some(Attribute::Underline(style))
                } else {
                    Some(Attribute::Underline(Underline::Single))
                }
            }
            5 | 6 => Some(Attribute::Blink),
            7 => Some(Attribute::Inverse),
            8 => Some(Attribute::Invisible),
            9 => Some(Attribute::Strikethrough),
            21 => Some(Attribute::Underline(Underline::Double)),
            22 => Some(Attribute::ResetBold),
            23 => Some(Attribute::ResetItalic),
            24 => Some(Attribute::Underline(Underline::None)),
            25 => Some(Attribute::ResetBlink),
            27 => Some(Attribute::ResetInverse),
            28 => Some(Attribute::ResetInvisible),
            29 => Some(Attribute::ResetStrikethrough),
            30..=37 => Some(Attribute::Fg8(color_name(v - 30))),
            38 => self.extended_color(slice, colon, true),
            39 => Some(Attribute::ResetFg),
            40..=47 => Some(Attribute::Bg8(color_name(v - 40))),
            48 => self.extended_color(slice, colon, false),
            49 => Some(Attribute::ResetBg),
            53 => Some(Attribute::Overline),
            55 => Some(Attribute::ResetOverline),
            58 => self.underline_color(slice, colon),
            59 => Some(Attribute::ResetUnderlineColor),
            90..=97 => Some(Attribute::BrightFg8(color_name(v - 82))),
            100..=107 => Some(Attribute::BrightBg8(color_name(v - 92))),
            _ => Some(Attribute::Unknown(UnknownAttribute {
                full: self.params.clone(),
                partial: slice.to_vec(),
            })),
        }
    }

    fn extended_color(&mut self, slice: &[u16], colon: bool, fg: bool) -> Option<Attribute> {
        if slice.len() < 2 { return self.unknown(slice); }
        match slice[1] {
            2 => match self.direct_color(slice, colon, ColorKind::FgBg(fg)) {
                Some(v) => Some(v),
                None => self.unknown(slice),
            },
            5 if slice.len() >= 3 => {
                self.idx += 2;
                Some(if fg { Attribute::Fg256(slice[2] as u8) } else { Attribute::Bg256(slice[2] as u8) })
            }
            _ => self.unknown(slice),
        }
    }

    fn underline_color(&mut self, slice: &[u16], colon: bool) -> Option<Attribute> {
        if slice.len() < 2 { return self.unknown(slice); }
        match slice[1] {
            2 => match self.direct_color(slice, colon, ColorKind::Underline) {
                Some(v) => Some(v),
                None => self.unknown(slice),
            },
            5 if slice.len() >= 3 => {
                self.idx += 2;
                Some(Attribute::Underline256(slice[2] as u8))
            }
            _ => self.unknown(slice),
        }
    }

    fn direct_color(&mut self, slice: &[u16], colon: bool, kind: ColorKind) -> Option<Attribute> {
        if slice.len() < 5 { return None; }
        let make = |rgb: Rgb| match kind {
            ColorKind::FgBg(true) => Attribute::DirectColorFg(rgb),
            ColorKind::FgBg(false) => Attribute::DirectColorBg(rgb),
            ColorKind::Underline => Attribute::UnderlineColor(rgb),
        };
        if !colon {
            self.idx += 4;
            return Some(make(Rgb { r: slice[2] as u8, g: slice[3] as u8, b: slice[4] as u8 }));
        }
        let count = self.count_colon();
        match count {
            3 => {
                self.idx += 4;
                Some(make(Rgb { r: slice[2] as u8, g: slice[3] as u8, b: slice[4] as u8 }))
            }
            4 if slice.len() >= 6 => {
                self.idx += 5;
                Some(make(Rgb { r: slice[3] as u8, g: slice[4] as u8, b: slice[5] as u8 }))
            }
            _ => { self.consume_unknown_colon(); None }
        }
    }

    fn unknown(&self, slice: &[u16]) -> Option<Attribute> {
        Some(Attribute::Unknown(UnknownAttribute { full: self.params.clone(), partial: slice.to_vec() }))
    }

    fn is_colon(&self) -> bool { self.idx < self.params.len() && self.params_sep.is_set(self.idx) }

    fn count_colon(&self) -> usize {
        let mut count = 0;
        let mut idx = self.idx;
        while idx < self.params.len().saturating_sub(1) && self.params_sep.is_set(idx) {
            count += 1;
            idx += 1;
        }
        count
    }

    fn consume_unknown_colon(&mut self) {
        let count = self.count_colon();
        self.idx += count + 1;
    }
}

fn color_name(v: u16) -> ColorName {
    match v {
        0 => ColorName::Black, 1 => ColorName::Red, 2 => ColorName::Green,
        3 => ColorName::Yellow, 4 => ColorName::Blue, 5 => ColorName::Magenta,
        6 => ColorName::Cyan, 7 => ColorName::White,
        8 => ColorName::BrightBlack, 9 => ColorName::BrightRed, 10 => ColorName::BrightGreen,
        11 => ColorName::BrightYellow, 12 => ColorName::BrightBlue, 13 => ColorName::BrightMagenta,
        14 => ColorName::BrightCyan, 15 => ColorName::BrightWhite,
        _ => ColorName::White,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_parse(params: &[u16]) -> Attribute {
        let mut p = SgrParser { params: params.to_vec(), params_sep: SepList::EMPTY, idx: 0 };
        p.next().unwrap()
    }

    fn test_parse_colon(params: &[u16]) -> Attribute {
        let mut p = SgrParser { params: params.to_vec(), params_sep: SepList::EMPTY, idx: 0 };
        for i in 0..params.len().saturating_sub(1) { p.params_sep.set(i); }
        p.next().unwrap()
    }

    fn p(params: &[u16], seps: &[usize]) -> SgrParser {
        let mut result = SgrParser { params: params.to_vec(), params_sep: SepList::EMPTY, idx: 0 };
        for &i in seps { result.params_sep.set(i); }
        result
    }

    // upstream test: "sgr: Attribute C compat"
    #[test]
    fn sgr_attribute_c_compat() {
        let _ = std::mem::size_of::<Attribute>();
    }

    // upstream test: "sgr: Parser"
    #[test]
    fn sgr_parser() {
        assert_eq!(test_parse(&[]), Attribute::Unset);
        assert_eq!(test_parse(&[0]), Attribute::Unset);
        assert_eq!(test_parse(&[38, 2, 40, 44, 52]), Attribute::DirectColorFg(Rgb { r: 40, g: 44, b: 52 }));
        assert_eq!(test_parse(&[38, 2, 44, 52]), Attribute::Unknown(UnknownAttribute { full: vec![38,2,44,52], partial: vec![38,2,44,52] }));
        assert_eq!(test_parse(&[48, 2, 40, 44, 52]), Attribute::DirectColorBg(Rgb { r: 40, g: 44, b: 52 }));
        assert_eq!(test_parse(&[48, 2, 44, 52]), Attribute::Unknown(UnknownAttribute { full: vec![48,2,44,52], partial: vec![48,2,44,52] }));
    }

    // upstream test: "sgr: Parser multiple"
    #[test]
    fn sgr_parser_multiple() {
        let mut parser = p(&[0, 38, 2, 40, 44, 52], &[]);
        assert_eq!(parser.next(), Some(Attribute::Unset));
        assert_eq!(parser.next(), Some(Attribute::DirectColorFg(Rgb { r: 40, g: 44, b: 52 })));
        assert_eq!(parser.next(), None);
        assert_eq!(parser.next(), None);
    }

    // upstream test: "sgr: unsupported with colon"
    #[test]
    fn sgr_unsupported_with_colon() {
        let mut parser = p(&[0, 4, 1], &[0]);
        assert_eq!(parser.next(), Some(Attribute::Unknown(UnknownAttribute { full: vec![0,4,1], partial: vec![0,4] })));
        assert_eq!(parser.next(), Some(Attribute::Bold));
        assert_eq!(parser.next(), None);
    }

    // upstream test: "sgr: unsupported with multiple colon"
    #[test]
    fn sgr_unsupported_with_multiple_colon() {
        let mut parser = p(&[0, 4, 2, 1], &[0, 1]);
        assert!(matches!(parser.next(), Some(Attribute::Unknown(_))));
        assert_eq!(parser.next(), Some(Attribute::Bold));
        assert_eq!(parser.next(), None);
    }

    // upstream test: "sgr: bold"
    #[test]
    fn sgr_bold() {
        assert_eq!(test_parse(&[1]), Attribute::Bold);
        assert_eq!(test_parse(&[22]), Attribute::ResetBold);
    }

    // upstream test: "sgr: italic"
    #[test]
    fn sgr_italic() {
        assert_eq!(test_parse(&[3]), Attribute::Italic);
        assert_eq!(test_parse(&[23]), Attribute::ResetItalic);
    }

    // upstream test: "sgr: underline"
    #[test]
    fn sgr_underline() {
        assert_eq!(test_parse(&[4]), Attribute::Underline(Underline::Single));
        assert_eq!(test_parse(&[24]), Attribute::Underline(Underline::None));
    }

    // upstream test: "sgr: underline styles"
    #[test]
    fn sgr_underline_styles() {
        assert_eq!(test_parse_colon(&[4, 2]), Attribute::Underline(Underline::Double));
        assert_eq!(test_parse_colon(&[4, 0]), Attribute::Underline(Underline::None));
        assert_eq!(test_parse_colon(&[4, 1]), Attribute::Underline(Underline::Single));
        assert_eq!(test_parse_colon(&[4, 3]), Attribute::Underline(Underline::Curly));
        assert_eq!(test_parse_colon(&[4, 4]), Attribute::Underline(Underline::Dotted));
        assert_eq!(test_parse_colon(&[4, 5]), Attribute::Underline(Underline::Dashed));
    }

    // upstream test: "sgr: underline style with more"
    #[test]
    fn sgr_underline_style_with_more() {
        let mut parser = p(&[4, 2, 1], &[0]);
        assert_eq!(parser.next(), Some(Attribute::Underline(Underline::Double)));
        assert_eq!(parser.next(), Some(Attribute::Bold));
        assert_eq!(parser.next(), None);
    }

    // upstream test: "sgr: underline style with too many colons"
    #[test]
    fn sgr_underline_style_with_too_many_colons() {
        let mut parser = p(&[4, 2, 3, 1], &[0, 1]);
        assert!(matches!(parser.next(), Some(Attribute::Unknown(_))));
        assert_eq!(parser.next(), Some(Attribute::Bold));
        assert_eq!(parser.next(), None);
    }

    // upstream test: "sgr: blink"
    #[test]
    fn sgr_blink() {
        assert_eq!(test_parse(&[5]), Attribute::Blink);
        assert_eq!(test_parse(&[6]), Attribute::Blink);
        assert_eq!(test_parse(&[25]), Attribute::ResetBlink);
    }

    // upstream test: "sgr: inverse"
    #[test]
    fn sgr_inverse() {
        assert_eq!(test_parse(&[7]), Attribute::Inverse);
        assert_eq!(test_parse(&[27]), Attribute::ResetInverse);
    }

    // upstream test: "sgr: strikethrough"
    #[test]
    fn sgr_strikethrough() {
        assert_eq!(test_parse(&[9]), Attribute::Strikethrough);
        assert_eq!(test_parse(&[29]), Attribute::ResetStrikethrough);
    }

    // upstream test: "sgr: 8 color"
    #[test]
    fn sgr_8_color() {
        let mut parser = p(&[31, 43, 90, 103], &[]);
        assert_eq!(parser.next(), Some(Attribute::Fg8(ColorName::Red)));
        assert_eq!(parser.next(), Some(Attribute::Bg8(ColorName::Yellow)));
        assert_eq!(parser.next(), Some(Attribute::BrightFg8(ColorName::BrightBlack)));
        assert_eq!(parser.next(), Some(Attribute::BrightBg8(ColorName::BrightYellow)));
    }

    // upstream test: "sgr: 256 color"
    #[test]
    fn sgr_256_color() {
        let mut parser = p(&[38, 5, 161, 48, 5, 236], &[]);
        assert_eq!(parser.next(), Some(Attribute::Fg256(161)));
        assert_eq!(parser.next(), Some(Attribute::Bg256(236)));
        assert_eq!(parser.next(), None);
    }

    // upstream test: "sgr: 256 color underline"
    #[test]
    fn sgr_256_color_underline() {
        let mut parser = p(&[58, 5, 9], &[]);
        assert_eq!(parser.next(), Some(Attribute::Underline256(9)));
        assert_eq!(parser.next(), None);
    }

    // upstream test: "sgr: 24-bit bg color"
    #[test]
    fn sgr_24_bit_bg_color() {
        assert_eq!(test_parse_colon(&[48, 2, 1, 2, 3]), Attribute::DirectColorBg(Rgb { r: 1, g: 2, b: 3 }));
    }

    // upstream test: "sgr: underline color"
    #[test]
    fn sgr_underline_color() {
        assert_eq!(test_parse_colon(&[58, 2, 1, 2, 3]), Attribute::UnderlineColor(Rgb { r: 1, g: 2, b: 3 }));
        assert_eq!(test_parse_colon(&[58, 2, 0, 1, 2, 3]), Attribute::UnderlineColor(Rgb { r: 1, g: 2, b: 3 }));
    }

    // upstream test: "sgr: reset underline color"
    #[test]
    fn sgr_reset_underline_color() {
        let mut parser = p(&[59], &[]);
        assert_eq!(parser.next(), Some(Attribute::ResetUnderlineColor));
    }

    // upstream test: "sgr: invisible"
    #[test]
    fn sgr_invisible() {
        let mut parser = p(&[8, 28], &[]);
        assert_eq!(parser.next(), Some(Attribute::Invisible));
        assert_eq!(parser.next(), Some(Attribute::ResetInvisible));
    }

    // upstream test: "sgr: underline, bg, and fg"
    #[test]
    fn sgr_underline_bg_and_fg() {
        let mut parser = p(&[4, 38, 2, 255, 247, 219, 48, 2, 242, 93, 147, 4], &[]);
        assert_eq!(parser.next(), Some(Attribute::Underline(Underline::Single)));
        assert_eq!(parser.next(), Some(Attribute::DirectColorFg(Rgb { r: 255, g: 247, b: 219 })));
        assert_eq!(parser.next(), Some(Attribute::DirectColorBg(Rgb { r: 242, g: 93, b: 147 })));
        assert_eq!(parser.next(), Some(Attribute::Underline(Underline::Single)));
    }

    // upstream test: "sgr: direct color fg missing color"
    #[test]
    fn sgr_direct_color_fg_missing_color() {
        let mut parser = p(&[38, 5], &[]);
        while parser.next().is_some() {}
    }

    // upstream test: "sgr: direct color bg missing color"
    #[test]
    fn sgr_direct_color_bg_missing_color() {
        let mut parser = p(&[48, 5], &[]);
        while parser.next().is_some() {}
    }

    // upstream test: "sgr: direct fg/bg/underline ignore optional color space"
    #[test]
    fn sgr_direct_fg_bg_underline_ignore_optional_color_space() {
        assert_eq!(test_parse_colon(&[38, 2, 0, 1, 2, 3]), Attribute::DirectColorFg(Rgb { r: 1, g: 2, b: 3 }));
        assert_eq!(test_parse_colon(&[48, 2, 0, 1, 2, 3]), Attribute::DirectColorBg(Rgb { r: 1, g: 2, b: 3 }));
        assert_eq!(test_parse_colon(&[58, 2, 0, 1, 2, 3]), Attribute::UnderlineColor(Rgb { r: 1, g: 2, b: 3 }));
        assert_eq!(test_parse(&[38, 2, 0, 1, 2, 3]), Attribute::DirectColorFg(Rgb { r: 0, g: 1, b: 2 }));
        assert_eq!(test_parse(&[48, 2, 0, 1, 2, 3]), Attribute::DirectColorBg(Rgb { r: 0, g: 1, b: 2 }));
        let mut parser = p(&[58, 2, 0, 1, 2, 3], &[]);
        assert_eq!(parser.next(), Some(Attribute::UnderlineColor(Rgb { r: 0, g: 1, b: 2 })));
    }

    // upstream test: "sgr: direct fg colon with too many colons"
    #[test]
    fn sgr_direct_fg_colon_with_too_many_colons() {
        let mut parser = p(&[38, 2, 0, 1, 2, 3, 4, 1], &[0, 1, 2, 3, 4, 5]);
        assert!(matches!(parser.next(), Some(Attribute::Unknown(_))));
        assert_eq!(parser.next(), Some(Attribute::Bold));
        assert_eq!(parser.next(), None);
    }

    // upstream test: "sgr: direct fg colon with colorspace and extra param"
    #[test]
    fn sgr_direct_fg_colon_with_colorspace_and_extra_param() {
        let mut parser = p(&[38, 2, 0, 1, 2, 3, 1], &[0, 1, 2, 3, 4]);
        assert_eq!(parser.next(), Some(Attribute::DirectColorFg(Rgb { r: 1, g: 2, b: 3 })));
        assert_eq!(parser.next(), Some(Attribute::Bold));
        assert_eq!(parser.next(), None);
    }

    // upstream test: "sgr: direct fg colon no colorspace and extra param"
    #[test]
    fn sgr_direct_fg_colon_no_colorspace_and_extra_param() {
        let mut parser = p(&[38, 2, 1, 2, 3, 1], &[0, 1, 2, 3]);
        assert_eq!(parser.next(), Some(Attribute::DirectColorFg(Rgb { r: 1, g: 2, b: 3 })));
        assert_eq!(parser.next(), Some(Attribute::Bold));
        assert_eq!(parser.next(), None);
    }

    // upstream test: "sgr: kakoune input"
    #[test]
    fn sgr_kakoune_input() {
        let mut parser = p(&[0, 4, 3, 38, 2, 175, 175, 215, 58, 2, 0, 190, 80, 70], &[1, 8, 9, 10, 11, 12]);
        assert_eq!(parser.next(), Some(Attribute::Unset));
        assert_eq!(parser.next(), Some(Attribute::Underline(Underline::Curly)));
        assert_eq!(parser.next(), Some(Attribute::DirectColorFg(Rgb { r: 175, g: 175, b: 215 })));
        assert_eq!(parser.next(), Some(Attribute::UnderlineColor(Rgb { r: 190, g: 80, b: 70 })));
    }

    // upstream test: "sgr: kakoune input issue underline, fg, and bg"
    #[test]
    fn sgr_kakoune_input_issue_underline_fg_and_bg() {
        let mut parser = p(&[4, 3, 38, 2, 51, 51, 51, 48, 2, 170, 170, 170, 58, 2, 255, 97, 136], &[0]);
        assert_eq!(parser.next(), Some(Attribute::Underline(Underline::Curly)));
        assert_eq!(parser.next(), Some(Attribute::DirectColorFg(Rgb { r: 51, g: 51, b: 51 })));
        assert_eq!(parser.next(), Some(Attribute::DirectColorBg(Rgb { r: 170, g: 170, b: 170 })));
        assert_eq!(parser.next(), Some(Attribute::UnderlineColor(Rgb { r: 255, g: 97, b: 136 })));
        assert_eq!(parser.next(), None);
    }

    // upstream test: "sgr: underline colon with trailing separator and short slice"
    #[test]
    fn sgr_underline_colon_with_trailing_separator_and_short_slice() {
        let mut parser = p(&[58, 4], &[0, 1]);
        assert!(matches!(parser.next(), Some(Attribute::Unknown(_))));
        assert!(matches!(parser.next(), Some(Attribute::Unknown(_))));
        assert_eq!(parser.next(), None);
    }
}
