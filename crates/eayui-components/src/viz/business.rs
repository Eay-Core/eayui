//! Business charts: OHLC candlesticks, Gantt timeline, segmented gauge, and funnel.

use std::borrow::Cow;
use std::f32::consts::PI;

use eayui_core::{EayTheme, NodeId, UiArena, div, text, text_bold};

use super::{
    Align, Hit, Plot, Reveal, VizBase, band, extent, gutter, label, line, nice_scale, rect, y_axis,
};
use crate::chart::primitives::{gpu_arc, gpu_line, readable_on};
use crate::chart::types::format_tick;
use crate::format_chart_value;

/// Open / high / low / close candlesticks (green up, red down).
#[derive(Debug, Clone)]
pub struct CandlestickChart<'a> {
    base: VizBase,
    rows: Vec<(Cow<'a, str>, [f32; 4])>,
}

viz_common!(CandlestickChart<'a>);

impl<'a> CandlestickChart<'a> {
    /// Creates a candlestick chart from `(label, open, high, low, close)` rows.
    #[must_use]
    pub fn new<L: Into<Cow<'a, str>>>(
        rows: impl IntoIterator<Item = (L, f32, f32, f32, f32)>,
    ) -> Self {
        Self {
            base: VizBase::new(360.0, 200.0),
            rows: rows
                .into_iter()
                .map(|(l, o, h, lo, c)| (l.into(), [o, h, lo, c]))
                .collect(),
        }
    }

    /// Emits the chart into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let fx = self.base.begin(arena, Reveal::Wipe);
        let (v0, v1) = extent(self.rows.iter().flat_map(|r| [r.1[1], r.1[2]]));
        let (lo, hi, step) = nice_scale(v0, v1, 4);
        let plot = Plot::inset(&self.base, 34.0, 18.0);
        let mut out = Vec::new();
        let mut hits = Vec::with_capacity(self.rows.len());
        y_axis(arena, theme, &self.base, &plot, lo, hi, step, &mut out);
        let slot = plot.w() / self.rows.len().max(1) as f32;
        let bw = (slot * 0.6).max(1.5);
        for (i, (name, [o, h, l, cl])) in self.rows.iter().enumerate() {
            let x = plot.l + slot * (i as f32 + 0.5);
            let col = if cl >= o { c.success } else { c.danger };
            hits.push(
                Hit::rect(x - slot * 0.5, plot.t, slot, plot.h(), name.as_ref())
                    .num("Open", *o, c.text_muted)
                    .num("High", *h, c.text_muted)
                    .num("Low", *l, c.text_muted)
                    .num("Close", *cl, col),
            );
            out.push(line(
                arena,
                (x, plot.y(*h, lo, hi)),
                (x, plot.y(*l, lo, hi)),
                1.0,
                col,
            ));
            let (yo, yc) = (plot.y(*o, lo, hi), plot.y(*cl, lo, hi));
            out.push(rect(
                arena,
                x - bw * 0.5,
                yo.min(yc),
                bw,
                (yo - yc).abs().max(1.0),
                col,
                1.0,
            ));
        }
        if self.base.labels {
            let every = (self.rows.len() / 4).max(1);
            for (i, (name, _)) in self.rows.iter().enumerate().step_by(every) {
                let x = plot.l + slot * (i as f32 + 0.5);
                out.push(label(
                    arena,
                    x,
                    plot.b + 10.0,
                    name.as_ref(),
                    c.text_muted,
                    Align::Center,
                ));
            }
        }
        self.base.finish(arena, theme, fx, out, &hits)
    }
}

/// Task timeline with one horizontal bar per `(label, start, end)` row.
#[derive(Debug, Clone)]
pub struct GanttChart<'a> {
    base: VizBase,
    tasks: Vec<(Cow<'a, str>, f32, f32)>,
    today: Option<f32>,
}

