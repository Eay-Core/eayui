//! Paint operations recorded by [`Canvas`](super::Canvas) callbacks and emitted as
//! absolutely positioned GPU shape nodes.

use super::canvas::path_raster::PathDrawOp;
use super::canvas::{FillRule, StrokeStyle, VectorPath};
use super::{GpuShape, NodeId, UiArena, div};
use crate::theme::Rgba;

/// Padding (logical px) added around line and triangle boxes so anti-aliased edges
/// are never clipped by the node bounds.
const SHAPE_PAD: f32 = 1.0;

/// One recorded drawing operation in canvas-local logical coordinates
/// (origin at the canvas's top-left corner).
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum PaintOp {
    /// Pie, donut, or ring segment centred on `center`.
    Arc {
        center: [f32; 2],
        radius: f32,
        inner_radius: f32,
        start_rad: f32,
        sweep_rad: f32,
        color: Rgba,
    },
    /// Solid or dashed stroke between two points.
    Line {
        from: [f32; 2],
        to: [f32; 2],
        thickness: f32,
        dash: f32,
        color: Rgba,
    },
    /// Filled triangle.
    Triangle { points: [[f32; 2]; 3], color: Rgba },
    /// Filled rounded rectangle `[x, y, width, height]`.
    FillRect {
        rect: [f32; 4],
        radius: f32,
        color: Rgba,
    },
    /// Hollow rounded rectangle stroke `[x, y, width, height]`.
    StrokeRect {
        rect: [f32; 4],
        radius: f32,
        stroke: f32,
        color: Rgba,
    },
    /// Arbitrary filled or stroked vector path rasterised into a cached texture layer.
    Path(PathDrawOp),
}

/// Records drawing operations for a [`Canvas`](super::Canvas).
///
/// All coordinates are logical pixels relative to the canvas's top-left corner.
/// Operations are painted in the order they are recorded, so later calls draw on top.
#[derive(Debug, Default)]
pub struct CanvasPainter {
    pub(crate) ops: Vec<PaintOp>,
}

impl CanvasPainter {
    /// Fills an anti-aliased arc, pie, or ring segment.
    ///
    /// `inner_radius` `0.0` draws a pie wedge; a value below `radius` draws a donut slice.
    /// Angles are in radians with `-FRAC_PI_2` at 12 o'clock, increasing clockwise.
    pub fn arc(
        &mut self,
        center: (f32, f32),
        radius: f32,
        inner_radius: f32,
        start_rad: f32,
        sweep_rad: f32,
        color: Rgba,
    ) {
        self.ops.push(PaintOp::Arc {
            center: [center.0, center.1],
            radius,
            inner_radius,
            start_rad,
            sweep_rad,
            color,
        });
    }

    /// Strokes a solid anti-aliased line segment.
    pub fn line(&mut self, from: (f32, f32), to: (f32, f32), thickness: f32, color: Rgba) {
        self.dashed_line(from, to, thickness, 0.0, color);
    }

    /// Strokes an anti-aliased line segment dashed with `dash` logical px on, `dash` off.
    /// A `dash` of `0.0` draws a solid line.
    pub fn dashed_line(
        &mut self,
        from: (f32, f32),
        to: (f32, f32),
        thickness: f32,
        dash: f32,
        color: Rgba,
    ) {
        self.ops.push(PaintOp::Line {
            from: [from.0, from.1],
            to: [to.0, to.1],
            thickness,
            dash,
            color,
        });
    }

    /// Fills an anti-aliased triangle with vertices `a`, `b`, and `c`.
    pub fn triangle(&mut self, a: (f32, f32), b: (f32, f32), c: (f32, f32), color: Rgba) {
        self.ops.push(PaintOp::Triangle {
            points: [[a.0, a.1], [b.0, b.1], [c.0, c.1]],
            color,
        });
    }

    /// Fills a rounded rectangle given as `[x, y, width, height]`.
    pub fn fill_rounded_rect(&mut self, rect: [f32; 4], radius: f32, color: Rgba) {
        self.ops.push(PaintOp::FillRect {
            rect,
            radius,
            color,
        });
    }

    /// Strokes a hollow rounded rectangle outline of `stroke` logical px.
    pub fn stroke_rounded_rect(&mut self, rect: [f32; 4], radius: f32, stroke: f32, color: Rgba) {
        self.ops.push(PaintOp::StrokeRect {
            rect,
            radius,
            stroke,
            color,
        });
    }

    /// Fills an arbitrary [`VectorPath`] using the default [`FillRule::NonZero`] winding rule.
    pub fn fill_path(&mut self, path: &VectorPath, color: Rgba) {
        self.fill_path_with(path, color, FillRule::NonZero);
    }

