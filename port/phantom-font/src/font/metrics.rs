// SPDX-License-Identifier: MIT
// Upstream: src/font/Metrics.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Recommended cell width/height and all derived metrics. Mirrors
//! `src/font/Metrics.zig` field-for-field.

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Metrics {
    /// Recommended cell width and height for a monospace grid using this font.
    pub cell_width: u32,
    pub cell_height: u32,
    /// Distance in pixels from the bottom of the cell to the text baseline.
    pub cell_baseline: u32,
    /// Distance in pixels from the top of the cell to the top of the underline.
    pub underline_position: u32,
    pub underline_thickness: u32,
    pub strikethrough_position: u32,
    pub strikethrough_thickness: u32,
    pub overline_position: i32,
    pub overline_thickness: u32,
    pub box_thickness: u32,
    pub cursor_thickness: u32,
    pub cursor_height: u32,
    pub icon_height: f64,
    pub icon_height_single: f64,
    pub face_width: f64,
    pub face_height: f64,
    pub face_y: f64,
}

/// Minimum acceptable values for some fields to prevent modifiers from being
/// able to, for example, cause 0-thickness underlines.
pub struct Minimums;
impl Minimums {
    pub const cell_width: u32 = 1;
    pub const cell_height: u32 = 1;
    pub const underline_thickness: u32 = 1;
    pub const strikethrough_thickness: u32 = 1;
    pub const overline_thickness: u32 = 1;
    pub const box_thickness: u32 = 1;
    pub const cursor_thickness: u32 = 1;
    pub const cursor_height: u32 = 1;
    pub const icon_height: f64 = 1.0;
    pub const icon_height_single: f64 = 1.0;
    pub const face_height: f64 = 1.0;
    pub const face_width: f64 = 1.0;
}

/// Metrics extracted from a font face, based on the metadata tables and glyph
/// measurements.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FaceMetrics {
    pub px_per_em: f64,
    pub cell_width: f64,
    /// Relative to the baseline, in px, +Y=up
    pub ascent: f64,
    /// Relative to the baseline, in px, +Y=up
    pub descent: f64,
    /// Positive value in px
    pub line_gap: f64,
    pub underline_position: Option<f64>,
    pub underline_thickness: Option<f64>,
    pub strikethrough_position: Option<f64>,
    pub strikethrough_thickness: Option<f64>,
    pub cap_height: Option<f64>,
    pub ex_height: Option<f64>,
    pub ascii_height: Option<f64>,
    pub ic_width: Option<f64>,
}

impl FaceMetrics {
    pub fn lineHeight(self) -> f64 {
        self.ascent - self.descent + self.line_gap
    }
    pub fn capHeight(self) -> f64 {
        if let Some(value) = self.cap_height {
            if value > 0.0 {
                return value;
            }
        }
        0.75 * self.ascent
    }
    pub fn exHeight(self) -> f64 {
        if let Some(value) = self.ex_height {
            if value > 0.0 {
                return value;
            }
        }
        0.75 * self.capHeight()
    }
    pub fn asciiHeight(self) -> f64 {
        if let Some(value) = self.ascii_height {
            if value > 0.0 {
                return value;
            }
        }
        1.5 * self.capHeight()
    }
    pub fn icWidth(self) -> f64 {
        if let Some(value) = self.ic_width {
            if value > 0.0 {
                return value;
            }
        }
        self.asciiHeight().min(2.0 * self.cell_width)
    }
    pub fn underlineThickness(self) -> f64 {
        if let Some(value) = self.underline_thickness {
            if value > 0.0 {
                return value;
            }
        }
        0.15 * self.exHeight()
    }
    pub fn strikethroughThickness(self) -> f64 {
        if let Some(value) = self.strikethrough_thickness {
            if value > 0.0 {
                return value;
            }
        }
        self.underlineThickness()
    }
    pub fn underlinePosition(self) -> f64 {
        self.underline_position.unwrap_or(-self.underlineThickness())
    }
    pub fn strikethroughPosition(self) -> f64 {
        self.strikethrough_position
            .unwrap_or((self.exHeight() + self.strikethroughThickness()) * 0.5)
    }
}

