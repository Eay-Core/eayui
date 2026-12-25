//! Cartesian charts: scatter, composed bar + line, histogram, ECDF, and waterfall.

use std::borrow::Cow;

use eayui_core::{EayTheme, NodeId, UiArena};

use super::stats::{histogram, sorted};
use super::{
    Align, Hit, Plot, Reveal, VizBase, dot, extent, label, line, nice_scale, polyline, rect,
    x_labels, y_axis,
};
use crate::chart::primitives::{gpu_line, sample_curve_points};
use crate::chart::types::format_tick;
use crate::{ChartCurve, format_chart_value};

/// Numeric x/y scatter plot with one or more colour-coded point series.
#[derive(Debug, Clone)]
pub struct ScatterChart {
    base: VizBase,
    series: Vec<Vec<(f32, f32)>>,
    radius: f32,
    connect: bool,
}

viz_common!(ScatterChart);

impl ScatterChart {
    /// Creates a scatter plot from `(x, y)` points.
    #[must_use]
    pub fn new(points: impl IntoIterator<Item = (f32, f32)>) -> Self {
        Self {
            base: VizBase::new(360.0, 200.0),
            series: vec![points.into_iter().collect()],
            radius: 3.5,
            connect: false,
        }
    }

    /// Adds another point series drawn in the next palette colour.
    #[must_use]
    pub fn series(mut self, points: impl IntoIterator<Item = (f32, f32)>) -> Self {
        self.series.push(points.into_iter().collect());
        self
    }

    /// Sets the dot radius in logical pixels (default `3.5`).
    #[must_use]
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius.max(1.0);
        self
    }

    /// Connects consecutive points of each series with a thin path.
    #[must_use]
    pub fn connect(mut self, connect: bool) -> Self {
        self.connect = connect;
        self
    }

    /// Emits the chart into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let fx = self.base.begin(arena, Reveal::Rise);
        let pal = self.base.palette(theme);
        let all = || self.series.iter().flatten();
        let (x0, x1) = extent(all().map(|p| p.0));
        let (y0, y1) = extent(all().map(|p| p.1));
        let (xl, xh, xs) = nice_scale(x0, x1, 5);
        let (yl, yh, ys) = nice_scale(y0, y1, 4);
        let plot = Plot::inset(&self.base, 30.0, 18.0);
        let mut out = Vec::new();
        let mut hits = Vec::new();
        y_axis(arena, theme, &self.base, &plot, yl, yh, ys, &mut out);
        let ticks: Vec<(f32, String)> = (0..=((xh - xl) / xs).round() as usize)
            .map(|i| {
                let v = xl + xs * i as f32;
                (plot.x(v, xl, xh), format_tick(v, xs, ""))
            })
            .collect();
        x_labels(
            arena,
            theme,
            &self.base,
            &plot,
            ticks.iter().map(|(x, s)| (*x, s.as_str())),
            &mut out,
        );
        for (si, pts) in self.series.iter().enumerate() {
            let col = if self.series.len() == 1 {
                self.base.primary(theme)
            } else {
                pal[si % pal.len()]
            };
            let px: Vec<(f32, f32)> = pts
                .iter()
                .map(|p| (plot.x(p.0, xl, xh), plot.y(p.1, yl, yh)))
                .collect();
            if self.connect {
                polyline(arena, &px, 1.2, col.with_alpha(0.5), &mut out);
            }
            let title = if self.series.len() == 1 {
                "Point".to_string()
            } else {
                format!("Series {}", si + 1)
            };
            for (p, raw) in px.iter().zip(pts) {
                out.push(dot(arena, p.0, p.1, self.radius, col.with_alpha(0.85)));
                hits.push(
                    Hit::circle(p.0, p.1, self.radius, title.as_str())
                        .num("x", raw.0, col)
                        .num("y", raw.1, col),
                );
            }
        }
        self.base.finish(arena, theme, fx, out, &hits)
    }
}

/// Category chart combining bars (first value) with a smooth line (second value).
#[derive(Debug, Clone)]
pub struct ComposedChart<'a> {
    base: VizBase,
    items: Vec<(Cow<'a, str>, f32, f32)>,
}

