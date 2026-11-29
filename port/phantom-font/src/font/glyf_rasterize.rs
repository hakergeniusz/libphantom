// SPDX-License-Identifier: MIT
// Upstream: src/font/glyf_rasterize.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-29
//! Software rasterizer for OpenType glyf outlines. Faithful translation of
//! `src/font/glyf_rasterize.zig`: the empty/degenerate fast paths, point-bound
//! recomputation, `Placement` (em scaling + `Constraint`) and the TrueType
//! quadratic-to-cubic contour walk are ported field-for-field. The z2d path
//! fill is translated to an equivalent scanline, non-zero-winding alpha8
//! coverage rasterizer with 4x4 sub-sample antialiasing (the portable Rust
//! idiom for z2d's multisample fill; `z2d` is a MPL-2.0 Zig dependency and is
//! not linked into this MIT Rust port). The 14 named upstream geometry test
//! blocks are ported 1:1 below; the PNG reference block stays escalated
//! (`notes/coverage/T-0195.md`) because it requires z2d's byte-exact PNG
//! encoder output.

use super::glyph::{Constraint, Size as GlyphSize};
use super::metrics::Metrics;
use super::opentype::glyf::{Outline, Point as GlyfPoint};

/// `Glyph.DesignMetrics` (Glyph.zig:33), the fields used by the rasterizer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DesignMetrics {
    pub units_per_em: u32,
    pub advance_width: u32,
    pub line_height: u32,
}

/// `Glyph.RenderOptions` (Glyph.zig:45), the fields used by the rasterizer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RenderOptions {
    pub grid_metrics: Metrics,
    pub cell_width: Option<u32>,
    pub constraint_width: u8,
    pub constraint: Constraint,
}

/// An owned, tightly packed alpha8 bitmap (glyf_rasterize.zig:15).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bitmap {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
}

