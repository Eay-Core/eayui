use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div};

use super::IconKind;

pub(super) fn build_basic_glyph(
    arena: &mut UiArena,
    theme: &EayTheme,
    kind: IconKind,
    s: f32,
    stroke: f32,
    fg: Rgba,
) -> Vec<NodeId> {
    let color = fg;
    let t = stroke;
    let half = s * 0.5;
    let bar = |arena: &mut UiArena, x: f32, y: f32, w: f32, h: f32, r: f32| -> NodeId {
        div()
            .absolute()
            .inset(Some(y), None, None, Some(x))
            .w(w)
            .h(h)
            .bg(color)
            .rounded(r)
            .build(arena)
    };
    let dot = |arena: &mut UiArena, cx: f32, cy: f32, d: f32| -> NodeId {
        div()
            .absolute()
            .inset(Some(cy - d * 0.5), None, None, Some(cx - d * 0.5))
            .w(d)
            .h(d)
            .bg(color)
            .rounded(d * 0.5)
            .build(arena)
    };
    let _ = (bar, dot);
    let mut parts: Vec<NodeId> = Vec::new();
    let _ = (stroke, t, half, theme);
    match kind {
        IconKind::Plus => {
            let h_bar = div()
                .absolute()
                .inset(Some(half - stroke * 0.5), None, None, Some(s * 0.18))
                .w(s * 0.64)
                .h(stroke)
                .bg(fg)
                .rounded(stroke)
                .build(arena);
            let v_bar = div()
                .absolute()
                .inset(Some(s * 0.18), None, None, Some(half - stroke * 0.5))
                .w(stroke)
                .h(s * 0.64)
                .bg(fg)
                .rounded(stroke)
                .build(arena);
            parts.extend([h_bar, v_bar]);
        }
        IconKind::Minus => {
            let h_bar = div()
                .absolute()
                .inset(Some(half - stroke * 0.5), None, None, Some(s * 0.18))
                .w(s * 0.64)
                .h(stroke)
                .bg(fg)
                .rounded(stroke)
                .build(arena);
            parts.push(h_bar);
        }
        IconKind::Check => {
            let d = (stroke * 1.18).max(1.5);
            for i in 0..=4 {
                let u = i as f32 / 4.0;
                parts.push(dot(arena, s * (0.20 + 0.22 * u), s * (0.54 + 0.20 * u), d));
            }
            for i in 1..=6 {
                let u = i as f32 / 6.0;
                parts.push(dot(arena, s * (0.42 + 0.38 * u), s * (0.74 - 0.44 * u), d));
            }
        }
        IconKind::Close => {
            let d = (stroke * 1.15).max(1.5);
            for i in 0..=7 {
                let u = i as f32 / 7.0;
                let p = 0.24 + 0.52 * u;
                parts.push(dot(arena, s * p, s * p, d));
                parts.push(dot(arena, s * (1.0 - p), s * p, d));
            }
        }
        IconKind::ChevronDown => {
            let d = (stroke * 1.15).max(1.5);
            for i in 0..=4 {
                let u = i as f32 / 4.0;
                parts.push(dot(arena, s * (0.24 + 0.26 * u), s * (0.37 + 0.26 * u), d));
                parts.push(dot(arena, s * (0.76 - 0.26 * u), s * (0.37 + 0.26 * u), d));
            }
        }
        IconKind::ChevronUp => {
            let d = (stroke * 1.15).max(1.5);
            for i in 0..=4 {
                let u = i as f32 / 4.0;
                parts.push(dot(arena, s * (0.24 + 0.26 * u), s * (0.63 - 0.26 * u), d));
                parts.push(dot(arena, s * (0.76 - 0.26 * u), s * (0.63 - 0.26 * u), d));
            }
        }
        IconKind::ChevronRight => {
            let d = (stroke * 1.15).max(1.5);
            for i in 0..=4 {
                let u = i as f32 / 4.0;
                parts.push(dot(arena, s * (0.37 + 0.26 * u), s * (0.24 + 0.26 * u), d));
                parts.push(dot(arena, s * (0.37 + 0.26 * u), s * (0.76 - 0.26 * u), d));
            }
        }
        IconKind::ChevronLeft => {
            let d = (stroke * 1.15).max(1.5);
            for i in 0..=4 {
                let u = i as f32 / 4.0;
                parts.push(dot(arena, s * (0.63 - 0.26 * u), s * (0.24 + 0.26 * u), d));
                parts.push(dot(arena, s * (0.63 - 0.26 * u), s * (0.76 - 0.26 * u), d));
            }
        }
        IconKind::ArrowRight => {
            parts.push(
                div()
                    .absolute()
                    .inset(Some(half - stroke * 0.5), None, None, Some(s * 0.16))
                    .w(s * 0.64)
                    .h(stroke)
                    .bg(fg)
                    .rounded(stroke)
                    .build(arena),
            );
            for (dx, dy) in [(0.56, 0.26), (0.68, 0.38), (0.68, 0.56), (0.56, 0.68)] {
                parts.push(
                    div()
                        .absolute()
                        .inset(Some(s * dy), None, None, Some(s * dx))
                        .w(stroke * 1.1)
                        .h(stroke * 1.1)
                        .bg(fg)
                        .rounded(stroke)
                        .build(arena),
                );
            }
        }
        IconKind::ArrowLeft => {
            parts.push(
                div()
                    .absolute()
                    .inset(Some(half - stroke * 0.5), None, None, Some(s * 0.20))
                    .w(s * 0.64)
                    .h(stroke)
                    .bg(fg)
                    .rounded(stroke)
                    .build(arena),
            );
            for (dx, dy) in [(0.36, 0.26), (0.24, 0.38), (0.24, 0.56), (0.36, 0.68)] {
                parts.push(
                    div()
                        .absolute()
                        .inset(Some(s * dy), None, None, Some(s * dx))
                        .w(stroke * 1.1)
                        .h(stroke * 1.1)
                        .bg(fg)
                        .rounded(stroke)
                        .build(arena),
                );
            }
        }
        IconKind::Search => {
            let ring = div()
                .absolute()
                .inset(Some(s * 0.14), None, None, Some(s * 0.14))
                .w(s * 0.54)
                .h(s * 0.54)
                .border(stroke, fg)
                .rounded(theme.radius.full)
                .build(arena);
            let handle = div()
                .absolute()
                .inset(Some(s * 0.66), None, None, Some(s * 0.66))
                .w(s * 0.22)
                .h(stroke * 1.2)
                .bg(fg)
                .rounded(stroke)
                .build(arena);
            parts.extend([ring, handle]);
        }
        IconKind::Copy => {
            let back = div()
                .absolute()
                .inset(Some(s * 0.14), None, None, Some(s * 0.14))
                .w(s * 0.52)
                .h(s * 0.58)
                .border(stroke, fg.with_alpha(0.65))
                .rounded(2.0)
                .build(arena);
            let front = div()
                .absolute()
                .inset(Some(s * 0.30), None, None, Some(s * 0.34))
                .w(s * 0.52)
                .h(s * 0.58)
                .bg(theme.colors.elevated)
                .border(stroke, fg)
                .rounded(2.0)
                .build(arena);
            parts.extend([back, front]);
        }
        _ => {}
    }
    parts
}
