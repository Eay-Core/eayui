//! Shared entrance animation and hover tooltips for every `viz` chart.
//!
//! Charts call [`VizBase::begin`] before drawing (to read the entrance progress),
//! collect a [`Hit`] per hoverable mark, and finish with [`VizBase::finish`], which
//! applies the reveal and overlays the spring-animated tooltip.

use std::f32::consts::TAU;

use eayui_core::{Easing, EayTheme, NodeId, Rgba, UiArena, div};

use super::VizBase;
use crate::{ChartTooltip, ChartTooltipEntry, format_chart_value};

/// How a chart's marks appear on first render.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reveal {
    /// Left-to-right clip wipe (cartesian charts).
    Wipe,
    /// Fade in while rising a few pixels (radial / grid charts).
    Rise,
    /// The chart animates its own geometry with [`Fx::p`].
    Custom,
}

/// Per-build animation and hover context from [`VizBase::begin`].
#[derive(Debug, Clone, Copy)]
pub(crate) struct Fx {
    /// Eased entrance progress `0..=1` (`1` when animation is off).
    pub(crate) p: f32,
    pub(crate) key: u64,
    reveal: Reveal,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Shape {
    Rect {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
    },
    Circle {
        cx: f32,
        cy: f32,
        r: f32,
    },
    Wedge {
        cx: f32,
        cy: f32,
        r0: f32,
        r1: f32,
        a0: f32,
        sweep: f32,
    },
}

/// A hoverable region with the tooltip content it shows.
#[derive(Debug, Clone)]
pub(crate) struct Hit {
    pub(crate) shape: Shape,
    title: String,
    rows: Vec<(String, String, Rgba)>,
}

impl Hit {
    pub(crate) fn rect(x: f32, y: f32, w: f32, h: f32, title: impl Into<String>) -> Self {
        let (x, w) = if w < 0.0 { (x + w, -w) } else { (x, w) };
        let (y, h) = if h < 0.0 { (y + h, -h) } else { (y, h) };
        Self::new(Shape::Rect { x, y, w, h }, title)
    }

    pub(crate) fn circle(cx: f32, cy: f32, r: f32, title: impl Into<String>) -> Self {
        Self::new(Shape::Circle { cx, cy, r }, title)
    }

    /// Ring segment; angles follow `gpu_arc` (radians, clockwise, `-π/2` = 12 o'clock).
    pub(crate) fn wedge(
        center: (f32, f32),
        radii: (f32, f32),
        a0: f32,
        sweep: f32,
        title: impl Into<String>,
    ) -> Self {
        let shape = Shape::Wedge {
            cx: center.0,
            cy: center.1,
            r0: radii.0,
            r1: radii.1,
            a0,
            sweep,
        };
        Self::new(shape, title)
    }

    fn new(shape: Shape, title: impl Into<String>) -> Self {
        Self {
            shape,
            title: title.into(),
            rows: Vec::new(),
        }
    }

    pub(crate) fn row(
        mut self,
        label: impl Into<String>,
        value: impl Into<String>,
        color: Rgba,
    ) -> Self {
        self.rows.push((label.into(), value.into(), color));
        self
    }

    pub(crate) fn num(self, label: impl Into<String>, value: f32, color: Rgba) -> Self {
        self.row(label, format_chart_value(value, ""), color)
    }

    /// Smaller is a better match; `None` when `(x, y)` is outside the region.
    fn score(&self, x: f32, y: f32) -> Option<f32> {
        match self.shape {
            Shape::Rect { x: rx, y: ry, w, h } => {
                (x >= rx && x <= rx + w && y >= ry && y <= ry + h).then_some(w * h)
            }
            Shape::Circle { cx, cy, r } => {
                let d2 = (x - cx).powi(2) + (y - cy).powi(2);
                (d2 <= (r + 3.0).powi(2)).then_some(d2)
            }
            Shape::Wedge {
                cx,
                cy,
                r0,
                r1,
                a0,
                sweep,
            } => {
                let (dx, dy) = (x - cx, y - cy);
                let d = (dx * dx + dy * dy).sqrt();
                let a = (dy.atan2(dx) - a0).rem_euclid(TAU);
                (d >= r0 && d <= r1 && a <= sweep).then_some((r1 - r0) * sweep * (r0 + r1) * 0.5)
            }
        }
    }