viz_common!(ComposedChart<'a>);

impl<'a> ComposedChart<'a> {
    /// Creates a composed chart from `(label, bar_value, line_value)` rows.
    #[must_use]
    pub fn new<L: Into<Cow<'a, str>>>(items: impl IntoIterator<Item = (L, f32, f32)>) -> Self {
        Self {
            base: VizBase::new(360.0, 200.0),
            items: items
                .into_iter()
                .map(|(l, b, v)| (l.into(), b, v))
                .collect(),
        }
    }

    /// Emits the chart into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let fx = self.base.begin(arena, Reveal::Wipe);
        let pal = self.base.palette(theme);
        let (_, peak) = extent(self.items.iter().flat_map(|i| [i.1, i.2]));
        let (lo, hi, step) = nice_scale(0.0, peak, 4);
        let plot = Plot::inset(&self.base, 30.0, 18.0);
        let mut out = Vec::new();
        y_axis(arena, theme, &self.base, &plot, lo, hi, step, &mut out);
        let n = self.items.len().max(1) as f32;
        let slot = plot.w() / n;
        let cx = |i: usize| plot.l + slot * (i as f32 + 0.5);
        let bar_col = self.base.primary(theme).with_alpha(0.55);
        for (i, (_, b, _)) in self.items.iter().enumerate() {
            let top = plot.y(*b, lo, hi);
            let bw = slot * 0.62;
            out.push(rect(
                arena,
                cx(i) - bw * 0.5,
                top,
                bw,
                plot.b - top,
                bar_col,
                3.0,
            ));
        }
        let pts: Vec<(f32, f32)> = self
            .items
            .iter()
            .enumerate()
            .map(|(i, it)| (cx(i), plot.y(it.2, lo, hi)))
            .collect();
        let curve = sample_curve_points(&pts, ChartCurve::Smooth, plot.t, plot.b);
        let line_col = pal[1 % pal.len()];
        polyline(arena, &curve, 2.0, line_col, &mut out);
        for p in &pts {
            out.push(dot(arena, p.0, p.1, 2.8, line_col));
        }
        x_labels(
            arena,
            theme,
            &self.base,
            &plot,
            self.items
                .iter()
                .enumerate()
                .map(|(i, it)| (cx(i), it.0.as_ref())),
            &mut out,
        );
        let hits: Vec<Hit> = self
            .items
            .iter()
            .enumerate()
            .map(|(i, (name, b, v))| {
                Hit::rect(cx(i) - slot * 0.5, plot.t, slot, plot.h(), name.as_ref())
                    .num("Bar", *b, bar_col.with_alpha(1.0))
                    .num("Line", *v, line_col)
            })
            .collect();
        self.base.finish(arena, theme, fx, out, &hits)
    }
}

/// Frequency histogram that bins raw samples into equal-width buckets.
#[derive(Debug, Clone)]
pub struct HistogramChart {
    base: VizBase,
    samples: Vec<f32>,
    bins: usize,
}

viz_common!(HistogramChart);

impl HistogramChart {
    /// Creates a histogram from raw `samples`.
    #[must_use]
    pub fn new(samples: impl IntoIterator<Item = f32>) -> Self {
        Self {
            base: VizBase::new(360.0, 200.0),
            samples: samples.into_iter().collect(),
            bins: 14,
        }
    }

    /// Sets the number of buckets (default `14`).
    #[must_use]
    pub fn bins(mut self, bins: usize) -> Self {
        self.bins = bins.clamp(1, 120);
        self
    }

