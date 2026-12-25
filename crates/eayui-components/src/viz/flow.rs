//! Flow & relationship charts: Sankey, streamgraph, tidy tree, and force-directed network.

use std::borrow::Cow;

use eayui_core::{EayTheme, NodeId, UiArena};

use super::layout::{force_layout, tree_layout};
use super::{
    Align, Hit, Plot, Reveal, VizBase, band, dot, label, line, polyline, rect, ring, x_labels,
};
use crate::chart::primitives::{readable_on, sample_curve_points};
use crate::{ChartCurve, format_chart_value};

/// Horizontal S-curve from `a` to `b` (smoothstep in y), sampled at `steps + 1` points.
fn s_curve(a: (f32, f32), b: (f32, f32), steps: usize) -> Vec<(f32, f32)> {
    (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            let s = t * t * (3.0 - 2.0 * t);
            (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * s)
        })
        .collect()
}

/// Column index per node: the longest path from any source node.
pub(crate) fn sankey_layers(n: usize, links: &[(usize, usize, f32)]) -> Vec<usize> {
    let mut layer = vec![0usize; n];
    for _ in 0..n {
        let mut changed = false;
        for &(s, t, _) in links.iter().filter(|(s, t, _)| *s < n && *t < n && s != t) {
            if layer[t] < layer[s] + 1 {
                layer[t] = layer[s] + 1;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    layer
}

/// Flow diagram: node bars in columns joined by value-weighted ribbons.
#[derive(Debug, Clone)]
pub struct SankeyChart<'a> {
    base: VizBase,
    nodes: Vec<Cow<'a, str>>,
    links: Vec<(usize, usize, f32)>,
}

viz_common!(SankeyChart<'a>);

impl<'a> SankeyChart<'a> {
    /// Creates a Sankey diagram from node labels and `(source, target, value)` links.
    #[must_use]
    pub fn new<L: Into<Cow<'a, str>>>(
        nodes: impl IntoIterator<Item = L>,
        links: impl IntoIterator<Item = (usize, usize, f32)>,
    ) -> Self {
        Self {
            base: VizBase::new(360.0, 220.0),
            nodes: nodes.into_iter().map(Into::into).collect(),
            links: links.into_iter().collect(),
        }
    }

    /// Emits the chart into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let fx = self.base.begin(arena, Reveal::Wipe);
        let mut hits = Vec::new();
        let pal = self.base.palette(theme);
        let n = self.nodes.len();
        let links: Vec<_> = self
            .links
            .iter()
            .copied()
            .filter(|(s, t, v)| *s < n && *t < n && s != t && *v > 0.0)
            .collect();
        let layer = sankey_layers(n, &links);
        let cols = layer.iter().copied().max().unwrap_or(0) + 1;
        let (mut vin, mut vout) = (vec![0.0f32; n], vec![0.0f32; n]);
        for &(s, t, v) in &links {
            vout[s] += v;
            vin[t] += v;
        }
        let value: Vec<f32> = vin.iter().zip(&vout).map(|(a, b)| a.max(*b)).collect();
        let (nw, gap) = (10.0, 8.0);
        let (top, bot) = (4.0, self.base.h - 4.0);
        let ky = (0..cols)
            .map(|col| {
                let members = layer.iter().filter(|l| **l == col).count();
                let sum: f32 = (0..n).filter(|i| layer[*i] == col).map(|i| value[i]).sum();
                (bot - top - gap * members.saturating_sub(1) as f32) / sum.max(1e-6)
            })
            .fold(f32::INFINITY, f32::min);
        let (left, right) = (2.0, self.base.w - 2.0 - nw);
        let mut pos = vec![(0.0f32, 0.0f32); n];
        for col in 0..cols {
            let mut y = top;
            for i in (0..n).filter(|i| layer[*i] == col) {
                let x = left + (right - left) * col as f32 / (cols.max(2) - 1) as f32;
                pos[i] = (x, y);
                y += value[i] * ky + gap;
            }
        }
        let mut out = Vec::new();
        let (mut off_out, mut off_in) = (vec![0.0f32; n], vec![0.0f32; n]);
        for &(s, t, v) in &links {
            let w = v * ky;
            let y0 = pos[s].1 + off_out[s];
            let y1 = pos[t].1 + off_in[t];
            off_out[s] += w;
            off_in[t] += w;
            let a = s_curve((pos[s].0 + nw, y0), (pos[t].0, y1), 14);
            let b: Vec<(f32, f32)> = a.iter().map(|p| (p.0, p.1 + w)).collect();
            let col = pal[s % pal.len()];
            band(arena, &a, &b, col.with_alpha(0.32), &mut out);
            let m = a[a.len() / 2];
            let title = format!("{} -> {}", self.nodes[s], self.nodes[t]);
            hits.push(
                Hit::circle(m.0, m.1 + w * 0.5, (w * 0.5).max(4.0), title)
                    .num("Flow", v, col)
                    .row(
                        "Of source",
                        format!("{:.0}%", v / vout[s].max(1e-6) * 100.0),
                        col,
                    ),
            );
        }
        for (i, (name, &(x, y))) in self.nodes.iter().zip(&pos).enumerate() {
            let h = (value[i] * ky).max(1.0);
            out.push(rect(arena, x, y, nw, h, pal[i % pal.len()], 2.0));
            hits.push(
                Hit::rect(x - 2.0, y, nw + 4.0, h, name.as_ref())
                    .num("In", vin[i], pal[i % pal.len()])
                    .num("Out", vout[i], pal[i % pal.len()]),
            );
            if self.base.labels {
                let txt = format!("{name} {}", format_chart_value(value[i], ""));
                let last = layer[i] + 1 == cols;
                let (lx, align) = if last {
                    (x - 5.0, Align::End)
                } else {
                    (x + nw + 5.0, Align::Start)
                };
                out.push(label(arena, lx, y + h * 0.5, txt, c.text_muted, align));
            }
        }
        self.base.finish(arena, theme, fx, out, &hits)
    }
}

/// Streamgraph: smoothly stacked layers around a centred (silhouette) baseline.
#[derive(Debug, Clone)]
pub struct StreamChart<'a> {
    base: VizBase,
    categories: Vec<Cow<'a, str>>,
    series: Vec<(Cow<'a, str>, Vec<f32>)>,
}

viz_common!(StreamChart<'a>);

impl<'a> StreamChart<'a> {
    /// Creates a streamgraph from x-axis categories and `(name, values)` series.
    #[must_use]
    pub fn new<C: Into<Cow<'a, str>>, L: Into<Cow<'a, str>>>(
        categories: impl IntoIterator<Item = C>,
        series: impl IntoIterator<Item = (L, Vec<f32>)>,
    ) -> Self {
        Self {
            base: VizBase::new(360.0, 200.0),
            categories: categories.into_iter().map(Into::into).collect(),
            series: series.into_iter().map(|(l, v)| (l.into(), v)).collect(),
        }
    }

    /// Emits the chart into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let fx = self.base.begin(arena, Reveal::Wipe);
        let pal = self.base.palette(theme);
        let m = self.categories.len().max(2);
        let get = |s: usize, i: usize| self.series[s].1.get(i).copied().unwrap_or(0.0).max(0.0);
        let totals: Vec<f32> = (0..m)
            .map(|i| (0..self.series.len()).map(|s| get(s, i)).sum())
            .collect();
        let peak = totals.iter().copied().fold(1e-6, f32::max);
        let plot = Plot::inset(&self.base, 4.0, 18.0);
        let mid = (plot.t + plot.b) * 0.5;
        let ky = plot.h() / peak;
        let x = |i: usize| plot.l + plot.w() * i as f32 / (m - 1) as f32;
        let mut bounds: Vec<Vec<(f32, f32)>> = Vec::with_capacity(self.series.len() + 1);
        let mut acc: Vec<f32> = totals.iter().map(|t| mid - t * ky * 0.5).collect();
        bounds.push((0..m).map(|i| (x(i), acc[i])).collect());
        for s in 0..self.series.len() {
            for (i, a) in acc.iter_mut().enumerate() {
                *a += get(s, i) * ky;
            }
            bounds.push((0..m).map(|i| (x(i), acc[i])).collect());
        }
        let smooth: Vec<Vec<(f32, f32)>> = bounds
            .iter()
            .map(|b| sample_curve_points(b, ChartCurve::Smooth, plot.t, plot.b))
            .collect();
        let mut out = Vec::new();
        for s in 0..self.series.len() {
            band(
                arena,
                &smooth[s],
                &smooth[s + 1],
                pal[s % pal.len()],
                &mut out,
            );
            if self.base.labels
                && let Some(i) = (0..m).max_by(|a, b| get(s, *a).total_cmp(&get(s, *b)))
                && get(s, i) * ky > 14.0
            {
                let y = (bounds[s][i].1 + bounds[s + 1][i].1) * 0.5;
                let xi = x(i).clamp(plot.l + 30.0, plot.r - 30.0);
                out.push(label(
                    arena,
                    xi,
                    y,
                    self.series[s].0.as_ref(),
                    readable_on(theme, pal[s % pal.len()]),
                    Align::Center,
                ));
            }
        }
        x_labels(
            arena,
            theme,
            &self.base,
            &plot,
            self.categories
                .iter()
                .enumerate()
                .map(|(i, s)| (x(i), s.as_ref())),
            &mut out,
        );
        let step = plot.w() / (m - 1) as f32;
        let hits: Vec<Hit> = (0..m)
            .map(|i| {
                let title = self.categories.get(i).map_or("", |s| s.as_ref());
                let hit = Hit::rect(x(i) - step * 0.5, plot.t, step, plot.h(), title);
                let hit = self
                    .series
                    .iter()
                    .enumerate()
                    .fold(hit, |hit, (s, (name, _))| {
                        hit.num(name.as_ref(), get(s, i), pal[s % pal.len()])
                    });
                hit.num("Total", totals[i], c.text_muted)
            })
            .collect();
        self.base.finish(arena, theme, fx, out, &hits)
    }
}

/// Left-to-right tidy tree with curved parent → child links.
#[derive(Debug, Clone)]
pub struct TreeChart<'a> {
    base: VizBase,
    nodes: Vec<(Cow<'a, str>, Option<usize>)>,
}

viz_common!(TreeChart<'a>);

impl<'a> TreeChart<'a> {
    /// Creates a tree from `(label, parent_index)` nodes (`None` marks a root).
    #[must_use]
    pub fn new<L: Into<Cow<'a, str>>>(nodes: impl IntoIterator<Item = (L, Option<usize>)>) -> Self {
        Self {
            base: VizBase::new(360.0, 220.0),
            nodes: nodes.into_iter().map(|(l, p)| (l.into(), p)).collect(),
        }
    }

    /// Emits the chart into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let fx = self.base.begin(arena, Reveal::Rise);
        let primary = self.base.primary(theme);
        let parents: Vec<Option<usize>> = self.nodes.iter().map(|n| n.1).collect();
        let (lay, max_depth, leaves) = tree_layout(&parents);
        let mut plot = Plot::inset(&self.base, 14.0, 4.0);
        if self.base.labels {
            plot.l = 46.0;
            plot.r -= 84.0;
        }
        let pt = |i: usize| {
            let (d, r) = lay[i];
            (
                plot.l + plot.w() * d as f32 / max_depth.max(1) as f32,
                plot.t + plot.h() * (r + 0.5) / leaves as f32,
            )
        };
        let mut out = Vec::new();
        let mut has_kids = vec![false; self.nodes.len()];
        for (i, p) in parents.iter().enumerate() {
            if let Some(p) = p.filter(|p| *p < self.nodes.len() && *p != i) {
                has_kids[p] = true;
                polyline(
                    arena,
                    &s_curve(pt(p), pt(i), 10),
                    1.2,
                    c.border_strong,
                    &mut out,
                );
            }
        }
        let mut hits = Vec::with_capacity(self.nodes.len());
        for (i, (name, _)) in self.nodes.iter().enumerate() {
            let (x, y) = pt(i);
            let kids = parents.iter().filter(|p| **p == Some(i)).count();
            hits.push(
                Hit::circle(x, y, 4.0, name.as_ref())
                    .num("Depth", lay[i].0 as f32, primary)
                    .num("Children", kids as f32, primary),
            );
            if has_kids[i] {
                out.push(ring(arena, x, y, 4.0, primary, c.surface));
            } else {
                out.push(dot(arena, x, y, 3.2, primary));
            }
            if self.base.labels {
                // Between two links the name goes above the node, where no link crosses it.
                let (lx, ly, align) = match (has_kids[i], lay[i].0) {
                    (true, 0) => (x - 8.0, y, Align::End),
                    (true, _) => (x, y - 12.0, Align::Center),
                    _ => (x + 8.0, y, Align::Start),
                };
                out.push(label(arena, lx, ly, name.as_ref(), c.text_muted, align));
            }
        }
        self.base.finish(arena, theme, fx, out, &hits)
    }
}

