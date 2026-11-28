// SPDX-License-Identifier: MIT
// Copyright (c) 2024 Mitchell Hashimoto, Ghostty contributors (MIT)
// Upstream: src/config/Config.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Value types from `src/config/Config.zig` (colors, repeatable values, maps).

use super::formatter::{format_entry, EntryFormatter, FormatEntry};
use super::string::CodepointIterator;
use super::{ParseError, Result};

/// Color represents a color using RGB.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColorC {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub fn cval(self) -> ColorC {
        ColorC { r: self.r, g: self.g, b: self.b }
    }

    /// Parse a hex color (`#RGB`, `#RRGGBB`, with optional `#`) or a named
    /// color, mirroring `terminal.color.RGB.parse`.
    pub fn parse_cli(input: Option<&str>) -> Result<Color> {
        let input = input.ok_or(ParseError::ValueRequired)?;
        let trimmed = input.trim();
        let hex = trimmed.strip_prefix('#').unwrap_or(trimmed);
        if (hex.len() == 3 || hex.len() == 6) && hex.bytes().all(|c| c.is_ascii_hexdigit()) {
            let expand = |c: char| -> u8 { c.to_digit(16).unwrap() as u8 };
            if hex.len() == 3 {
                let chars: Vec<char> = hex.chars().collect();
                return Ok(Color {
                    r: expand(chars[0]) * 17,
                    g: expand(chars[1]) * 17,
                    b: expand(chars[2]) * 17,
                });
            }
            let r = u8::from_str_radix(&hex[0..2], 16).unwrap();
            let g = u8::from_str_radix(&hex[2..4], 16).unwrap();
            let b = u8::from_str_radix(&hex[4..6], 16).unwrap();
            return Ok(Color { r, g, b });
        }
        let named = match trimmed {
            "black" => (0, 0, 0),
            "white" => (255, 255, 255),
            "red" => (255, 0, 0),
            "green" => (0, 255, 0),
            "blue" => (0, 0, 255),
            "yellow" => (255, 255, 0),
            "cyan" => (0, 255, 255),
            "magenta" => (255, 0, 255),
            _ => return Err(ParseError::InvalidValue),
        };
        Ok(Color { r: named.0, g: named.1, b: named.2 })
    }

    pub fn format_buf(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    pub fn format_entry(self, formatter: &mut EntryFormatter<'_>) {
        format_entry(formatter.name, &self.format_buf(), formatter.writer);
    }
}

impl FormatEntry for Color {
    fn format_entry(&self, f: &mut EntryFormatter<'_>) {
        Color::format_entry(*self, f);
    }
}

/// Colors that can also reference special terminal colors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalColor {
    Color(Color),
    CellForeground,
    CellBackground,
}

impl TerminalColor {
    pub fn parse_cli(input: Option<&str>) -> Result<TerminalColor> {
        let input = input.ok_or(ParseError::ValueRequired)?;
        match input {
            "cell-foreground" => Ok(TerminalColor::CellForeground),
            "cell-background" => Ok(TerminalColor::CellBackground),
            _ => Ok(TerminalColor::Color(Color::parse_cli(Some(input))?)),
        }
    }

    pub fn format_entry(self, formatter: &mut EntryFormatter<'_>) {
        match self {
            TerminalColor::Color(color) => color.format_entry(formatter),
            TerminalColor::CellForeground => {
                format_entry(formatter.name, &"cell-foreground", formatter.writer)
            }
            TerminalColor::CellBackground => {
                format_entry(formatter.name, &"cell-background", formatter.writer)
            }
        }
    }
}

impl FormatEntry for TerminalColor {
    fn format_entry(&self, f: &mut EntryFormatter<'_>) {
        TerminalColor::format_entry(*self, f);
    }
}

/// Colors usable for bold text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoldColor {
    Color(Color),
    Bright,
}

impl Default for BoldColor {
    fn default() -> Self {
        BoldColor::Color(Color { r: 255, g: 255, b: 255 })
    }
}

