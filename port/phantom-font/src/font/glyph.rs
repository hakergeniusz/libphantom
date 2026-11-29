// SPDX-License-Identifier: MIT
// Upstream: src/font/Glyph.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-29
//! Glyph sizing/alignment constraints. Faithful translation of
//! `src/font/Glyph.zig` (`Size`, `RenderOptions.Constraint` and the
//! `Constraints` test block).

use super::metrics::Metrics;

/// `Glyph.Size` from Glyph.zig:25. Cell-relative pixel rectangle, y-up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Size {
    pub width: f64,
    pub height: f64,
    pub x: f64,
    pub y: f64,
}

/// `RenderOptions.Constraint.Size` (Glyph.zig:121).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConstraintSize {
    None,
    Fit,
    Cover,
    FitCover1,
    Stretch,
}

/// `RenderOptions.Constraint.Align` (Glyph.zig:141).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    None,
    Start,
    End,
    Center,
    Center1,
}

/// `RenderOptions.Constraint.Height` (Glyph.zig:158).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Height {
    Cell,
    Icon,
}

/// `RenderOptions.Constraint` (Glyph.zig:83), field-for-field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Constraint {
    pub size: ConstraintSize,
    pub align_vertical: Align,
    pub align_horizontal: Align,
    pub pad_top: f64,
    pub pad_left: f64,
    pub pad_right: f64,
    pub pad_bottom: f64,
    pub relative_width: f64,
    pub relative_height: f64,
    pub relative_x: f64,
    pub relative_y: f64,
    pub max_xy_ratio: Option<f64>,
    /// Upstream u2 (0..=3); kept as u8, values are the same.
    pub max_constraint_width: u8,
    pub height: Height,
}

impl Default for Constraint {
    fn default() -> Self {
        Constraint::NONE
    }
}

impl Constraint {
    /// `Constraint.none` (Glyph.zig:85). Const form for generated tables.
    pub const NONE: Constraint = Constraint {
        size: ConstraintSize::None,
        align_vertical: Align::None,
        align_horizontal: Align::None,
        pad_top: 0.0,
        pad_left: 0.0,
        pad_right: 0.0,
        pad_bottom: 0.0,
        relative_width: 1.0,
        relative_height: 1.0,
        relative_x: 0.0,
        relative_y: 0.0,
        max_xy_ratio: None,
        max_constraint_width: 2,
        height: Height::Cell,
    };
    pub const none: Constraint = Constraint::NONE;

    /// `Constraint.doesAnything` (Glyph.zig:172).
    pub fn does_anything(self) -> bool {
        self.size != ConstraintSize::None
            || self.align_horizontal != Align::None
            || self.align_vertical != Align::None
    }

    /// `Constraint.constrain` (Glyph.zig:180).
    pub fn constrain(self, glyph: Size, metrics: Metrics, constraint_width: u8) -> Size {
        if !self.does_anything() {
            return glyph;
        }
        if (self.size == ConstraintSize::Stretch) {
            let mut m = metrics;
            m.face_width = m.cell_width as f64;
            m.face_height = m.cell_height as f64;
            m.face_y = 0.0;
            let mut c = self;
            c.pad_bottom = c.pad_bottom.max(0.0);
            c.pad_top = c.pad_top.max(0.0);
            c.pad_left = c.pad_left.max(0.0);
            c.pad_right = c.pad_right.max(0.0);
            return c.constrain_inner(glyph, m, constraint_width);
        }
        self.constrain_inner(glyph, metrics, constraint_width)
    }

    fn constrain_inner(self, glyph: Size, metrics: Metrics, constraint_width: u8) -> Size {
        // For extra-wide font faces, never stretch across two cells.
        let min_constraint_width = if self.size == ConstraintSize::Stretch
            && metrics.face_width > 0.9 * metrics.face_height
        {
            1
        } else {
            self.max_constraint_width.min(constraint_width)
        };

        let group_width = glyph.width / self.relative_width;
        let group_height = glyph.height / self.relative_height;
        let mut group = Size {
            width: group_width,
            height: group_height,
            x: glyph.x - group_width * self.relative_x,
            y: glyph.y - group_height * self.relative_y,
        };

        let (width_factor, height_factor) =
            self.scale_factors(group, metrics, min_constraint_width);
        let center_x = group.x + group.width / 2.0;
        let center_y = group.y + group.height / 2.0;
        group.width *= width_factor;
        group.height *= height_factor;
        group.x = center_x - group.width / 2.0;
        group.y = center_y - group.height / 2.0;

        group.y = self.aligned_y(group, metrics);
        group.x = self.aligned_x(group, metrics, min_constraint_width);

        Size {
            width: width_factor * glyph.width,
            height: height_factor * glyph.height,
            x: group.x + group.width * self.relative_x,
            y: group.y + group.height * self.relative_y,
        }
    }