viz_common!(GanttChart<'a>);

impl<'a> GanttChart<'a> {
    /// Creates a Gantt chart from `(label, start, end)` tasks on a numeric time axis.
    #[must_use]
    pub fn new<L: Into<Cow<'a, str>>>(tasks: impl IntoIterator<Item = (L, f32, f32)>) -> Self {
        Self {
            base: VizBase::new(360.0, 200.0),
            tasks: tasks
                .into_iter()
                .map(|(l, a, b)| (l.into(), a, b))
                .collect(),
            today: None,
        }
    }

    /// Draws a dashed "today" marker at time `t`.
    #[must_use]
    pub fn today(mut self, t: f32) -> Self {
        self.today = Some(t);
        self
    }

    /// Emits the chart into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let fx = self.base.begin(arena, Reveal::Wipe);
        let pal = self.base.palette(theme);
        let (t0, t1) = extent(self.tasks.iter().flat_map(|t| [t.1, t.2]));
        let (lo, hi, step) = nice_scale(t0, t1, 5);
        let left = gutter(&self.base, self.tasks.iter().map(|t| t.0.as_ref()));
        let mut plot = Plot::inset(&self.base, left, 18.0);
        plot.r -= 4.0;
        let mut out = Vec::new();
        let mut hits = Vec::with_capacity(self.tasks.len());
        for i in 0..=((hi - lo) / step).round() as usize {
            let v = lo + step * i as f32;
            let x = plot.x(v, lo, hi);
            out.push(line(
                arena,
                (x, plot.t),
                (x, plot.b),
                1.0,
                c.border.with_alpha(0.6),
            ));
            if self.base.labels {
                let txt = format_tick(v, step, "");
                out.push(label(
                    arena,
                    x,
                    plot.b + 10.0,
                    txt,
                    c.text_muted,
                    Align::Center,
                ));
            }
        }
        let row = plot.h() / self.tasks.len().max(1) as f32;
        for (i, (name, a, b)) in self.tasks.iter().enumerate() {
            let y = plot.t + row * i as f32 + row * 0.2;
            let (xa, xb) = (plot.x(*a, lo, hi), plot.x(*b, lo, hi));
            let h = row * 0.6;
            let col = pal[i % pal.len()];
            out.push(rect(arena, xa, y, (xb - xa).max(3.0), h, col, 3.0));
            hits.push(
                Hit::rect(xa, y, (xb - xa).max(3.0), h, name.as_ref())
                    .num("Start", *a, col)
                    .num("End", *b, col)
                    .num("Duration", b - a, c.text_muted),
            );
            if self.base.labels {
                let lbl = label(
                    arena,
                    plot.l - 8.0,
                    y + h * 0.5,
                    name.as_ref(),
                    c.text_muted,
                    Align::End,
                );
                out.push(lbl);
            }
        }
        if let Some(t) = self.today {
            let x = plot.x(t, lo, hi);
            out.push(gpu_line(arena, x, plot.t, x, plot.b, 1.2, 3.0, c.danger));
        }
        self.base.finish(arena, theme, fx, out, &hits)
    }
}

/// 240° segmented gauge with a centred value readout.
#[derive(Debug, Clone)]
pub struct GaugeChart<'a> {
    base: VizBase,
    value: f32,
    range: (f32, f32),
    caption: Option<Cow<'a, str>>,
    segments: usize,
}