impl BoldColor {
    pub fn parse_cli(input: Option<&str>) -> Result<BoldColor> {
        let input = input.ok_or(ParseError::ValueRequired)?;
        if input == "bright" {
            Ok(BoldColor::Bright)
        } else {
            Ok(BoldColor::Color(Color::parse_cli(Some(input))?))
        }
    }

    pub fn format_entry(self, formatter: &mut EntryFormatter<'_>) {
        match self {
            BoldColor::Color(color) => color.format_entry(formatter),
            BoldColor::Bright => format_entry(formatter.name, &"bright", formatter.writer),
        }
    }
}

impl FormatEntry for BoldColor {
    fn format_entry(&self, f: &mut EntryFormatter<'_>) {
        BoldColor::format_entry(*self, f);
    }
}

/// A comma-separated list of up to 64 colors.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ColorList {
    pub colors: Vec<Color>,
}

impl ColorList {
    pub fn parse_cli(&mut self, input: Option<&str>) -> Result<()> {
        let input = input.ok_or(ParseError::ValueRequired)?;
        if input.is_empty() {
            return Err(ParseError::ValueRequired);
        }
        self.colors.clear();
        for raw in input.split(',') {
            if self.colors.len() >= 64 {
                return Err(ParseError::InvalidValue);
            }
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return Err(ParseError::InvalidValue);
            }
            self.colors.push(Color::parse_cli(Some(trimmed))?);
        }
        if self.colors.is_empty() {
            return Err(ParseError::InvalidValue);
        }
        Ok(())
    }

    pub fn format_entry(&self, formatter: &mut EntryFormatter<'_>) {
        if self.colors.is_empty() {
            format_entry(formatter.name, &(), formatter.writer);
            return;
        }
        let joined: Vec<String> = self.colors.iter().map(|c| c.format_buf()).collect();
        format_entry(formatter.name, &joined.join(","), formatter.writer);
    }
}

impl FormatEntry for ColorList {
    fn format_entry(&self, f: &mut EntryFormatter<'_>) {
        ColorList::format_entry(self, f);
    }
}

/// The 256-color palette. Index 0 defaults to Ghostty's `#1d1f21`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Palette {
    pub value: Vec<Color>,
    pub mask: Vec<bool>,
}

impl Default for Palette {
    fn default() -> Self {
        let mut value = vec![Color { r: 0, g: 0, b: 0 }; 256];
        value[0] = Color { r: 0x1d, g: 0x1f, b: 0x21 };
        Self {
            value,
            mask: vec![false; 256],
        }
    }
}

impl Palette {
    pub fn parse_cli(&mut self, input: Option<&str>) -> Result<()> {
        let input = input.ok_or(ParseError::ValueRequired)?;
        let idx = input.find('=').ok_or(ParseError::InvalidValue)?;
        let index_str = input[..idx].trim();
        let color_str = input[idx + 1..].trim();
        let index = parse_index(index_str)?;
        if index >= 256 {
            return Err(ParseError::Overflow);
        }
        let color = Color::parse_cli(Some(color_str))?;
        self.value[index] = color;
        self.mask[index] = true;
        Ok(())
    }

    pub fn format_entry(&self, formatter: &mut EntryFormatter<'_>) {
        for (k, color) in self.value.iter().enumerate() {
            let line = format!("{}={}", k, color.format_buf());
            format_entry(formatter.name, &line, formatter.writer);
        }
    }
}

fn parse_index(input: &str) -> Result<usize> {
    let (radix, digits) = if let Some(rest) = input.strip_prefix("0x") {
        (16, rest)
    } else if let Some(rest) = input.strip_prefix("0o") {
        (8, rest)
    } else if let Some(rest) = input.strip_prefix("0b") {
        (2, rest)
    } else {
        (10, input)
    };
    usize::from_str_radix(digits, radix).map_err(|_| ParseError::InvalidValue)
}

impl FormatEntry for Palette {
    fn format_entry(&self, f: &mut EntryFormatter<'_>) {
        Palette::format_entry(self, f);
    }
}

