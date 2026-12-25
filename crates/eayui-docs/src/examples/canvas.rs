//! Tiered "Examples & Variants" showcase for [`Canvas`](eayui_core::Canvas):
//! 1. Simple: Progress Rings & Geometric Badges
//! 2. Simple: Inline Sparklines & Target Thresholds
//! 3. Intermediate: Custom Gauge & Rotary Audio Knobs
//! 4. Intermediate: 5-Axis Radar / Spider Chart
//! 5. Complex: Audio Spectrum Waveform & Mini Pipeline Node Graph

use eayui_components::ui;
use std::f32::consts::{FRAC_PI_2, PI};

use crate::DocsApp;
use crate::previews::canvas_preview::{draw_gauge, draw_node_graph, draw_ring, polar};
use eayui_core::{
    Canvas, CanvasPainter, EayTheme, FillRule, LineCap, LineJoin, NodeId, Rgba, StrokeStyle,
    UiArena, VectorPath,
};

/// Draws a sparkline with an SLA dashed threshold and a triangle peak marker.
fn draw_sparkline(
    p: &mut CanvasPainter,
    w: f32,
    h: f32,
    points: &[f32],
    target: f32,
    accent: Rgba,
    theme: &EayTheme,
) {
    let c = &theme.colors;
    p.fill_rounded_rect([1.0, 1.0, w - 2.0, h - 2.0], 8.0, c.surface);
    p.stroke_rounded_rect([1.0, 1.0, w - 2.0, h - 2.0], 8.0, 1.0, c.border);

    let pad_x = 12.0;
    let pad_y = 12.0;
    let inner_w = w - pad_x * 2.0;
    let inner_h = h - pad_y * 2.0;
    let to_xy = |i: usize, v: f32| -> (f32, f32) {
        let x = pad_x + inner_w * (i as f32 / (points.len().saturating_sub(1).max(1)) as f32);
        let y = pad_y + inner_h * (1.0 - v.clamp(0.0, 1.0));
        (x, y)
    };

    let target_y = pad_y + inner_h * (1.0 - target.clamp(0.0, 1.0));
    p.dashed_line(
        (pad_x, target_y),
        (w - pad_x, target_y),
        1.0,
        4.0,
        c.warning,
    );

    let mut peak = (0usize, 0.0f32);
    for (i, &v) in points.iter().enumerate() {
        if v > peak.1 {
            peak = (i, v);
        }
        if i > 0 {
            p.line(to_xy(i - 1, points[i - 1]), to_xy(i, v), 2.0, accent);
        }
    }

    let (px, py) = to_xy(peak.0, peak.1);
    p.triangle(
        (px, py - 2.0),
        (px - 4.0, py - 8.0),
        (px + 4.0, py - 8.0),
        c.danger,
    );
}

/// Draws a rotary synth knob (`value` in `0.0..=1.0`).
fn draw_knob(p: &mut CanvasPainter, size: f32, value: f32, accent: Rgba, theme: &EayTheme) {
    let c = &theme.colors;
    let center = (size * 0.5, size * 0.5);
    let outer = size * 0.42;
    let start = 0.75 * PI;
    let sweep = 1.5 * PI;
    let clamped = value.clamp(0.0, 1.0);

    p.arc(center, outer, outer - 4.5, start, sweep, c.border);
    if clamped > 0.005 {
        p.arc(center, outer, outer - 4.5, start, sweep * clamped, accent);
    }
    p.arc(center, outer - 9.0, 0.0, 0.0, PI * 2.0, c.elevated);
    p.arc(center, outer - 9.0, outer - 10.5, 0.0, PI * 2.0, c.border);

    let ang = start + sweep * clamped;
    p.line(
        polar(center, 4.0, ang),
        polar(center, outer - 12.0, ang),
        2.2,
        c.text,
    );
}

/// Draws a 5-axis radar / spider chart using concentric polygon lines and a triangle fan.
fn draw_radar(p: &mut CanvasPainter, size: f32, scores: &[f32; 5], theme: &EayTheme) {
    let c = &theme.colors;
    let center = (size * 0.5, size * 0.52);
    let radius = size * 0.38;
    let n = scores.len();
    let angle_of = |i: usize| -FRAC_PI_2 + (2.0 * PI * i as f32) / n as f32;

    p.fill_rounded_rect([2.0, 2.0, size - 4.0, size - 4.0], 12.0, c.surface);
    p.stroke_rounded_rect([2.0, 2.0, size - 4.0, size - 4.0], 12.0, 1.0, c.border);

    for ring in [0.33f32, 0.66, 1.0] {
        for i in 0..n {
            let a = polar(center, radius * ring, angle_of(i));
            let b = polar(center, radius * ring, angle_of((i + 1) % n));
            p.line(a, b, 1.0, c.border);
        }
    }
    for i in 0..n {
        p.line(
            center,
            polar(center, radius, angle_of(i)),
            1.0,
            c.border.with_alpha(0.7),
        );
    }

    let pts: [(f32, f32); 5] =
        std::array::from_fn(|i| polar(center, radius * scores[i].clamp(0.05, 1.0), angle_of(i)));
    let fill = c.accent.with_alpha(0.28);
    for i in 0..n {
        p.triangle(center, pts[i], pts[(i + 1) % n], fill);
    }
    for i in 0..n {
        p.line(pts[i], pts[(i + 1) % n], 2.0, c.accent);
        p.arc(pts[i], 3.2, 0.0, 0.0, PI * 2.0, c.accent);
    }
}

