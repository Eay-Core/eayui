//! Distribution charts: box plot, violin, ridgeline, and beeswarm.

use std::borrow::Cow;

use eayui_core::{EayTheme, NodeId, Rgba, UiArena};

use super::layout::beeswarm;
use super::stats::{Summary, bandwidth, kde, linspace, sorted, summarize};
use super::{
    Align, Hit, Plot, Reveal, VizBase, band, dot, extent, gutter, label, line, nice_scale,
    polyline, rect, x_labels, y_axis,
};
use crate::chart::primitives::gpu_area_trap;
use crate::chart::types::format_tick;

type Groups<'a> = Vec<(Cow<'a, str>, Vec<f32>)>;

fn groups<'a, L: Into<Cow<'a, str>>>(items: impl IntoIterator<Item = (L, Vec<f32>)>) -> Groups<'a> {
    items.into_iter().map(|(l, v)| (l.into(), v)).collect()
}

fn summary_hit(hit: Hit, s: &Summary, n: usize, col: Rgba, muted: Rgba) -> Hit {
    hit.num("Median", s.median, col)
        .num("Q1", s.q1, muted)
        .num("Q3", s.q3, muted)
        .num("Range", s.hi - s.lo, muted)
        .num("Samples", n as f32, muted)
}

fn x_ticks(
    arena: &mut UiArena,
    theme: &EayTheme,
    base: &VizBase,
    plot: &Plot,
    (lo, hi, step): (f32, f32, f32),
    out: &mut Vec<NodeId>,
) {
    let c = &theme.colors;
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
        if base.labels {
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
}

macro_rules! group_chart {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone)]
        pub struct $name<'a> {
            base: VizBase,
            groups: Groups<'a>,
        }

        viz_common!($name<'a>);

        impl<'a> $name<'a> {
            /// Creates the chart from `(label, samples)` groups.
            #[must_use]
            pub fn new<L: Into<Cow<'a, str>>>(
                items: impl IntoIterator<Item = (L, Vec<f32>)>,
            ) -> Self {
                Self {
                    base: VizBase::new(360.0, 200.0),
                    groups: groups(items),
                }
            }
        }
    };
}

group_chart!(
    /// Tukey box plot (quartile box, median, 1.5 × IQR whiskers, outliers) per group.
    BoxPlot
);
group_chart!(
    /// Mirrored kernel-density violins with median and interquartile markers per group.
    ViolinPlot
);
group_chart!(
    /// Overlapping kernel-density ridges, one row per group on a shared x-axis.
    RidgelinePlot
);
group_chart!(
    /// Collision-packed dots per category row on a shared numeric x-axis.
    BeeswarmChart
);

impl BoxPlot<'_> {
    /// Emits the chart into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let fx = self.base.begin(arena, Reveal::Rise);
        let (v0, v1) = extent(self.groups.iter().flat_map(|g| g.1.iter().copied()));
        let (lo, hi, step) = nice_scale(v0, v1, 4);
        let plot = Plot::inset(&self.base, 32.0, 18.0);
        let mut out = Vec::new();
        y_axis(arena, theme, &self.base, &plot, lo, hi, step, &mut out);
        let slot = plot.w() / self.groups.len().max(1) as f32;
        let col = self.base.primary(theme);
        let bw = (slot * 0.42).min(64.0);
        let mut hits = Vec::with_capacity(self.groups.len());
        for (i, (name, samples)) in self.groups.iter().enumerate() {
            let s = summarize(samples);
            let x = plot.l + slot * (i as f32 + 0.5);
            let hit = Hit::rect(x - slot * 0.5, plot.t, slot, plot.h(), name.as_ref());
            hits.push(summary_hit(hit, &s, samples.len(), col, c.text_muted).num(
                "Outliers",
                s.outliers.len() as f32,
                c.text_muted,
            ));
            let y = |v: f32| plot.y(v, lo, hi);
            out.push(line(arena, (x, y(s.lo)), (x, y(s.q1)), 1.2, c.text_muted));
            out.push(line(arena, (x, y(s.q3)), (x, y(s.hi)), 1.2, c.text_muted));
            for v in [s.lo, s.hi] {
                out.push(line(
                    arena,
                    (x - bw * 0.25, y(v)),
                    (x + bw * 0.25, y(v)),
                    1.2,
                    c.text_muted,
                ));
            }
            let top = y(s.q3);
            out.push(rect(
                arena,
                x - bw * 0.5,
                top,
                bw,
                y(s.q1) - top,
                col.with_alpha(0.35),
                3.0,
            ));
            out.push(line(
                arena,
                (x - bw * 0.5, y(s.median)),
                (x + bw * 0.5, y(s.median)),
                2.0,
                col,
            ));
            for o in s.outliers {
                out.push(dot(arena, x, y(o), 2.2, c.text_muted));
            }
        }
        x_labels(
            arena,
            theme,
            &self.base,
            &plot,
            self.groups
                .iter()
                .enumerate()
                .map(|(i, g)| (plot.l + slot * (i as f32 + 0.5), g.0.as_ref())),
            &mut out,
        );
        self.base.finish(arena, theme, fx, out, &hits)
    }
}