/// Repeatable string list (append, empty resets, optional overwrite).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RepeatableString {
    pub list: Vec<String>,
    pub overwrite_next: bool,
}

impl RepeatableString {
    pub fn parse_cli(&mut self, input: Option<&str>) -> Result<()> {
        let value = input.ok_or(ParseError::ValueRequired)?;
        if value.is_empty() {
            self.list.clear();
            return Ok(());
        }
        if self.overwrite_next {
            self.list.clear();
            self.overwrite_next = false;
        }
        self.list.push(value.to_string());
        Ok(())
    }

    pub fn count(&self) -> usize {
        self.list.len()
    }

    pub fn format_entry(&self, formatter: &mut EntryFormatter<'_>) {
        if self.list.is_empty() {
            format_entry(formatter.name, &(), formatter.writer);
            return;
        }
        for value in &self.list {
            format_entry(formatter.name, value, formatter.writer);
        }
    }
}

impl FormatEntry for RepeatableString {
    fn format_entry(&self, f: &mut EntryFormatter<'_>) {
        RepeatableString::format_entry(self, f);
    }
}

/// Parsed codepoints for word-boundary characters (always starts with NUL).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SelectionWordChars {
    pub codepoints: Vec<u32>,
}

impl SelectionWordChars {
    pub fn parse_cli(&mut self, input: Option<&str>) -> Result<()> {
        let value = input.ok_or(ParseError::ValueRequired)?;
        self.parse_cli_bytes(value.as_bytes())
    }

    pub fn parse_cli_bytes(&mut self, value: &[u8]) -> Result<()> {
        let mut codepoints = vec![0u32];
        let mut it = CodepointIterator::new(value);
        while let Some(cp) = it.next().map_err(|_| ParseError::InvalidValue)? {
            codepoints.push(cp);
        }
        self.codepoints = codepoints;
        Ok(())
    }

    pub fn format_entry(&self, formatter: &mut EntryFormatter<'_>) {
        let mut out = String::new();
        for cp in self.codepoints.iter().skip(1) {
            if let Some(ch) = char::from_u32(*cp) {
                out.push(ch);
            }
        }
        format_entry(formatter.name, &out, formatter.writer);
    }
}

impl FormatEntry for SelectionWordChars {
    fn format_entry(&self, f: &mut EntryFormatter<'_>) {
        SelectionWordChars::format_entry(self, f);
    }
}

/// A repeatable font variation axis (`id=value`).
#[derive(Debug, Clone, PartialEq)]
pub struct FontVariation {
    pub id: String,
    pub value: f64,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RepeatableFontVariation {
    pub list: Vec<FontVariation>,
}

impl RepeatableFontVariation {
    pub fn parse_cli(&mut self, input: Option<&str>) -> Result<()> {
        let input = input.ok_or(ParseError::ValueRequired)?;
        let idx = input.find('=').ok_or(ParseError::InvalidValue)?;
        let key = input[..idx].trim();
        let value = input[idx + 1..].trim();
        if key.len() != 4 {
            return Err(ParseError::InvalidValue);
        }
        let value = value.parse::<f64>().map_err(|_| ParseError::InvalidValue)?;
        self.list.push(FontVariation { id: key.to_string(), value });
        Ok(())
    }

    pub fn format_entry(&self, formatter: &mut EntryFormatter<'_>) {
        if self.list.is_empty() {
            format_entry(formatter.name, &(), formatter.writer);
            return;
        }
        for item in &self.list {
            let line = format!("{}={}", item.id, item.value);
            format_entry(formatter.name, &line, formatter.writer);
        }
    }
}

impl FormatEntry for RepeatableFontVariation {
    fn format_entry(&self, f: &mut EntryFormatter<'_>) {
        RepeatableFontVariation::format_entry(self, f);
    }
}

/// Working directory configuration value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkingDirectory {
    Home,
    Inherit,
    Path(String),
}