    /// `Constraint.scale_factors` (Glyph.zig:273).
    fn scale_factors(
        self,
        group: Size,
        metrics: Metrics,
        min_constraint_width: u8,
    ) -> (f64, f64) {
        if (self.size == ConstraintSize::None) {
            return (1.0, 1.0);
        }
        let multi_cell = min_constraint_width > 1;
        let pad_width_factor = min_constraint_width as f64 - (self.pad_left + self.pad_right);
        let pad_height_factor = 1.0 - (self.pad_bottom + self.pad_top);
        let target_width = pad_width_factor * metrics.face_width;
        let target_height = pad_height_factor
            * match self.height {
                Height::Cell => metrics.face_height,
                Height::Icon => {
                    if multi_cell { metrics.icon_height } else { metrics.icon_height_single }
                }
            };
        let mut width_factor = target_width / group.width;
        let mut height_factor = target_height / group.height;

        match self.size {
            ConstraintSize::None => unreachable!(),
            ConstraintSize::Fit => {
                height_factor = 1.0f64.min(width_factor).min(height_factor);
                width_factor = height_factor;
            }
            ConstraintSize::Cover => {
                height_factor = width_factor.min(height_factor);
                width_factor = height_factor;
            }
            ConstraintSize::FitCover1 => {
                height_factor = width_factor.min(height_factor);
                if (multi_cell && height_factor > 1.0) {
                    let (_, single_height_factor) = self.scale_factors(group, metrics, 1);
                    height_factor = 1.0f64.max(single_height_factor);
                }
                width_factor = height_factor;
            }
            ConstraintSize::Stretch => {}
        }

        if let Some(ratio) = self.max_xy_ratio {
            if group.width * width_factor > group.height * height_factor * ratio {
                width_factor = group.height * height_factor * ratio / group.width;
            }
        }
        (width_factor, height_factor)
    }

    /// `Constraint.aligned_y` (Glyph.zig:352).
    fn aligned_y(self, group: Size, metrics: Metrics) -> f64 {
        if self.size == ConstraintSize::None && self.align_vertical == Align::None {
            return group.y;
        }
        let pad_bottom_dy = self.pad_bottom * metrics.face_height;
        let pad_top_dy = self.pad_top * metrics.face_height;
        let start_y = metrics.face_y + pad_bottom_dy;
        let end_y = metrics.face_y + (metrics.face_height - group.height - pad_top_dy);
        let center_y = (start_y + end_y) / 2.0;
        match self.align_vertical {
            Align::None => {
                if end_y < start_y { center_y } else { start_y.max(group.y.min(end_y)) }
            }
            Align::Start => start_y,
            Align::End => end_y,
            Align::Center | Align::Center1 => center_y,
        }
    }

    /// `Constraint.aligned_x` (Glyph.zig:390).
    fn aligned_x(self, group: Size, metrics: Metrics, min_constraint_width: u8) -> f64 {
        if self.size == ConstraintSize::None && self.align_horizontal == Align::None {
            return group.x;
        }
        let full_face_span = metrics.face_width
            + (min_constraint_width.saturating_sub(1) as f64) * (metrics.cell_width as f64);
        let pad_left_dx = self.pad_left * metrics.face_width;
        let pad_right_dx = self.pad_right * metrics.face_width;
        let start_x = pad_left_dx;
        let end_x = full_face_span - group.width - pad_right_dx;
        match self.align_horizontal {
            Align::None => start_x.max(group.x.min(end_x)),
            Align::Start => start_x,
            Align::End => start_x.max(end_x),
            Align::Center => start_x.max((start_x + end_x) / 2.0),
            Align::Center1 => {
                let end1_x = metrics.face_width - group.width - pad_right_dx;
                start_x.max((start_x + end1_x) / 2.0)
            }
        }
    }
}

// upstream: test "Constraints" (Glyph.zig:437).
#[cfg(test)]
mod tests {
    use super::*;
    use super::super::nerd_font_attributes::get_constraint;