    /// Emits the chart into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let fx = self.base.begin(arena, Reveal::Wipe);
        let (s0, s1) = extent(self.samples.iter().copied());
        let counts = histogram(&self.samples, s0, s1, self.bins);
        let peak = counts.iter().copied().max().unwrap_or(1) as f32;
        let (lo, hi, step) = nice_scale(0.0, peak, 4);
        let plot = Plot::inset(&self.base, 28.0, 18.0);
        let mut out = Vec::new();
        let mut hits = Vec::with_capacity(counts.len());
        y_axis(arena, theme, &self.base, &plot, lo, hi, step, &mut out);
        let bw = plot.w() / self.bins as f32;
        let col = self.base.primary(theme);
        let edge = |i: usize| s0 + (s1 - s0) * i as f32 / self.bins as f32;
        for (i, n) in counts.iter().enumerate() {
            let top = plot.y(*n as f32, lo, hi);
            let x = plot.l + bw * i as f32;
            out.push(rect(arena, x + 0.5, top, bw - 1.0, plot.b - top, col, 1.5));
            let range = format!(
                "{} – {}",
                format_chart_value(edge(i), ""),
                format_chart_value(edge(i + 1), "")
            );
            hits.push(Hit::rect(x, plot.t, bw, plot.h(), range).num("Count", *n as f32, col));
        }
        if self.base.labels {
            for i in (0..=self.bins).step_by((self.bins / 4).max(1)) {
                let v = s0 + (s1 - s0) * i as f32 / self.bins as f32;
                let x = plot.l + bw * i as f32;
                let txt = format_chart_value(v, "");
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
        self.base.finish(arena, theme, fx, out, &hits)
    }
}

/// Empirical cumulative distribution (step curve) for one or more sample sets.
#[derive(Debug, Clone)]
pub struct EcdfChart {
    base: VizBase,
    series: Vec<Vec<f32>>,
}

viz_common!(EcdfChart);

impl EcdfChart {
    /// Creates an ECDF from raw `samples`.
    #[must_use]
    pub fn new(samples: impl IntoIterator<Item = f32>) -> Self {
        Self {
            base: VizBase::new(360.0, 200.0),
            series: vec![samples.into_iter().collect()],
        }
    }

    /// Adds another sample set drawn in the next palette colour.
    #[must_use]
    pub fn series(mut self, samples: impl IntoIterator<Item = f32>) -> Self {
        self.series.push(samples.into_iter().collect());
        self
    }

