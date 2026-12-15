//! Layout, files, theme, and status glyphs.

use eayui_core::NodeId;

use super::IconKind;
use super::prim::Ctx;

pub(super) fn build(ctx: &mut Ctx<'_>, kind: IconKind) -> Vec<NodeId> {
    let (s, stroke) = (ctx.s, ctx.stroke);
    let half = s * 0.5;
    let mut parts = Vec::new();
    match kind {
        IconKind::Menu => {
            for row_y in [0.22_f32, 0.48, 0.74] {
                let h = if ctx.filled() { stroke * 1.35 } else { stroke };
                parts.push(ctx.bar(s * 0.14, s * row_y, s * 0.72, h, h));
            }
        }
        IconKind::Grid => {
            let cell = s * 0.32;
            for (y, x) in [(0.14_f32, 0.14), (0.14, 0.54), (0.54, 0.14), (0.54, 0.54)] {
                parts.push(ctx.box_shape(s * x, s * y, cell, cell, 2.0));
            }
        }
        IconKind::Layout => {
            parts.push(ctx.box_shape(s * 0.12, s * 0.14, s * 0.76, s * 0.22, 2.0));
            parts.push(ctx.box_shape(s * 0.12, s * 0.42, s * 0.34, s * 0.44, 2.0));
            parts.push(ctx.box_shape(s * 0.52, s * 0.42, s * 0.36, s * 0.44, 2.0));
        }
        IconKind::PanelLeft => {
            parts.push(ctx.box_shape(s * 0.12, s * 0.14, s * 0.76, s * 0.72, 2.5));
            parts.push(ctx.bar(s * 0.40, s * 0.18, stroke, s * 0.64, 0.0));
            if ctx.filled() {
                parts.push(ctx.bar(s * 0.16, s * 0.20, s * 0.20, s * 0.60, 1.5));
            }
        }
        IconKind::MoreHorizontal => {
            for x in [0.22_f32, 0.50, 0.78] {
                parts.push(ctx.dot(s * x, half, s * 0.14));
            }
        }
        IconKind::MoreVertical => {
            for y in [0.22_f32, 0.50, 0.78] {
                parts.push(ctx.dot(half, s * y, s * 0.14));
            }
        }
        IconKind::Home => {
            // Roof
            for i in 0..=5 {
                let u = i as f32 / 5.0;
                parts.push(ctx.dot(s * (0.18 + 0.32 * u), s * (0.48 - 0.28 * u), stroke));
                parts.push(ctx.dot(s * (0.82 - 0.32 * u), s * (0.48 - 0.28 * u), stroke));
            }
            parts.push(ctx.box_shape(s * 0.22, s * 0.46, s * 0.56, s * 0.40, 2.0));
            parts.push(ctx.box_shape(s * 0.40, s * 0.56, s * 0.20, s * 0.30, 1.5));
        }
        IconKind::Maximize => {
            parts.push(ctx.box_shape(s * 0.18, s * 0.18, s * 0.28, s * 0.28, 1.5));
            parts.push(ctx.box_shape(s * 0.54, s * 0.54, s * 0.28, s * 0.28, 1.5));
            parts.push(ctx.bar(s * 0.18, s * 0.18, s * 0.18, stroke, stroke));
            parts.push(ctx.bar(s * 0.18, s * 0.18, stroke, s * 0.18, stroke));
            parts.push(ctx.bar(s * 0.64, s * 0.74, s * 0.18, stroke, stroke));
            parts.push(ctx.bar(s * 0.74, s * 0.64, stroke, s * 0.18, stroke));
        }
        IconKind::Minimize => {
            parts.push(ctx.bar(
                s * 0.22,
                half - stroke * 0.5,
                s * 0.56,
                stroke * 1.2,
                stroke,
            ));
        }
        IconKind::Sun => {
            if ctx.filled() {
                parts.push(ctx.circle(s * 0.30, s * 0.30, s * 0.40));
            } else {
                parts.push(ctx.ring(s * 0.30, s * 0.30, s * 0.40));
            }
            for (x, y) in [
                (0.46, 0.08),
                (0.46, 0.82),
                (0.08, 0.46),
                (0.82, 0.46),
                (0.18, 0.18),
                (0.74, 0.18),
                (0.18, 0.74),
                (0.74, 0.74),
            ] {
                parts.push(ctx.bar(s * x, s * y, stroke, stroke, stroke));
            }
        }
        IconKind::Moon => {
            if ctx.filled() {
                parts.push(ctx.circle(s * 0.16, s * 0.16, s * 0.68));
                parts.push(ctx.surface_disc(s * 0.36, s * 0.12, s * 0.56));
            } else {
                parts.push(ctx.ring(s * 0.16, s * 0.16, s * 0.68));
                parts.push(ctx.ring(s * 0.34, s * 0.14, s * 0.52));
            }
        }
        IconKind::Command => {
            let loop_sz = s * 0.28;
            for (x, y) in [(0.14, 0.14), (0.58, 0.14), (0.14, 0.58), (0.58, 0.58)] {
                parts.push(ctx.box_shape(s * x, s * y, loop_sz, loop_sz, loop_sz * 0.5));
            }
            parts.push(ctx.box_shape(s * 0.36, s * 0.36, s * 0.28, s * 0.28, 2.0));
        }
        IconKind::Sparkles => {
            let t = if ctx.filled() {
                stroke * 1.35
            } else {
                stroke * 1.1
            };
            parts.push(ctx.bar(s * 0.42, s * 0.14, t, s * 0.66, t));
            parts.push(ctx.bar(s * 0.14, s * 0.42, s * 0.66, t, t));
            parts.push(ctx.dot(s * 0.78, s * 0.22, t * 1.4));
        }
        IconKind::Folder => {
            parts.push(ctx.box_shape(s * 0.12, s * 0.18, s * 0.34, s * 0.18, 2.0));
            parts.push(ctx.box_shape(s * 0.12, s * 0.30, s * 0.76, s * 0.52, 2.5));
        }
        IconKind::File => {
            parts.push(ctx.box_shape(s * 0.20, s * 0.12, s * 0.60, s * 0.76, 2.0));
            parts.push(ctx.bar(s * 0.34, s * 0.40, s * 0.32, stroke * 0.85, stroke));
            parts.push(ctx.bar(s * 0.34, s * 0.58, s * 0.24, stroke * 0.85, stroke));
        }
        IconKind::Star => {
            parts.push(ctx.box_shape(s * 0.26, s * 0.26, s * 0.48, s * 0.48, s * 0.14));
            for (x, y, w, h) in [
                (0.42, 0.10, 0.16, 0.80),
                (0.10, 0.40, 0.80, 0.16),
                (0.20, 0.62, 0.18, 0.24),
                (0.62, 0.62, 0.18, 0.24),
            ] {
                parts.push(ctx.bar(s * x, s * y, s * w, s * h, stroke));
            }
        }
        IconKind::Eye | IconKind::EyeOff => {
            parts.push(ctx.box_shape(s * 0.10, s * 0.28, s * 0.80, s * 0.44, s * 0.22));
            if ctx.filled() {
                parts.push(ctx.surface_disc(s * 0.36, s * 0.36, s * 0.28));
                parts.push(ctx.dot(half, half, s * 0.16));
            } else {
                parts.push(ctx.dot(half, half, s * 0.22));
            }
            if kind == IconKind::EyeOff {
                for i in 0..5 {
                    let t = 0.16 + (i as f32) * 0.15;
                    parts.push(ctx.bar(s * t, s * t, stroke * 1.1, stroke * 1.1, stroke));
                }
            }
        }
        IconKind::Settings => {
            parts.push(ctx.circle(s * 0.24, s * 0.24, s * 0.52));
            if ctx.filled() {
                parts.push(ctx.surface_disc(s * 0.36, s * 0.36, s * 0.28));
            }
            for (x, y) in [(0.44, 0.10), (0.44, 0.78), (0.10, 0.44), (0.78, 0.44)] {
                parts.push(ctx.bar(s * x, s * y, stroke * 1.2, stroke * 1.2, 1.5));
            }
        }
        IconKind::Info => {
            parts.push(ctx.circle(s * 0.12, s * 0.12, s * 0.76));
            if ctx.filled() {
                parts.push(ctx.surface_disc(s * 0.28, s * 0.28, s * 0.44));
            }
            parts.push(ctx.dot(half, s * 0.32, stroke));
            parts.push(ctx.bar(half - stroke * 0.5, s * 0.46, stroke, s * 0.26, stroke));
        }
        IconKind::AlertTriangle => {
            parts.push(ctx.box_shape(s * 0.14, s * 0.14, s * 0.72, s * 0.72, 3.0));
            if ctx.filled() {
                parts.push(ctx.bar(half - stroke * 0.5, s * 0.30, stroke, s * 0.26, stroke));
                parts.push(ctx.dot(half, s * 0.68, stroke));
            } else {
                parts.push(ctx.bar(half - stroke * 0.5, s * 0.28, stroke, s * 0.28, stroke));
                parts.push(ctx.dot(half, s * 0.68, stroke));
            }
        }
        IconKind::Calendar => {
            for x in [0.28_f32, 0.64] {
                parts.push(ctx.bar(s * x, s * 0.08, stroke, s * 0.18, stroke * 0.5));
            }
            parts.push(ctx.box_shape(s * 0.12, s * 0.18, s * 0.76, s * 0.70, 2.5));
            parts.push(ctx.bar(s * 0.14, s * 0.38, s * 0.72, stroke * 0.9, 0.0));
            for ry in [0.54_f32, 0.70] {
                for rx in [0.30_f32, 0.50, 0.70] {
                    parts.push(ctx.dot(s * rx, s * ry, stroke * 1.05));
                }
            }
        }
        IconKind::Clock => {
            parts.push(ctx.circle(s * 0.10, s * 0.10, s * 0.80));
            if ctx.filled() {
                parts.push(ctx.surface_disc(s * 0.24, s * 0.24, s * 0.52));
            }
            parts.push(ctx.bar(
                half - stroke * 0.5,
                s * 0.26,
                stroke,
                s * 0.28,
                stroke * 0.5,
            ));
            parts.push(ctx.bar(
                half - stroke * 0.35,
                half - stroke * 0.5,
                s * 0.24,
                stroke,
                stroke * 0.5,
            ));
        }
        IconKind::GitHub => {
            parts.push(ctx.bar(s * 0.22, s * 0.10, s * 0.17, s * 0.22, s * 0.05));
            parts.push(ctx.bar(s * 0.61, s * 0.10, s * 0.17, s * 0.22, s * 0.05));
            parts.push(ctx.bar(s * 0.16, s * 0.19, s * 0.68, s * 0.44, s * 0.22));
            parts.push(ctx.bar(s * 0.33, s * 0.58, s * 0.34, s * 0.32, s * 0.10));
            parts.push(ctx.bar(s * 0.12, s * 0.67, s * 0.13, s * 0.09, s * 0.045));
            parts.push(ctx.bar(s * 0.19, s * 0.73, s * 0.18, s * 0.09, s * 0.045));
        }
        IconKind::Trash => {
            parts.push(ctx.box_shape(s * 0.38, s * 0.10, s * 0.24, s * 0.18, 1.5));
            parts.push(ctx.bar(s * 0.12, s * 0.24, s * 0.76, stroke, stroke * 0.5));
            parts.push(ctx.box_shape(s * 0.22, s * 0.32, s * 0.56, s * 0.58, 2.5));
            for x in [0.41_f32, 0.59] {
                let w = stroke * 0.85;
                parts.push(ctx.bar(s * x - w * 0.5, s * 0.44, w, s * 0.32, w * 0.5));
            }
        }
        IconKind::HardDrive => {
            parts.push(ctx.box_shape(s * 0.10, s * 0.22, s * 0.80, s * 0.56, 3.0));
            parts.push(ctx.bar(
                s * 0.10,
                s * 0.50 - stroke * 0.4,
                s * 0.80,
                stroke * 0.8,
                0.0,
            ));
            parts.push(ctx.dot(s * 0.72, s * 0.64, stroke * 1.3));
            parts.push(ctx.dot(s * 0.58, s * 0.64, stroke * 1.3));
        }
        _ => {}
    }
    parts
}