impl ViolinPlot<'_> {
    /// Emits the chart into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let fx = self.base.begin(arena, Reveal::Rise);
        let (v0, v1) = extent(self.groups.iter().flat_map(|g| g.1.iter().copied()));
        let (lo, hi, step) = nice_scale(v0, v1, 4);
        let plot = Plot::inset(&self.base, 32.0, 18.0);
        let mut out = Vec::new();
        y_axis(arena, theme, &self.base, &plot, lo, hi, step, &mut out);
        // Each violin ends just past its own samples, not at those of the widest group.
        let shapes: Vec<(Vec<f32>, Vec<f32>)> = self
            .groups
            .iter()
            .map(|g| {
                let s = sorted(&g.1);
                let (Some(first), Some(last)) = (s.first(), s.last()) else {
                    return (Vec::new(), Vec::new());
                };
                let bw = bandwidth(&s);
                let ys = linspace((first - bw).max(lo), (last + bw).min(hi), 48);
                let density = kde(&s, &ys, bw);
                (ys, density)
            })
            .collect();
        let peak = shapes
            .iter()
            .flat_map(|(_, d)| d.iter().copied())
            .fold(1e-6, f32::max);
        let slot = plot.w() / self.groups.len().max(1) as f32;
        let half = slot * 0.4;
        let col = self.base.primary(theme);
        let mut hits = Vec::with_capacity(self.groups.len());
        for (i, (ys, d)) in shapes.iter().enumerate() {
            let x = plot.l + slot * (i as f32 + 0.5);
            let left: Vec<(f32, f32)> = ys
                .iter()
                .zip(d)
                .map(|(v, k)| (x - k / peak * half, plot.y(*v, lo, hi)))
                .collect();
            let right: Vec<(f32, f32)> = left.iter().map(|p| (2.0 * x - p.0, p.1)).collect();
            band(arena, &left, &right, col.with_alpha(0.4), &mut out);
            polyline(arena, &left, 1.2, col, &mut out);
            polyline(arena, &right, 1.2, col, &mut out);
            let (name, samples) = &self.groups[i];
            let s = summarize(samples);
            let hit = Hit::rect(x - slot * 0.5, plot.t, slot, plot.h(), name.as_ref());
            hits.push(summary_hit(hit, &s, samples.len(), col, c.text_muted));
            let (y1, y3) = (plot.y(s.q1, lo, hi), plot.y(s.q3, lo, hi));
            out.push(line(arena, (x, y1), (x, y3), 3.0, c.text));
            out.push(dot(arena, x, plot.y(s.median, lo, hi), 2.6, c.surface));
        }
        x_labels(
            arena,
            theme,
            &self.base,
            &plot,
            self.groups
                .iter()
                .enumerate()
                .map(|(i, g)| (plot.l + slot * (i as f32 + 0.5), g.0.as_ref())),
            &mut out,
        );
        self.base.finish(arena, theme, fx, out, &hits)
    }
}