/// Calculate our metrics based on values extracted from a font.
pub fn calc(face: FaceMetrics) -> Metrics {
    let face_width = face.cell_width;
    let face_height = face.lineHeight();
    let cell_width = face_width.round();
    let cell_height = face_height.round();
    let half_line_gap = face.line_gap / 2.0;
    let face_baseline = half_line_gap - face.descent;
    let cell_baseline = face_baseline - (cell_height - face_height) / 2.0;
    let cell_baseline = cell_baseline.round();
    let face_y = cell_baseline - face_baseline;
    let top_to_baseline = cell_height - cell_baseline;
    let cap_height = face.capHeight();
    let underline_thickness = face.underlineThickness().ceil().max(1.0);
    let strikethrough_thickness = face.strikethroughThickness().ceil().max(1.0);
    let underline_position = (top_to_baseline - face.underlinePosition()).round();
    let strikethrough_position = (top_to_baseline - face.strikethroughPosition()).round();
    let icon_height = face_height;
    let icon_height_single = (2.0 * cap_height + face_height) / 3.0;
    let mut result = Metrics {
        cell_width: cell_width as u32,
        cell_height: cell_height as u32,
        cell_baseline: cell_baseline as u32,
        underline_position: underline_position as u32,
        underline_thickness: underline_thickness as u32,
        strikethrough_position: strikethrough_position as u32,
        strikethrough_thickness: strikethrough_thickness as u32,
        overline_position: 0,
        overline_thickness: underline_thickness as u32,
        box_thickness: underline_thickness as u32,
        cursor_thickness: 1,
        cursor_height: cell_height as u32,
        icon_height,
        icon_height_single,
        face_width,
        face_height,
        face_y,
    };
    result.clamp();
    result
}

/// A modifier. The value represents a delta: `"20%"` is 20% larger, and an
/// absolute value of `"20"` is 20 larger.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Modifier {
    Percent(f64),
    Absolute(i32),
}

#[derive(Debug, PartialEq, Eq)]
pub enum ModifierError {
    InvalidFormat,
    ValueRequired,
}

impl Modifier {
    /// Parses the modifier value. If the value ends in "%" it is assumed to be
    /// a percent, otherwise the value is parsed as an integer.
    pub fn parse(input: &str) -> Result<Self, ModifierError> {
        if input.is_empty() {
            return Err(ModifierError::InvalidFormat);
        }
        if let Some(stripped) = input.strip_suffix('%') {
            let mut percent: f64 = stripped
                .parse()
                .map_err(|_| ModifierError::InvalidFormat)?;
            percent /= 100.0;
            if percent <= -1.0 {
                return Ok(Modifier::Percent(0.0));
            }
            if percent < 0.0 {
                return Ok(Modifier::Percent(1.0 + percent));
            }
            return Ok(Modifier::Percent(1.0 + percent));
        }
        let v: i32 = input.parse().map_err(|_| ModifierError::InvalidFormat)?;
        Ok(Modifier::Absolute(v))
    }

    pub fn parseCLI(input: Option<&str>) -> Result<Self, ModifierError> {
        Self::parse(input.ok_or(ModifierError::ValueRequired)?)
    }

    /// Apply a modifier to a u32 (saturating at zero and u32::MAX).
    pub fn apply_u32(self, v: u32) -> u32 {
        match self {
            Modifier::Percent(p) => (v as f64 * p.max(0.0)).round() as u32,
            Modifier::Absolute(abs) => {
                let applied = (v as i64).saturating_add(abs as i64).max(0);
                applied.min(u32::MAX as i64) as u32
            }
        }
    }

    /// Apply a modifier to an i32 (saturating at the i32 bounds).
    pub fn apply_i32(self, v: i32) -> i32 {
        match self {
            Modifier::Percent(p) => (v as f64 * p.max(0.0)).round() as i32,
            Modifier::Absolute(abs) => v.saturating_add(abs),
        }
    }