    /// Emits the chart into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let fx = self.base.begin(arena, Reveal::Wipe);
        let pal = self.base.palette(theme);
        let (x0, x1) = extent(self.series.iter().flatten().copied());
        let (xl, xh, xs) = nice_scale(x0, x1, 5);
        let plot = Plot::inset(&self.base, 32.0, 18.0);
        let mut out = Vec::new();
        let color_of = |si: usize| {
            if self.series.len() == 1 {
                self.base.primary(theme)
            } else {
                pal[si % pal.len()]
            }
        };
        let sorted_series: Vec<Vec<f32>> = self.series.iter().map(|s| sorted(s)).collect();
        for i in 0..=4 {
            let f = i as f32 / 4.0;
            let y = plot.y(f, 0.0, 1.0);
            out.push(line(
                arena,
                (plot.l, y),
                (plot.r, y),
                1.0,
                c.border.with_alpha(0.7),
            ));
            if self.base.labels {
                let txt = format!("{:.0}%", f * 100.0);
                out.push(label(arena, plot.l - 6.0, y, txt, c.text_muted, Align::End));
            }
        }
        if self.base.labels {
            for i in 0..=((xh - xl) / xs).round() as usize {
                let v = xl + xs * i as f32;
                let txt = format_tick(v, xs, "");
                let x = plot.x(v, xl, xh);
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
        for (si, s) in sorted_series.iter().enumerate() {
            let n = s.len().max(1) as f32;
            let mut pts = vec![(plot.l, plot.b)];
            for (i, v) in s.iter().enumerate() {
                let x = plot.x(*v, xl, xh);
                pts.push((x, plot.y(i as f32 / n, 0.0, 1.0)));
                pts.push((x, plot.y((i + 1) as f32 / n, 0.0, 1.0)));
            }
            pts.push((plot.r, plot.t));
            polyline(arena, &pts, 1.8, color_of(si), &mut out);
        }
        const COLS: usize = 24;
        let cw = plot.w() / COLS as f32;
        let hits: Vec<Hit> = (0..COLS)
            .map(|k| {
                let v = xl + (xh - xl) * (k as f32 + 0.5) / COLS as f32;
                let title = format!("<= {}", format_chart_value(v, ""));
                let hit = Hit::rect(plot.l + cw * k as f32, plot.t, cw, plot.h(), title);
                sorted_series.iter().enumerate().fold(hit, |hit, (si, s)| {
                    let f = s.partition_point(|x| *x <= v) as f32 / s.len().max(1) as f32;
                    hit.row(
                        format!("Series {}", si + 1),
                        format!("{:.0}%", f * 100.0),
                        color_of(si),
                    )
                })
            })
            .collect();
        self.base.finish(arena, theme, fx, out, &hits)
    }
}

/// Running-total waterfall with increase / decrease steps and an optional total bar.
#[derive(Debug, Clone)]
pub struct WaterfallChart<'a> {
    base: VizBase,
    steps: Vec<(Cow<'a, str>, f32)>,
    total: Option<Cow<'a, str>>,
}

viz_common!(WaterfallChart<'a>);

impl<'a> WaterfallChart<'a> {
    /// Creates a waterfall from `(label, delta)` steps (the first step is the start value).
    #[must_use]
    pub fn new<L: Into<Cow<'a, str>>>(steps: impl IntoIterator<Item = (L, f32)>) -> Self {
        Self {
            base: VizBase::new(360.0, 200.0),
            steps: steps.into_iter().map(|(l, v)| (l.into(), v)).collect(),
            total: None,
        }
    }

    /// Appends a final bar showing the running total under `label`.
    #[must_use]
    pub fn total(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.total = Some(label.into());
        self
    }

    /// Emits the chart into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let fx = self.base.begin(arena, Reveal::Wipe);
        let mut spans = Vec::with_capacity(self.steps.len() + 1);
        let mut run = 0.0f32;
        for (_, d) in &self.steps {
            spans.push((run, run + d));
            run += d;
        }
        if self.total.is_some() {
            spans.push((0.0, run));
        }
        let (lo, hi) = extent(spans.iter().flat_map(|s| [s.0, s.1]).chain([0.0]));
        let (lo, hi, step) = nice_scale(lo, hi, 4);
        let plot = Plot::inset(&self.base, 30.0, 18.0);
        let mut out = Vec::new();
        y_axis(arena, theme, &self.base, &plot, lo, hi, step, &mut out);
        let slot = plot.w() / spans.len().max(1) as f32;
        let bw = slot * 0.64;
        let total_idx = self.total.as_ref().map(|_| spans.len() - 1);
        let names: Vec<&str> = self
            .steps
            .iter()
            .map(|s| s.0.as_ref())
            .chain(self.total.as_deref())
            .collect();
        let mut hits = Vec::with_capacity(spans.len());
        for (i, (a, b)) in spans.iter().enumerate() {
            let x = plot.l + slot * i as f32 + (slot - bw) * 0.5;
            let (ya, yb) = (plot.y(*a, lo, hi), plot.y(*b, lo, hi));
            let col = if Some(i) == total_idx || i == 0 {
                self.base.primary(theme)
            } else if b >= a {
                c.success
            } else {
                c.danger
            };
            out.push(rect(arena, x, ya.min(yb), bw, (ya - yb).abs(), col, 2.0));
            let name = names.get(i).copied().unwrap_or("");
            let hit = Hit::rect(x - (slot - bw) * 0.5, plot.t, slot, plot.h(), name);
            hits.push(if Some(i) == total_idx {
                hit.num("Total", *b, col)
            } else {
                hit.num("Change", b - a, col)
                    .num("Running", *b, c.text_muted)
            });
            if i + 1 < spans.len() && Some(i + 1) != total_idx {
                out.push(gpu_line(
                    arena,
                    x + bw,
                    yb,
                    x + slot,
                    yb,
                    1.0,
                    3.0,
                    c.border_strong,
                ));
            }
        }
        x_labels(
            arena,
            theme,
            &self.base,
            &plot,
            names
                .iter()
                .enumerate()
                .map(|(i, s)| (plot.l + slot * (i as f32 + 0.5), *s)),
            &mut out,
        );
        self.base.finish(arena, theme, fx, out, &hits)
    }
}
