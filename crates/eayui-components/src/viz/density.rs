//! Density charts: heatmap matrix, hexbin, 2D kernel density, and vector field.

use std::borrow::Cow;
use std::collections::HashMap;

use eayui_core::{EayTheme, NodeId, Rgba, UiArena};

use super::{
    Align, Hit, Plot, Reveal, VizBase, dot, extent, label, line, nice_scale, rect, y_axis,
};
use crate::chart::primitives::gpu_triangle;
use crate::chart::types::format_tick;
use crate::format_chart_value;

/// Sequential colour ramp from the surface tint (`t = 0`) to `primary` (`t = 1`).
fn ramp(theme: &EayTheme, primary: Rgba, t: f32) -> Rgba {
    theme
        .colors
        .surface
        .lerp(primary, 0.08 + 0.92 * t.clamp(0.0, 1.0))
}

fn axes(
    arena: &mut UiArena,
    theme: &EayTheme,
    base: &VizBase,
    plot: &Plot,
    xs: (f32, f32, f32),
    ys: (f32, f32, f32),
    out: &mut Vec<NodeId>,
) {
    y_axis(arena, theme, base, plot, ys.0, ys.1, ys.2, out);
    if base.labels {
        for i in 0..=((xs.1 - xs.0) / xs.2).round() as usize {
            let v = xs.0 + xs.2 * i as f32;
            let x = plot.x(v, xs.0, xs.1);
            let txt = format_tick(v, xs.2, "");
            out.push(label(
                arena,
                x,
                plot.b + 10.0,
                txt,
                theme.colors.text_muted,
                Align::Center,
            ));
        }
    }
}

/// Row × column matrix of colour-scaled cells.
#[derive(Debug, Clone)]
pub struct HeatmapChart<'a> {
    base: VizBase,
    rows: Vec<Cow<'a, str>>,
    cols: Vec<Cow<'a, str>>,
    values: Vec<f32>,
}

viz_common!(HeatmapChart<'a>);

impl<'a> HeatmapChart<'a> {
    /// Creates a heatmap from row labels, column labels, and row-major `values`.
    #[must_use]
    pub fn new<R: Into<Cow<'a, str>>, C: Into<Cow<'a, str>>>(
        rows: impl IntoIterator<Item = R>,
        cols: impl IntoIterator<Item = C>,
        values: impl IntoIterator<Item = f32>,
    ) -> Self {
        Self {
            base: VizBase::new(360.0, 200.0),
            rows: rows.into_iter().map(Into::into).collect(),
            cols: cols.into_iter().map(Into::into).collect(),
            values: values.into_iter().collect(),
        }
    }

    /// Emits the chart into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let fx = self.base.begin(arena, Reveal::Custom);
        let primary = self.base.primary(theme);
        let (nr, nc) = (self.rows.len().max(1), self.cols.len().max(1));
        let (lo, hi) = extent(self.values.iter().copied());
        let left = if self.base.labels { 34.0 } else { 2.0 };
        let top = if self.base.labels { 16.0 } else { 2.0 };
        let cw = (self.base.w - left - 2.0) / nc as f32;
        let ch = (self.base.h - top - 2.0) / nr as f32;
        let gap = (cw.min(ch) * 0.12).clamp(0.5, 2.0);
        let mut out = Vec::with_capacity(nr * nc + nr + nc);
        let mut hits = Vec::with_capacity(nr * nc);
        for r in 0..nr {
            for col in 0..nc {
                let v = self.values.get(r * nc + col).copied().unwrap_or(lo);
                let t = (v - lo) / (hi - lo).max(1e-6);
                let (x, y) = (left + cw * col as f32, top + ch * r as f32);
                // Diagonal sweep: each cell fades in slightly after its top-left neighbour.
                let phase = (r + col) as f32 / (nr + nc) as f32;
                let alpha = ((fx.p * 1.6 - phase) / 0.6).clamp(0.0, 1.0);
                let fill = ramp(theme, primary, t);
                out.push(rect(
                    arena,
                    x,
                    y,
                    cw - gap,
                    ch - gap,
                    fill.with_alpha(alpha),
                    1.5,
                ));
                let row_name = self.rows.get(r).map_or("", |s| s.as_ref());
                let col_name = self.cols.get(col).map_or("", |s| s.as_ref());
                hits.push(
                    Hit::rect(x, y, cw - gap, ch - gap, format!("{row_name} · {col_name}"))
                        .num("Value", v, fill),
                );
            }
        }
        if self.base.labels {
            for (r, name) in self.rows.iter().enumerate() {
                let y = top + ch * (r as f32 + 0.5);
                out.push(label(
                    arena,
                    left - 6.0,
                    y,
                    name.as_ref(),
                    c.text_muted,
                    Align::End,
                ));
            }
            let every = (24.0 / cw).ceil().max(1.0) as usize;
            for (i, name) in self.cols.iter().enumerate().step_by(every) {
                let x = left + cw * (i as f32 + 0.5);
                out.push(label(
                    arena,
                    x,
                    6.0,
                    name.as_ref(),
                    c.text_muted,
                    Align::Center,
                ));
            }
        }
        self.base.finish(arena, theme, fx, out, &hits)
    }
}