    fn anchor(&self) -> (f32, f32) {
        match self.shape {
            Shape::Rect { x, y, w, h } => (x + w * 0.5, y + h * 0.5),
            Shape::Circle { cx, cy, .. } => (cx, cy),
            Shape::Wedge {
                cx,
                cy,
                r0,
                r1,
                a0,
                sweep,
            } => {
                let (a, r) = (a0 + sweep * 0.5, (r0 + r1) * 0.5);
                (cx + r * a.cos(), cy + r * a.sin())
            }
        }
    }
}

/// Index of the best-matching hit; later (top-most) hits win ties.
pub(crate) fn pick(hits: &[Hit], x: f32, y: f32) -> Option<usize> {
    hits.iter()
        .enumerate()
        .rev()
        .filter_map(|(i, h)| h.score(x, y).map(|s| (i, s)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}

impl VizBase {
    /// Resolves the state key and entrance progress; call once at the top of `build`.
    pub(crate) fn begin(&self, arena: &mut UiArena, reveal: Reveal) -> Fx {
        let key = match self.id {
            Some(id) => 0x5649_5A00_0000_0000 ^ id,
            None => 0x5649_5B00_0000_0000 ^ arena.next_auto_key(),
        };
        let p = if self.animate {
            Easing::EaseOut.apply(arena.stagger_progress(key, 0.0, 0.75))
        } else {
            1.0
        };
        Fx { p, key, reveal }
    }

    /// Wraps the drawn marks in the fixed-size canvas with reveal and hover overlay.
    pub(crate) fn finish(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        fx: Fx,
        children: Vec<NodeId>,
        hits: &[Hit],
    ) -> NodeId {
        let (w, h) = (self.w, self.h);
        let p = fx.p.clamp(0.0, 1.0);
        let body = div()
            .absolute()
            .inset(Some(0.0), None, None, Some(0.0))
            .h(h);
        let body = match fx.reveal {
            Reveal::Wipe if p < 1.0 => body.w(w * p).clip(),
            Reveal::Rise if p < 1.0 => body.w(w).opacity(p).translate(0.0, (1.0 - p) * 10.0),
            _ => body.w(w),
        }
        .children(children)
        .build(arena);
        let mut layers = vec![body];
        if self.tooltip.unwrap_or(arena.chart_tooltips_enabled) && !hits.is_empty() {
            hover_layers(arena, theme, fx.key, (w, h), hits, &mut layers);
        }
        div()
            .w(w)
            .h(h)
            .shrink_0()
            .track_bounds(fx.key)
            .children(layers)
            .build(arena)
    }
}

fn hover_layers(
    arena: &mut UiArena,
    theme: &EayTheme,
    key: u64,
    (w, h): (f32, f32),
    hits: &[Hit],
    out: &mut Vec<NodeId>,
) {
    let live = arena.pointer_in(key).and_then(|(x, y, _)| pick(hits, x, y));
    if let Some(i) = live {
        arena.set_last_hover_index(key, i);
    }
    let target = if live.is_some() { 1.0 } else { 0.0 };
    let vis = arena.animate_spring(key ^ 0x11, target).clamp(0.0, 1.0);
    let (xk, yk) = (key ^ 0x22, key ^ 0x33);
    if live.is_none() && vis <= 0.015 {
        arena.spring_values.remove(&xk);
        arena.spring_values.remove(&yk);
        return;
    }
    let Some(hit) = live
        .or_else(|| arena.last_hover_index(key))
        .and_then(|i| hits.get(i))
    else {
        return;
    };
    let c = &theme.colors;
    match hit.shape {
        Shape::Rect { x, y, w: rw, h: rh } => out.push(
            div()
                .absolute()
                .inset(Some(y - 1.0), None, None, Some(x - 1.0))
                .w(rw + 2.0)
                .h(rh + 2.0)
                .rounded(4.0)
                .bg(c.text.with_alpha(0.07 * vis))
                .border(1.0, c.text.with_alpha(0.28 * vis))
                .z_index(10)
                .build(arena),
        ),
        Shape::Circle { cx, cy, r } => {
            let rr = r + 3.5;
            out.push(
                div()
                    .absolute()
                    .inset(Some(cy - rr), None, None, Some(cx - rr))
                    .w(rr * 2.0)
                    .h(rr * 2.0)
                    .rounded(rr)
                    .border(1.5, c.text.with_alpha(0.75 * vis))
                    .z_index(10)
                    .build(arena),
            );
        }
        Shape::Wedge { .. } => {}
    }

    let longest = hit
        .rows
        .iter()
        .map(|(l, v, _)| l.len() + v.len() + 3)
        .chain([hit.title.len()])
        .max()
        .unwrap_or(8);
    let tip_w = (longest as f32 * 6.6 + 44.0).clamp(128.0, 240.0);
    let tip_h = 34.0 + hit.rows.len() as f32 * 19.0;
    let entries = hit
        .rows
        .iter()
        .map(|(l, v, col)| ChartTooltipEntry::new(l.as_str(), v.as_str(), *col));
    let tip = ChartTooltip::new(entries)
        .heading(hit.title.as_str())
        .width(tip_w)
        .build(arena, theme);
    let (ax, ay) = hit.anchor();
    let tx = if ax + 12.0 + tip_w <= w - 4.0 {
        ax + 12.0
    } else if ax - tip_w - 12.0 >= 4.0 {
        ax - tip_w - 12.0
    } else {
        (ax + 12.0).clamp(4.0, (w - tip_w - 4.0).max(4.0))
    };
    let ty = (ay - tip_h * 0.5).clamp(4.0, (h - tip_h - 4.0).max(4.0));
    let gx = arena.animate_spring(xk, tx);
    let gy = arena.animate_spring(yk, ty);
    out.push(
        div()
            .absolute()
            .inset(Some(gy), None, None, Some(gx))
            .opacity(vis)
            .translate(0.0, (1.0 - vis) * 8.0)
            .z_index(120)
            .child(tip)
            .build(arena),
    );
}
