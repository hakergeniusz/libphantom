// SPDX-License-Identifier: MIT
// Copyright (c) 2024 Mitchell Hashimoto, Ghostty contributors (MIT)
// Upstream: src/config/Config.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! More value types from `src/config/Config.zig` (maps, sizes, durations).

use super::formatter::{format_entry, EntryFormatter, FormatEntry};
use super::{args, ParseError, Result};

/// Parses lists of Unicode codepoint ranges such as
/// `U+1234`, `U+1234-5678`, `U+1234,U+5678`.
#[derive(Debug)]
pub struct UnicodeRangeParser<'a> {
    pub input: &'a [u8],
    pub i: usize,
}

impl<'a> UnicodeRangeParser<'a> {
    pub fn new(input: &'a str) -> Self {
        Self { input: input.as_bytes(), i: 0 }
    }

    fn eof(&self) -> bool {
        self.i >= self.input.len()
    }

    fn consume_whitespace(&mut self) {
        while !self.eof() && matches!(self.input[self.i], b' ' | b'\t') {
            self.i += 1;
        }
    }

    fn parse_codepoint(&mut self) -> Result<u32> {
        if self.eof() || self.input[self.i] != b'U' {
            return Err(ParseError::InvalidValue);
        }
        self.i += 1;
        if self.eof() || self.input[self.i] != b'+' {
            return Err(ParseError::InvalidValue);
        }
        self.i += 1;
        let start = self.i;
        while !self.eof() && self.input[self.i].is_ascii_hexdigit() {
            self.i += 1;
        }
        if start == self.i {
            return Err(ParseError::InvalidValue);
        }
        let text = std::str::from_utf8(&self.input[start..self.i])
            .map_err(|_| ParseError::InvalidValue)?;
        u32::from_str_radix(text, 16).map_err(|_| ParseError::InvalidValue)
    }