viz_common!(GaugeChart<'a>);

impl<'a> GaugeChart<'a> {
    /// Creates a gauge showing `value` within `min..=max`.
    #[must_use]
    pub fn new(value: f32, min: f32, max: f32) -> Self {
        Self {
            base: VizBase::new(200.0, 160.0),
            value,
            range: (min, max),
            caption: None,
            segments: 28,
        }
    }

    /// Sets the caption under the value readout.
    #[must_use]
    pub fn caption(mut self, caption: impl Into<Cow<'a, str>>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    /// Sets the number of tick segments (default `28`; `1` draws a continuous arc).
    #[must_use]
    pub fn segments(mut self, segments: usize) -> Self {
        self.segments = segments.clamp(1, 80);
        self
    }

    /// Emits the chart into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let fx = self.base.begin(arena, Reveal::Custom);
        let primary = self.base.primary(theme);
        let (w, h) = (self.base.w, self.base.h);
        let r = (w * 0.5).min(h * 0.62) - 4.0;
        let (cx, cy) = (w * 0.5, r + 4.0);
        let full =
            ((self.value - self.range.0) / (self.range.1 - self.range.0).max(1e-6)).clamp(0.0, 1.0);
        let frac = full * fx.p;
        let shown = self.range.0 + (self.value - self.range.0) * fx.p;
        let start = PI * 5.0 / 6.0;
        let sweep = PI * 4.0 / 3.0;
        let n = self.segments;
        let seg = sweep / n as f32;
        let gap = if n > 1 { 1.6 } else { 0.0 };
        let mut out = Vec::with_capacity(n + 1);
        for i in 0..n {
            // One segment is the track; the arc on top of it shows the value.
            let lit = n > 1 && (i as f32 + 0.5) / n as f32 <= frac;
            let col = if lit { primary } else { c.border };
            out.push(gpu_arc(
                arena,
                cx,
                cy,
                r,
                0.8,
                start + seg * i as f32,
                seg,
                gap,
                n == 1,
                col,
                None,
            ));
        }
        if n == 1 && frac > 0.0 {
            out.push(gpu_arc(
                arena,
                cx,
                cy,
                r,
                0.8,
                start,
                sweep * frac,
                0.0,
                true,
                primary,
                None,
            ));
        }
        let mut readout = vec![text_bold(
            arena,
            format_chart_value(shown, ""),
            c.text,
            r * 0.34,
        )];
        if let Some(cap) = &self.caption {
            readout.push(text(arena, cap.as_ref(), c.text_muted, 11.0));
        }
        out.push(
            div()
                .absolute()
                .inset(Some(cy - r * 0.32), None, None, Some(cx - r))
                .w(r * 2.0)
                .col()
                .items_center()
                .gap(2.0)
                .children(readout)
                .build(arena),
        );
        let title = self.caption.as_deref().unwrap_or("Value");
        let hit = Hit::wedge((cx, cy), (r * 0.8, r), start, sweep, title)
            .num("Value", self.value, primary)
            .row("Of range", format!("{:.0}%", full * 100.0), c.text_muted)
            .num("Min", self.range.0, c.text_muted)
            .num("Max", self.range.1, c.text_muted);
        self.base.finish(arena, theme, fx, out, &[hit])
    }
}

/// Horizontal conversion funnel with tapered connectors between stages.
#[derive(Debug, Clone)]
pub struct FunnelChart<'a> {
    base: VizBase,
    stages: Vec<(Cow<'a, str>, f32)>,
}

viz_common!(FunnelChart<'a>);

impl<'a> FunnelChart<'a> {
    /// Creates a funnel from `(label, value)` stages, widest first.
    #[must_use]
    pub fn new<L: Into<Cow<'a, str>>>(stages: impl IntoIterator<Item = (L, f32)>) -> Self {
        Self {
            base: VizBase::new(360.0, 200.0),
            stages: stages.into_iter().map(|(l, v)| (l.into(), v)).collect(),
        }
    }

    /// Emits the chart into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let fx = self.base.begin(arena, Reveal::Custom);
        let primary = self.base.primary(theme);
        let pad = if self.base.labels { 18.0 } else { 4.0 };
        let (top, bot) = (pad, self.base.h - pad);
        let mid = (top + bot) * 0.5;
        let peak = self.stages.iter().map(|s| s.1).fold(1e-6, f32::max);
        let first = self.stages.first().map_or(1.0, |s| s.1.max(1e-6));
        let slot = self.base.w / self.stages.len().max(1) as f32;
        let bw = slot * 0.46;
        let half = |v: f32| (v / peak).max(0.02) * (bot - top) * 0.5 * fx.p;
        let mut out = Vec::new();
        let mut hits = Vec::with_capacity(self.stages.len());
        for (i, (name, v)) in self.stages.iter().enumerate() {
            let x = slot * i as f32 + (slot - bw) * 0.5;
            let hh = half(*v);
            let col = primary.with_alpha(1.0 - 0.55 * i as f32 / self.stages.len().max(1) as f32);
            out.push(rect(arena, x, mid - hh, bw, hh * 2.0, col, 3.0));
            let prev = if i == 0 { *v } else { self.stages[i - 1].1 };
            hits.push(
                Hit::rect(x, top, bw, bot - top, name.as_ref())
                    .num("Count", *v, primary)
                    .row(
                        "Of first",
                        format!("{:.1}%", v / first * 100.0),
                        c.text_muted,
                    )
                    .row(
                        "From previous",
                        format!("{:.1}%", v / prev.max(1e-6) * 100.0),
                        c.text_muted,
                    ),
            );
            if let Some((_, nv)) = self.stages.get(i + 1) {
                let (x0, x1, nh) = (x + bw, x + slot, half(*nv));
                band(
                    arena,
                    &[(x0, mid - hh), (x1, mid - nh)],
                    &[(x0, mid + hh), (x1, mid + nh)],
                    col.with_alpha(0.28),
                    &mut out,
                );
            }
            if self.base.labels {
                let cx = x + bw * 0.5;
                let pct = format!("{:.0}%", v / first * 100.0);
                out.push(label(
                    arena,
                    cx,
                    8.0,
                    format_chart_value(*v, ""),
                    c.text,
                    Align::Center,
                ));
                if hh * 2.0 >= 16.0 {
                    let on_bar = readable_on(theme, col);
                    out.push(label(arena, cx, mid, pct, on_bar, Align::Center));
                }
                out.push(label(
                    arena,
                    cx,
                    self.base.h - 8.0,
                    name.as_ref(),
                    c.text_muted,
                    Align::Center,
                ));
            }
        }
        self.base.finish(arena, theme, fx, out, &hits)
    }
}
