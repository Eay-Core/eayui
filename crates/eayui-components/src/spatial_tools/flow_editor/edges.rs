//! Edge path sampling, curve variants, and connector animation for `FlowEditor`.

use super::emit_segment;
use eayui_core::{NodeId, Rgba, UiArena};

/// Path drawn between connected ports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FlowEdgeCurve {
    /// Cubic bezier with horizontal handles (default — flexible / “lentur”).
    #[default]
    Smooth,
    /// Longer bezier handles for a softer S-curve.
    Soft,
    /// Right-angled step through the midpoint.
    Step,
    /// Orthogonal routing with rounded elbows.
    Orthogonal,
    /// One straight segment.
    Straight,
}

impl FlowEdgeCurve {
    /// Samples the curve from port `a` to port `b` into polyline points.
    #[must_use]
    pub fn points(self, a: (f32, f32), b: (f32, f32)) -> Vec<(f32, f32)> {
        match self {
            Self::Straight => vec![a, b],
            Self::Step => {
                let mx = (a.0 + b.0) * 0.5;
                vec![a, (mx, a.1), (mx, b.1), b]
            }
            Self::Smooth => sample_cubic(a, b, 0.45, 18),
            Self::Soft => sample_cubic(a, b, 0.72, 24),
            Self::Orthogonal => sample_orthogonal(a, b, 14.0),
        }
    }
}

/// Motion applied to active (or explicitly animated) edges.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FlowEdgeAnim {
    /// Static stroke.
    #[default]
    None,
    /// Traveling highlight packet along the path.
    Flow,
    /// Marching dashes along the polyline.
    Dash,
    /// Soft thickness / alpha pulse.
    Pulse,
}

/// Draws a sampled edge path with optional motion.
pub(super) fn emit_edge_path(
    arena: &mut UiArena,
    pts: &[(f32, f32)],
    color: Rgba,
    thickness: f32,
    dashed: bool,
    anim: FlowEdgeAnim,
) -> Vec<NodeId> {
    if pts.len() < 2 {
        return Vec::new();
    }
    let mut out = Vec::new();
    let phase = match anim {
        FlowEdgeAnim::None => 0.0,
        _ if arena.reduced_motion => 0.0,
        _ => arena.loop_phase(1.6),
    };
    let base_dash = if dashed { 6.0 } else { 0.0 };
    let base_alpha = match anim {
        FlowEdgeAnim::Pulse => {
            let wave = (phase * std::f32::consts::TAU).sin() * 0.5 + 0.5;
            0.55 + 0.45 * wave
        }
        _ => 1.0,
    };
    let base_col = color.with_alpha(
        color.a
            * base_alpha
            * if anim == FlowEdgeAnim::Flow {
                0.45
            } else {
                1.0
            },
    );
    let base_thick = match anim {
        FlowEdgeAnim::Pulse => {
            thickness * (0.85 + 0.25 * ((phase * std::f32::consts::TAU).sin() * 0.5 + 0.5))
        }
        _ => thickness,
    };

    match anim {
        FlowEdgeAnim::Dash => {
            let period = 18.0;
            let dash_len = 9.0;
            let offset = phase * period;
            let mut cursor = 0.0_f32;
            for pair in pts.windows(2) {
                let (p0, p1) = (pair[0], pair[1]);
                let seg_len = dist(p0, p1).max(0.001);
                let steps = ((seg_len / 4.0).ceil() as usize).clamp(1, 32);
                for i in 0..steps {
                    let t0 = i as f32 / steps as f32;
                    let t1 = (i + 1) as f32 / steps as f32;
                    let a = lerp(p0, p1, t0);
                    let b = lerp(p0, p1, t1);
                    let mid = cursor + seg_len * (t0 + t1) * 0.5;
                    if ((mid + offset) % period + period) % period < dash_len {
                        out.push(emit_segment(arena, a, b, color, thickness, 0.0));
                    }
                    let _ = t1;
                }
                cursor += seg_len;
            }
        }
        FlowEdgeAnim::Flow => {
            for pair in pts.windows(2) {
                out.push(emit_segment(
                    arena,
                    pair[0],
                    pair[1],
                    base_col,
                    base_thick * 0.85,
                    base_dash,
                ));
            }
            let lengths = segment_lengths(pts);
            let total: f32 = lengths.iter().sum::<f32>().max(1.0);
            let head = (phase * total) % total;
            let packet = (total * 0.18).clamp(28.0, 72.0);
            let mut cursor = 0.0_f32;
            for (i, pair) in pts.windows(2).enumerate() {
                let seg = lengths[i];
                let start = cursor;
                let end = cursor + seg;
                if end >= head - packet && start <= head {
                    let local_t0 = ((head - packet).max(start) - start) / seg.max(0.001);
                    let local_t1 = (head.min(end) - start) / seg.max(0.001);
                    if local_t1 > local_t0 {
                        let a = lerp(pair[0], pair[1], local_t0.clamp(0.0, 1.0));
                        let b = lerp(pair[0], pair[1], local_t1.clamp(0.0, 1.0));
                        let glow = color.with_alpha((color.a * 0.95).min(1.0));
                        out.push(emit_segment(arena, a, b, glow, thickness + 1.1, 0.0));
                    }
                }
                cursor = end;
            }
        }
        FlowEdgeAnim::None | FlowEdgeAnim::Pulse => {
            for pair in pts.windows(2) {
                out.push(emit_segment(
                    arena, pair[0], pair[1], base_col, base_thick, base_dash,
                ));
            }
        }
    }
    out
}