    pub fn next(&mut self) -> Result<Option<[u32; 2]>> {
        if self.eof() {
            return Ok(None);
        }
        let start = self.parse_codepoint()?;
        if self.eof() {
            return Ok(Some([start, start]));
        }
        self.consume_whitespace();
        if self.eof() {
            return Err(ParseError::InvalidValue);
        }
        match self.input[self.i] {
            b',' => {
                self.i += 1;
                self.consume_whitespace();
                if self.eof() {
                    return Err(ParseError::InvalidValue);
                }
                Ok(Some([start, start]))
            }
            b'-' => {
                self.i += 1;
                self.consume_whitespace();
                if self.eof() {
                    return Err(ParseError::InvalidValue);
                }
                let end = self.parse_codepoint()?;
                self.consume_whitespace();
                if !self.eof() && self.input[self.i] != b',' {
                    return Err(ParseError::InvalidValue);
                }
                if !self.eof() {
                    self.i += 1;
                }
                self.consume_whitespace();
                if start > end {
                    return Err(ParseError::InvalidValue);
                }
                Ok(Some([start, end]))
            }
            _ => Err(ParseError::InvalidValue),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodepointMapEntry {
    pub range: [u32; 2],
    pub family: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RepeatableCodepointMap {
    pub entries: Vec<CodepointMapEntry>,
}

impl RepeatableCodepointMap {
    pub fn parse_cli(&mut self, input: Option<&str>) -> Result<()> {
        let input = input.ok_or(ParseError::ValueRequired)?;
        let idx = input.find('=').ok_or(ParseError::InvalidValue)?;
        let key = input[..idx].trim();
        let value = input[idx + 1..].trim().to_string();
        let mut parser = UnicodeRangeParser::new(key);
        while let Some(range) = parser.next()? {
            self.entries.push(CodepointMapEntry { range, family: value.clone() });
        }
        Ok(())
    }

    pub fn format_entry(&self, formatter: &mut EntryFormatter<'_>) {
        if self.entries.is_empty() {
            format_entry(formatter.name, &(), formatter.writer);
            return;
        }
        for entry in &self.entries {
            let value = if entry.range[0] == entry.range[1] {
                format!("U+{:04X}={}", entry.range[0], entry.family)
            } else {
                format!("U+{:04X}-U+{:04X}={}", entry.range[0], entry.range[1], entry.family)
            };
            format_entry(formatter.name, &value, formatter.writer);
        }
    }
}

impl FormatEntry for RepeatableCodepointMap {
    fn format_entry(&self, f: &mut EntryFormatter<'_>) {
        RepeatableCodepointMap::format_entry(self, f);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Replacement {
    Codepoint(u32),
    String(String),
}

impl Default for Replacement {
    fn default() -> Self {
        Replacement::String(String::new())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClipboardCodepointMapEntry {
    pub range: [u32; 2],
    pub replacement: Replacement,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RepeatableClipboardCodepointMap {
    pub entries: Vec<ClipboardCodepointMapEntry>,
}

impl RepeatableClipboardCodepointMap {
    pub fn parse_cli(&mut self, input: Option<&str>) -> Result<()> {
        let input = input.ok_or(ParseError::ValueRequired)?;
        let idx = input.find('=').ok_or(ParseError::InvalidValue)?;
        let key = input[..idx].trim();
        let value = input[idx + 1..].trim();
        let replacement = if let Some(cp) = value.strip_prefix("U+") {
            let cp = u32::from_str_radix(cp, 16).map_err(|_| ParseError::InvalidValue)?;
            Replacement::Codepoint(cp)
        } else {
            Replacement::String(value.to_string())
        };
        let mut parser = UnicodeRangeParser::new(key);
        while let Some(range) = parser.next()? {
            self.entries.push(ClipboardCodepointMapEntry {
                range,
                replacement: replacement.clone(),
            });
        }
        Ok(())
    }

    pub fn format_entry(&self, formatter: &mut EntryFormatter<'_>) {
        if self.entries.is_empty() {
            format_entry(formatter.name, &(), formatter.writer);
            return;
        }
        for entry in &self.entries {
            let value = match &entry.replacement {
                Replacement::Codepoint(cp) => format!("U+{:04X}", cp),
                Replacement::String(s) => s.clone(),
            };
            let line = if entry.range[0] == entry.range[1] {
                format!("U+{:04X}={}", entry.range[0], value)
            } else {
                format!("U+{:04X}-U+{:04X}={}", entry.range[0], entry.range[1], value)
            };
            format_entry(formatter.name, &line, formatter.writer);
        }
    }
}

impl FormatEntry for RepeatableClipboardCodepointMap {
    fn format_entry(&self, f: &mut EntryFormatter<'_>) {
        RepeatableClipboardCodepointMap::format_entry(self, f);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FontStyle {
    Default,
    False,
    Name(String),
}

impl FontStyle {
    pub fn parse_cli(&mut self, input: Option<&str>) -> Result<()> {
        let value = input.ok_or(ParseError::ValueRequired)?;
        *self = match value {
            "default" => FontStyle::Default,
            "false" => FontStyle::False,
            name => FontStyle::Name(name.to_string()),
        };
        Ok(())
    }

    pub fn name_value(&self) -> Option<&str> {
        match self {
            FontStyle::Name(name) => Some(name),
            _ => None,
        }
    }

    pub fn format_entry(&self, formatter: &mut EntryFormatter<'_>) {
        let value = match self {
            FontStyle::Default => "default",
            FontStyle::False => "false",
            FontStyle::Name(name) => name,
        };
        format_entry(formatter.name, &value, formatter.writer);
    }
}

impl FormatEntry for FontStyle {
    fn format_entry(&self, f: &mut EntryFormatter<'_>) {
        FontStyle::format_entry(self, f);
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MouseScrollMultiplier {
    pub precision: f64,
    pub discrete: f64,
}

impl Default for MouseScrollMultiplier {
    fn default() -> Self {
        Self { precision: 1.0, discrete: 3.0 }
    }
}

impl MouseScrollMultiplier {
    pub fn parse_cli(&mut self, input: Option<&str>) -> Result<()> {
        let input = input.ok_or(ParseError::ValueRequired)?;
        if !input.contains(':') && !input.contains(',') {
            let v = input.parse::<f64>().map_err(|_| ParseError::InvalidValue)?;
            *self = Self { precision: v, discrete: v };
            return Ok(());
        }
        let fields = args::parse_comma_fields(input).map_err(|_| ParseError::InvalidValue)?;
        let mut result = *self;
        for (key, value) in fields {
            let parsed = value.parse::<f64>().map_err(|_| ParseError::InvalidValue)?;
            match key.as_str() {
                "precision" => result.precision = parsed,
                "discrete" => result.discrete = parsed,
                _ => return Err(ParseError::InvalidValue),
            }
        }
        *self = result;
        Ok(())
    }

    pub fn format_entry(self, formatter: &mut EntryFormatter<'_>) {
        let value = format!("precision:{},discrete:{}", self.precision, self.discrete);
        format_entry(formatter.name, &value, formatter.writer);
    }
}

impl FormatEntry for MouseScrollMultiplier {
    fn format_entry(&self, f: &mut EntryFormatter<'_>) {
        MouseScrollMultiplier::format_entry(*self, f);
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Size {
    Percentage(f32),
    Pixels(u32),
}

impl Size {
    fn parse(input: &str) -> Result<Size> {
        if input.is_empty() {
            return Err(ParseError::ValueRequired);
        }
        if let Some(rest) = input.strip_suffix("px") {
            let v = rest.parse::<u32>().map_err(|_| ParseError::InvalidValue)?;
            return Ok(Size::Pixels(v));
        }
        if let Some(rest) = input.strip_suffix('%') {
            let v = rest.parse::<f32>().map_err(|_| ParseError::InvalidValue)?;
            if v < 0.0 {
                return Err(ParseError::InvalidValue);
            }
            return Ok(Size::Percentage(v));
        }
        Err(ParseError::MissingUnit)
    }

    fn to_pixels(self, parent: u32) -> u32 {
        match self {
            Size::Percentage(v) => (v / 100.0 * parent as f32) as u32,
            Size::Pixels(v) => v,
        }
    }

    fn format(self) -> String {
        match self {
            Size::Percentage(v) => format!("{}%", v),
            Size::Pixels(v) => format!("{}px", v),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuickTerminalPosition {
    Top,
    Bottom,
    Left,
    Right,
    Center,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct QuickTerminalSize {
    pub primary: Option<Size>,
    pub secondary: Option<Size>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dimensions {
    pub width: u32,
    pub height: u32,
}

impl QuickTerminalSize {
    pub fn parse_cli(&mut self, input: Option<&str>) -> Result<()> {
        let input = input.ok_or(ParseError::ValueRequired)?;
        let mut it = input.split(',');
        let primary = it.next().ok_or(ParseError::ValueRequired)?.trim();
        self.primary = Some(Size::parse(primary)?);
        self.secondary = match it.next() {
            Some(secondary) => Some(Size::parse(secondary.trim())?),
            None => None,
        };
        if it.next().is_some() {
            return Err(ParseError::TooManyArguments);
        }
        Ok(())
    }

    pub fn calculate(self, position: QuickTerminalPosition, dims: Dimensions) -> Dimensions {
        match position {
            QuickTerminalPosition::Left | QuickTerminalPosition::Right => Dimensions {
                width: self.primary.map_or(400, |v| v.to_pixels(dims.width)),
                height: self.secondary.map_or(dims.height, |v| v.to_pixels(dims.height)),
            },
            QuickTerminalPosition::Top | QuickTerminalPosition::Bottom => Dimensions {
                width: self.secondary.map_or(dims.width, |v| v.to_pixels(dims.width)),
                height: self.primary.map_or(400, |v| v.to_pixels(dims.height)),
            },
            QuickTerminalPosition::Center => {
                if dims.width >= dims.height {
                    Dimensions {
                        width: self.primary.map_or(800, |v| v.to_pixels(dims.width)),
                        height: self.secondary.map_or(400, |v| v.to_pixels(dims.height)),
                    }
                } else {
                    Dimensions {
                        width: self.secondary.map_or(400, |v| v.to_pixels(dims.width)),
                        height: self.primary.map_or(800, |v| v.to_pixels(dims.height)),
                    }
                }
            }
        }
    }

    pub fn format_entry(self, formatter: &mut EntryFormatter<'_>) {
        let Some(primary) = self.primary else { return };
        let mut value = primary.format();
        if let Some(secondary) = self.secondary {
            value.push(',');
            value.push_str(&secondary.format());
        }
        format_entry(formatter.name, &value, formatter.writer);
    }
}

impl FormatEntry for QuickTerminalSize {
    fn format_entry(&self, f: &mut EntryFormatter<'_>) {
        QuickTerminalSize::format_entry(*self, f);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackgroundBlur {
    False,
    True,
    MacosGlassRegular,
    MacosGlassClear,
    Radius(u8),
}

impl BackgroundBlur {
    pub fn parse_cli(&mut self, input: Option<&str>) -> Result<()> {
        let Some(input) = input else {
            *self = BackgroundBlur::True;
            return Ok(());
        };
        if let Ok(b) = args::parse_bool(input) {
            *self = if b { BackgroundBlur::True } else { BackgroundBlur::False };
            return Ok(());
        }
        *self = match input {
            "macos-glass-regular" => BackgroundBlur::MacosGlassRegular,
            "macos-glass-clear" => BackgroundBlur::MacosGlassClear,
            _ => {
                let radius = parse_decimal::<u8>(input).ok_or(ParseError::InvalidValue)?;
                BackgroundBlur::Radius(radius)
            }
        };
        Ok(())
    }

    pub fn cval(self) -> i16 {
        match self {
            BackgroundBlur::False => 0,
            BackgroundBlur::True => 20,
            BackgroundBlur::Radius(v) => v as i16,
            BackgroundBlur::MacosGlassRegular => -1,
            BackgroundBlur::MacosGlassClear => -2,
        }
    }

    pub fn enabled(self) -> bool {
        match self {
            BackgroundBlur::False => false,
            BackgroundBlur::True => true,
            BackgroundBlur::Radius(v) => v > 0,
            BackgroundBlur::MacosGlassRegular | BackgroundBlur::MacosGlassClear => true,
        }
    }

    pub fn format_entry(self, formatter: &mut EntryFormatter<'_>) {
        match self {
            BackgroundBlur::False => format_entry(formatter.name, &false, formatter.writer),
            BackgroundBlur::True => format_entry(formatter.name, &true, formatter.writer),
            BackgroundBlur::Radius(v) => format_entry(formatter.name, &v, formatter.writer),
            BackgroundBlur::MacosGlassRegular => format_entry(formatter.name, &"macos-glass-regular", formatter.writer),
            BackgroundBlur::MacosGlassClear => format_entry(formatter.name, &"macos-glass-clear", formatter.writer),
        }
    }
}

fn parse_decimal<T: std::str::FromStr>(input: &str) -> Option<T> {
    let (radix, digits) = if let Some(rest) = input.strip_prefix("0x").or_else(|| input.strip_prefix("0X")) {
        (16, rest)
    } else if let Some(rest) = input.strip_prefix("0o").or_else(|| input.strip_prefix("0O")) {
        (8, rest)
    } else if let Some(rest) = input.strip_prefix("0b").or_else(|| input.strip_prefix("0B")) {
        (2, rest)
    } else {
        (10, input)
    };
    if radix == 10 {
        return digits.parse::<T>().ok();
    }
    u128::from_str_radix(digits, radix).ok()?.to_string().parse::<T>().ok()
}

impl FormatEntry for BackgroundBlur {
    fn format_entry(&self, f: &mut EntryFormatter<'_>) {
        BackgroundBlur::format_entry(*self, f);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowDecoration {
    Auto,
    Client,
    Server,
    None,
}

impl WindowDecoration {
    pub fn parse_cli(input: Option<&str>) -> Result<WindowDecoration> {
        let Some(input) = input else { return Ok(WindowDecoration::Auto) };
        if let Ok(b) = args::parse_bool(input) {
            return Ok(if b { WindowDecoration::Auto } else { WindowDecoration::None });
        }
        match input {
            "auto" => Ok(WindowDecoration::Auto),
            "client" => Ok(WindowDecoration::Client),
            "server" => Ok(WindowDecoration::Server),
            "none" => Ok(WindowDecoration::None),
            _ => Err(ParseError::InvalidValue),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Theme {
    pub light: String,
    pub dark: String,
}

impl Theme {
    pub fn parse_cli(&mut self, input: Option<&str>) -> Result<()> {
        let input = input.ok_or(ParseError::ValueRequired)?;
        if input.is_empty() {
            return Err(ParseError::ValueRequired);
        }
        let has_colon = input.contains(':');
        if input.contains(',') || input.contains('=') || has_colon {
            let fields = args::parse_comma_fields(input).map_err(|_| ParseError::InvalidValue)?;
            let mut light: Option<String> = None;
            let mut dark: Option<String> = None;
            for (key, value) in fields {
                match key.as_str() {
                    "light" => light = Some(value),
                    "dark" => dark = Some(value),
                    _ => return Err(ParseError::InvalidValue),
                }
            }
            let light = light.ok_or(ParseError::InvalidValue)?;
            let dark = dark.ok_or(ParseError::InvalidValue)?;
            *self = Theme { light, dark };
            return Ok(());
        }
        let trimmed = input.trim();
        *self = Theme { light: trimmed.to_string(), dark: trimmed.to_string() };
        Ok(())
    }

    pub fn finalize(&mut self) {
        if let Some(rest) = self.light.strip_prefix("~/") {
            if let Ok(home) = std::env::var("HOME") {
                self.light = format!("{}/{}", home.trim_end_matches('/'), rest);
            }
        }
        if let Some(rest) = self.dark.strip_prefix("~/") {
            if let Ok(home) = std::env::var("HOME") {
                self.dark = format!("{}/{}", home.trim_end_matches('/'), rest);
            }
        }
    }

    pub fn format_entry(&self, formatter: &mut EntryFormatter<'_>) {
        let value = if self.light == self.dark {
            self.light.clone()
        } else {
            format!("light:{},dark:{}", self.light, self.dark)
        };
        format_entry(formatter.name, &value, formatter.writer);
    }
}

impl FormatEntry for Theme {
    fn format_entry(&self, f: &mut EntryFormatter<'_>) {
        Theme::format_entry(self, f);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Duration {
    pub duration: u64,
}

const NS_PER_YEAR: u64 = 365 * 24 * 60 * 60 * 1_000_000_000;
const NS_PER_WEEK: u64 = 7 * 24 * 60 * 60 * 1_000_000_000;
const NS_PER_DAY: u64 = 24 * 60 * 60 * 1_000_000_000;
const NS_PER_HOUR: u64 = 60 * 60 * 1_000_000_000;
const NS_PER_MIN: u64 = 60 * 1_000_000_000;
const NS_PER_S: u64 = 1_000_000_000;
const NS_PER_MS: u64 = 1_000_000;
const NS_PER_US: u64 = 1_000;

/// Order matters: the first matching unit is used for formatting.
pub const DURATION_UNITS: [(&str, u64); 10] = [
    ("y", NS_PER_YEAR),
    ("w", NS_PER_WEEK),
    ("d", NS_PER_DAY),
    ("h", NS_PER_HOUR),
    ("m", NS_PER_MIN),
    ("s", NS_PER_S),
    ("ms", NS_PER_MS),
    ("µs", NS_PER_US),
    ("us", NS_PER_US),
    ("ns", 1),
];

impl Duration {
    pub fn parse_cli(input: Option<&str>) -> Result<Duration> {
        let mut remaining: &[u8] = input.ok_or(ParseError::ValueRequired)?.as_bytes();
        let mut value: Option<u64> = None;
        while !remaining.is_empty() {
            while !remaining.is_empty() && remaining[0].is_ascii_whitespace() {
                remaining = &remaining[1..];
            }
            if remaining.is_empty() {
                break;
            }
            // Longest run of ASCII decimal digits (safe with multibyte units).
            let mut end = 0usize;
            while end < remaining.len() && remaining[end].is_ascii_digit() {
                end += 1;
            }
            if end == 0 {
                return Err(ParseError::InvalidValue);
            }
            let number = std::str::from_utf8(&remaining[..end])
                .map_err(|_| ParseError::InvalidValue)?
                .parse::<u64>()
                .map_err(|_| ParseError::InvalidValue)?;
            remaining = &remaining[end..];
            if remaining.is_empty() {
                if number == 0 {
                    value = Some(0);
                    break;
                }
                return Err(ParseError::InvalidValue);
            }
            // Longest matching unit (so "ms" wins over "m").
            let mut factor: Option<u64> = None;
            let mut unit_len = 0usize;
            for (name, f) in DURATION_UNITS {
                let bytes = name.as_bytes();
                if bytes.len() > unit_len && remaining.starts_with(bytes) {
                    factor = Some(f);
                    unit_len = bytes.len();
                }
            }
            let factor = factor.ok_or(ParseError::InvalidValue)?;
            remaining = &remaining[unit_len..];
            let diff = number.saturating_mul(factor);
            value = Some(value.unwrap_or(0).saturating_add(diff));
        }
        value
            .map(|duration| Duration { duration })
            .ok_or(ParseError::ValueRequired)
    }

    pub fn format(&self) -> String {
        let mut value = self.duration;
        let mut out = String::new();
        let mut i = 0;
        for (name, factor) in DURATION_UNITS {
            if value >= factor {
                if i > 0 {
                    out.push(' ');
                }
                let remainder = value % factor;
                let quotient = (value - remainder) / factor;
                out.push_str(&format!("{}{}", quotient, name));
                value = remainder;
                i += 1;
            }
        }
        out
    }

    pub fn format_entry(&self, formatter: &mut EntryFormatter<'_>) {
        format_entry(formatter.name, &self.format(), formatter.writer);
    }
}

impl FormatEntry for Duration {
    fn format_entry(&self, f: &mut EntryFormatter<'_>) {
        Duration::format_entry(self, f);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowPadding {
    pub top_left: u32,
    pub bottom_right: u32,
}

impl WindowPadding {
    pub fn parse_cli(input: Option<&str>) -> Result<WindowPadding> {
        let input = input.ok_or(ParseError::ValueRequired)?;
        if let Some(idx) = input.find(',') {
            let left = input[..idx].trim().parse::<u32>().map_err(|_| ParseError::InvalidValue)?;
            let right = input[idx + 1..].trim().parse::<u32>().map_err(|_| ParseError::InvalidValue)?;
            Ok(WindowPadding { top_left: left, bottom_right: right })
        } else {
            let value = input.trim().parse::<u32>().map_err(|_| ParseError::InvalidValue)?;
            Ok(WindowPadding { top_left: value, bottom_right: value })
        }
    }

    pub fn format_entry(self, formatter: &mut EntryFormatter<'_>) {
        let value = if self.top_left == self.bottom_right {
            self.top_left.to_string()
        } else {
            format!("{},{}", self.top_left, self.bottom_right)
        };
        format_entry(formatter.name, &value, formatter.writer);
    }
}

impl FormatEntry for WindowPadding {
    fn format_entry(&self, f: &mut EntryFormatter<'_>) {
        WindowPadding::format_entry(*self, f);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CopyOnSelect {
    None,
    Primary,
    Clipboard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GtkSingleInstance {
    False,
    True,
    Detect,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowTheme {
    Auto,
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MacOSDockDropBehavior {
    NewTab,
    NewWindow,
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "parseCLI" (RepeatableCodepointMap)
    #[test]
    fn repeatable_codepoint_map_parse_cli() {
        let mut list = RepeatableCodepointMap::default();
        list.parse_cli(Some("U+ABCD=Comic Sans")).unwrap();
        list.parse_cli(Some("U+0001 - U+0005=Verdana")).unwrap();
        list.parse_cli(Some("U+0006-U+0009, U+ABCD=Courier")).unwrap();
        assert_eq!(list.entries.len(), 4);
        assert_eq!(list.entries[0].range, [0xabcd, 0xabcd]);
        assert_eq!(list.entries[0].family, "Comic Sans");
        assert_eq!(list.entries[1].range, [1, 5]);
        assert_eq!(list.entries[1].family, "Verdana");
        assert_eq!(list.entries[2].range, [6, 9]);
        assert_eq!(list.entries[2].family, "Courier");
        assert_eq!(list.entries[3].range, [0xabcd, 0xabcd]);
        assert_eq!(list.entries[3].family, "Courier");
    }

    // upstream test: "formatConfig single"
    #[test]
    fn repeatable_codepoint_map_format_config_single() {
        let mut list = RepeatableCodepointMap::default();
        list.parse_cli(Some("U+ABCD=Comic Sans")).unwrap();
        let mut buf = String::new();
        list.format_entry(&mut EntryFormatter::new("a", &mut buf));
        assert_eq!(buf, "a = U+ABCD=Comic Sans\n");
    }

    // upstream test: "formatConfig range"
    #[test]
    fn repeatable_codepoint_map_format_config_range() {
        let mut list = RepeatableCodepointMap::default();
        list.parse_cli(Some("U+0001 - U+0005=Verdana")).unwrap();
        let mut buf = String::new();
        list.format_entry(&mut EntryFormatter::new("a", &mut buf));
        assert_eq!(buf, "a = U+0001-U+0005=Verdana\n");
    }

    // upstream test: "formatConfig multiple"
    #[test]
    fn repeatable_codepoint_map_format_config_multiple() {
        let mut list = RepeatableCodepointMap::default();
        list.parse_cli(Some("U+0006-U+0009, U+ABCD=Courier")).unwrap();
        let mut buf = String::new();
        list.format_entry(&mut EntryFormatter::new("a", &mut buf));
        assert_eq!(buf, "a = U+0006-U+0009=Courier\na = U+ABCD=Courier\n");
    }

    // upstream test: "parseCLI codepoint replacement"
    #[test]
    fn clipboard_codepoint_map_parse_cli_codepoint_replacement() {
        let mut list = RepeatableClipboardCodepointMap::default();
        list.parse_cli(Some("U+2500=U+002D")).unwrap();
        assert_eq!(list.entries.len(), 1);
        assert_eq!(list.entries[0].range, [0x2500, 0x2500]);
        assert_eq!(list.entries[0].replacement, Replacement::Codepoint(0x002d));
    }

    // upstream test: "parseCLI string replacement"
    #[test]
    fn clipboard_codepoint_map_parse_cli_string_replacement() {
        let mut list = RepeatableClipboardCodepointMap::default();
        list.parse_cli(Some("U+03A3=SUM")).unwrap();
        assert_eq!(list.entries.len(), 1);
        assert_eq!(list.entries[0].range, [0x03a3, 0x03a3]);
        assert_eq!(list.entries[0].replacement, Replacement::String("SUM".into()));
    }

    // upstream test: "parseCLI range replacement"
    #[test]
    fn clipboard_codepoint_map_parse_cli_range_replacement() {
        let mut list = RepeatableClipboardCodepointMap::default();
        list.parse_cli(Some("U+2500-U+2503=|")).unwrap();
        assert_eq!(list.entries.len(), 1);
        assert_eq!(list.entries[0].range, [0x2500, 0x2503]);
        assert_eq!(list.entries[0].replacement, Replacement::String("|".into()));
    }

    // upstream test: "formatConfig codepoint"
    #[test]
    fn clipboard_codepoint_map_format_config_codepoint() {
        let mut list = RepeatableClipboardCodepointMap::default();
        list.parse_cli(Some("U+2500=U+002D")).unwrap();
        let mut buf = String::new();
        list.format_entry(&mut EntryFormatter::new("a", &mut buf));
        assert_eq!(buf, "a = U+2500=U+002D\n");
    }

    // upstream test: "formatConfig string"
    #[test]
    fn clipboard_codepoint_map_format_config_string() {
        let mut list = RepeatableClipboardCodepointMap::default();
        list.parse_cli(Some("U+03A3=SUM")).unwrap();
        let mut buf = String::new();
        list.format_entry(&mut EntryFormatter::new("a", &mut buf));
        assert_eq!(buf, "a = U+03A3=SUM\n");
    }

    // upstream test: "parseCLI" (FontStyle)
    #[test]
    fn font_style_parse_cli() {
        let mut p = FontStyle::Default;
        p.parse_cli(Some("default")).unwrap();
        assert_eq!(p, FontStyle::Default);
        p.parse_cli(Some("false")).unwrap();
        assert_eq!(p, FontStyle::False);
        p.parse_cli(Some("bold")).unwrap();
        assert_eq!(p, FontStyle::Name("bold".into()));
    }

    // upstream test: "formatConfig default"
    #[test]
    fn font_style_format_config_default() {
        let mut buf = String::new();
        FontStyle::Default.format_entry(&mut EntryFormatter::new("a", &mut buf));
        assert_eq!(buf, "a = default\n");
    }

    // upstream test: "formatConfig false"
    #[test]
    fn font_style_format_config_false() {
        let mut buf = String::new();
        FontStyle::False.format_entry(&mut EntryFormatter::new("a", &mut buf));
        assert_eq!(buf, "a = false\n");
    }

    // upstream test: "formatConfig named"
    #[test]
    fn font_style_format_config_named() {
        let mut buf = String::new();
        FontStyle::Name("bold".into()).format_entry(&mut EntryFormatter::new("a", &mut buf));
        assert_eq!(buf, "a = bold\n");
    }

    // upstream test: "parse" (MouseScrollMultiplier)
    #[test]
    fn mouse_scroll_multiplier_parse() {
        const EPSILON: f64 = 0.00001;
        let mut args = MouseScrollMultiplier { precision: 0.1, discrete: 3.0 };
        args.parse_cli(Some("3")).unwrap();
        assert!((args.precision - 3.0).abs() < EPSILON);
        assert!((args.discrete - 3.0).abs() < EPSILON);

        args = MouseScrollMultiplier { precision: 0.1, discrete: 3.0 };
        args.parse_cli(Some("precision:1")).unwrap();
        assert!((args.precision - 1.0).abs() < EPSILON);
        assert!((args.discrete - 3.0).abs() < EPSILON);

        args = MouseScrollMultiplier { precision: 0.1, discrete: 3.0 };
        args.parse_cli(Some("discrete:5")).unwrap();
        assert!((args.precision - 0.1).abs() < EPSILON);
        assert!((args.discrete - 5.0).abs() < EPSILON);

        args = MouseScrollMultiplier { precision: 0.1, discrete: 3.0 };
        args.parse_cli(Some("precision:3,discrete:7")).unwrap();
        assert!((args.precision - 3.0).abs() < EPSILON);
        assert!((args.discrete - 7.0).abs() < EPSILON);

        args = MouseScrollMultiplier { precision: 0.1, discrete: 3.0 };
        args.parse_cli(Some("discrete:8,precision:6")).unwrap();
        assert!((args.precision - 6.0).abs() < EPSILON);
        assert!((args.discrete - 8.0).abs() < EPSILON);

        let mut default = MouseScrollMultiplier::default();
        for input in ["foo:1", "precision:bar", "precision:1,discrete:3,foo:5", "precision:1,,discrete:3", ",precision:1,discrete:3"] {
            assert!(matches!(default.parse_cli(Some(input)), Err(ParseError::InvalidValue)), "input {}", input);
        }
    }

    // upstream test: "format entry MouseScrollMultiplier"
    #[test]
    fn mouse_scroll_multiplier_format_entry() {
        let mut buf = String::new();
        let args = MouseScrollMultiplier { precision: 1.5, discrete: 2.5 };
        args.format_entry(&mut EntryFormatter::new("mouse-scroll-multiplier", &mut buf));
        assert_eq!(buf, "mouse-scroll-multiplier = precision:1.5,discrete:2.5\n");
    }

    // upstream test: "parse QuickTerminalSize"
    #[test]
    fn quick_terminal_size_parse() {
        let mut v = QuickTerminalSize::default();
        v.parse_cli(Some("50%")).unwrap();
        assert_eq!(v.primary, Some(Size::Percentage(50.0)));
        assert_eq!(v.secondary, None);
        v.parse_cli(Some("200px")).unwrap();
        assert_eq!(v.primary, Some(Size::Pixels(200)));
        assert_eq!(v.secondary, None);
        v.parse_cli(Some("50%,200px")).unwrap();
        assert_eq!(v.primary, Some(Size::Percentage(50.0)));
        assert_eq!(v.secondary, Some(Size::Pixels(200)));
        assert!(matches!(v.parse_cli(None), Err(ParseError::ValueRequired)));
        assert!(matches!(v.parse_cli(Some("")), Err(ParseError::ValueRequired)));
        assert!(matches!(v.parse_cli(Some("69px,")), Err(ParseError::ValueRequired)));
        assert!(matches!(v.parse_cli(Some("69px,42%,69px")), Err(ParseError::TooManyArguments)));
        assert!(matches!(v.parse_cli(Some("420")), Err(ParseError::MissingUnit)));
        assert!(matches!(v.parse_cli(Some("bobr")), Err(ParseError::MissingUnit)));
        assert!(matches!(v.parse_cli(Some("bobr%")), Err(ParseError::InvalidValue)));
        assert!(matches!(v.parse_cli(Some("-32%")), Err(ParseError::InvalidValue)));
        assert!(matches!(v.parse_cli(Some("-69px")), Err(ParseError::InvalidValue)));
    }

    // upstream test: "calculate QuickTerminalSize"
    #[test]
    fn quick_terminal_size_calculate() {
        let landscape = Dimensions { width: 2560, height: 1600 };
        let portrait = Dimensions { width: 1600, height: 2560 };
        {
            let size = QuickTerminalSize::default();
            assert_eq!(size.calculate(QuickTerminalPosition::Top, landscape), Dimensions { width: 2560, height: 400 });
            assert_eq!(size.calculate(QuickTerminalPosition::Left, landscape), Dimensions { width: 400, height: 1600 });
            assert_eq!(size.calculate(QuickTerminalPosition::Center, landscape), Dimensions { width: 800, height: 400 });
            assert_eq!(size.calculate(QuickTerminalPosition::Center, portrait), Dimensions { width: 400, height: 800 });
        }
        {
            let size = QuickTerminalSize { primary: Some(Size::Percentage(20.0)), secondary: None };
            assert_eq!(size.calculate(QuickTerminalPosition::Top, landscape), Dimensions { width: 2560, height: 320 });
            assert_eq!(size.calculate(QuickTerminalPosition::Left, landscape), Dimensions { width: 512, height: 1600 });
            assert_eq!(size.calculate(QuickTerminalPosition::Center, landscape), Dimensions { width: 512, height: 400 });
            assert_eq!(size.calculate(QuickTerminalPosition::Center, portrait), Dimensions { width: 400, height: 512 });
        }
        {
            let size = QuickTerminalSize { primary: Some(Size::Pixels(600)), secondary: None };
            assert_eq!(size.calculate(QuickTerminalPosition::Top, landscape), Dimensions { width: 2560, height: 600 });
            assert_eq!(size.calculate(QuickTerminalPosition::Left, landscape), Dimensions { width: 600, height: 1600 });
            assert_eq!(size.calculate(QuickTerminalPosition::Center, landscape), Dimensions { width: 600, height: 400 });
            assert_eq!(size.calculate(QuickTerminalPosition::Center, portrait), Dimensions { width: 400, height: 600 });
        }
        {
            let size = QuickTerminalSize {
                primary: Some(Size::Percentage(69.0)),
                secondary: Some(Size::Pixels(420)),
            };
            assert_eq!(size.calculate(QuickTerminalPosition::Top, landscape), Dimensions { width: 420, height: 1104 });
            assert_eq!(size.calculate(QuickTerminalPosition::Left, landscape), Dimensions { width: 1766, height: 420 });
            assert_eq!(size.calculate(QuickTerminalPosition::Center, landscape), Dimensions { width: 1766, height: 420 });
            assert_eq!(size.calculate(QuickTerminalPosition::Center, portrait), Dimensions { width: 420, height: 1766 });
        }
    }

    // upstream test: "parse BackgroundBlur"
    #[test]
    fn parse_background_blur() {
        let mut v = BackgroundBlur::Radius(0);
        v.parse_cli(None).unwrap();
        assert_eq!(v, BackgroundBlur::True);
        v.parse_cli(Some("true")).unwrap();
        assert_eq!(v, BackgroundBlur::True);
        v.parse_cli(Some("false")).unwrap();
        assert_eq!(v, BackgroundBlur::False);
        v.parse_cli(Some("42")).unwrap();
        assert_eq!(v, BackgroundBlur::Radius(42));
        v.parse_cli(Some("macos-glass-regular")).unwrap();
        assert_eq!(v, BackgroundBlur::MacosGlassRegular);
        v.parse_cli(Some("macos-glass-clear")).unwrap();
        assert_eq!(v, BackgroundBlur::MacosGlassClear);
        assert!(matches!(v.parse_cli(Some("")), Err(ParseError::InvalidValue)));
        assert!(matches!(v.parse_cli(Some("aaaa")), Err(ParseError::InvalidValue)));
        assert!(matches!(v.parse_cli(Some("420")), Err(ParseError::InvalidValue)));
    }

    // upstream test: "parse WindowDecoration"
    #[test]
    fn parse_window_decoration() {
        assert_eq!(WindowDecoration::parse_cli(None).unwrap(), WindowDecoration::Auto);
        assert_eq!(WindowDecoration::parse_cli(Some("true")).unwrap(), WindowDecoration::Auto);
        assert_eq!(WindowDecoration::parse_cli(Some("false")).unwrap(), WindowDecoration::None);
        assert_eq!(WindowDecoration::parse_cli(Some("server")).unwrap(), WindowDecoration::Server);
        assert_eq!(WindowDecoration::parse_cli(Some("client")).unwrap(), WindowDecoration::Client);
        assert_eq!(WindowDecoration::parse_cli(Some("auto")).unwrap(), WindowDecoration::Auto);
        assert_eq!(WindowDecoration::parse_cli(Some("none")).unwrap(), WindowDecoration::None);
        assert!(matches!(WindowDecoration::parse_cli(Some("")), Err(ParseError::InvalidValue)));
        assert!(matches!(WindowDecoration::parse_cli(Some("aaaa")), Err(ParseError::InvalidValue)));
    }

    // upstream test: "parse Theme"
    #[test]
    fn parse_theme() {
        let mut v = Theme { light: String::new(), dark: String::new() };
        v.parse_cli(Some("foo")).unwrap();
        assert_eq!(v.light, "foo");
        assert_eq!(v.dark, "foo");
        v.parse_cli(Some("  foo  ")).unwrap();
        assert_eq!(v.light, "foo");
        assert_eq!(v.dark, "foo");
        v.parse_cli(Some(" light:foo,  dark : bar  ")).unwrap();
        assert_eq!(v.light, "foo");
        assert_eq!(v.dark, "bar");
        v.parse_cli(Some("light:~/foo, dark:~/bar")).unwrap();
        v.finalize();
        let home = std::env::var("HOME").unwrap_or_default();
        assert_eq!(v.light, format!("{}/foo", home.trim_end_matches('/')));
        assert_eq!(v.dark, format!("{}/bar", home.trim_end_matches('/')));
        assert!(matches!(v.parse_cli(None), Err(ParseError::ValueRequired)));
        assert!(matches!(v.parse_cli(Some("")), Err(ParseError::ValueRequired)));
        assert!(matches!(v.parse_cli(Some("light:foo")), Err(ParseError::InvalidValue)));
        assert!(matches!(v.parse_cli(Some("dark:foo")), Err(ParseError::InvalidValue)));
    }

    // upstream test: "parse duration"
    #[test]
    fn parse_duration() {
        for (name, factor) in DURATION_UNITS {
            let input = format!("0{}", name);
            assert_eq!(Duration::parse_cli(Some(&input)).unwrap().duration, 0);
            let input = format!("1{}", name);
            assert_eq!(Duration::parse_cli(Some(&input)).unwrap().duration, factor);
        }
        assert_eq!(Duration::parse_cli(Some("0")).unwrap().duration, 0);
        assert_eq!(Duration::parse_cli(Some("100ns")).unwrap().duration, 100);
        assert_eq!(Duration::parse_cli(Some("1µs")).unwrap().duration, 1000);
        assert_eq!(Duration::parse_cli(Some("1µs1ns")).unwrap().duration, 1001);
        assert_eq!(Duration::parse_cli(Some("1µs 1ns")).unwrap().duration, 1001);
        assert_eq!(Duration::parse_cli(Some(" 1µs1ns")).unwrap().duration, 1001);
        assert_eq!(Duration::parse_cli(Some("1µs1ns ")).unwrap().duration, 1001);
        assert_eq!(Duration::parse_cli(Some("30s")).unwrap().duration, 30 * NS_PER_S);
        assert_eq!(
            Duration::parse_cli(Some("584y 49w 23h 34m 33s 709ms 551µs 615ns")).unwrap().duration,
            u64::MAX
        );
        assert_eq!(Duration::parse_cli(Some("600y")).unwrap().duration, u64::MAX);
        assert_eq!(Duration::parse_cli(Some("100ns100ns")).unwrap().duration, 200);
        assert!(matches!(Duration::parse_cli(None), Err(ParseError::ValueRequired)));
        assert!(matches!(Duration::parse_cli(Some("")), Err(ParseError::ValueRequired)));
        assert!(matches!(Duration::parse_cli(Some("1")), Err(ParseError::InvalidValue)));
        assert!(matches!(Duration::parse_cli(Some("s")), Err(ParseError::InvalidValue)));
        assert!(matches!(Duration::parse_cli(Some("1x")), Err(ParseError::InvalidValue)));
        assert!(matches!(Duration::parse_cli(Some("1 ")), Err(ParseError::InvalidValue)));
    }

    // upstream test: "test format" (Duration)
    #[test]
    fn duration_test_format() {
        for (name, factor) in DURATION_UNITS {
            let d = Duration { duration: factor };
            let expected = if name == "us" { "1µs" } else { "" };
            if name == "us" {
                assert_eq!(d.format(), expected);
            } else {
                assert_eq!(d.format(), format!("1{}", name));
            }
        }
    }

    // upstream test: "test entryFormatter"
    #[test]
    fn duration_test_entry_formatter() {
        let mut buf = String::new();
        let p = Duration { duration: u64::MAX };
        p.format_entry(&mut EntryFormatter::new("a", &mut buf));
        assert_eq!(buf, "a = 584y 49w 23h 34m 33s 709ms 551µs 615ns\n");
    }

    // upstream test: "parse WindowPadding"
    #[test]
    fn parse_window_padding() {
        assert_eq!(WindowPadding::parse_cli(Some("100")).unwrap(), WindowPadding { top_left: 100, bottom_right: 100 });
        assert_eq!(WindowPadding::parse_cli(Some("100,200")).unwrap(), WindowPadding { top_left: 100, bottom_right: 200 });
        assert_eq!(WindowPadding::parse_cli(Some(" 100 , 200 ")).unwrap(), WindowPadding { top_left: 100, bottom_right: 200 });
        assert!(matches!(WindowPadding::parse_cli(None), Err(ParseError::ValueRequired)));
        assert!(matches!(WindowPadding::parse_cli(Some("")), Err(ParseError::InvalidValue)));
        assert!(matches!(WindowPadding::parse_cli(Some("a")), Err(ParseError::InvalidValue)));
    }
}