impl RidgelinePlot<'_> {
    /// Emits the chart into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let fx = self.base.begin(arena, Reveal::Wipe);
        let (v0, v1) = extent(self.groups.iter().flat_map(|g| g.1.iter().copied()));
        let scale = nice_scale(v0, v1, 5);
        let (lo, hi, _) = scale;
        let left = gutter(&self.base, self.groups.iter().map(|g| g.0.as_ref()));
        let plot = Plot::inset(&self.base, left, 18.0);
        let mut out = Vec::new();
        x_ticks(arena, theme, &self.base, &plot, scale, &mut out);
        let n = self.groups.len().max(1) as f32;
        let row = plot.h() / (n + 0.6);
        let xs = linspace(lo, hi, ((plot.w() / 10.0) as usize).clamp(36, 96));
        let col = self.base.primary(theme);
        let fill_top = c.surface.lerp(col, 0.38);
        let fill_bot = c.surface.lerp(col, 0.1);
        let mut hits = Vec::with_capacity(self.groups.len());
        for (i, (name, samples)) in self.groups.iter().enumerate() {
            let top = plot.t + row * (i as f32 + 0.6);
            let hit = Hit::rect(plot.l, top, plot.w(), row, name.as_ref());
            hits.push(summary_hit(
                hit,
                &summarize(samples),
                samples.len(),
                col,
                c.text_muted,
            ));
            let s = sorted(samples);
            let d = kde(&s, &xs, bandwidth(&s));
            let peak = d.iter().copied().fold(1e-6, f32::max);
            let base_y = plot.t + row * (i as f32 + 1.6);
            let pts: Vec<(f32, f32)> = xs
                .iter()
                .zip(&d)
                .map(|(x, k)| (plot.x(*x, lo, hi), base_y - k / peak * row * 1.5))
                .collect();
            for w in pts.windows(2) {
                out.push(gpu_area_trap(
                    arena, w[0].0, w[0].1, w[1].0, w[1].1, base_y, fill_top, fill_bot,
                ));
            }
            polyline(arena, &pts, 1.4, col, &mut out);
            if self.base.labels {
                let lbl = label(
                    arena,
                    plot.l - 8.0,
                    base_y - 4.0,
                    name.as_ref(),
                    c.text_muted,
                    Align::End,
                );
                out.push(lbl);
            }
        }
        self.base.finish(arena, theme, fx, out, &hits)
    }
}

impl BeeswarmChart<'_> {
    /// Emits the chart into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let fx = self.base.begin(arena, Reveal::Rise);
        let pal = self.base.palette(theme);
        let (v0, v1) = extent(self.groups.iter().flat_map(|g| g.1.iter().copied()));
        let scale = nice_scale(v0, v1, 5);
        let (lo, hi, _) = scale;
        let left = gutter(&self.base, self.groups.iter().map(|g| g.0.as_ref()));
        let plot = Plot::inset(&self.base, left, 18.0);
        let mut out = Vec::new();
        x_ticks(arena, theme, &self.base, &plot, scale, &mut out);
        let row = plot.h() / self.groups.len().max(1) as f32;
        let r = (row * 0.11).clamp(2.0, 4.0);
        let mut hits = Vec::new();
        for (i, (name, samples)) in self.groups.iter().enumerate() {
            let cy = plot.t + row * (i as f32 + 0.5);
            let xs: Vec<f32> = samples.iter().map(|v| plot.x(*v, lo, hi)).collect();
            let col = pal[i % pal.len()];
            for ((x, off), v) in xs.iter().zip(beeswarm(&xs, r)).zip(samples) {
                let off = off.clamp(-row * 0.45, row * 0.45);
                out.push(dot(arena, *x, cy + off, r, col.with_alpha(0.85)));
                hits.push(Hit::circle(*x, cy + off, r, name.as_ref()).num("Value", *v, col));
            }
            if self.base.labels {
                out.push(label(
                    arena,
                    plot.l - 8.0,
                    cy,
                    name.as_ref(),
                    c.text_muted,
                    Align::End,
                ));
            }
        }
        self.base.finish(arena, theme, fx, out, &hits)
    }
}