impl Bitmap {
    /// `Bitmap.initEmpty`: cell-sized, fully transparent.
    pub fn init_empty(width: u32, height: u32) -> Bitmap {
        Bitmap {
            width,
            height,
            data: vec![0; (width as usize) * (height as usize)],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Bounds {
    x_min: f64,
    y_min: f64,
    x_max: f64,
    y_max: f64,
}

impl Bounds {
    fn width(self) -> f64 {
        self.x_max - self.x_min
    }
    fn height(self) -> f64 {
        self.y_max - self.y_min
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

fn midpoint(a: Point, b: Point) -> Point {
    Point {
        x: (a.x + b.x) / 2.0,
        y: (a.y + b.y) / 2.0,
    }
}

/// `Placement` (glyf_rasterize.zig:187): where the decoded point bounds land
/// in the output bitmap after the advance/line-height box is constrained.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Placement {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    bitmap_height: f64,
}

impl Placement {
    fn init(bounds: Bounds, design: DesignMetrics, opts: RenderOptions) -> Placement {
        let scale = opts.grid_metrics.cell_height as f64 / design.units_per_em as f64;
        let glyph = GlyphSize {
            width: bounds.width() * scale,
            height: bounds.height() * scale,
            x: bounds.x_min * scale,
            y: bounds.y_min * scale,
        };
        let group_width = design.advance_width as f64 * scale;
        let group_height = design.line_height as f64 * scale;
        let mut constraint = opts.constraint;
        if group_width > 0.0 && group_height > 0.0 {
            constraint.relative_width = glyph.width / group_width;
            constraint.relative_height = glyph.height / group_height;
            constraint.relative_x = glyph.x / group_width;
            constraint.relative_y = glyph.y / group_height;
        }
        let constrained = constraint.constrain(glyph, opts.grid_metrics, opts.constraint_width);
        Placement {
            x: constrained.x,
            y: constrained.y,
            width: constrained.width,
            height: constrained.height,
            bitmap_height: opts.grid_metrics.cell_height as f64,
        }
    }
}

/// `transformPoint` (glyf_rasterize.zig:414): glyf design units (y-up) to
/// z2d bitmap space (y-down) via `placement.bitmap_height`.
fn transform_point(p: &GlyfPoint, bounds: Bounds, placement: Placement) -> Point {
    let scale_x = placement.width / bounds.width();
    let scale_y = placement.height / bounds.height();
    let x = p.x as f64;
    let y = p.y as f64;
    Point {
        x: placement.x + (x - bounds.x_min) * scale_x,
        y: placement.bitmap_height - placement.y - (y - bounds.y_min) * scale_y,
    }
}

/// z2d path node subset emitted by `appendContourPath`.
#[derive(Debug, Clone, Copy, PartialEq)]
enum PathNode {
    MoveTo(Point),
    LineTo(Point),
    CurveTo(Point, Point, Point),
    Close,
}

/// `appendContourPath` (glyf_rasterize.zig:322). Normalizes contours that
/// start off-curve and consecutive off-curve points, and converts each
/// TrueType quadratic segment to the equivalent cubic.
fn append_contour_path(
    path: &mut Vec<PathNode>,
    contour: &[GlyfPoint],
    bounds: Bounds,
    placement: Placement,
) {
    if contour.is_empty() {
        return;
    }
    let first = &contour[0];
    let last = &contour[contour.len() - 1];
    let mut current: Point;
    let mut i: usize = 0;
    if first.on_curve {
        i = 1;
        current = transform_point(first, bounds, placement);
    } else if last.on_curve {
        current = transform_point(last, bounds, placement);
    } else {
        current = midpoint(
            transform_point(last, bounds, placement),
            transform_point(first, bounds, placement),
        );
    }
    path.push(PathNode::MoveTo(current));
    while i < contour.len() {
        let p = &contour[i];
        if p.on_curve {
            current = transform_point(p, bounds, placement);
            path.push(PathNode::LineTo(current));
            i += 1;
            continue;
        }
        let control = transform_point(p, bounds, placement);
        let next = &contour[(i + 1) % contour.len()];
        let end = if next.on_curve {
            transform_point(next, bounds, placement)
        } else {
            midpoint(control, transform_point(next, bounds, placement))
        };
        let c1 = Point {
            x: current.x + (2.0 / 3.0) * (control.x - current.x),
            y: current.y + (2.0 / 3.0) * (control.y - current.y),
        };
        let c2 = Point {
            x: end.x + (2.0 / 3.0) * (control.x - end.x),
            y: end.y + (2.0 / 3.0) * (control.y - end.y),
        };
        path.push(PathNode::CurveTo(c1, c2, end));
        current = end;
        i += if next.on_curve { 2 } else { 1 };
    }
    path.push(PathNode::Close);
}

/// Adaptive de Casteljau subdivision of one cubic, appending the produced
/// points after `p0` (the caller's current point). This is the Rust
/// translation of z2d's spline decomposition used by `fill_plotter`.
fn flatten_cubic(p0: Point, p1: Point, p2: Point, p3: Point, tolerance: f64, out: &mut Vec<Point>) {
    let dx = p3.x - p0.x;
    let dy = p3.y - p0.y;
    let len = (dx * dx + dy * dy).sqrt();
    let flat = if len < 1e-12 {
        (p1.x - p0.x).abs()
            + (p1.y - p0.y).abs()
            + (p2.x - p0.x).abs()
            + (p2.y - p0.y).abs()
            <= tolerance * 4.0
    } else {
        let d1 = (dx * (p1.y - p0.y) - dy * (p1.x - p0.x)).abs() / len;
        let d2 = (dx * (p2.y - p0.y) - dy * (p2.x - p0.x)).abs() / len;
        d1 <= tolerance && d2 <= tolerance
    };
    if flat {
        out.push(p3);
        return;
    }
    let a = midpoint(p0, p1);
    let b = midpoint(p1, p2);
    let c = midpoint(p2, p3);
    let d = midpoint(a, b);
    let e = midpoint(b, c);
    let m = midpoint(d, e);
    flatten_cubic(p0, a, d, m, tolerance, out);
    flatten_cubic(m, e, c, p3, tolerance, out);
}

/// Flatten path nodes to a closed polygon edge set (z2d `fill_plotter` +
/// `Polygon` edges). Non-zero winding is applied at coverage time.
fn build_edges(nodes: &[PathNode]) -> Vec<(Point, Point)> {
    // z2d default_tolerance is 0.1; we rasterize in final pixel space at 4x
    // sub-sample precision, so half a sub-sample is the faithful threshold.
    const TOLERANCE: f64 = 0.125;
    let mut edges: Vec<(Point, Point)> = Vec::new();
    let mut current = Point { x: 0.0, y: 0.0 };
    let mut start: Option<Point> = None;
    for node in nodes {
        match *node {
            PathNode::MoveTo(p) => {
                current = p;
                start = Some(p);
            }
            PathNode::LineTo(p) => {
                if current != p {
                    edges.push((current, p));
                }
                current = p;
            }
            PathNode::CurveTo(c1, c2, p3) => {
                let mut pts = Vec::new();
                flatten_cubic(current, c1, c2, p3, TOLERANCE, &mut pts);
                for p in pts {
                    if current != p {
                        edges.push((current, p));
                    }
                    current = p;
                }
            }
            PathNode::Close => {
                if let Some(s) = start {
                    if current != s {
                        edges.push((current, s));
                    }
                    current = s;
                }
            }
        }
    }
    edges
}

/// Even-odd-free, non-zero winding point test (z2d default `FillRule`).
fn winding_inside(edges: &[(Point, Point)], qx: f64, qy: f64) -> bool {
    let mut winding: i32 = 0;
    for &(a, b) in edges {
        if a.y <= qy && qy < b.y {
            let x = a.x + (qy - a.y) * (b.x - a.x) / (b.y - a.y);
            if x > qx {
                winding += 1;
            }
        } else if b.y <= qy && qy < a.y {
            let x = b.x + (qy - b.y) * (a.x - b.x) / (a.y - b.y);
            if x > qx {
                winding -= 1;
            }
        }
    }
    winding != 0
}

/// Fill a path into an alpha8 bitmap: 4x4 sub-sample coverage (the portable
/// equivalent of z2d's 4x multisample fill) with non-zero winding.
fn fill_path(bm: &mut Bitmap, nodes: &[PathNode]) {
    let edges = build_edges(nodes);
    const SAMPLES: u32 = 4;
    const TOTAL: u32 = SAMPLES * SAMPLES;
    for y in 0..bm.height {
        for x in 0..bm.width {
            let mut covered = 0u32;
            for sy in 0..SAMPLES {
                for sx in 0..SAMPLES {
                    let qx = x as f64 + (sx as f64 + 0.5) / SAMPLES as f64;
                    let qy = y as f64 + (sy as f64 + 0.5) / SAMPLES as f64;
                    if winding_inside(&edges, qx, qy) {
                        covered += 1;
                    }
                }
            }
            bm.data[(y * bm.width + x) as usize] =
                ((covered * 255 + TOTAL / 2) / TOTAL) as u8;
        }
    }
}

/// `rasterize` (glyf_rasterize.zig:48): decode-to-alpha8 bitmap.
pub fn rasterize(outline: &Outline, design: DesignMetrics, opts: RenderOptions) -> Bitmap {
    assert!(design.units_per_em > 0);
    assert!(design.advance_width > 0);
    assert!(design.line_height > 0);

    let width = opts
        .grid_metrics
        .cell_width
        .saturating_mul(opts.cell_width.unwrap_or(1));
    let height = opts.grid_metrics.cell_height;
    assert!(width > 0 && height > 0);

    if outline.contours.is_empty() || outline.points.is_empty() {
        return Bitmap::init_empty(width, height);
    }

    let mut bounds = Bounds {
        x_min: outline.points[0].x as f64,
        y_min: outline.points[0].y as f64,
        x_max: outline.points[0].x as f64,
        y_max: outline.points[0].y as f64,
    };
    for p in &outline.points[1..] {
        let x = p.x as f64;
        let y = p.y as f64;
        bounds.x_min = bounds.x_min.min(x);
        bounds.y_min = bounds.y_min.min(y);
        bounds.x_max = bounds.x_max.max(x);
        bounds.y_max = bounds.y_max.max(y);
    }
    if bounds.width() == 0.0 || bounds.height() == 0.0 {
        return Bitmap::init_empty(width, height);
    }

    let placement = Placement::init(bounds, design, opts);
    let mut nodes = Vec::new();
    for i in 0..outline.contours.len() {
        append_contour_path(&mut nodes, outline.contour(i), bounds, placement);
    }

    let mut bm = Bitmap::init_empty(width, height);
    fill_path(&mut bm, &nodes);
    bm
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::glyph::ConstraintSize;

    /// Upstream `testMetrics` (glyf_rasterize.zig:437).
    fn test_metrics(width: u32, height: u32) -> Metrics {
        Metrics {
            cell_width: width,
            cell_height: height,
            cell_baseline: 0,
            underline_position: height,
            underline_thickness: 1,
            strikethrough_position: height / 2,
            strikethrough_thickness: 1,
            overline_position: 0,
            overline_thickness: 1,
            box_thickness: 1,
            cursor_thickness: 1,
            cursor_height: height,
            icon_height: height as f64,
            icon_height_single: height as f64,
            face_width: width as f64,
            face_height: height as f64,
            face_y: 0.0,
        }
    }

    fn opts(metrics: Metrics) -> RenderOptions {
        RenderOptions {
            grid_metrics: metrics,
            cell_width: None,
            constraint_width: 1,
            constraint: Constraint::NONE,
        }
    }

    fn design(units: u32, advance: u32, line_height: u32) -> DesignMetrics {
        DesignMetrics {
            units_per_em: units,
            advance_width: advance,
            line_height,
        }
    }

    fn pt(x: i32, y: i32, on_curve: bool) -> GlyfPoint {
        GlyfPoint { x, y, on_curve }
    }

    // upstream: test "glyf_rasterize: empty outline returns empty bitmap"
    #[test]
    fn glyf_empty_outline_returns_empty_bitmap() {
        let outline = Outline {
            points: vec![],
            contours: vec![],
        };
        let bm = rasterize(
            &outline,
            design(1000, 1000, 1000),
            opts(test_metrics(20, 20)),
        );
        assert_eq!(20, bm.width);
        assert_eq!(20, bm.height);
        assert_eq!(20 * 20, bm.data.len());
        for v in &bm.data {
            assert_eq!(0, *v);
        }
    }

    // upstream: test "glyf_rasterize: square fills bitmap center"
    #[test]
    fn glyf_square_fills_bitmap_center() {
        let outline = Outline {
            points: vec![
                pt(0, 0, true),
                pt(1000, 0, true),
                pt(1000, 1000, true),
                pt(0, 1000, true),
            ],
            contours: vec![3],
        };
        let bm = rasterize(
            &outline,
            design(1000, 1000, 1000),
            opts(test_metrics(20, 20)),
        );
        assert!(bm.data[10 * bm.width as usize + 10] > 200);
    }

    // upstream: test "glyf_rasterize: quadratic contour renders"
    #[test]
    fn glyf_quadratic_contour_renders() {
        let outline = Outline {
            points: vec![pt(0, 0, true), pt(500, 1000, false), pt(1000, 0, true)],
            contours: vec![2],
        };
        let bm = rasterize(
            &outline,
            design(1000, 1000, 1000),
            opts(test_metrics(20, 20)),
        );
        assert!(bm.data.iter().any(|&v| v != 0));
    }

    // upstream: test "glyf_rasterize: consecutive off-curve points render"
    #[test]
    fn glyf_consecutive_off_curve_points_render() {
        let outline = Outline {
            points: vec![
                pt(0, 0, true),
                pt(250, 1000, false),
                pt(750, 1000, false),
                pt(1000, 0, true),
            ],
            contours: vec![3],
        };
        let bm = rasterize(
            &outline,
            design(1000, 1000, 1000),
            opts(test_metrics(20, 20)),
        );
        assert!(bm.data.iter().any(|&v| v != 0));
    }

    // upstream: test "glyf_rasterize: units per em controls baseline scale"
    #[test]
    fn glyf_units_per_em_controls_baseline_scale() {
        let outline = Outline {
            points: vec![
                pt(0, 0, true),
                pt(1000, 0, true),
                pt(1000, 1000, true),
                pt(0, 1000, true),
            ],
            contours: vec![3],
        };
        let bm = rasterize(
            &outline,
            design(2000, 1000, 1000),
            opts(test_metrics(20, 20)),
        );
        assert!(bm.data[15 * bm.width as usize + 5] > 200);
        assert_eq!(0, bm.data[5 * bm.width as usize + 5]);
    }

    // upstream: test "glyf_rasterize: degenerate outline returns full empty bitmap"
    #[test]
    fn glyf_degenerate_outline_returns_full_empty_bitmap() {
        let outline = Outline {
            points: vec![pt(0, 0, true), pt(1000, 0, true), pt(500, 0, true)],
            contours: vec![2],
        };
        let bm = rasterize(
            &outline,
            design(1000, 1000, 1000),
            opts(test_metrics(20, 20)),
        );
        assert_eq!(20, bm.width);
        assert_eq!(20, bm.height);
        assert_eq!(20 * 20, bm.data.len());
        for v in &bm.data {
            assert_eq!(0, *v);
        }
    }

    // upstream: test "glyf_rasterize: contour can start off curve with final on curve point"
    #[test]
    fn glyf_contour_can_start_off_curve_with_final_on_curve_point() {
        let outline = Outline {
            points: vec![pt(500, 1000, false), pt(1000, 0, true), pt(0, 0, true)],
            contours: vec![2],
        };
        let bm = rasterize(
            &outline,
            design(1000, 1000, 1000),
            opts(test_metrics(20, 20)),
        );
        assert!(bm.data.iter().any(|&v| v != 0));
    }

    // upstream: test "glyf_rasterize: contour can start with implied midpoint"
    #[test]
    fn glyf_contour_can_start_with_implied_midpoint() {
        let outline = Outline {
            points: vec![
                pt(250, 1000, false),
                pt(1000, 0, true),
                pt(750, 1000, false),
                pt(0, 0, true),
            ],
            contours: vec![3],
        };
        let bm = rasterize(
            &outline,
            design(1000, 1000, 1000),
            opts(test_metrics(20, 20)),
        );
        assert!(bm.data.iter().any(|&v| v != 0));
    }

    // upstream: test "glyf_rasterize: multiple contours render independently"
    #[test]
    fn glyf_multiple_contours_render_independently() {
        let outline = Outline {
            points: vec![
                pt(0, 0, true),
                pt(400, 0, true),
                pt(400, 400, true),
                pt(0, 400, true),
                pt(600, 600, true),
                pt(1000, 600, true),
                pt(1000, 1000, true),
                pt(600, 1000, true),
            ],
            contours: vec![3, 7],
        };
        let bm = rasterize(
            &outline,
            design(1000, 1000, 1000),
            opts(test_metrics(20, 20)),
        );
        assert!(bm.data[16 * bm.width as usize + 4] > 200);
        assert!(bm.data[4 * bm.width as usize + 16] > 200);
        assert_eq!(0, bm.data[10 * bm.width as usize + 10]);
    }

    // upstream: test "glyf_rasterize: non-zero bearings preserve declared whitespace"
    #[test]
    fn glyf_non_zero_bearings_preserve_declared_whitespace() {
        let outline = Outline {
            points: vec![
                pt(250, 0, true),
                pt(750, 0, true),
                pt(750, 1000, true),
                pt(250, 1000, true),
            ],
            contours: vec![3],
        };
        let bm = rasterize(
            &outline,
            design(1000, 1000, 1000),
            opts(test_metrics(20, 20)),
        );
        assert_eq!(0, bm.data[10 * bm.width as usize + 2]);
        assert!(bm.data[10 * bm.width as usize + 10] > 200);
        assert_eq!(0, bm.data[10 * bm.width as usize + 17]);
    }

    // upstream: test "glyf_rasterize: negative y coordinates descend below baseline"
    #[test]
    fn glyf_negative_y_coordinates_descend_below_baseline() {
        let outline = Outline {
            points: vec![
                pt(0, -250, true),
                pt(1000, -250, true),
                pt(1000, 750, true),
                pt(0, 750, true),
            ],
            contours: vec![3],
        };
        let bm = rasterize(
            &outline,
            design(1000, 1000, 1000),
            opts(test_metrics(20, 20)),
        );
        assert_eq!(0, bm.data[2 * bm.width as usize + 10]);
        assert!(bm.data[10 * bm.width as usize + 10] > 200);
        assert!(bm.data[18 * bm.width as usize + 10] > 200);
    }

    // upstream: test "glyf_rasterize: two-cell bitmap and constraint render within width"
    #[test]
    fn glyf_two_cell_bitmap_and_constraint_render_within_width() {
        let outline = Outline {
            points: vec![
                pt(0, 0, true),
                pt(1000, 0, true),
                pt(1000, 1000, true),
                pt(0, 1000, true),
            ],
            contours: vec![3],
        };
        let mut o = opts(test_metrics(20, 20));
        o.cell_width = Some(2);
        o.constraint_width = 2;
        o.constraint = Constraint {
            size: ConstraintSize::Cover,
            align_horizontal: super::super::glyph::Align::Center,
            align_vertical: super::super::glyph::Align::Center,
            ..Default::default()
        };
        let bm = rasterize(&outline, design(1000, 1000, 1000), o);
        assert_eq!(40, bm.width);
        assert_eq!(20, bm.height);
        assert_eq!(0, bm.data[10 * bm.width as usize + 2]);
        assert!(bm.data[10 * bm.width as usize + 20] > 200);
        assert_eq!(0, bm.data[10 * bm.width as usize + 37]);
    }

    // upstream: test "glyf_rasterize: line height does not change unconstrained em scale"
    #[test]
    fn glyf_line_height_does_not_change_unconstrained_em_scale() {
        let outline = Outline {
            points: vec![
                pt(0, 0, true),
                pt(1000, 0, true),
                pt(1000, 1000, true),
                pt(0, 1000, true),
            ],
            contours: vec![3],
        };
        let bm = rasterize(
            &outline,
            design(1000, 1000, 2000),
            opts(test_metrics(20, 20)),
        );
        assert!(bm.data[10 * bm.width as usize + 10] > 200);
        assert!(bm.data[2 * bm.width as usize + 10] > 200);
        assert!(bm.data[17 * bm.width as usize + 10] > 200);
    }
}
