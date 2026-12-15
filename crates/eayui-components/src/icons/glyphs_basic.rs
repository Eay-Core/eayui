//! Chevrons, arrows, marks, and edit primitives.

use eayui_core::NodeId;

use super::IconKind;
use super::prim::Ctx;

pub(super) fn build(ctx: &mut Ctx<'_>, kind: IconKind) -> Vec<NodeId> {
    let (s, stroke, fg) = (ctx.s, ctx.stroke, ctx.fg);
    let half = s * 0.5;
    let mut parts = Vec::new();
    let thick = if ctx.filled() {
        (stroke * 1.25).max(1.6)
    } else {
        stroke
    };
    match kind {
        IconKind::Plus => {
            parts.push(ctx.bar(s * 0.18, half - thick * 0.5, s * 0.64, thick, thick));
            parts.push(ctx.bar(half - thick * 0.5, s * 0.18, thick, s * 0.64, thick));
        }
        IconKind::Minus => {
            parts.push(ctx.bar(s * 0.18, half - thick * 0.5, s * 0.64, thick, thick));
        }
        IconKind::Check => {
            let d = (thick * 1.2).max(1.5);
            for i in 0..=4 {
                let u = i as f32 / 4.0;
                parts.push(ctx.dot(s * (0.20 + 0.22 * u), s * (0.54 + 0.20 * u), d));
            }
            for i in 1..=6 {
                let u = i as f32 / 6.0;
                parts.push(ctx.dot(s * (0.42 + 0.38 * u), s * (0.74 - 0.44 * u), d));
            }
        }
        IconKind::Close => {
            let d = (thick * 1.15).max(1.5);
            for i in 0..=7 {
                let u = i as f32 / 7.0;
                let p = 0.24 + 0.52 * u;
                parts.push(ctx.dot(s * p, s * p, d));
                parts.push(ctx.dot(s * (1.0 - p), s * p, d));
            }
        }
        IconKind::ChevronDown => chevron_v(&mut parts, ctx, true),
        IconKind::ChevronUp => chevron_v(&mut parts, ctx, false),
        IconKind::ChevronRight => chevron_h(&mut parts, ctx, true),
        IconKind::ChevronLeft => chevron_h(&mut parts, ctx, false),
        IconKind::ArrowRight => arrow_h(&mut parts, ctx, true),
        IconKind::ArrowLeft => arrow_h(&mut parts, ctx, false),
        IconKind::ArrowUp => arrow_v(&mut parts, ctx, true),
        IconKind::ArrowDown => arrow_v(&mut parts, ctx, false),
        IconKind::ExternalLink => {
            parts.push(ctx.box_shape(s * 0.18, s * 0.34, s * 0.48, s * 0.48, 2.0));
            parts.push(ctx.bar(s * 0.52, s * 0.18, s * 0.30, thick, thick));
            parts.push(ctx.bar(s * 0.70, s * 0.18, thick, s * 0.30, thick));
            for i in 0..=4 {
                let u = i as f32 / 4.0;
                parts.push(ctx.dot(s * (0.48 + 0.22 * u), s * (0.48 - 0.22 * u), thick));
            }
        }
        IconKind::Share => {
            parts.push(ctx.dot(s * 0.72, s * 0.22, s * 0.16));
            parts.push(ctx.dot(s * 0.22, s * 0.50, s * 0.16));
            parts.push(ctx.dot(s * 0.72, s * 0.78, s * 0.16));
            for i in 0..=4 {
                let u = i as f32 / 4.0;
                parts.push(ctx.dot(s * (0.32 + 0.32 * u), s * (0.44 - 0.14 * u), thick * 0.95));
                parts.push(ctx.dot(s * (0.32 + 0.32 * u), s * (0.56 + 0.14 * u), thick * 0.95));
            }
        }
        IconKind::Search => {
            if ctx.filled() {
                parts.push(ctx.circle(s * 0.12, s * 0.12, s * 0.56));
                parts.push(ctx.surface_disc(s * 0.24, s * 0.24, s * 0.32));
            } else {
                parts.push(ctx.ring(s * 0.14, s * 0.14, s * 0.54));
            }
            parts.push(ctx.bar(s * 0.64, s * 0.64, s * 0.24, thick * 1.15, thick));
        }
        IconKind::Copy => {
            if ctx.filled() {
                parts.push(ctx.box_shape(s * 0.14, s * 0.14, s * 0.52, s * 0.58, 2.0));
                parts.push(ctx.box_shape(s * 0.34, s * 0.30, s * 0.52, s * 0.58, 2.0));
            } else {
                parts.push(ctx.box_shape(s * 0.14, s * 0.14, s * 0.52, s * 0.58, 2.0));
                let front = div_elevated_border(ctx, s * 0.34, s * 0.30, s * 0.52, s * 0.58);
                parts.push(front);
            }
        }
        IconKind::CircleCheck | IconKind::CircleX | IconKind::CircleHelp => {
            parts.push(ctx.circle(s * 0.12, s * 0.12, s * 0.76));
            if ctx.filled() {
                parts.push(ctx.surface_disc(s * 0.26, s * 0.26, s * 0.48));
            }
            match kind {
                IconKind::CircleCheck => {
                    let d = thick * 1.05;
                    for i in 0..=3 {
                        let u = i as f32 / 3.0;
                        parts.push(ctx.dot(s * (0.30 + 0.14 * u), s * (0.50 + 0.12 * u), d));
                    }
                    for i in 1..=4 {
                        let u = i as f32 / 4.0;
                        parts.push(ctx.dot(s * (0.44 + 0.22 * u), s * (0.62 - 0.28 * u), d));
                    }
                }
                IconKind::CircleX => {
                    let d = thick;
                    for i in 0..=4 {
                        let u = i as f32 / 4.0;
                        let p = 0.34 + 0.32 * u;
                        parts.push(ctx.dot(s * p, s * p, d));
                        parts.push(ctx.dot(s * (1.0 - p), s * p, d));
                    }
                }
                _ => {
                    parts.push(ctx.dot(half, s * 0.34, thick * 1.2));
                    parts.push(ctx.bar(half - thick * 0.5, s * 0.46, thick, s * 0.26, thick));
                }
            }
        }
        IconKind::Ban => {
            parts.push(ctx.circle(s * 0.12, s * 0.12, s * 0.76));
            if ctx.filled() {
                parts.push(ctx.surface_disc(s * 0.26, s * 0.26, s * 0.48));
            }
            for i in 0..=6 {
                let u = i as f32 / 6.0;
                parts.push(ctx.dot(s * (0.28 + 0.44 * u), s * (0.72 - 0.44 * u), thick));
            }
        }
        IconKind::Pencil => {
            for i in 0..=6 {
                let u = i as f32 / 6.0;
                parts.push(ctx.dot(s * (0.22 + 0.46 * u), s * (0.72 - 0.46 * u), thick * 1.15));
            }
            parts.push(ctx.bar(s * 0.16, s * 0.70, s * 0.22, thick, thick));
            parts.push(ctx.box_shape(s * 0.62, s * 0.14, s * 0.20, s * 0.20, 1.5));
        }
        IconKind::Save => {
            parts.push(ctx.box_shape(s * 0.16, s * 0.16, s * 0.68, s * 0.68, 2.5));
            if !ctx.filled() {
                parts.push(ctx.bar(s * 0.30, s * 0.16, s * 0.40, s * 0.28, 1.5));
            }
            parts.push(ctx.box_shape(s * 0.30, s * 0.52, s * 0.40, s * 0.28, 1.5));
        }
        IconKind::Clipboard => {
            parts.push(ctx.box_shape(s * 0.28, s * 0.10, s * 0.44, s * 0.18, 2.0));
            parts.push(ctx.box_shape(s * 0.20, s * 0.20, s * 0.60, s * 0.68, 2.5));
            parts.push(ctx.bar(s * 0.34, s * 0.42, s * 0.32, thick * 0.85, thick));
            parts.push(ctx.bar(s * 0.34, s * 0.56, s * 0.24, thick * 0.85, thick));
        }
        IconKind::Scissors => {
            parts.push(ctx.circle(s * 0.14, s * 0.58, s * 0.26));
            parts.push(ctx.circle(s * 0.60, s * 0.58, s * 0.26));
            for i in 0..=5 {
                let u = i as f32 / 5.0;
                parts.push(ctx.dot(s * (0.28 + 0.20 * u), s * (0.55 - 0.30 * u), thick));
                parts.push(ctx.dot(s * (0.72 - 0.20 * u), s * (0.55 - 0.30 * u), thick));
            }
        }
        IconKind::Paperclip => {
            parts.push(ctx.box_shape(s * 0.34, s * 0.14, s * 0.32, s * 0.72, s * 0.16));
            if ctx.filled() {
                parts.push(ctx.surface_disc(s * 0.42, s * 0.26, s * 0.16));
                parts.push(div_surface_bar(
                    ctx,
                    s * 0.42,
                    s * 0.34,
                    s * 0.16,
                    s * 0.40,
                    s * 0.08,
                ));
            }
        }
        IconKind::Filter => {
            parts.push(ctx.bar(s * 0.16, s * 0.22, s * 0.68, thick * 1.1, thick));
            parts.push(ctx.bar(s * 0.26, s * 0.46, s * 0.48, thick * 1.1, thick));
            parts.push(ctx.bar(s * 0.38, s * 0.70, s * 0.24, thick * 1.1, thick));
        }
        _ => {}
    }
    let _ = fg;
    parts
}

