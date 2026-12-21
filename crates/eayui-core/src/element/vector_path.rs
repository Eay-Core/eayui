//! Arbitrary 2D vector paths (`MoveTo`, `LineTo`, quadratic & cubic Béziers, and arcs)
//! plus fill and stroke styles for [`CanvasPainter`](super::super::CanvasPainter).

use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Winding rule used when filling self-intersecting or compound [`VectorPath`]s.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum FillRule {
    /// Non-zero winding rule (default, matches SVG `nonzero`).
    #[default]
    NonZero,
    /// Alternating even-odd rule (matches SVG `evenodd`, ideal for cutouts/holes).
    EvenOdd,
}

/// Cap drawn at open endpoints of a stroked [`VectorPath`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum LineCap {
    /// Flat cap flush with the endpoint (default).
    #[default]
    Butt,
    /// Semicircular cap extending by half the stroke width.
    Round,
    /// Square cap extending by half the stroke width.
    Square,
}

/// Join drawn where two stroked segments meet at an angle.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum LineJoin {
    /// Sharp corner clamped by [`StrokeStyle::miter_limit`] (default).
    #[default]
    Miter,
    /// Circular arc join.
    Round,
    /// Flattened bevel join.
    Bevel,
}

/// Stroke configuration for [`CanvasPainter::stroke_path`](super::super::CanvasPainter::stroke_path).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct StrokeStyle {
    /// Stroke width in logical pixels (clamped to `>= 0.0`).
    pub width: f32,
    /// Cap shape at open subpath endpoints.
    pub cap: LineCap,
    /// Join shape at corners between segments.
    pub join: LineJoin,
    /// Maximum miter length ratio before falling back to a bevel join.
    pub miter_limit: f32,
    /// Optional alternating `[on, off, ...]` dash lengths in logical pixels.
    pub dash: Vec<f32>,
    /// Starting phase offset into `dash` in logical pixels.
    pub dash_offset: f32,
}

impl Default for StrokeStyle {
    fn default() -> Self {
        Self::new(1.0)
    }
}

impl StrokeStyle {
    /// Creates a solid stroke of `width` logical pixels with butt caps and miter joins.
    #[must_use]
    pub fn new(width: f32) -> Self {
        Self {
            width: width.max(0.0),
            cap: LineCap::Butt,
            join: LineJoin::Miter,
            miter_limit: 4.0,
            dash: Vec::new(),
            dash_offset: 0.0,
        }
    }

    /// Sets the endpoint [`LineCap`].
    #[must_use]
    pub fn cap(mut self, cap: LineCap) -> Self {
        self.cap = cap;
        self
    }

    /// Sets the corner [`LineJoin`].
    #[must_use]
    pub fn join(mut self, join: LineJoin) -> Self {
        self.join = join;
        self
    }

    /// Sets the miter limit ratio (`>= 1.0`).
    #[must_use]
    pub fn miter_limit(mut self, limit: f32) -> Self {
        self.miter_limit = limit.max(1.0);
        self
    }

    /// Sets an alternating dash pattern (`[on, off, ...]`) and phase offset in logical pixels.
    #[must_use]
    pub fn dash(mut self, pattern: &[f32], offset: f32) -> Self {
        self.dash = pattern.iter().copied().filter(|&v| v > 0.0).collect();
        self.dash_offset = offset;
        self
    }

    /// Conservative logical-pixel expansion needed around a path's control bounds
    /// so stroke caps, joins, and anti-aliasing fringes are never clipped.
    pub(crate) fn bounds_pad(&self) -> f32 {
        let half = self.width * 0.5;
        let join_mul = match self.join {
            LineJoin::Miter => self.miter_limit.min(8.0),
            LineJoin::Round | LineJoin::Bevel => 1.0,
        };
        let cap_mul = match self.cap {
            LineCap::Square => std::f32::consts::SQRT_2,
            LineCap::Butt | LineCap::Round => 1.0,
        };
        half * join_mul.max(cap_mul) + 2.0
    }
}

/// One canonical geometry command inside a [`VectorPath`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum PathVerb {
    MoveTo(f32, f32),
    LineTo(f32, f32),
    QuadTo(f32, f32, f32, f32),
    CubicTo(f32, f32, f32, f32, f32, f32),
    Close,
}

/// Immutable 2D vector path in canvas-local logical coordinates.
///
/// Build one with [`VectorPath::build`] or [`PathBuilder`] and pass it to
/// [`CanvasPainter::fill_path`](super::super::CanvasPainter::fill_path) or
/// [`CanvasPainter::stroke_path`](super::super::CanvasPainter::stroke_path).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VectorPath {
    pub(crate) verbs: Vec<PathVerb>,
}

impl VectorPath {
    /// Builds a [`VectorPath`] using a closure over a fresh [`PathBuilder`].
    #[must_use]
    pub fn build(f: impl FnOnce(&mut PathBuilder)) -> Self {
        let mut builder = PathBuilder::new();
        f(&mut builder);
        builder.finish()
    }