    /// Fills an arbitrary [`VectorPath`] using the specified [`FillRule`].
    pub fn fill_path_with(&mut self, path: &VectorPath, color: Rgba, rule: FillRule) {
        if !path.is_empty() {
            self.ops.push(PaintOp::Path(PathDrawOp::Fill {
                path: path.clone(),
                color,
                rule,
            }));
        }
    }

    /// Strokes an arbitrary [`VectorPath`] with `stroke` and `color`.
    pub fn stroke_path(&mut self, path: &VectorPath, stroke: &StrokeStyle, color: Rgba) {
        if !path.is_empty() && stroke.width > 0.0 {
            self.ops.push(PaintOp::Path(PathDrawOp::Stroke {
                path: path.clone(),
                stroke: stroke.clone(),
                color,
            }));
        }
    }
}

impl PaintOp {
    /// Allocates the absolutely positioned node that paints this operation.
    pub(crate) fn emit(self, arena: &mut UiArena) -> NodeId {
        match self {
            Self::Arc {
                center,
                radius,
                inner_radius,
                start_rad,
                sweep_rad,
                color,
            } => {
                // The shader's outer radius is `min(half) - 1`, so pad the box by one pixel.
                let half = radius + 1.0;
                let ratio = if radius > 0.0 {
                    (inner_radius / radius).clamp(0.0, 0.98)
                } else {
                    0.0
                };
                div()
                    .absolute()
                    .inset(Some(center[1] - half), None, None, Some(center[0] - half))
                    .w(2.0 * half)
                    .h(2.0 * half)
                    .bg(color)
                    .gpu_shape(GpuShape::Arc {
                        inner_ratio: ratio,
                        start_rad,
                        sweep_rad,
                        gap_px: 0.0,
                        rounded_caps: false,
                    })
                    .build(arena)
            }
            Self::Line {
                from,
                to,
                thickness,
                dash,
                color,
            } => {
                let pad = thickness * 0.5 + SHAPE_PAD;
                let (ox, oy, w, h) = bounds_of(&[from, to], pad);
                let norm = |p: [f32; 2]| [(p[0] - ox) / w, (p[1] - oy) / h];
                div()
                    .absolute()
                    .inset(Some(oy), None, None, Some(ox))
                    .w(w)
                    .h(h)
                    .bg(color)
                    .gpu_shape(GpuShape::Line {
                        p0: norm(from),
                        p1: norm(to),
                        thickness,
                        dash,
                    })
                    .build(arena)
            }
            Self::Triangle { points, color } => {
                let (ox, oy, w, h) = bounds_of(&points, SHAPE_PAD);
                let norm = |p: [f32; 2]| [(p[0] - ox) / w, (p[1] - oy) / h];
                div()
                    .absolute()
                    .inset(Some(oy), None, None, Some(ox))
                    .w(w)
                    .h(h)
                    .bg(color)
                    .gpu_shape(GpuShape::Triangle {
                        p0: norm(points[0]),
                        p1: norm(points[1]),
                        p2: norm(points[2]),
                    })
                    .build(arena)
            }
            Self::FillRect {
                rect: [x, y, w, h],
                radius,
                color,
            } => div()
                .absolute()
                .inset(Some(y), None, None, Some(x))
                .w(w)
                .h(h)
                .bg(color)
                .rounded(radius)
                .build(arena),
            Self::StrokeRect {
                rect: [x, y, w, h],
                radius,
                stroke,
                color,
            } => div()
                .absolute()
                .inset(Some(y), None, None, Some(x))
                .w(w)
                .h(h)
                .bg(color)
                .rounded(radius)
                .gpu_shape(GpuShape::RoundedStroke { stroke })
                .build(arena),
            Self::Path(_) => unreachable!("path ops are flushed by Canvas::build"),
        }
    }
}

/// Returns `(x, y, width, height)` of the bounding box of `points`, grown by `pad` on
/// every side. The width and height are always positive.
fn bounds_of(points: &[[f32; 2]], pad: f32) -> (f32, f32, f32, f32) {
    let mut min = [f32::MAX; 2];
    let mut max = [f32::MIN; 2];
    for p in points {
        for axis in 0..2 {
            min[axis] = min[axis].min(p[axis]);
            max[axis] = max[axis].max(p[axis]);
        }
    }
    let x = min[0] - pad;
    let y = min[1] - pad;
    let w = (max[0] - min[0]) + 2.0 * pad;
    let h = (max[1] - min[1]) + 2.0 * pad;
    (x, y, w, h)
}