/// Draws a real-time style audio spectrum waveform with reflection, 0 dB ceiling, and playhead.
fn draw_waveform(p: &mut CanvasPainter, w: f32, h: f32, theme: &EayTheme) {
    let c = &theme.colors;
    const BARS: [f32; 28] = [
        0.18, 0.28, 0.44, 0.62, 0.51, 0.35, 0.72, 0.88, 0.66, 0.48, 0.32, 0.56, 0.84, 0.95, 0.74,
        0.58, 0.42, 0.68, 0.79, 0.61, 0.46, 0.34, 0.52, 0.64, 0.48, 0.30, 0.22, 0.16,
    ];
    p.fill_rounded_rect([1.0, 1.0, w - 2.0, h - 2.0], 10.0, c.surface);
    p.stroke_rounded_rect([1.0, 1.0, w - 2.0, h - 2.0], 10.0, 1.0, c.border);

    let mid_y = h * 0.56;
    let max_up = h * 0.38;
    let max_dn = h * 0.24;
    let pad_x = 12.0;
    let slot = (w - pad_x * 2.0) / BARS.len() as f32;
    let bar_w = (slot - 2.5).max(2.0);
    let playhead_idx = 13usize;

    p.dashed_line(
        (pad_x, mid_y - max_up * 0.85),
        (w - pad_x, mid_y - max_up * 0.85),
        1.0,
        4.0,
        c.danger.with_alpha(0.65),
    );
    p.line((pad_x, mid_y), (w - pad_x, mid_y), 1.0, c.border);

    for (i, &amp) in BARS.iter().enumerate() {
        let x = pad_x + i as f32 * slot;
        let up = (amp * max_up).max(3.0);
        let dn = (amp * max_dn).max(2.0);
        let col = if i <= playhead_idx {
            if amp > 0.82 { c.warning } else { c.accent }
        } else {
            c.text_muted.with_alpha(0.45)
        };
        p.fill_rounded_rect([x, mid_y - up, bar_w, up], 2.0, col);
        p.fill_rounded_rect([x, mid_y + 1.5, bar_w, dn], 2.0, col.with_alpha(0.35));
    }

    let px = pad_x + playhead_idx as f32 * slot + bar_w * 0.5;
    p.line((px, 10.0), (px, h - 10.0), 1.5, c.text);
    p.triangle((px, 15.0), (px - 4.5, 8.0), (px + 4.5, 8.0), c.text);
}

fn captioned_canvas(arena: &mut UiArena, theme: &EayTheme, label: &str, canvas: Canvas) -> NodeId {
    ui!(arena, theme =>
        Column(
            items_center,
            gap: 6.0,
            children: [
                canvas,
                Text(label, color: theme.colors.text_muted, size: 11.0, family: Mono),
            ],
        )
    )
}