    /// Returns `true` when the path contains no drawing commands.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.verbs.is_empty()
    }

    /// Returns conservative `[min_x, min_y, max_x, max_y]` bounds covering every
    /// endpoint and curve control point, or `None` if the path is empty.
    #[must_use]
    pub fn bounds(&self) -> Option<[f32; 4]> {
        let mut min_x = f32::INFINITY;
        let mut min_y = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut max_y = f32::NEG_INFINITY;
        let mut include = |x: f32, y: f32| {
            if x.is_finite() && y.is_finite() {
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        };
        for &verb in &self.verbs {
            match verb {
                PathVerb::MoveTo(x, y) | PathVerb::LineTo(x, y) => include(x, y),
                PathVerb::QuadTo(cx, cy, x, y) => {
                    include(cx, cy);
                    include(x, y);
                }
                PathVerb::CubicTo(c1x, c1y, c2x, c2y, x, y) => {
                    include(c1x, c1y);
                    include(c2x, c2y);
                    include(x, y);
                }
                PathVerb::Close => {}
            }
        }
        (min_x <= max_x && min_y <= max_y).then_some([min_x, min_y, max_x, max_y])
    }
}

/// Imperative / chainable builder for [`VectorPath`].
#[derive(Debug, Default)]
pub struct PathBuilder {
    verbs: Vec<PathVerb>,
    current: Option<(f32, f32)>,
    subpath_start: Option<(f32, f32)>,
}

impl PathBuilder {
    /// Creates an empty path builder.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Starts a new subpath at `(x, y)`.
    pub fn move_to(&mut self, x: f32, y: f32) -> &mut Self {
        self.verbs.push(PathVerb::MoveTo(x, y));
        self.current = Some((x, y));
        self.subpath_start = Some((x, y));
        self
    }

    /// Appends a straight line segment from the current point to `(x, y)`.
    /// Starts a subpath at `(x, y)` if none is open.
    pub fn line_to(&mut self, x: f32, y: f32) -> &mut Self {
        if self.current.is_none() {
            return self.move_to(x, y);
        }
        self.verbs.push(PathVerb::LineTo(x, y));
        self.current = Some((x, y));
        self
    }