    // Zig datastruct/comparison.zig expectApproxEqual: recurse into
    // struct fields and use sqrt(f64::EPSILON) relative tolerance.
    fn assert_approx(expected: Size, actual: Size) {
        let tolerance = f64::EPSILON.sqrt();
        for pair in [(expected.width, actual.width),
                     (expected.height, actual.height),
                     (expected.x, actual.x),
                     (expected.y, actual.y)] {
            let (e, a) = pair;
            assert!(
                (e - a).abs() <= e.abs().max(a.abs()) * tolerance,
                "expected approximately {e}, found {a}"
            );
        }
    }

    #[test]
    fn constraints() {
        let metrics = Metrics {
            cell_width: 10,
            cell_height: 22,
            cell_baseline: 5,
            underline_position: 19,
            underline_thickness: 1,
            strikethrough_position: 12,
            strikethrough_thickness: 1,
            overline_position: 0,
            overline_thickness: 1,
            box_thickness: 1,
            cursor_thickness: 1,
            cursor_height: 22,
            icon_height: 21.12,
            icon_height_single: 44.48 / 3.0,
            face_width: 9.6,
            face_height: 21.12,
            face_y: 0.2,
        };

        // ASCII (no constraint).
        {
            let constraint = Constraint::none;
            let glyph_x = Size { width: 6.784, height: 15.28, x: 1.408, y: 4.84 };
            for constraint_width in [1, 2] {
                assert_approx(glyph_x, constraint.constrain(glyph_x, metrics, constraint_width));
            }
        }

        // Symbol, size = fit.
        {
            let constraint = Constraint { size: ConstraintSize::Fit, ..Default::default() };
            let glyph = Size { width: 10.272, height: 10.272, x: 2.864, y: 5.304 };
            assert_approx(
                Size { width: metrics.face_width, height: metrics.face_width, x: 0.0, y: 5.64 },
                constraint.constrain(glyph, metrics, 1),
            );
            assert_approx(glyph, constraint.constrain(glyph, metrics, 2));
        }

        // Emoji, cover + center + padding.
        {
            let constraint = Constraint {
                size: ConstraintSize::Cover,
                align_horizontal: Align::Center,
                align_vertical: Align::Center,
                pad_left: 0.025,
                pad_right: 0.025,
                ..Default::default()
            };
            let glyph = Size { width: 20.0, height: 20.0, x: 0.46, y: 1.0 };
            assert_approx(
                Size { width: 18.72, height: 18.72, x: 0.44, y: 1.4 },
                constraint.constrain(glyph, metrics, 2),
            );
        }

        // Nerd Font default (0xEA61).
        {
            let constraint = get_constraint(0xea61).unwrap();
            assert_eq!(ConstraintSize::FitCover1, constraint.size);
            assert_eq!(Height::Icon, constraint.height);
            assert_eq!(Align::Center1, constraint.align_horizontal);
            assert_eq!(Align::Center1, constraint.align_vertical);
            let glyph = Size {
                width: 9.015625, height: 13.015625, x: 3.015625, y: 3.76525,
            };
            assert_approx(
                Size {
                    width: 7.2125, height: 10.4125, x: 0.8125,
                    y: 5.950695224719102,
                },
                constraint.constrain(glyph, metrics, 1),
            );
            assert_approx(
                Size {
                    width: glyph.width, height: glyph.height, x: 1.015625,
                    y: 4.7483690308988775,
                },
                constraint.constrain(glyph, metrics, 2),
            );
        }

        // Nerd Font stretch (0xE0C0).
        {
            let constraint = get_constraint(0xe0c0).unwrap();
            assert_eq!(ConstraintSize::Stretch, constraint.size);
            assert_eq!(Height::Cell, constraint.height);
            assert_eq!(Align::Start, constraint.align_horizontal);
            assert_eq!(Align::Center1, constraint.align_vertical);
            let glyph = Size {
                width: 16.796875, height: 16.46875, x: -0.796875, y: 1.7109375,
            };
            assert_approx(
                Size {
                    width: metrics.cell_width as f64, height: metrics.cell_height as f64,
                    x: 0.0, y: 0.0,
                },
                constraint.constrain(glyph, metrics, 1),
            );
            assert_approx(
                Size {
                    width: (2 * metrics.cell_width) as f64, height: metrics.cell_height as f64,
                    x: 0.0, y: 0.0,
                },
                constraint.constrain(glyph, metrics, 2),
            );
        }
    }
}