/// Force-directed node-link graph; node size grows with degree.
#[derive(Debug, Clone)]
pub struct NetworkChart<'a> {
    base: VizBase,
    nodes: Vec<Cow<'a, str>>,
    edges: Vec<(usize, usize)>,
    groups: Vec<usize>,
}

viz_common!(NetworkChart<'a>);

impl<'a> NetworkChart<'a> {
    /// Creates a network from node labels and `(a, b)` undirected edges.
    #[must_use]
    pub fn new<L: Into<Cow<'a, str>>>(
        nodes: impl IntoIterator<Item = L>,
        edges: impl IntoIterator<Item = (usize, usize)>,
    ) -> Self {
        Self {
            base: VizBase::new(360.0, 220.0),
            nodes: nodes.into_iter().map(Into::into).collect(),
            edges: edges.into_iter().collect(),
            groups: Vec::new(),
        }
    }

    /// Assigns a palette group per node (missing entries use group `0`).
    #[must_use]
    pub fn groups(mut self, groups: impl IntoIterator<Item = usize>) -> Self {
        self.groups = groups.into_iter().collect();
        self
    }

    /// Emits the chart into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let fx = self.base.begin(arena, Reveal::Rise);
        let mut hits = Vec::with_capacity(self.nodes.len());
        let pal = self.base.palette(theme);
        let n = self.nodes.len();
        let pos = force_layout(n, &self.edges, 140);
        let mut degree = vec![0usize; n];
        for &(a, b) in self.edges.iter().filter(|(a, b)| *a < n && *b < n) {
            degree[a] += 1;
            degree[b] += 1;
        }
        let right_pad = if self.base.labels { 60.0 } else { 12.0 };
        let (l, t) = (12.0, 12.0);
        let (w, h) = (self.base.w - l - right_pad, self.base.h - t * 2.0);
        let px = |i: usize| (l + pos[i].0 * w, t + pos[i].1 * h);
        let mut out = Vec::new();
        for &(a, b) in self
            .edges
            .iter()
            .filter(|(a, b)| *a < n && *b < n && a != b)
        {
            out.push(line(arena, px(a), px(b), 1.0, c.border_strong));
        }
        for (i, (name, deg)) in self.nodes.iter().zip(&degree).enumerate() {
            let (x, y) = px(i);
            let group = self.groups.get(i).copied().unwrap_or(0);
            let col = pal[group % pal.len()];
            let r = 3.0 + (*deg as f32).sqrt() * 1.6;
            out.push(ring(arena, x, y, r, col, col.with_alpha(0.35)));
            hits.push(
                Hit::circle(x, y, r, name.as_ref())
                    .num("Connections", *deg as f32, col)
                    .num("Group", (group + 1) as f32, col),
            );
            if self.base.labels {
                out.push(label(
                    arena,
                    x + r + 4.0,
                    y,
                    name.as_ref(),
                    c.text_muted,
                    Align::Start,
                ));
            }
        }
        self.base.finish(arena, theme, fx, out, &hits)
    }
}