    /// Appends a quadratic Bézier curve with control point `(cx, cy)` and endpoint `(x, y)`.
    pub fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) -> &mut Self {
        if self.current.is_none() {
            self.move_to(cx, cy);
        }
        self.verbs.push(PathVerb::QuadTo(cx, cy, x, y));
        self.current = Some((x, y));
        self
    }

    /// Appends a cubic Bézier curve with control points `(c1x, c1y)`, `(c2x, c2y)` and endpoint `(x, y)`.
    pub fn cubic_to(
        &mut self,
        c1x: f32,
        c1y: f32,
        c2x: f32,
        c2y: f32,
        x: f32,
        y: f32,
    ) -> &mut Self {
        if self.current.is_none() {
            self.move_to(c1x, c1y);
        }
        self.verbs.push(PathVerb::CubicTo(c1x, c1y, c2x, c2y, x, y));
        self.current = Some((x, y));
        self
    }

    /// Appends a circular arc centered at `(cx, cy)` with `radius`, starting at `start_rad`
    /// and sweeping `sweep_rad` radians (positive sweeps clockwise in screen coordinates).
    ///
    /// Connects with a line from the current point if a subpath is open, or moves to the arc start.
    pub fn arc(
        &mut self,
        cx: f32,
        cy: f32,
        radius: f32,
        start_rad: f32,
        sweep_rad: f32,
    ) -> &mut Self {
        if radius <= 0.0 || sweep_rad.abs() < 1e-6 {
            return self;
        }
        let sweep = sweep_rad.clamp(-TAU, TAU);
        let sx = cx + radius * start_rad.cos();
        let sy = cy + radius * start_rad.sin();
        if self.current.is_some() {
            self.line_to(sx, sy);
        } else {
            self.move_to(sx, sy);
        }
        let segments = (sweep.abs() / FRAC_PI_2).ceil().max(1.0) as usize;
        let delta = sweep / segments as f32;
        let kappa = (4.0 / 3.0) * (delta * 0.25).tan();
        let mut a0 = start_rad;
        for _ in 0..segments {
            let a1 = a0 + delta;
            let (s0, c0) = a0.sin_cos();
            let (s1, c1) = a1.sin_cos();
            let p0x = cx + radius * c0;
            let p0y = cy + radius * s0;
            let p1x = cx + radius * c1;
            let p1y = cy + radius * s1;
            self.cubic_to(
                p0x - kappa * radius * s0,
                p0y + kappa * radius * c0,
                p1x + kappa * radius * s1,
                p1y - kappa * radius * c1,
                p1x,
                p1y,
            );
            a0 = a1;
        }
        self
    }

    /// Appends an SVG-style elliptical arc from the current point to `(x, y)`.
    ///
    /// `rx` and `ry` are the ellipse radii, `x_rot_rad` rotates the ellipse's x-axis
    /// clockwise in radians, `large_arc` selects the >180° arc, and `sweep` chooses
    /// the clockwise direction.
    #[allow(clippy::too_many_arguments)]
    pub fn arc_to(
        &mut self,
        rx: f32,
        ry: f32,
        x_rot_rad: f32,
        large_arc: bool,
        sweep: bool,
        x: f32,
        y: f32,
    ) -> &mut Self {
        let Some((x1, y1)) = self.current else {
            return self.move_to(x, y);
        };
        if (x - x1).abs() < 1e-6 && (y - y1).abs() < 1e-6 {
            return self;
        }
        let mut rx = rx.abs();
        let mut ry = ry.abs();
        if rx < 1e-6 || ry < 1e-6 {
            return self.line_to(x, y);
        }

        // SVG 1.1 F.6.5 endpoint-to-center parameterization.
        let (sin_phi, cos_phi) = x_rot_rad.sin_cos();
        let dx2 = (x1 - x) * 0.5;
        let dy2 = (y1 - y) * 0.5;
        let x1p = cos_phi * dx2 + sin_phi * dy2;
        let y1p = -sin_phi * dx2 + cos_phi * dy2;

        let lambda = (x1p * x1p) / (rx * rx) + (y1p * y1p) / (ry * ry);
        if lambda > 1.0 {
            let s = lambda.sqrt();
            rx *= s;
            ry *= s;
        }

        let rx2 = rx * rx;
        let ry2 = ry * ry;
        let x1p2 = x1p * x1p;
        let y1p2 = y1p * y1p;
        let num = (rx2 * ry2 - rx2 * y1p2 - ry2 * x1p2).max(0.0);
        let den = (rx2 * y1p2 + ry2 * x1p2).max(1e-12);
        let sign = if large_arc == sweep { -1.0 } else { 1.0 };
        let coef = sign * (num / den).sqrt();
        let cxp = coef * (rx * y1p / ry);
        let cyp = coef * -(ry * x1p / rx);

        let cx = cos_phi * cxp - sin_phi * cyp + (x1 + x) * 0.5;
        let cy = sin_phi * cxp + cos_phi * cyp + (y1 + y) * 0.5;

        let ux = (x1p - cxp) / rx;
        let uy = (y1p - cyp) / ry;
        let vx = (-x1p - cxp) / rx;
        let vy = (-y1p - cyp) / ry;

        let theta1 = vec_angle(1.0, 0.0, ux, uy);
        let mut dtheta = vec_angle(ux, uy, vx, vy);
        if !sweep && dtheta > 0.0 {
            dtheta -= TAU;
        } else if sweep && dtheta < 0.0 {
            dtheta += TAU;
        }

        let segments = (dtheta.abs() / FRAC_PI_2).ceil().max(1.0) as usize;
        let delta = dtheta / segments as f32;
        let kappa = (4.0 / 3.0) * (delta * 0.25).tan();
        let map = |ux: f32, uy: f32| -> (f32, f32) {
            let ex = rx * ux;
            let ey = ry * uy;
            (
                cos_phi * ex - sin_phi * ey + cx,
                sin_phi * ex + cos_phi * ey + cy,
            )
        };

        let mut a0 = theta1;
        for _ in 0..segments {
            let a1 = a0 + delta;
            let (s0, c0) = a0.sin_cos();
            let (s1, c1) = a1.sin_cos();
            let (c1x, c1y) = map(c0 - kappa * s0, s0 + kappa * c0);
            let (c2x, c2y) = map(c1 + kappa * s1, s1 - kappa * c1);
            let (px, py) = map(c1, s1);
            self.cubic_to(c1x, c1y, c2x, c2y, px, py);
            a0 = a1;
        }
        self
    }

    /// Closes the current subpath back to its starting point.
    pub fn close(&mut self) -> &mut Self {
        self.verbs.push(PathVerb::Close);
        self.current = self.subpath_start;
        self
    }

    /// Appends a closed axis-aligned rectangle `[x, y, width, height]`.
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32) -> &mut Self {
        self.move_to(x, y)
            .line_to(x + w, y)
            .line_to(x + w, y + h)
            .line_to(x, y + h)
            .close()
    }

    /// Appends a closed circle centered at `(cx, cy)` with `radius`.
    pub fn circle(&mut self, cx: f32, cy: f32, radius: f32) -> &mut Self {
        if radius <= 0.0 {
            return self;
        }
        self.move_to(cx + radius, cy);
        self.arc(cx, cy, radius, 0.0, PI);
        self.arc(cx, cy, radius, PI, PI);
        self.close()
    }

    /// Consumes the builder and returns the immutable [`VectorPath`].
    #[must_use]
    pub fn finish(self) -> VectorPath {
        VectorPath { verbs: self.verbs }
    }
}

fn vec_angle(ux: f32, uy: f32, vx: f32, vy: f32) -> f32 {
    let dot = ux * vx + uy * vy;
    let len = (ux * ux + uy * uy).sqrt() * (vx * vx + vy * vy).sqrt();
    let cos = if len > 1e-12 {
        (dot / len).clamp(-1.0, 1.0)
    } else {
        1.0
    };
    let ang = cos.acos();
    if ux * vy - uy * vx < 0.0 { -ang } else { ang }
}
