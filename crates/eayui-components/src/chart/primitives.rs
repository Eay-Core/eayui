use eayui_core::Action;
use eayui_core::theme::contrast::contrast_ratio;
use eayui_core::{ActionId, EayTheme, GpuShape, NodeId, Rgba, UiArena, div};

use super::types::ChartCurve;

/// White or near-black, whichever reads better on `fill` drawn over the theme's surface.
pub(crate) fn readable_on(theme: &EayTheme, fill: Rgba) -> Rgba {
    let behind = theme.colors.surface.lerp(fill.with_alpha(1.0), fill.a);
    let (light, dark) = (Rgba::hex(0xFFFFFF), Rgba::hex(0x0A0A0A));
    if contrast_ratio(light, behind) >= contrast_ratio(dark, behind) {
        light
    } else {
        dark
    }
}

/// Emits an anti-aliased GPU SDF line segment between `(x0, y0)` and `(x1, y1)`.
#[allow(clippy::too_many_arguments)]
pub fn gpu_line(
    arena: &mut UiArena,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    thickness: f32,
    dash: f32,
    color: Rgba,
) -> NodeId {
    let pad = thickness.max(1.0) + 2.5;
    let min_x = x0.min(x1) - pad;
    let min_y = y0.min(y1) - pad;
    let max_x = x0.max(x1) + pad;
    let max_y = y0.max(y1) + pad;
    let w = (max_x - min_x).max(2.0);
    let h = (max_y - min_y).max(2.0);
    let p0 = [(x0 - min_x) / w, (y0 - min_y) / h];
    let p1 = [(x1 - min_x) / w, (y1 - min_y) / h];
    div()
        .absolute()
        .inset(Some(min_y), None, None, Some(min_x))
        .w(w)
        .h(h)
        .bg(color)
        .gpu_shape(GpuShape::Line {
            p0,
            p1,
            thickness,
            dash,
        })
        .build(arena)
}

/// Emits an anti-aliased GPU SDF pie wedge, donut slice, or rounded-cap radial arc.
#[allow(clippy::too_many_arguments)]
pub fn gpu_arc(
    arena: &mut UiArena,
    cx: f32,
    cy: f32,
    outer_r: f32,
    inner_ratio: f32,
    start_rad: f32,
    sweep_rad: f32,
    gap_px: f32,
    rounded_caps: bool,
    color: Rgba,
    on_click: Option<ActionId>,
) -> NodeId {
    let r = outer_r.max(4.0);
    let diam = r * 2.0 + 2.0;
    let mut node = div()
        .absolute()
        .inset(Some(cy - diam * 0.5), None, None, Some(cx - diam * 0.5))
        .w(diam)
        .h(diam)
        .bg(color)
        .gpu_shape(GpuShape::Arc {
            inner_ratio,
            start_rad,
            sweep_rad,
            gap_px,
            rounded_caps,
        });
    if let Some(act) = on_click {
        node = node
            .on_click(Action::from_id(act))
            .accessible(eayui_core::Accessible::new(
                eayui_core::AccessRole::Button,
                "Chart slice",
            ));
    }
    node.build(arena)
}

/// Emits an anti-aliased vertical-gradient trapezoid from `(x0, y0)` to `(x1, y1)` down to `base_y`.
/// Its sides are not softened, so neighbours that share a side join without a seam.
#[allow(clippy::too_many_arguments)]
pub fn gpu_area_trap(
    arena: &mut UiArena,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    base_y: f32,
    top_color: Rgba,
    bottom_color: Rgba,
) -> NodeId {
    // The shape reads its heights from left to right.
    let (x0, y0, x1, y1) = if x1 < x0 {
        (x1, y1, x0, y0)
    } else {
        (x0, y0, x1, y1)
    };
    let min_x = x0;
    let w = x1 - x0;
    let top_box = y0.min(y1).min(base_y) - 1.5;
    let h = (base_y - top_box).max(2.0);
    let ny0 = ((y0 - top_box) / h).clamp(0.0, 1.0);
    let ny1 = ((y1 - top_box) / h).clamp(0.0, 1.0);
    div()
        .absolute()
        .inset(Some(top_box), None, None, Some(min_x))
        .w(w)
        .h(h)
        .bg(top_color)
        .gpu_shape(GpuShape::AreaTrap {
            y0: ny0,
            y1: ny1,
            bottom_color,
        })
        .build(arena)
}