fn chevron_v(parts: &mut Vec<NodeId>, ctx: &mut Ctx<'_>, down: bool) {
    let (s, stroke) = (ctx.s, ctx.stroke);
    let d = (stroke * 1.15).max(1.5);
    for i in 0..=4 {
        let u = i as f32 / 4.0;
        let y = if down {
            s * (0.37 + 0.26 * u)
        } else {
            s * (0.63 - 0.26 * u)
        };
        parts.push(ctx.dot(s * (0.24 + 0.26 * u), y, d));
        parts.push(ctx.dot(s * (0.76 - 0.26 * u), y, d));
    }
}

fn chevron_h(parts: &mut Vec<NodeId>, ctx: &mut Ctx<'_>, right: bool) {
    let (s, stroke) = (ctx.s, ctx.stroke);
    let d = (stroke * 1.15).max(1.5);
    for i in 0..=4 {
        let u = i as f32 / 4.0;
        let x = if right {
            s * (0.37 + 0.26 * u)
        } else {
            s * (0.63 - 0.26 * u)
        };
        parts.push(ctx.dot(x, s * (0.24 + 0.26 * u), d));
        parts.push(ctx.dot(x, s * (0.76 - 0.26 * u), d));
    }
}

fn arrow_h(parts: &mut Vec<NodeId>, ctx: &mut Ctx<'_>, right: bool) {
    let (s, stroke) = (ctx.s, ctx.stroke);
    let half = s * 0.5;
    let thick = if ctx.filled() { stroke * 1.2 } else { stroke };
    parts.push(ctx.bar(s * 0.16, half - thick * 0.5, s * 0.64, thick, thick));
    let tips = if right {
        [(0.56, 0.26), (0.68, 0.38), (0.68, 0.56), (0.56, 0.68)]
    } else {
        [(0.36, 0.26), (0.24, 0.38), (0.24, 0.56), (0.36, 0.68)]
    };
    for (dx, dy) in tips {
        parts.push(ctx.bar(s * dx, s * dy, thick * 1.1, thick * 1.1, thick));
    }
}

