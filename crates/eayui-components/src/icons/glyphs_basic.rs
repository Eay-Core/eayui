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
                for (dx, dy) in [
                    (0.20, 0.54),
                    (0.32, 0.66),
                    (0.44, 0.72),
                    (0.58, 0.54),
                    (0.72, 0.34),
                ] {
                    parts.push(
                        div()
                            .absolute()
                            .inset(Some(s * dy), None, None, Some(s * dx))
                            .w(stroke * 1.15)
                            .h(stroke * 1.15)
                            .bg(fg)
                            .rounded(stroke)
                            .build(arena),
                    );
                }
            }
            IconKind::Close => {
                for i in 0..5 {
                    let t = 0.22 + (i as f32) * 0.13;
                    parts.push(
                        div()
                            .absolute()
                            .inset(Some(s * t), None, None, Some(s * t))
                            .w(stroke * 1.1)
                            .h(stroke * 1.1)
                            .bg(fg)
                            .rounded(stroke)
                            .build(arena),
                    );
                    parts.push(
                        div()
                            .absolute()
                            .inset(Some(s * t), None, None, Some(s * (0.96 - t)))
                            .w(stroke * 1.1)
                            .h(stroke * 1.1)
                            .bg(fg)
                            .rounded(stroke)
                            .build(arena),
                    );
                }
            }
            IconKind::ChevronDown => {
                for (dx, dy) in [
                    (0.22, 0.36),
                    (0.34, 0.48),
                    (0.46, 0.60),
                    (0.58, 0.48),
                    (0.70, 0.36),
                ] {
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
            IconKind::ChevronUp => {
                for (dx, dy) in [
                    (0.22, 0.60),
                    (0.34, 0.48),
                    (0.46, 0.36),
                    (0.58, 0.48),
                    (0.70, 0.60),
                ] {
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
            IconKind::ChevronRight => {
                for (dx, dy) in [
                    (0.36, 0.22),
                    (0.48, 0.34),
                    (0.60, 0.46),
                    (0.48, 0.58),
                    (0.36, 0.70),
                ] {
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
            IconKind::ChevronLeft => {
                for (dx, dy) in [
                    (0.60, 0.22),
                    (0.48, 0.34),
                    (0.36, 0.46),
                    (0.48, 0.58),
                    (0.60, 0.70),
                ] {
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
