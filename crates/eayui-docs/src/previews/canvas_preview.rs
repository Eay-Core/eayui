//! Live GPU showcase for [`Canvas`](eayui_core::Canvas) and [`CanvasPainter`],
//! progressing from simple rings to intermediate gauges and complex node graphs.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalog::ComponentId;
use eayui_components::{Badge, BadgeTone, ui};
use eayui_core::{Canvas, CanvasPainter, EayTheme, NodeId, Rgba, UiArena};

/// Returns `(x, y)` on a circle of `radius` around `center` at `angle` radians.
pub(crate) fn polar(center: (f32, f32), radius: f32, angle: f32) -> (f32, f32) {
    (
        center.0 + radius * angle.cos(),
        center.1 + radius * angle.sin(),
    )
}

/// Paints a minimal progress ring (`value` in `0.0..=1.0`) using two `arc` calls.
pub(crate) fn draw_ring(
    p: &mut CanvasPainter,
    size: f32,
    value: f32,
    accent: Rgba,
    theme: &EayTheme,
) {
    let c = (size * 0.5, size * 0.5);
    let r = size * 0.42;
    let inner = r - 7.0;
    let start = -FRAC_PI_2;
    let clamped = value.clamp(0.0, 1.0);
    p.arc(c, r, inner, 0.0, PI * 2.0, theme.colors.border);
    if clamped > 0.005 {
        p.arc(c, r, inner, start, PI * 2.0 * clamped, accent);
    }
}

/// Paints a custom speedometer gauge (`value` in `0.0..=1.0`) with ticks,
/// dashed 80% target line, needle + triangle tip, and hub.
pub(crate) fn draw_gauge(p: &mut CanvasPainter, size: f32, value: f32, theme: &EayTheme) {
    let c = &theme.colors;
    let center = (size * 0.5, size * 0.54);
    let radius = size * 0.38;
    let start = 0.75 * PI;
    let sweep = 1.5 * PI;
    let clamped = value.clamp(0.0, 1.0);

    p.fill_rounded_rect([2.0, 2.0, size - 4.0, size - 4.0], 14.0, c.surface);
    p.stroke_rounded_rect([2.0, 2.0, size - 4.0, size - 4.0], 14.0, 1.0, c.border);

    let active_color = if clamped < 0.5 {
        c.success
    } else if clamped < 0.8 {
        c.warning
    } else {
        c.danger
    };
    p.arc(center, radius, radius - 9.0, start, sweep, c.border);
    if clamped > 0.005 {
        p.arc(
            center,
            radius,
            radius - 9.0,
            start,
            sweep * clamped,
            active_color,
        );
    }

    for i in 0..=10 {
        let a = start + sweep * (i as f32 / 10.0);
        let major = i % 5 == 0;
        let p0 = polar(center, radius + 3.0, a);
        let p1 = polar(center, radius + if major { 8.0 } else { 5.0 }, a);
        p.line(
            p0,
            p1,
            if major { 1.6 } else { 1.0 },
            if major { c.text_muted } else { c.border },
        );
    }

    let target_angle = start + sweep * 0.8;
    p.dashed_line(
        center,
        polar(center, radius - 11.0, target_angle),
        1.2,
        4.0,
        c.text_muted,
    );

    let needle_angle = start + sweep * clamped;
    let tip = polar(center, radius - 10.0, needle_angle);
    let shaft_end = polar(center, radius - 19.0, needle_angle);
    p.line(center, shaft_end, 2.0, c.text);
    p.triangle(
        tip,
        polar(shaft_end, 3.8, needle_angle + FRAC_PI_2),
        polar(shaft_end, 3.8, needle_angle - FRAC_PI_2),
        c.text,
    );
    p.arc(center, 5.0, 0.0, 0.0, PI * 2.0, c.text);
}