impl DocsApp {
    /// Builds the tiered `Canvas` showcase from Simple to Complex.
    pub(super) fn examples_canvas(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        // 1. Simple — Progress Rings & Geometric Badge
        let rings = ui!(arena, t =>
            Row(
                wrap,
                items_center,
                gap: 18.0,
                children: [
                    captioned_canvas(
                        arena,
                        t,
                        "CPU 42%",
                        Canvas::new(88.0, 88.0).paint(|p| draw_ring(p, 88.0, 0.42, c.success, t)),
                    ),
                    captioned_canvas(
                        arena,
                        t,
                        "MEM 78%",
                        Canvas::new(88.0, 88.0).paint(|p| draw_ring(p, 88.0, 0.78, c.warning, t)),
                    ),
                    captioned_canvas(
                        arena,
                        t,
                        "DISK 91%",
                        Canvas::new(88.0, 88.0).paint(|p| draw_ring(p, 88.0, 0.91, c.danger, t)),
                    ),
                    captioned_canvas(
                        arena,
                        t,
                        "Vector Emblem",
                        Canvas::new(88.0, 88.0).paint(|p| {
                            p.fill_rounded_rect([8.0, 8.0, 72.0, 72.0], 16.0, c.surface);
                            p.stroke_rounded_rect([8.0, 8.0, 72.0, 72.0], 16.0, 1.5, c.accent);
                            p.triangle((44.0, 22.0), (24.0, 62.0), (64.0, 62.0), c.accent);
                            p.arc((44.0, 49.0), 8.0, 0.0, 0.0, PI * 2.0, c.surface);
                        }),
                    ),
                ],
            )
        );

        // 2. Simple — Inline Sparklines & Target Thresholds
        let spark_row = ui!(arena, t =>
            Row(
                wrap,
                gap: 16.0,
                children: [
                    captioned_canvas(
                        arena,
                        t,
                        "p99 Latency (SLA 70%)",
                        Canvas::new(220.0, 76.0).paint(|p| {
                            draw_sparkline(
                                p,
                                220.0,
                                76.0,
                                &[0.22, 0.30, 0.28, 0.48, 0.40, 0.62, 0.85, 0.54, 0.46, 0.38],
                                0.70,
                                c.accent,
                                t,
                            );
                        }),
                    ),
                    captioned_canvas(
                        arena,
                        t,
                        "Throughput (Target 60%)",
                        Canvas::new(220.0, 76.0).paint(|p| {
                            draw_sparkline(
                                p,
                                220.0,
                                76.0,
                                &[0.35, 0.42, 0.55, 0.52, 0.68, 0.74, 0.70, 0.82, 0.79, 0.88],
                                0.60,
                                c.success,
                                t,
                            );
                        }),
                    ),
                ],
            )
        );

        // 3. Intermediate — Custom Gauge & Rotary Audio Knobs
        let gauge_and_knobs = ui!(arena, t =>
            Row(
                wrap,
                items_center,
                gap: 20.0,
                children: [
                    captioned_canvas(
                        arena,
                        t,
                        "Load 84% (critical)",
                        Canvas::new(152.0, 152.0).paint(|p| draw_gauge(p, 152.0, 0.84, t)),
                    ),
                    Row(
                        wrap,
                        gap: 14.0,
                        children: [
                            captioned_canvas(
                                arena,
                                t,
                                "Gain 35%",
                                Canvas::new(82.0, 82.0)
                                    .paint(|p| draw_knob(p, 82.0, 0.35, c.success, t)),
                            ),
                            captioned_canvas(
                                arena,
                                t,
                                "Cutoff 68%",
                                Canvas::new(82.0, 82.0)
                                    .paint(|p| draw_knob(p, 82.0, 0.68, c.accent, t)),
                            ),
                            captioned_canvas(
                                arena,
                                t,
                                "Res 88%",
                                Canvas::new(82.0, 82.0)
                                    .paint(|p| draw_knob(p, 82.0, 0.88, c.warning, t)),
                            ),
                        ],
                    ),
                ],
            )
        );

        // 4. Intermediate — 5-Axis Radar Chart
        let radar_row = ui!(arena, t =>
            Row(
                wrap,
                items_center,
                gap: 20.0,
                children: [
                    captioned_canvas(
                        arena,
                        t,
                        "GPU Engine Profile",
                        Canvas::new(176.0, 176.0)
                            .paint(|p| draw_radar(p, 176.0, &[0.92, 0.78, 0.85, 0.64, 0.88], t)),
                    ),
                    Column(
                        gap: 4.0,
                        children: [
                            Text(
                                "Axes (clockwise from top)",
                                color: c.text,
                                size: 12.0,
                                weight: Medium,
                            ),
                            Text(
                                "1. Layout speed    92%",
                                color: c.text_muted,
                                size: 11.0,
                                family: Mono,
                            ),
                            Text(
                                "2. Shader fill     78%",
                                color: c.text_muted,
                                size: 11.0,
                                family: Mono,
                            ),
                            Text(
                                "3. Text shaping    85%",
                                color: c.text_muted,
                                size: 11.0,
                                family: Mono,
                            ),
                            Text(
                                "4. Memory footpr.  64%",
                                color: c.text_muted,
                                size: 11.0,
                                family: Mono,
                            ),
                            Text(
                                "5. WASM parity     88%",
                                color: c.text_muted,
                                size: 11.0,
                                family: Mono,
                            ),
                        ],
                    ),
                ],
            )
        );

        // 5. Complex — Audio Waveform & Mini Pipeline Node Graph
        let complex_row = ui!(arena, t =>
            Row(
                wrap,
                items_center,
                gap: 16.0,
                children: [
                    captioned_canvas(
                        arena,
                        t,
                        "Audio Spectrum + Playhead",
                        Canvas::new(260.0, 148.0).paint(|p| draw_waveform(p, 260.0, 148.0, t)),
                    ),
                    captioned_canvas(
                        arena,
                        t,
                        "Directed Pipeline Graph",
                        Canvas::new(260.0, 148.0).paint(|p| draw_node_graph(p, 260.0, 148.0, t)),
                    ),
                ],
            )
        );

        // 6. Complex — Arbitrary Vector Paths (Bézier Curves, Arcs & Even-Odd Cutout)
        let paths_row = ui!(arena, t =>
            Row(
                wrap,
                items_center,
                gap: 16.0,
                children: [
                    captioned_canvas(
                        arena,
                        t,
                        "Cubic Bézier Area + Curve",
                        Canvas::new(240.0, 132.0).paint(|p| {
                            p.fill_rounded_rect([1.0, 1.0, 238.0, 130.0], 10.0, c.surface);
                            p.stroke_rounded_rect([1.0, 1.0, 238.0, 130.0], 10.0, 1.0, c.border);
                            let area = VectorPath::build(|b| {
                                b.move_to(14.0, 96.0)
                                    .cubic_to(62.0, 20.0, 118.0, 112.0, 168.0, 44.0)
                                    .quad_to(198.0, 16.0, 226.0, 34.0)
                                    .line_to(226.0, 116.0)
                                    .line_to(14.0, 116.0)
                                    .close();
                            });
                            let curve = VectorPath::build(|b| {
                                b.move_to(14.0, 96.0)
                                    .cubic_to(62.0, 20.0, 118.0, 112.0, 168.0, 44.0)
                                    .quad_to(198.0, 16.0, 226.0, 34.0);
                            });
                            p.fill_path(&area, c.accent.with_alpha(0.24));
                            p.stroke_path(
                                &curve,
                                &StrokeStyle::new(2.5)
                                    .cap(LineCap::Round)
                                    .join(LineJoin::Round),
                                c.accent,
                            );
                        }),
                    ),
                    captioned_canvas(
                        arena,
                        t,
                        "Even-Odd Cutout & Dashed Arc",
                        Canvas::new(160.0, 132.0).paint(|p| {
                            p.fill_rounded_rect([1.0, 1.0, 158.0, 130.0], 10.0, c.surface);
                            p.stroke_rounded_rect([1.0, 1.0, 158.0, 130.0], 10.0, 1.0, c.border);
                            let badge = VectorPath::build(|b| {
                                b.circle(80.0, 66.0, 42.0);
                                b.circle(80.0, 66.0, 20.0);
                            });
                            let orbit = VectorPath::build(|b| {
                                b.move_to(26.0, 66.0)
                                    .arc_to(54.0, 26.0, -0.35, true, true, 134.0, 66.0);
                            });
                            p.fill_path_with(&badge, c.success.with_alpha(0.85), FillRule::EvenOdd);
                            p.stroke_path(
                                &orbit,
                                &StrokeStyle::new(2.0)
                                    .cap(LineCap::Round)
                                    .dash(&[6.0, 4.0], 0.0),
                                c.warning,
                            );
                        }),
                    ),
                ],
            )
        );

        vec![
            self.example_frame(
                arena,
                "1 · Simple — Progress Rings & Geometric Emblem",
                "Minimal custom meters built from two arc() calls, plus a clipped emblem combining fill_rounded_rect, stroke_rounded_rect, and triangle.",
                rings,
            ),
            self.example_frame(
                arena,
                "2 · Simple — Inline Sparklines & SLA Thresholds",
                "Line segments, a dashed_line() SLA threshold, and a triangle() peak marker drawn directly inside a clipped local coordinate space.",
                spark_row,
            ),
            self.example_frame(
                arena,
                "3 · Intermediate — Custom Gauge & Rotary Audio Knobs",
                "Combines threshold-colored arcs, radial tick lines, a dashed 80% target line, a triangle-tipped needle, and three rotary synth dials.",
                gauge_and_knobs,
            ),
            self.example_frame(
                arena,
                "4 · Intermediate — 5-Axis Radar / Spider Chart",
                "Concentric polygon rings and spokes via line(), filled area via a fan of triangle() primitives, and vertex dots via arc().",
                radar_row,
            ),
            self.example_frame(
                arena,
                "5 · Complex — Audio Spectrum Waveform & Pipeline Node Graph",
                "Composes dozens of primitives per canvas: mirrored spectrum bars with a 0 dB ceiling and playhead beside a gridded directed node graph with feedback loop.",
                complex_row,
            ),
            self.example_frame(
                arena,
                "6 · Complex — Arbitrary Vector Paths (Bézier Curves, Arcs & Even-Odd)",
                "Smooth cubic & quadratic Bézier curves, elliptical arc_to orbits, dashed strokes, and FillRule::EvenOdd cutouts rendered with scale-aware cached anti-aliasing.",
                paths_row,
            ),
        ]
    }
}