fn sample_cubic(a: (f32, f32), b: (f32, f32), tension: f32, steps: usize) -> Vec<(f32, f32)> {
    let dx = (b.0 - a.0).abs().max(24.0);
    let handle = dx * tension.clamp(0.2, 1.0);
    let c1 = (a.0 + handle, a.1);
    let c2 = (b.0 - handle, b.1);
    let n = steps.max(8);
    let mut pts = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let t = i as f32 / n as f32;
        pts.push(cubic_point(a, c1, c2, b, t));
    }
    pts
}

fn sample_orthogonal(a: (f32, f32), b: (f32, f32), radius: f32) -> Vec<(f32, f32)> {
    let mx = (a.0 + b.0) * 0.5;
    let dy = (b.1 - a.1).abs();
    let dx_half = ((b.0 - a.0).abs() * 0.5).max(1.0);
    let r = radius.min(dy * 0.45).min(dx_half * 0.9).max(2.0);
    if dy < 4.0 {
        return vec![a, (mx, a.1), b];
    }
    let sign = if b.1 >= a.1 { 1.0 } else { -1.0 };
    let mut pts = vec![a, (mx - r, a.1)];
    // First elbow: horizontal → vertical
    for i in 1..=6 {
        let t = i as f32 / 6.0;
        let ang = std::f32::consts::FRAC_PI_2 * t;
        pts.push((mx - r + r * ang.sin(), a.1 + sign * r * (1.0 - ang.cos())));
    }
    pts.push((mx, b.1 - sign * r));
    // Second elbow: vertical → horizontal
    for i in 1..=6 {
        let t = i as f32 / 6.0;
        let ang = std::f32::consts::FRAC_PI_2 * t;
        pts.push((
            mx + r * (1.0 - ang.cos()),
            b.1 - sign * r + sign * r * ang.sin(),
        ));
    }
    pts.push((mx + r, b.1));
    pts.push(b);
    pts
}

fn cubic_point(
    p0: (f32, f32),
    p1: (f32, f32),
    p2: (f32, f32),
    p3: (f32, f32),
    t: f32,
) -> (f32, f32) {
    let u = 1.0 - t;
    let uu = u * u;
    let tt = t * t;
    let uuu = uu * u;
    let ttt = tt * t;
    (
        uuu * p0.0 + 3.0 * uu * t * p1.0 + 3.0 * u * tt * p2.0 + ttt * p3.0,
        uuu * p0.1 + 3.0 * uu * t * p1.1 + 3.0 * u * tt * p2.1 + ttt * p3.1,
    )
}

fn dist(a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    (dx * dx + dy * dy).sqrt()
}

fn lerp(a: (f32, f32), b: (f32, f32), t: f32) -> (f32, f32) {
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}

fn segment_lengths(pts: &[(f32, f32)]) -> Vec<f32> {
    pts.windows(2).map(|w| dist(w[0], w[1])).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smooth_and_soft_sample_many_points() {
        let a = (0.0, 40.0);
        let b = (200.0, 120.0);
        assert!(FlowEdgeCurve::Smooth.points(a, b).len() >= 16);
        assert!(FlowEdgeCurve::Soft.points(a, b).len() >= 20);
        assert_eq!(FlowEdgeCurve::Straight.points(a, b).len(), 2);
        assert!(FlowEdgeCurve::Orthogonal.points(a, b).len() > 4);
    }
}