/// Paints a compact directed node graph with grid lines, nodes, arrows, and feedback loop.
pub(crate) fn draw_node_graph(p: &mut CanvasPainter, w: f32, h: f32, theme: &EayTheme) {
    let c = &theme.colors;
    p.fill_rounded_rect([1.0, 1.0, w - 2.0, h - 2.0], 10.0, c.surface);
    p.stroke_rounded_rect([1.0, 1.0, w - 2.0, h - 2.0], 10.0, 1.0, c.border);

    let grid = c.border.with_alpha(0.4);
    let step = 22.0;
    let mut x = step;
    while x < w - 6.0 {
        p.line((x, 6.0), (x, h - 6.0), 1.0, grid);
        x += step;
    }
    let mut y = step;
    while y < h - 6.0 {
        p.line((6.0, y), (w - 6.0, y), 1.0, grid);
        y += step;
    }

    // Node bounding boxes: [x, y, w, h]
    let n_in = [14.0, h * 0.5 - 16.0, 48.0, 32.0];
    let n_mid = [w * 0.5 - 26.0, 18.0, 52.0, 32.0];
    let n_low = [w * 0.5 - 26.0, h - 50.0, 52.0, 32.0];
    let n_out = [w - 62.0, h * 0.5 - 16.0, 48.0, 32.0];

    let arrow = |p: &mut CanvasPainter, a: (f32, f32), b: (f32, f32), col: Rgba| {
        p.line(a, b, 1.6, col);
        let ang = (b.1 - a.1).atan2(b.0 - a.0);
        p.triangle(b, polar(b, 6.0, ang + 2.65), polar(b, 6.0, ang - 2.65), col);
    };

    arrow(
        p,
        (n_in[0] + n_in[2], n_in[1] + 12.0),
        (n_mid[0] - 2.0, n_mid[1] + 16.0),
        c.accent,
    );
    arrow(
        p,
        (n_in[0] + n_in[2], n_in[1] + 20.0),
        (n_low[0] - 2.0, n_low[1] + 16.0),
        c.accent,
    );
    arrow(
        p,
        (n_mid[0] + n_mid[2], n_mid[1] + 16.0),
        (n_out[0] - 2.0, n_out[1] + 12.0),
        c.success,
    );
    arrow(
        p,
        (n_low[0] + n_low[2], n_low[1] + 16.0),
        (n_out[0] - 2.0, n_out[1] + 20.0),
        c.warning,
    );
    p.dashed_line(
        (n_out[0] + 24.0, n_out[1] + n_out[3] + 2.0),
        (n_in[0] + 24.0, n_in[1] + n_in[3] + 2.0),
        1.2,
        4.0,
        c.text_muted,
    );

    for (rect, dot) in [
        (n_in, c.accent),
        (n_mid, c.success),
        (n_low, c.warning),
        (n_out, c.accent),
    ] {
        p.fill_rounded_rect(rect, 7.0, c.canvas);
        p.stroke_rounded_rect(rect, 7.0, 1.4, dot);
        p.arc(
            (rect[0] + 10.0, rect[1] + rect[3] * 0.5),
            3.5,
            0.0,
            0.0,
            PI * 2.0,
            dot,
        );
        p.fill_rounded_rect(
            [rect[0] + 18.0, rect[1] + 13.0, rect[2] - 25.0, 6.0],
            3.0,
            c.text_muted.with_alpha(0.55),
        );
    }
}

/// Builds a labeled tier tile wrapping a `Canvas` node for the hero preview.
fn tier_tile(
    arena: &mut UiArena,
    theme: &EayTheme,
    tier: &str,
    tone: BadgeTone,
    title: &str,
    caption: &str,
    canvas_node: NodeId,
) -> NodeId {
    let c = &theme.colors;
    ui!(arena, theme =>
        Column(
            items_center,
            gap: 8.0,
            p: 12.0,
            rounded: theme.radius.md,
            bg: c.elevated,
            border: (1.0, c.border),
            children: [
                Row(
                    items_center,
                    gap: 6.0,
                    children: [
                        Badge(tier, tone: tone),
                        Text(title, color: c.text, size: 12.0, weight: SemiBold),
                    ],
                ),
                canvas_node,
                Text(caption, color: c.text_muted, size: 10.5, family: Mono),
            ],
        )
    )
}

/// Builds the main live preview for `ComponentId::Canvas`.
pub(super) fn build_canvas_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    id: ComponentId,
) -> Option<NodeId> {
    if id != ComponentId::Canvas {
        return None;
    }
    let c = &theme.colors;

    let ring = ui!(arena, theme =>
        Canvas(112.0, 112.0, paint: |p| draw_ring(p, 112.0, 0.72, c.accent, theme))
    );
    let gauge = ui!(arena, theme =>
        Canvas(136.0, 136.0, paint: |p| draw_gauge(p, 136.0, 0.64, theme))
    );
    let graph = ui!(arena, theme =>
        Canvas(220.0, 136.0, paint: |p| draw_node_graph(p, 220.0, 136.0, theme))
    );

    let row = ui!(arena, theme =>
        Row(
            wrap,
            items_center,
            justify_center,
            gap: 14.0,
            children: [
                tier_tile(
                    arena,
                    theme,
                    "Simple",
                    BadgeTone::Success,
                    "Progress Ring",
                    "2 arc() calls",
                    ring,
                ),
                tier_tile(
                    arena,
                    theme,
                    "Intermediate",
                    BadgeTone::Warning,
                    "Custom Gauge",
                    "arc + line + dashed + tri",
                    gauge,
                ),
                tier_tile(
                    arena,
                    theme,
                    "Complex",
                    BadgeTone::Accent,
                    "Pipeline Graph",
                    "grid + nodes + arrows",
                    graph,
                ),
            ],
        )
    );

    Some(row)
}