    /// Apply a modifier to an f64.
    pub fn apply_f64(self, v: f64) -> f64 {
        match self {
            Modifier::Percent(p) => v * p.max(0.0),
            Modifier::Absolute(abs) => v + abs as f64,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    CellWidth,
    CellHeight,
    CellBaseline,
    UnderlinePosition,
    UnderlineThickness,
    StrikethroughPosition,
    StrikethroughThickness,
    OverlinePosition,
    OverlineThickness,
    BoxThickness,
    CursorThickness,
    CursorHeight,
    IconHeight,
    IconHeightSingle,
    FaceWidth,
    FaceHeight,
    FaceY,
}

pub type ModifierSet = HashMap<Key, Modifier>;

impl Metrics {
    /// Helper function for adding an f64 to a u32. Performs saturating addition
    /// or subtraction depending on the sign of the provided float.
    fn add_float_to_int(int: &mut u32, float: f64) {
        debug_assert!(float.floor() == float);
        if float >= 0.0 {
            *int = int.saturating_add(float as u32);
        } else {
            *int = int.saturating_sub((-float) as u32);
        }
    }

    /// Apply a set of modifiers.
    pub fn apply(&mut self, mods: ModifierSet) {
        for (key, modifier) in mods {
            match key {
                Key::CellWidth | Key::CellHeight => {
                    let original = if key == Key::CellWidth {
                        self.cell_width
                    } else {
                        self.cell_height
                    };
                    let new = modifier.apply_u32(original).max(1);
                    if new == original {
                        continue;
                    }
                    if key == Key::CellWidth {
                        self.cell_width = new;
                    } else {
                        self.cell_height = new;
                    }
                    if key == Key::CellHeight {
                        let original_f64 = original as f64;
                        let new_f64 = new as f64;
                        let diff = new_f64 - original_f64;
                        let half_diff = diff / 2.0;
                        let position_with_respect_to_center =
                            self.face_y - (original_f64 - self.face_height) / 2.0;
                        let (diff_top, diff_bottom) = if position_with_respect_to_center > 0.0 {
                            (half_diff.ceil(), half_diff.floor())
                        } else {
                            (half_diff.floor(), half_diff.ceil())
                        };
                        Self::add_float_to_int(&mut self.cell_baseline, diff_bottom);
                        self.face_y += diff_bottom;
                        Self::add_float_to_int(&mut self.underline_position, diff_top);
                        Self::add_float_to_int(&mut self.strikethrough_position, diff_top);
                        self.overline_position = self
                            .overline_position
                            .saturating_add(diff_top as i32);
                    }
                }
                Key::IconHeight => {
                    self.icon_height = modifier.apply_f64(self.icon_height);
                    self.icon_height_single = modifier.apply_f64(self.icon_height_single);
                }
                Key::CellBaseline => {
                    self.cell_baseline = modifier.apply_u32(self.cell_baseline)
                }
                Key::UnderlinePosition => {
                    self.underline_position = modifier.apply_u32(self.underline_position)
                }
                Key::UnderlineThickness => {
                    self.underline_thickness = modifier.apply_u32(self.underline_thickness)
                }
                Key::StrikethroughPosition => {
                    self.strikethrough_position = modifier.apply_u32(self.strikethrough_position)
                }
                Key::StrikethroughThickness => {
                    self.strikethrough_thickness = modifier.apply_u32(self.strikethrough_thickness)
                }
                Key::OverlinePosition => {
                    self.overline_position = modifier.apply_i32(self.overline_position)
                }
                Key::OverlineThickness => {
                    self.overline_thickness = modifier.apply_u32(self.overline_thickness)
                }
                Key::BoxThickness => {
                    self.box_thickness = modifier.apply_u32(self.box_thickness)
                }
                Key::CursorThickness => {
                    self.cursor_thickness = modifier.apply_u32(self.cursor_thickness)
                }
                Key::CursorHeight => {
                    self.cursor_height = modifier.apply_u32(self.cursor_height)
                }
                Key::IconHeightSingle => {
                    self.icon_height_single = modifier.apply_f64(self.icon_height_single)
                }
                Key::FaceWidth => self.face_width = modifier.apply_f64(self.face_width),
                Key::FaceHeight => self.face_height = modifier.apply_f64(self.face_height),
                Key::FaceY => self.face_y = modifier.apply_f64(self.face_y),
            }
        }
        self.clamp();
    }

    /// Clamp all metrics to their allowable range.
    fn clamp(&mut self) {
        self.cell_width = self.cell_width.max(Minimums::cell_width);
        self.cell_height = self.cell_height.max(Minimums::cell_height);
        self.underline_thickness = self
            .underline_thickness
            .max(Minimums::underline_thickness);
        self.strikethrough_thickness = self
            .strikethrough_thickness
            .max(Minimums::strikethrough_thickness);
        self.overline_thickness = self.overline_thickness.max(Minimums::overline_thickness);
        self.box_thickness = self.box_thickness.max(Minimums::box_thickness);
        self.cursor_thickness = self.cursor_thickness.max(Minimums::cursor_thickness);
        self.cursor_height = self.cursor_height.max(Minimums::cursor_height);
        self.icon_height = self.icon_height.max(Minimums::icon_height);
        self.icon_height_single = self.icon_height_single.max(Minimums::icon_height_single);
        self.face_height = self.face_height.max(Minimums::face_height);
        self.face_width = self.face_width.max(Minimums::face_width);
    }
}

/// Upstream `fn init()` is purposely private to force `.{}` syntax. This is the
/// direct Rust equivalent used by the ported tests.
pub fn init() -> Metrics {
    Metrics {
        cell_width: 0,
        cell_height: 0,
        cell_baseline: 0,
        underline_position: 0,
        underline_thickness: 0,
        strikethrough_position: 0,
        strikethrough_thickness: 0,
        overline_position: 0,
        overline_thickness: 0,
        box_thickness: 0,
        cursor_thickness: 1,
        cursor_height: 0,
        icon_height: 0.0,
        icon_height_single: 0.0,
        face_width: 0.0,
        face_height: 0.0,
        face_y: 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream: test "formatConfig percent"
    // Port note: the upstream config.entryFormatter helper is cross-crate
    // (`phantom-core`), so the assertion is expressed with the same format.
    #[test]
    fn formatConfig_percent() {
        let p = Modifier::parseCLI(Some("24%")).unwrap();
        let rendered = match p {
            Modifier::Percent(v) => format!("a = {}%\n", (v - 1.0) * 100.0),
            Modifier::Absolute(v) => format!("a = {}\n", v),
        };
        assert_eq!("a = 24%\n", rendered);
    }

    // upstream: test "formatConfig absolute"
    #[test]
    fn formatConfig_absolute() {
        let p = Modifier::parseCLI(Some("-30")).unwrap();
        let rendered = match p {
            Modifier::Percent(v) => format!("a = {}%\n", (v - 1.0) * 100.0),
            Modifier::Absolute(v) => format!("a = {}\n", v),
        };
        assert_eq!("a = -30\n", rendered);
    }

    // upstream: test "Metrics: apply modifiers"
    #[test]
    fn Metrics_apply_modifiers() {
        let mut set = ModifierSet::new();
        set.insert(Key::CellWidth, Modifier::Percent(1.2));
        let mut m = init();
        m.cell_width = 100;
        m.apply(set);
        assert_eq!(120, m.cell_width);
    }

    // upstream: test "Metrics: adjust cell height smaller"
    #[test]
    fn Metrics_adjust_cell_height_smaller() {
        let mut set = ModifierSet::new();
        set.insert(Key::CellHeight, Modifier::Percent(0.75));
        let mut m = init();
        m.face_y = 0.33;
        m.cell_baseline = 50;
        m.underline_position = 55;
        m.strikethrough_position = 30;
        m.overline_position = 0;
        m.cell_height = 100;
        m.face_height = 99.67;
        m.cursor_height = 100;
        m.apply(set);
        assert_eq!(-12.67, m.face_y);
        assert_eq!(75, m.cell_height);
        assert_eq!(37, m.cell_baseline);
        assert_eq!(43, m.underline_position);
        assert_eq!(18, m.strikethrough_position);
        assert_eq!(-12, m.overline_position);
        assert_eq!(100, m.cursor_height);
    }

    // upstream: test "Metrics: adjust cell height larger"
    #[test]
    fn Metrics_adjust_cell_height_larger() {
        let mut set = ModifierSet::new();
        set.insert(Key::CellHeight, Modifier::Percent(1.75));
        let mut m = init();
        m.face_y = 0.33;
        m.cell_baseline = 50;
        m.underline_position = 55;
        m.strikethrough_position = 30;
        m.overline_position = 0;
        m.cell_height = 100;
        m.face_height = 99.67;
        m.cursor_height = 100;
        m.apply(set);
        assert_eq!(37.33, m.face_y);
        assert_eq!(175, m.cell_height);
        assert_eq!(87, m.cell_baseline);
        assert_eq!(93, m.underline_position);
        assert_eq!(68, m.strikethrough_position);
        assert_eq!(38, m.overline_position);
        assert_eq!(100, m.cursor_height);
    }

    // upstream: test "Metrics: adjust icon height by percentage"
    #[test]
    fn Metrics_adjust_icon_height_by_percentage() {
        let mut set = ModifierSet::new();
        set.insert(Key::IconHeight, Modifier::Percent(0.75));
        let mut m = init();
        m.icon_height = 100.0;
        m.icon_height_single = 80.0;
        m.face_height = 100.0;
        m.face_y = 1.0;
        m.apply(set);
        assert_eq!(75.0, m.icon_height);
        assert_eq!(60.0, m.icon_height_single);
        assert_eq!(100.0, m.face_height);
        assert_eq!(1.0, m.face_y);
    }

    // upstream: test "Metrics: adjust icon height by absolute pixels"
    #[test]
    fn Metrics_adjust_icon_height_by_absolute_pixels() {
        let mut set = ModifierSet::new();
        set.insert(Key::IconHeight, Modifier::Absolute(-5));
        let mut m = init();
        m.icon_height = 100.0;
        m.icon_height_single = 80.0;
        m.face_height = 100.0;
        m.face_y = 1.0;
        m.apply(set);
        assert_eq!(95.0, m.icon_height);
        assert_eq!(75.0, m.icon_height_single);
        assert_eq!(100.0, m.face_height);
        assert_eq!(1.0, m.face_y);
    }

    // upstream: test "Modifier: parse absolute"
    #[test]
    fn Modifier_parse_absolute() {
        assert_eq!(Modifier::Absolute(100), Modifier::parse("100").unwrap());
        assert_eq!(Modifier::Absolute(-100), Modifier::parse("-100").unwrap());
    }

    // upstream: test "Modifier: parse percent"
    #[test]
    fn Modifier_parse_percent() {
        assert_eq!(Modifier::Percent(1.2), Modifier::parse("20%").unwrap());
        assert_eq!(Modifier::Percent(0.8), Modifier::parse("-20%").unwrap());
        assert_eq!(Modifier::Percent(1.0), Modifier::parse("0%").unwrap());
    }

    // upstream: test "Modifier: percent"
    #[test]
    fn Modifier_percent() {
        assert_eq!(80, Modifier::Percent(0.8).apply_u32(100));
        assert_eq!(180, Modifier::Percent(1.8).apply_u32(100));
    }

    // upstream: test "Modifier: absolute"
    #[test]
    fn Modifier_absolute() {
        assert_eq!(0, Modifier::Absolute(-100).apply_u32(100));
        assert_eq!(0, Modifier::Absolute(-120).apply_u32(100));
        assert_eq!(200, Modifier::Absolute(100).apply_u32(100));
    }
}