impl WorkingDirectory {
    pub fn parse_cli(&mut self, input: Option<&str>) -> Result<()> {
        let mut input = input.ok_or(ParseError::ValueRequired)?;
        input = input.trim();
        if input.is_empty() {
            return Err(ParseError::ValueRequired);
        }
        if input.len() >= 2 && input.starts_with('"') && input.ends_with('"') {
            input = &input[1..input.len() - 1];
        }
        *self = match input {
            "home" => WorkingDirectory::Home,
            "inherit" => WorkingDirectory::Inherit,
            path => WorkingDirectory::Path(path.to_string()),
        };
        Ok(())
    }

    pub fn finalize(&mut self) {
        if let WorkingDirectory::Path(path) = self {
            if let Some(rest) = path.strip_prefix("~/") {
                if let Ok(home) = std::env::var("HOME") {
                    *path = format!("{}/{}", home.trim_end_matches('/'), rest);
                }
            }
        }
    }

    pub fn value(&self) -> Option<&str> {
        match self {
            WorkingDirectory::Path(path) => Some(path),
            _ => None,
        }
    }

    pub fn format_entry(&self, formatter: &mut EntryFormatter<'_>) {
        let value = match self {
            WorkingDirectory::Home => "home",
            WorkingDirectory::Inherit => "inherit",
            WorkingDirectory::Path(path) => path,
        };
        format_entry(formatter.name, &value, formatter.writer);
    }
}