fn arrow_v(parts: &mut Vec<NodeId>, ctx: &mut Ctx<'_>, up: bool) {
    let (s, stroke) = (ctx.s, ctx.stroke);
    let half = s * 0.5;
    let thick = if ctx.filled() { stroke * 1.2 } else { stroke };
    parts.push(ctx.bar(half - thick * 0.5, s * 0.16, thick, s * 0.64, thick));
    let tips = if up {
        [(0.26, 0.36), (0.38, 0.24), (0.56, 0.24), (0.68, 0.36)]
    } else {
        [(0.26, 0.56), (0.38, 0.68), (0.56, 0.68), (0.68, 0.56)]
    };
    for (dx, dy) in tips {
        parts.push(ctx.bar(s * dx, s * dy, thick * 1.1, thick * 1.1, thick));
    }
}

fn div_elevated_border(ctx: &mut Ctx<'_>, x: f32, y: f32, w: f32, h: f32) -> NodeId {
    eayui_core::div()
        .absolute()
        .inset(Some(y), None, None, Some(x))
        .w(w)
        .h(h)
        .bg(ctx.theme.colors.elevated)
        .border(ctx.stroke, ctx.fg)
        .rounded(2.0)
        .build(ctx.arena)
}

fn div_surface_bar(ctx: &mut Ctx<'_>, x: f32, y: f32, w: f32, h: f32, r: f32) -> NodeId {
    eayui_core::div()
        .absolute()
        .inset(Some(y), None, None, Some(x))
        .w(w)
        .h(h)
        .bg(ctx.theme.colors.surface)
        .rounded(r)
        .build(ctx.arena)
}
