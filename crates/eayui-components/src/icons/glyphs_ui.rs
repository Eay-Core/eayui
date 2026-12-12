use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div};

use super::IconKind;

pub(super) fn build_ui_glyph(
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
        IconKind::Menu => {
            for row_y in [0.22_f32, 0.48, 0.74] {
                parts.push(
                    div()
                        .absolute()
                        .inset(Some(s * row_y), None, None, Some(s * 0.14))
                        .w(s * 0.72)
                        .h(stroke)
                        .bg(fg)
                        .rounded(stroke)
                        .build(arena),
                );
            }
        }
        IconKind::Grid => {
            let cell = s * 0.32;
            for (y, x) in [
                (0.14_f32, 0.14_f32),
                (0.14, 0.54),
                (0.54, 0.14),
                (0.54, 0.54),
            ] {
                parts.push(
                    div()
                        .absolute()
                        .inset(Some(s * y), None, None, Some(s * x))
                        .w(cell)
                        .h(cell)
                        .border(stroke, fg)
                        .rounded(2.0)
                        .build(arena),
                );
            }
        }
        IconKind::Sun => {
            let core = div()
                .absolute()
                .inset(Some(s * 0.30), None, None, Some(s * 0.30))
                .w(s * 0.40)
                .h(s * 0.40)
                .border(stroke, fg)
                .rounded(theme.radius.full)
                .build(arena);
            parts.push(core);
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
                parts.push(
                    div()
                        .absolute()
                        .inset(Some(s * y), None, None, Some(s * x))
                        .w(stroke)
                        .h(stroke)
                        .bg(fg)
                        .rounded(stroke)
                        .build(arena),
                );
            }
        }
        IconKind::Moon => {
            let outer = div()
                .absolute()
                .inset(Some(s * 0.16), None, None, Some(s * 0.16))
                .w(s * 0.68)
                .h(s * 0.68)
                .bg(fg)
                .rounded(theme.radius.full)
                .build(arena);
            let cutout = div()
                .absolute()
                .inset(Some(s * 0.12), None, None, Some(s * 0.36))
                .w(s * 0.56)
                .h(s * 0.56)
                .bg(theme.colors.surface)
                .rounded(theme.radius.full)
                .build(arena);
            parts.extend([outer, cutout]);
        }
        IconKind::Command => {
            let loop_sz = s * 0.28;
            for (x, y) in [(0.14, 0.14), (0.58, 0.14), (0.14, 0.58), (0.58, 0.58)] {
                parts.push(
                    div()
                        .absolute()
                        .inset(Some(s * y), None, None, Some(s * x))
                        .w(loop_sz)
                        .h(loop_sz)
                        .border(stroke, fg)
                        .rounded(loop_sz * 0.5)
                        .build(arena),
                );
            }
            parts.push(
                div()
                    .absolute()
                    .inset(Some(s * 0.36), None, None, Some(s * 0.36))
                    .w(s * 0.28)
                    .h(s * 0.28)
                    .border(stroke, fg)
                    .build(arena),
            );
        }
        IconKind::Sparkles => {
            // Large 4-point star
            parts.push(
                div()
                    .absolute()
                    .inset(Some(s * 0.14), None, None, Some(s * 0.42))
                    .w(stroke * 1.1)
                    .h(s * 0.66)
                    .bg(fg)
                    .rounded(stroke)
                    .build(arena),
            );
            parts.push(
                div()
                    .absolute()
                    .inset(Some(s * 0.42), None, None, Some(s * 0.14))
                    .w(s * 0.66)
                    .h(stroke * 1.1)
                    .bg(fg)
                    .rounded(stroke)
                    .build(arena),
            );
            // Small accent dot
            parts.push(
                div()
                    .absolute()
                    .inset(Some(s * 0.16), None, None, Some(s * 0.72))
                    .w(stroke * 1.3)
                    .h(stroke * 1.3)
                    .bg(fg.with_alpha(0.75))
                    .rounded(theme.radius.full)
                    .build(arena),
            );
        }
        IconKind::Folder => {
            let tab = div()
                .absolute()
                .inset(Some(s * 0.18), None, None, Some(s * 0.12))
                .w(s * 0.34)
                .h(s * 0.18)
                .border(stroke, fg)
                .rounded(2.0)
                .build(arena);
            let body = div()
                .absolute()
                .inset(Some(s * 0.30), None, None, Some(s * 0.12))
                .w(s * 0.76)
                .h(s * 0.52)
                .bg(theme.colors.surface)
                .border(stroke, fg)
                .rounded(2.5)
                .build(arena);
            parts.extend([tab, body]);
        }
        IconKind::File => {
            let page = div()
                .absolute()
                .inset(Some(s * 0.12), None, None, Some(s * 0.20))
                .w(s * 0.60)
                .h(s * 0.76)
                .border(stroke, fg)
                .rounded(2.0)
                .build(arena);
            let line1 = div()
                .absolute()
                .inset(Some(s * 0.40), None, None, Some(s * 0.34))
                .w(s * 0.32)
                .h(stroke * 0.85)
                .bg(fg.with_alpha(0.7))
                .rounded(stroke)
                .build(arena);
            let line2 = div()
                .absolute()
                .inset(Some(s * 0.58), None, None, Some(s * 0.34))
                .w(s * 0.24)
                .h(stroke * 0.85)
                .bg(fg.with_alpha(0.7))
                .rounded(stroke)
                .build(arena);
            parts.extend([page, line1, line2]);
        }
        IconKind::Star => {
            // Crisp geometric diamond/star composite via SDF rects
            parts.push(
                div()
                    .absolute()
                    .inset(Some(s * 0.26), None, None, Some(s * 0.26))
                    .w(s * 0.48)
                    .h(s * 0.48)
                    .bg(fg)
                    .rounded(s * 0.14)
                    .build(arena),
            );
            for (x, y, w, h) in [
                (0.42, 0.10, 0.16, 0.80),
                (0.10, 0.40, 0.80, 0.16),
                (0.20, 0.62, 0.18, 0.24),
                (0.62, 0.62, 0.18, 0.24),
            ] {
                parts.push(
                    div()
                        .absolute()
                        .inset(Some(s * y), None, None, Some(s * x))
                        .w(s * w)
                        .h(s * h)
                        .bg(fg)
                        .rounded(stroke)
                        .build(arena),
                );
            }
        }
        IconKind::Eye | IconKind::EyeOff => {
            parts.push(
                div()
                    .absolute()
                    .inset(Some(s * 0.28), None, None, Some(s * 0.10))
                    .w(s * 0.80)
                    .h(s * 0.44)
                    .border(stroke, fg)
                    .rounded(theme.radius.full)
                    .build(arena),
            );
            parts.push(
                div()
                    .absolute()
                    .inset(Some(s * 0.39), None, None, Some(s * 0.39))
                    .w(s * 0.22)
                    .h(s * 0.22)
                    .bg(fg)
                    .rounded(theme.radius.full)
                    .build(arena),
            );
            if kind == IconKind::EyeOff {
                for i in 0..5 {
                    let t = 0.16 + (i as f32) * 0.15;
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
                }
            }
        }
        IconKind::Settings => {
            parts.push(
                div()
                    .absolute()
                    .inset(Some(s * 0.24), None, None, Some(s * 0.24))
                    .w(s * 0.52)
                    .h(s * 0.52)
                    .border(stroke * 1.2, fg)
                    .rounded(theme.radius.full)
                    .build(arena),
            );
            for (x, y) in [(0.44, 0.10), (0.44, 0.78), (0.10, 0.44), (0.78, 0.44)] {
                parts.push(
                    div()
                        .absolute()
                        .inset(Some(s * y), None, None, Some(s * x))
                        .w(stroke * 1.2)
                        .h(stroke * 1.2)
                        .bg(fg)
                        .rounded(1.5)
                        .build(arena),
                );
            }
        }
        IconKind::Info => {
            parts.push(
                div()
                    .absolute()
                    .inset(Some(s * 0.12), None, None, Some(s * 0.12))
                    .w(s * 0.76)
                    .h(s * 0.76)
                    .border(stroke, fg)
                    .rounded(theme.radius.full)
                    .build(arena),
            );
            parts.push(
                div()
                    .absolute()
                    .inset(Some(s * 0.28), None, None, Some(half - stroke * 0.5))
                    .w(stroke)
                    .h(stroke)
                    .bg(fg)
                    .rounded(stroke)
                    .build(arena),
            );
            parts.push(
                div()
                    .absolute()
                    .inset(Some(s * 0.46), None, None, Some(half - stroke * 0.5))
                    .w(stroke)
                    .h(s * 0.26)
                    .bg(fg)
                    .rounded(stroke)
                    .build(arena),
            );
        }
        IconKind::AlertTriangle => {
            parts.push(
                div()
                    .absolute()
                    .inset(Some(s * 0.14), None, None, Some(s * 0.14))
                    .w(s * 0.72)
                    .h(s * 0.72)
                    .border(stroke, fg)
                    .rounded(3.0)
                    .build(arena),
            );
            parts.push(
                div()
                    .absolute()
                    .inset(Some(s * 0.28), None, None, Some(half - stroke * 0.5))
                    .w(stroke)
                    .h(s * 0.28)
                    .bg(fg)
                    .rounded(stroke)
                    .build(arena),
            );
            parts.push(
                div()
                    .absolute()
                    .inset(Some(s * 0.64), None, None, Some(half - stroke * 0.5))
                    .w(stroke)
                    .h(stroke)
                    .bg(fg)
                    .rounded(stroke)
                    .build(arena),
            );
        }
        IconKind::Calendar => {
            // Top binding hooks
            for x in [0.28_f32, 0.64] {
                parts.push(bar(arena, s * x, s * 0.08, stroke, s * 0.18, stroke * 0.5));
            }
            // Outer calendar frame
            parts.push(
                div()
                    .absolute()
                    .inset(Some(s * 0.18), None, None, Some(s * 0.12))
                    .w(s * 0.76)
                    .h(s * 0.70)
                    .border(stroke, fg)
                    .rounded(2.5)
                    .build(arena),
            );
            // Header divider rule
            parts.push(bar(arena, s * 0.14, s * 0.38, s * 0.72, stroke * 0.9, 0.0));
            // Date dots (2x3)
            for ry in [0.54_f32, 0.70] {
                for rx in [0.30_f32, 0.50, 0.70] {
                    parts.push(dot(arena, s * rx, s * ry, stroke * 1.05));
                }
            }
        }
        IconKind::Clock => {
            // Outer circular clock dial
            parts.push(
                div()
                    .absolute()
                    .inset(Some(s * 0.10), None, None, Some(s * 0.10))
                    .w(s * 0.80)
                    .h(s * 0.80)
                    .border(stroke, fg)
                    .rounded(theme.radius.full)
                    .build(arena),
            );
            // Hour/minute hands meeting at center
            parts.push(bar(
                arena,
                half - stroke * 0.5,
                s * 0.26,
                stroke,
                s * 0.28,
                stroke * 0.5,
            ));
            parts.push(bar(
                arena,
                half - stroke * 0.35,
                half - stroke * 0.5,
                s * 0.24,
                stroke,
                stroke * 0.5,
            ));
        }
        IconKind::GitHub => {
            // Crisp Octocat silhouette: ears, rounded head, shoulders, and curled tail
            parts.push(bar(arena, s * 0.22, s * 0.10, s * 0.17, s * 0.22, s * 0.05));
            parts.push(bar(arena, s * 0.61, s * 0.10, s * 0.17, s * 0.22, s * 0.05));
            parts.push(bar(arena, s * 0.16, s * 0.19, s * 0.68, s * 0.44, s * 0.22));
            parts.push(bar(arena, s * 0.33, s * 0.58, s * 0.34, s * 0.32, s * 0.10));
            parts.push(bar(
                arena,
                s * 0.12,
                s * 0.67,
                s * 0.13,
                s * 0.09,
                s * 0.045,
            ));
            parts.push(bar(
                arena,
                s * 0.19,
                s * 0.73,
                s * 0.18,
                s * 0.09,
                s * 0.045,
            ));
        }
        IconKind::Trash => {
            // Handle, lid, and a can with two ribs
            parts.push(
                div()
                    .absolute()
                    .inset(Some(s * 0.10), None, None, Some(s * 0.38))
                    .w(s * 0.24)
                    .h(s * 0.18)
                    .border(stroke, fg)
                    .rounded(1.5)
                    .build(arena),
            );
            parts.push(bar(
                arena,
                s * 0.12,
                s * 0.24,
                s * 0.76,
                stroke,
                stroke * 0.5,
            ));
            parts.push(
                div()
                    .absolute()
                    .inset(Some(s * 0.32), None, None, Some(s * 0.22))
                    .w(s * 0.56)
                    .h(s * 0.58)
                    .border(stroke, fg)
                    .rounded(2.5)
                    .build(arena),
            );
            for x in [0.41_f32, 0.59] {
                let w = stroke * 0.85;
                parts.push(bar(arena, s * x - w * 0.5, s * 0.44, w, s * 0.32, w * 0.5));
            }
        }
        IconKind::HardDrive => {
            // Drive case split by a seam, status light bottom-right
            parts.push(
                div()
                    .absolute()
                    .inset(Some(s * 0.22), None, None, Some(s * 0.10))
                    .w(s * 0.80)
                    .h(s * 0.56)
                    .border(stroke, fg)
                    .rounded(3.0)
                    .build(arena),
            );
            parts.push(bar(
                arena,
                s * 0.10,
                s * 0.50 - stroke * 0.4,
                s * 0.80,
                stroke * 0.8,
                0.0,
            ));
            parts.push(dot(arena, s * 0.72, s * 0.64, stroke * 1.3));
            parts.push(dot(arena, s * 0.58, s * 0.64, stroke * 1.3));
        }
        _ => {}
    }
    parts
}