/// Hexagonal binning of dense `(x, y)` scatter data.
#[derive(Debug, Clone)]
pub struct HexbinChart {
    base: VizBase,
    points: Vec<(f32, f32)>,
    radius: f32,
}

viz_common!(HexbinChart);

impl HexbinChart {
    /// Creates a hexbin chart from `(x, y)` points.
    #[must_use]
    pub fn new(points: impl IntoIterator<Item = (f32, f32)>) -> Self {
        Self {
            base: VizBase::new(360.0, 200.0),
            points: points.into_iter().collect(),
            radius: 9.0,
        }
    }

    /// Sets the hexagon radius in logical pixels (default `9`).
    #[must_use]
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius.clamp(3.0, 40.0);
        self
    }

    /// Emits the chart into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let fx = self.base.begin(arena, Reveal::Rise);
        let primary = self.base.primary(theme);
        let xs = nice_scale_of(self.points.iter().map(|p| p.0));
        let ys = nice_scale_of(self.points.iter().map(|p| p.1));
        let plot = Plot::inset(&self.base, 30.0, 18.0);
        let mut out = Vec::new();
        let mut hits = Vec::new();
        axes(arena, theme, &self.base, &plot, xs, ys, &mut out);
        let s = self.radius;
        let total = self.points.len().max(1) as f32;
        let sq3 = 3f32.sqrt();
        let mut bins: HashMap<(i32, i32), u32> = HashMap::new();
        for p in &self.points {
            let px = plot.x(p.0, xs.0, xs.1) - plot.l;
            let py = plot.y(p.1, ys.0, ys.1) - plot.t;
            let (q, r) = ((sq3 / 3.0 * px - py / 3.0) / s, (2.0 / 3.0 * py) / s);
            *bins.entry(hex_round(q, r)).or_insert(0) += 1;
        }
        let peak = bins.values().copied().max().unwrap_or(1) as f32;
        let mut cells: Vec<_> = bins.into_iter().collect();
        cells.sort_unstable();
        for ((q, r), n) in cells {
            let cx = plot.l + s * (sq3 * q as f32 + sq3 * 0.5 * r as f32);
            let cy = plot.t + s * 1.5 * r as f32;
            let v: Vec<(f32, f32)> = (0..6)
                .map(|k| {
                    let a = (60.0 * k as f32 - 30.0).to_radians();
                    (cx + s * 0.94 * a.cos(), cy + s * 0.94 * a.sin())
                })
                .collect();
            let col = ramp(theme, primary, n as f32 / peak);
            for k in 1..5 {
                out.push(gpu_triangle(arena, v[0], v[k], v[k + 1], col));
            }
            let vx = xs.0 + (cx - plot.l) / plot.w() * (xs.1 - xs.0);
            let vy = ys.0 + (plot.b - cy) / plot.h() * (ys.1 - ys.0);
            let title = format!(
                "x ~ {}, y ~ {}",
                format_chart_value(vx, ""),
                format_chart_value(vy, "")
            );
            hits.push(
                Hit::circle(cx, cy, s * 0.85, title)
                    .num("Points", n as f32, col)
                    .row("Share", format!("{:.1}%", n as f32 / total * 100.0), col),
            );
        }
        self.base.finish(arena, theme, fx, out, &hits)
    }
}