/// Emits an anti-aliased GPU SDF filled triangle from three logical coordinates.
pub fn gpu_triangle(
    arena: &mut UiArena,
    p0: (f32, f32),
    p1: (f32, f32),
    p2: (f32, f32),
    color: Rgba,
) -> NodeId {
    let pad = 2.0;
    let min_x = p0.0.min(p1.0).min(p2.0) - pad;
    let min_y = p0.1.min(p1.1).min(p2.1) - pad;
    let max_x = p0.0.max(p1.0).max(p2.0) + pad;
    let max_y = p0.1.max(p1.1).max(p2.1) + pad;
    let w = (max_x - min_x).max(2.0);
    let h = (max_y - min_y).max(2.0);
    div()
        .absolute()
        .inset(Some(min_y), None, None, Some(min_x))
        .w(w)
        .h(h)
        .bg(color)
        .gpu_shape(GpuShape::Triangle {
            p0: [(p0.0 - min_x) / w, (p0.1 - min_y) / h],
            p1: [(p1.0 - min_x) / w, (p1.1 - min_y) / h],
            p2: [(p2.0 - min_x) / w, (p2.1 - min_y) / h],
        })
        .build(arena)
}

/// Emits a pure-GPU `TrendingUp` zigzag arrow icon (zero Unicode glyphs).
pub fn gpu_trending_up_icon(arena: &mut UiArena, size: f32, color: Rgba) -> NodeId {
    let s = size.max(10.0);
    let t = (s * 0.12).clamp(1.2, 2.0);
    let seg1 = gpu_line(arena, s * 0.08, s * 0.74, s * 0.40, s * 0.42, t, 0.0, color);
    let seg2 = gpu_line(arena, s * 0.40, s * 0.42, s * 0.60, s * 0.58, t, 0.0, color);
    let seg3 = gpu_line(arena, s * 0.60, s * 0.58, s * 0.90, s * 0.24, t, 0.0, color);
    let head1 = gpu_line(arena, s * 0.66, s * 0.24, s * 0.90, s * 0.24, t, 0.0, color);
    let head2 = gpu_line(arena, s * 0.90, s * 0.24, s * 0.90, s * 0.48, t, 0.0, color);
    div()
        .w(s)
        .h(s)
        .shrink_0()
        .children([seg1, seg2, seg3, head1, head2])
        .build(arena)
}

/// Samples a sequence of `(x, y)` points according to `curve` (`Smooth`, `Linear`, or `Step`).
pub fn sample_curve_points(
    pts: &[(f32, f32)],
    curve: ChartCurve,
    min_y: f32,
    max_y: f32,
) -> Vec<(f32, f32)> {
    if pts.len() < 2 {
        return pts.to_vec();
    }
    match curve {
        ChartCurve::Linear => pts.to_vec(),
        ChartCurve::Step => {
            let mut out = Vec::with_capacity(pts.len() * 2);
            out.push(pts[0]);
            for i in 0..(pts.len() - 1) {
                let (_, y0) = pts[i];
                let (x1, y1) = pts[i + 1];
                out.push((x1, y0));
                out.push((x1, y1));
            }
            out
        }
        ChartCurve::Smooth => {
            // A step about every 5 px, so a wide chart stays as round as a small one.
            let gap = (pts[pts.len() - 1].0 - pts[0].0).abs() / (pts.len() - 1) as f32;
            let subs = ((gap / 5.0).ceil() as usize).clamp(3, 24);
            let mut out = Vec::with_capacity((pts.len() - 1) * subs + 1);
            for i in 0..(pts.len() - 1) {
                let p0 = if i == 0 { pts[0] } else { pts[i - 1] };
                let p1 = pts[i];
                let p2 = pts[i + 1];
                let p3 = if i + 2 < pts.len() {
                    pts[i + 2]
                } else {
                    pts[pts.len() - 1]
                };
                for s in 0..subs {
                    let t = s as f32 / subs as f32;
                    let t2 = t * t;
                    let t3 = t2 * t;
                    // Monotone-friendly Catmull-Rom tension (0.5) clamped to plot bounds
                    let x = p1.0 + (p2.0 - p1.0) * t;
                    let y = 0.5
                        * ((2.0 * p1.1)
                            + (-p0.1 + p2.1) * t
                            + (2.0 * p0.1 - 5.0 * p1.1 + 4.0 * p2.1 - p3.1) * t2
                            + (-p0.1 + 3.0 * p1.1 - 3.0 * p2.1 + p3.1) * t3);
                    let (lo_y, hi_y) = if min_y <= max_y {
                        (min_y, max_y)
                    } else {
                        (max_y, min_y)
                    };
                    out.push((x, y.clamp(lo_y, hi_y)));
                }
            }
            out.push(pts[pts.len() - 1]);
            out
        }
    }
}