impl FormatEntry for WorkingDirectory {
    fn format_entry(&self, f: &mut EntryFormatter<'_>) {
        WorkingDirectory::format_entry(self, f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "parseCLI hex" (Color)
    #[test]
    fn color_parse_cli_hex() {
        assert_eq!(Color::parse_cli(Some("#000000")).unwrap(), Color { r: 0, g: 0, b: 0 });
        assert_eq!(Color::parse_cli(Some("#0A0B0C")).unwrap(), Color { r: 10, g: 11, b: 12 });
        assert_eq!(Color::parse_cli(Some("0A0B0C")).unwrap(), Color { r: 10, g: 11, b: 12 });
        assert_eq!(Color::parse_cli(Some("FFFFFF")).unwrap(), Color { r: 255, g: 255, b: 255 });
        assert_eq!(Color::parse_cli(Some("FFF")).unwrap(), Color { r: 255, g: 255, b: 255 });
        assert_eq!(Color::parse_cli(Some("#345")).unwrap(), Color { r: 51, g: 68, b: 85 });
    }

    // upstream test: "parseCLI from name"
    #[test]
    fn color_parse_cli_from_name() {
        assert_eq!(Color::parse_cli(Some("black")).unwrap(), Color { r: 0, g: 0, b: 0 });
    }

    // upstream test: "formatConfig" (Color)
    #[test]
    fn color_format_config() {
        let mut buf = String::new();
        Color { r: 10, g: 11, b: 12 }.format_entry(&mut EntryFormatter::new("a", &mut buf));
        assert_eq!(buf, "a = #0a0b0c\n");
    }

    // upstream test: "parseCLI with whitespace"
    #[test]
    fn color_parse_cli_with_whitespace() {
        assert_eq!(Color::parse_cli(Some(" #AABBCC   ")).unwrap(), Color { r: 0xaa, g: 0xbb, b: 0xcc });
        assert_eq!(Color::parse_cli(Some("  black ")).unwrap(), Color { r: 0, g: 0, b: 0 });
    }

    // upstream test: "parseCLI" (TerminalColor)
    #[test]
    fn terminal_color_parse_cli() {
        assert_eq!(
            TerminalColor::parse_cli(Some("#4e2a84")).unwrap(),
            TerminalColor::Color(Color { r: 78, g: 42, b: 132 })
        );
        assert_eq!(
            TerminalColor::parse_cli(Some("black")).unwrap(),
            TerminalColor::Color(Color { r: 0, g: 0, b: 0 })
        );
        assert_eq!(TerminalColor::parse_cli(Some("cell-foreground")).unwrap(), TerminalColor::CellForeground);
        assert_eq!(TerminalColor::parse_cli(Some("cell-background")).unwrap(), TerminalColor::CellBackground);
        assert!(matches!(TerminalColor::parse_cli(Some("a")), Err(ParseError::InvalidValue)));
    }

    // upstream test: "formatConfig" (TerminalColor)
    #[test]
    fn terminal_color_format_config() {
        let mut buf = String::new();
        TerminalColor::CellForeground.format_entry(&mut EntryFormatter::new("a", &mut buf));
        assert_eq!(buf, "a = cell-foreground\n");
    }

    // upstream test: "parseCLI" (BoldColor)
    #[test]
    fn bold_color_parse_cli() {
        assert_eq!(
            BoldColor::parse_cli(Some("#4e2a84")).unwrap(),
            BoldColor::Color(Color { r: 78, g: 42, b: 132 })
        );
        assert_eq!(BoldColor::parse_cli(Some("black")).unwrap(), BoldColor::Color(Color { r: 0, g: 0, b: 0 }));
        assert_eq!(BoldColor::parse_cli(Some("bright")).unwrap(), BoldColor::Bright);
        assert!(matches!(BoldColor::parse_cli(Some("a")), Err(ParseError::InvalidValue)));
    }

    // upstream test: "formatConfig" (BoldColor)
    #[test]
    fn bold_color_format_config() {
        let mut buf = String::new();
        BoldColor::Bright.format_entry(&mut EntryFormatter::new("a", &mut buf));
        assert_eq!(buf, "a = bright\n");
    }

    // upstream test: "parseCLI" (ColorList)
    #[test]
    fn color_list_parse_cli() {
        let mut p = ColorList::default();
        p.parse_cli(Some("black,white")).unwrap();
        assert_eq!(p.colors.len(), 2);
        p.parse_cli(Some("black, white")).unwrap();
        assert_eq!(p.colors.len(), 2);
        p.parse_cli(Some("black , white")).unwrap();
        assert_eq!(p.colors.len(), 2);
        p.parse_cli(Some(" black , white ")).unwrap();
        assert_eq!(p.colors.len(), 2);
        assert!(matches!(p.parse_cli(None), Err(ParseError::ValueRequired)));
        assert!(matches!(p.parse_cli(Some(" ")), Err(ParseError::InvalidValue)));
    }

    // upstream test: "format" (ColorList)
    #[test]
    fn color_list_format() {
        let mut p = ColorList::default();
        p.parse_cli(Some("black,white")).unwrap();
        let mut buf = String::new();
        p.format_entry(&mut EntryFormatter::new("a", &mut buf));
        assert_eq!(buf, "a = #000000,#ffffff\n");
    }

    // upstream test: "clone" (ColorList)
    #[test]
    fn color_list_clone() {
        let mut source = ColorList::default();
        source.parse_cli(Some("#ff0000,#00ff00,#0000ff")).unwrap();
        let cloned = source.clone();
        assert_eq!(source, cloned);
    }

    // upstream test: "parseCLI" (Palette)
    #[test]
    fn palette_parse_cli() {
        let mut p = Palette::default();
        p.parse_cli(Some("0=#AABBCC")).unwrap();
        assert_eq!(p.value[0], Color { r: 0xaa, g: 0xbb, b: 0xcc });
        assert!(p.mask[0]);
        assert!(!p.mask[1]);
    }

    // upstream test: "parseCLI base"
    #[test]
    fn palette_parse_cli_base() {
        let mut p = Palette::default();
        p.parse_cli(Some("0b1=#014589")).unwrap();
        p.parse_cli(Some("0o7=#234567")).unwrap();
        p.parse_cli(Some("0xF=#ABCDEF")).unwrap();
        assert_eq!(p.value[1], Color { r: 0x01, g: 0x45, b: 0x89 });
        assert_eq!(p.value[7], Color { r: 0x23, g: 0x45, b: 0x67 });
        assert_eq!(p.value[15], Color { r: 0xab, g: 0xcd, b: 0xef });
        assert!(p.mask[1] && p.mask[7] && p.mask[15]);
        assert!(!p.mask[0] && !p.mask[2]);
    }

    // upstream test: "parseCLI overflow"
    #[test]
    fn palette_parse_cli_overflow() {
        let mut p = Palette::default();
        assert!(matches!(p.parse_cli(Some("256=#AABBCC")), Err(ParseError::Overflow)));
        assert_eq!(p.mask.iter().filter(|v| **v).count(), 0);
    }

    // upstream test: "formatConfig" (Palette)
    #[test]
    fn palette_format_config() {
        let list = Palette::default();
        let mut buf = String::new();
        list.format_entry(&mut EntryFormatter::new("a", &mut buf));
        assert_eq!(&buf[..14], "a = 0=#1d1f21\n");
    }

    // upstream test: "parseCLI with whitespace" (Palette)
    #[test]
    fn palette_parse_cli_with_whitespace() {
        let mut p = Palette::default();
        p.parse_cli(Some("0 =  #AABBCC")).unwrap();
        p.parse_cli(Some(" 1= #DDEEFF    ")).unwrap();
        p.parse_cli(Some("  2  =  #123456 ")).unwrap();
        assert_eq!(p.value[0], Color { r: 0xaa, g: 0xbb, b: 0xcc });
        assert_eq!(p.value[1], Color { r: 0xdd, g: 0xee, b: 0xff });
        assert_eq!(p.value[2], Color { r: 0x12, g: 0x34, b: 0x56 });
        assert!(p.mask[0] && p.mask[1] && p.mask[2] && !p.mask[3]);
    }

    // upstream test: "parseCLI" (RepeatableString)
    #[test]
    fn repeatable_string_parse_cli() {
        let mut list = RepeatableString::default();
        list.parse_cli(Some("A")).unwrap();
        list.parse_cli(Some("B")).unwrap();
        assert_eq!(list.count(), 2);
        list.parse_cli(Some("")).unwrap();
        assert_eq!(list.count(), 0);
    }

    // upstream test: "parseCLI overwrite"
    #[test]
    fn repeatable_string_parse_cli_overwrite() {
        let mut list = RepeatableString::default();
        list.parse_cli(Some("A")).unwrap();
        list.overwrite_next = true;
        list.parse_cli(Some("B")).unwrap();
        assert_eq!(list.count(), 1);
        list.parse_cli(Some("C")).unwrap();
        assert_eq!(list.count(), 2);
    }

    // upstream test: "formatConfig empty"
    #[test]
    fn repeatable_string_format_config_empty() {
        let list = RepeatableString::default();
        let mut buf = String::new();
        list.format_entry(&mut EntryFormatter::new("a", &mut buf));
        assert_eq!(buf, "a = \n");
    }

    // upstream test: "formatConfig single item"
    #[test]
    fn repeatable_string_format_config_single_item() {
        let mut list = RepeatableString::default();
        list.parse_cli(Some("A")).unwrap();
        let mut buf = String::new();
        list.format_entry(&mut EntryFormatter::new("a", &mut buf));
        assert_eq!(buf, "a = A\n");
    }

    // upstream test: "formatConfig multiple items"
    #[test]
    fn repeatable_string_format_config_multiple_items() {
        let mut list = RepeatableString::default();
        list.parse_cli(Some("A")).unwrap();
        list.parse_cli(Some("B")).unwrap();
        let mut buf = String::new();
        list.format_entry(&mut EntryFormatter::new("a", &mut buf));
        assert_eq!(buf, "a = A\na = B\n");
    }

    // upstream test: "parseCLI" (SelectionWordChars)
    #[test]
    fn selection_word_chars_parse_cli() {
        let mut chars = SelectionWordChars::default();
        chars.parse_cli(Some(" \t;,")).unwrap();
        assert_eq!(chars.codepoints, vec![0, ' ' as u32, '\t' as u32, ';' as u32, ',' as u32]);
    }

    // upstream test: "parseCLI escape sequences"
    #[test]
    fn selection_word_chars_parse_cli_escape_sequences() {
        let mut chars = SelectionWordChars::default();
        chars.parse_cli(Some(" \\t;,")).unwrap();
        assert_eq!(chars.codepoints, vec![0, ' ' as u32, '\t' as u32, ';' as u32, ',' as u32]);
    }

    // upstream test: "parseCLI backslash escape"
    #[test]
    fn selection_word_chars_parse_cli_backslash_escape() {
        let mut chars = SelectionWordChars::default();
        chars.parse_cli(Some("\\\\;")).unwrap();
        assert_eq!(chars.codepoints, vec![0, '\\' as u32, ';' as u32]);
    }

    // upstream test: "parseCLI unicode escape"
    #[test]
    fn selection_word_chars_parse_cli_unicode_escape() {
        let mut chars = SelectionWordChars::default();
        chars.parse_cli(Some("\\u{2502};")).unwrap();
        assert_eq!(chars.codepoints, vec![0, 0x2502, ';' as u32]);
    }

    // upstream test: "parseCLI truncated UTF-8"
    #[test]
    fn selection_word_chars_parse_cli_truncated_utf8() {
        let cases: [&[u8]; 6] = [
            b"\xc2", b"\xe2", b"\xe2\x94", b"\xf0", b"\xf0\x9f", b"\xf0\x9f\x98",
        ];
        for input in cases {
            let mut chars = SelectionWordChars::default();
            assert!(matches!(chars.parse_cli_bytes(input), Err(ParseError::InvalidValue)));
        }
    }

    // upstream test: "parseCLI" (RepeatableFontVariation)
    #[test]
    fn repeatable_font_variation_parse_cli() {
        let mut list = RepeatableFontVariation::default();
        list.parse_cli(Some("wght=200")).unwrap();
        list.parse_cli(Some("slnt=-15")).unwrap();
        assert_eq!(list.list.len(), 2);
        assert_eq!(list.list[0], FontVariation { id: "wght".into(), value: 200.0 });
        assert_eq!(list.list[1], FontVariation { id: "slnt".into(), value: -15.0 });
    }

    // upstream test: "parseCLI with whitespace"
    #[test]
    fn repeatable_font_variation_parse_cli_with_whitespace() {
        let mut list = RepeatableFontVariation::default();
        list.parse_cli(Some("wght =200")).unwrap();
        list.parse_cli(Some("slnt= -15")).unwrap();
        assert_eq!(list.list.len(), 2);
        assert_eq!(list.list[0], FontVariation { id: "wght".into(), value: 200.0 });
        assert_eq!(list.list[1], FontVariation { id: "slnt".into(), value: -15.0 });
    }

    // upstream test: "formatConfig single"
    #[test]
    fn repeatable_font_variation_format_config_single() {
        let mut list = RepeatableFontVariation::default();
        list.parse_cli(Some("wght = 200")).unwrap();
        let mut buf = String::new();
        list.format_entry(&mut EntryFormatter::new("a", &mut buf));
        assert_eq!(buf, "a = wght=200\n");
    }

    // upstream test: "WorkingDirectory parseCLI"
    #[test]
    fn working_directory_parse_cli() {
        let mut wd = WorkingDirectory::Inherit;
        wd.parse_cli(Some("inherit")).unwrap();
        assert_eq!(wd, WorkingDirectory::Inherit);
        wd.parse_cli(Some("home")).unwrap();
        assert_eq!(wd, WorkingDirectory::Home);
        wd.parse_cli(Some("~/projects/ghostty")).unwrap();
        assert_eq!(wd, WorkingDirectory::Path("~/projects/ghostty".into()));
        wd.parse_cli(Some("\"/tmp path\"")).unwrap();
        assert_eq!(wd, WorkingDirectory::Path("/tmp path".into()));
    }

    // upstream test: "WorkingDirectory finalize"
    #[test]
    fn working_directory_finalize() {
        let mut wd = WorkingDirectory::Path("~/projects/ghostty".into());
        wd.finalize();
        let expected = match std::env::var("HOME") {
            Ok(home) => format!("{}/projects/ghostty", home.trim_end_matches('/')),
            Err(_) => "~/projects/ghostty".to_string(),
        };
        assert_eq!(wd.value().unwrap(), expected);
    }
}