fn nice_scale_of(values: impl IntoIterator<Item = f32>) -> (f32, f32, f32) {
    let (lo, hi) = extent(values);
    nice_scale(lo, hi, 4)
}

/// Rounds fractional axial hex coordinates to the nearest hex cell.
pub(crate) fn hex_round(q: f32, r: f32) -> (i32, i32) {
    let s = -q - r;
    let (mut rq, mut rr, rs) = (q.round(), r.round(), s.round());
    let (dq, dr, ds) = ((rq - q).abs(), (rr - r).abs(), (rs - s).abs());
    if dq > dr && dq > ds {
        rq = -rr - rs;
    } else if dr > ds {
        rr = -rq - rs;
    }
    (rq as i32, rr as i32)
}

/// Smoothed 2D kernel-density raster with the raw points overlaid.
#[derive(Debug, Clone)]
pub struct DensityChart {
    base: VizBase,
    points: Vec<(f32, f32)>,
    show_points: bool,
}

viz_common!(DensityChart);

impl DensityChart {
    /// Creates a density chart from `(x, y)` points.
    #[must_use]
    pub fn new(points: impl IntoIterator<Item = (f32, f32)>) -> Self {
        Self {
            base: VizBase::new(360.0, 200.0),
            points: points.into_iter().collect(),
            show_points: true,
        }
    }

    /// Toggles the raw point overlay (default `true`).
    #[must_use]
    pub fn show_points(mut self, show: bool) -> Self {
        self.show_points = show;
        self
    }

    /// Emits the chart into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let fx = self.base.begin(arena, Reveal::Rise);
        let primary = self.base.primary(theme);
        let xs = nice_scale_of(self.points.iter().map(|p| p.0));
        let ys = nice_scale_of(self.points.iter().map(|p| p.1));
        let plot = Plot::inset(&self.base, 30.0, 18.0);
        let mut out = Vec::new();
        let mut hits = Vec::new();
        axes(arena, theme, &self.base, &plot, xs, ys, &mut out);
        let (gx, gy) = (26usize, 14usize);
        let (bx, by) = ((xs.1 - xs.0) / 9.0, (ys.1 - ys.0) / 7.0);
        let mut grid = vec![0.0f32; gx * gy];
        for (i, cell) in grid.iter_mut().enumerate() {
            let vx = xs.0 + (xs.1 - xs.0) * ((i % gx) as f32 + 0.5) / gx as f32;
            let vy = ys.0 + (ys.1 - ys.0) * ((i / gx) as f32 + 0.5) / gy as f32;
            *cell = self
                .points
                .iter()
                .map(|p| {
                    let (dx, dy) = ((p.0 - vx) / bx, (p.1 - vy) / by);
                    (-0.5 * (dx * dx + dy * dy)).exp()
                })
                .sum();
        }
        let peak = grid.iter().copied().fold(1e-6, f32::max);
        let (cw, ch) = (plot.w() / gx as f32, plot.h() / gy as f32);
        for (i, d) in grid.iter().enumerate() {
            let t = d / peak;
            if t < 0.05 {
                continue;
            }
            let x = plot.l + cw * (i % gx) as f32;
            let y = plot.b - ch * ((i / gx) as f32 + 1.0);
            let fill = primary.with_alpha(0.08 + 0.72 * t);
            out.push(rect(arena, x, y, cw + 0.4, ch + 0.4, fill, 0.0));
            let vx = xs.0 + (xs.1 - xs.0) * ((i % gx) as f32 + 0.5) / gx as f32;
            let vy = ys.0 + (ys.1 - ys.0) * ((i / gx) as f32 + 0.5) / gy as f32;
            let title = format!(
                "x ~ {}, y ~ {}",
                format_chart_value(vx, ""),
                format_chart_value(vy, "")
            );
            hits.push(Hit::rect(x, y, cw, ch, title).row(
                "Density",
                format!("{:.0}%", t * 100.0),
                primary,
            ));
        }
        if self.show_points {
            for p in &self.points {
                let (x, y) = (plot.x(p.0, xs.0, xs.1), plot.y(p.1, ys.0, ys.1));
                out.push(dot(arena, x, y, 1.4, theme.colors.text.with_alpha(0.55)));
            }
        }
        self.base.finish(arena, theme, fx, out, &hits)
    }
}

/// Grid of arrows showing direction and magnitude of a 2D vector field.
#[derive(Debug, Clone)]
pub struct VectorFieldChart {
    base: VizBase,
    cols: usize,
    rows: usize,
    vectors: Vec<(f32, f32)>,
}

viz_common!(VectorFieldChart);

impl VectorFieldChart {
    /// Creates a field of `cols × rows` arrows from row-major `(dx, dy)` vectors (y up).
    #[must_use]
    pub fn new(cols: usize, rows: usize, vectors: impl IntoIterator<Item = (f32, f32)>) -> Self {
        Self {
            base: VizBase::new(360.0, 200.0),
            cols: cols.max(1),
            rows: rows.max(1),
            vectors: vectors.into_iter().collect(),
        }
    }

    /// Emits the chart into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let fx = self.base.begin(arena, Reveal::Rise);
        let primary = self.base.primary(theme);
        let plot = Plot::inset(&self.base, 8.0, 8.0);
        let mut hits = Vec::new();
        let mut out = vec![rect(
            arena,
            plot.l,
            plot.t,
            plot.w(),
            plot.h(),
            c.border.with_alpha(0.25),
            6.0,
        )];
        let (cw, ch) = (plot.w() / self.cols as f32, plot.h() / self.rows as f32);
        let peak = self
            .vectors
            .iter()
            .map(|v| v.0.hypot(v.1))
            .fold(1e-6, f32::max);
        let len = cw.min(ch) * 0.85;
        for (i, (dx, dy)) in self.vectors.iter().take(self.cols * self.rows).enumerate() {
            let cx = plot.l + cw * ((i % self.cols) as f32 + 0.5);
            let cy = plot.t + ch * ((i / self.cols) as f32 + 0.5);
            let m = dx.hypot(*dy);
            if m < 1e-6 {
                continue;
            }
            let t = m / peak;
            let (ux, uy) = (dx / m, -dy / m);
            let l = len * (0.35 + 0.65 * t);
            let tail = (cx - ux * l * 0.5, cy - uy * l * 0.5);
            let tip = (cx + ux * l * 0.5, cy + uy * l * 0.5);
            let col = c.text_muted.lerp(primary, t);
            out.push(line(arena, tail, tip, 1.2, col));
            let title = format!("Cell {}, {}", i % self.cols + 1, i / self.cols + 1);
            hits.push(
                Hit::rect(cx - cw * 0.5, cy - ch * 0.5, cw, ch, title)
                    .num("dx", *dx, col)
                    .num("dy", *dy, col)
                    .num("Magnitude", m, col),
            );
            let hs = (l * 0.3).clamp(2.5, 5.0);
            let back = (tip.0 - ux * hs, tip.1 - uy * hs);
            let side = (-uy * hs * 0.55, ux * hs * 0.55);
            out.push(gpu_triangle(
                arena,
                tip,
                (back.0 + side.0, back.1 + side.1),
                (back.0 - side.0, back.1 - side.1),
                col,
            ));
        }
        self.base.finish(arena, theme, fx, out, &hits)
    }
}
