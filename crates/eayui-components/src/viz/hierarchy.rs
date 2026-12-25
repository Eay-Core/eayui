//! Part-to-whole charts: sunburst, Marimekko (mosaic), and waffle.

use std::borrow::Cow;
use std::f32::consts::{FRAC_PI_2, TAU};

use eayui_core::{EayTheme, NodeId, Rgba, UiArena};

use super::{Align, Hit, Reveal, VizBase, dot, label, label_w, rect};
use crate::chart::primitives::{gpu_arc, readable_on};

/// Angular span `(start, sweep, depth)` per node of a parent-pointer hierarchy.
///
/// Leaves contribute their own value; parents use the sum of their children.
pub(crate) fn sunburst_spans(nodes: &[(Option<usize>, f32)]) -> Vec<(f32, f32, usize)> {
    let n = nodes.len();
    let mut kids = vec![Vec::new(); n];
    let mut roots = Vec::new();
    for (i, (p, _)) in nodes.iter().enumerate() {
        match p {
            Some(p) if *p < i => kids[*p].push(i),
            _ => roots.push(i),
        }
    }
    // Children always follow their parent (enforced above), so a reverse pass sums subtrees.
    let mut sums: Vec<f32> = nodes.iter().map(|(_, v)| v.max(0.0)).collect();
    for (i, ks) in kids.iter().enumerate().rev() {
        if !ks.is_empty() {
            sums[i] = ks.iter().map(|k| sums[*k]).sum();
        }
    }
    let mut spans = vec![(0.0, 0.0, 0usize); n];
    let total: f32 = roots.iter().map(|r| sums[*r]).sum::<f32>().max(1e-6);
    let mut a = -FRAC_PI_2;
    for &r in &roots {
        spans[r] = (a, TAU * sums[r] / total, 0);
        a += spans[r].1;
    }
    for (i, ks) in kids.iter().enumerate() {
        let (start, sweep, depth) = spans[i];
        let mut a = start;
        for &k in ks {
            let s = sweep * sums[k] / sums[i].max(1e-6);
            spans[k] = (a, s, depth + 1);
            a += s;
        }
    }
    spans
}

/// Concentric hierarchical rings (inner = top level) sized by value.
#[derive(Debug, Clone)]
pub struct SunburstChart<'a> {
    base: VizBase,
    nodes: Vec<(Cow<'a, str>, Option<usize>, f32)>,
}

viz_common!(SunburstChart<'a>);

impl<'a> SunburstChart<'a> {
    /// Creates a sunburst from `(label, parent_index, value)` nodes. Parents must appear
    /// before their children; only leaf values are used.
    #[must_use]
    pub fn new<L: Into<Cow<'a, str>>>(
        nodes: impl IntoIterator<Item = (L, Option<usize>, f32)>,
    ) -> Self {
        Self {
            base: VizBase::new(220.0, 220.0),
            nodes: nodes
                .into_iter()
                .map(|(l, p, v)| (l.into(), p, v))
                .collect(),
        }
    }

    /// Emits the chart into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let fx = self.base.begin(arena, Reveal::Custom);
        let pal = self.base.palette(theme);
        let shape: Vec<(Option<usize>, f32)> = self.nodes.iter().map(|n| (n.1, n.2)).collect();
        let spans = sunburst_spans(&shape);
        let depth = spans.iter().map(|s| s.2).max().unwrap_or(0) + 1;
        let (cx, cy) = (self.base.w * 0.5, self.base.h * 0.5);
        let outer = cx.min(cy) - 2.0;
        let hole = outer * 0.22;
        let ring = (outer - hole) / depth as f32;
        let mut root_of: Vec<usize> = (0..self.nodes.len()).collect();
        for (i, node) in self.nodes.iter().enumerate() {
            if let Some(p) = node.1.filter(|p| *p < i) {
                root_of[i] = root_of[p];
            }
        }
        let mut roots: Vec<usize> = root_of.clone();
        roots.sort_unstable();
        roots.dedup();
        let mut out = Vec::with_capacity(self.nodes.len());
        let mut hits = Vec::with_capacity(self.nodes.len());
        for (i, &(start, sweep, d)) in spans.iter().enumerate() {
            if sweep <= 1e-4 {
                continue;
            }
            let parent_sweep = self.nodes[i]
                .1
                .filter(|p| *p < i)
                .map_or(TAU, |p| spans[p].1);
            // Unfold clockwise from 12 o'clock during the entrance.
            let (start, sweep) = (-FRAC_PI_2 + (start + FRAC_PI_2) * fx.p, sweep * fx.p);
            let ri = roots.iter().position(|r| *r == root_of[i]).unwrap_or(0);
            let col: Rgba = pal[ri % pal.len()].lerp(theme.colors.surface, 0.22 * d as f32);
            let r_out = hole + ring * (d as f32 + 1.0);
            let r_in = hole + ring * d as f32;
            out.push(gpu_arc(
                arena,
                cx,
                cy,
                r_out,
                r_in / r_out,
                start,
                sweep,
                1.2,
                false,
                col,
                None,
            ));
            let full = spans[i].1;
            hits.push(
                Hit::wedge(
                    (cx, cy),
                    (r_in, r_out),
                    start,
                    sweep,
                    self.nodes[i].0.as_ref(),
                )
                .row("Share", format!("{:.1}%", full / TAU * 100.0), col)
                .row(
                    "Of parent",
                    format!("{:.1}%", full / parent_sweep.max(1e-6) * 100.0),
                    theme.colors.text_muted,
                ),
            );
        }
        self.base.finish(arena, theme, fx, out, &hits)
    }
}

/// Variable-width 100% stacked columns (column width ∝ column total).
#[derive(Debug, Clone)]
pub struct MarimekkoChart<'a> {
    base: VizBase,
    segments: Vec<Cow<'a, str>>,
    columns: Vec<(Cow<'a, str>, Vec<f32>)>,
}

viz_common!(MarimekkoChart<'a>);

impl<'a> MarimekkoChart<'a> {
    /// Creates a Marimekko chart from segment names and `(label, segment_values)` columns.
    #[must_use]
    pub fn new<S: Into<Cow<'a, str>>, L: Into<Cow<'a, str>>>(
        segments: impl IntoIterator<Item = S>,
        columns: impl IntoIterator<Item = (L, Vec<f32>)>,
    ) -> Self {
        Self {
            base: VizBase::new(360.0, 200.0),
            segments: segments.into_iter().map(Into::into).collect(),
            columns: columns.into_iter().map(|(l, v)| (l.into(), v)).collect(),
        }
    }

    /// Emits the chart into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let fx = self.base.begin(arena, Reveal::Wipe);
        let mut hits = Vec::new();
        let pal = self.base.palette(theme);
        let (top, bot) = if self.base.labels {
            (20.0, self.base.h - 18.0)
        } else {
            (2.0, self.base.h - 2.0)
        };
        let grand: f32 = self
            .columns
            .iter()
            .map(|c| c.1.iter().sum::<f32>())
            .sum::<f32>()
            .max(1e-6);
        let width = self.base.w - 2.0;
        let mut out = Vec::new();
        let mut x = 1.0;
        for (name, vals) in &self.columns {
            let total = vals.iter().sum::<f32>().max(1e-6);
            let w = width * total / grand;
            let mut y = top;
            for (si, v) in vals.iter().enumerate() {
                let h = (bot - top) * v / total;
                let fill = pal[si % pal.len()].with_alpha(0.85);
                out.push(rect(arena, x, y, w - 1.5, h - 1.5, fill, 2.0));
                let seg = self.segments.get(si).map_or("", |s| s.as_ref());
                hits.push(
                    Hit::rect(x, y, w - 1.5, h - 1.5, format!("{name} · {seg}"))
                        .num("Value", *v, fill)
                        .row("Of column", format!("{:.1}%", v / total * 100.0), fill)
                        .row(
                            "Of total",
                            format!("{:.1}%", v / grand * 100.0),
                            c.text_muted,
                        ),
                );
                if self.base.labels && w > 30.0 && h > 14.0 {
                    let txt = format!("{:.0}%", v / total * 100.0);
                    out.push(label(
                        arena,
                        x + w * 0.5,
                        y + h * 0.5,
                        txt,
                        readable_on(theme, fill),
                        Align::Center,
                    ));
                }
                y += h;
            }
            if self.base.labels {
                out.push(label(
                    arena,
                    x + w * 0.5,
                    bot + 10.0,
                    name.as_ref(),
                    c.text_muted,
                    Align::Center,
                ));
            }
            x += w;
        }
        if self.base.labels {
            let mut lx = 2.0;
            for (si, s) in self.segments.iter().enumerate() {
                out.push(dot(arena, lx + 4.0, 8.0, 4.0, pal[si % pal.len()]));
                out.push(label(
                    arena,
                    lx + 12.0,
                    8.0,
                    s.as_ref(),
                    c.text_muted,
                    Align::Start,
                ));
                lx += 26.0 + label_w(s);
            }
        }
        self.base.finish(arena, theme, fx, out, &hits)
    }
}

/// Splits `cells` across `values` with the largest-remainder method so counts sum exactly.
pub(crate) fn waffle_counts(values: &[f32], cells: usize) -> Vec<usize> {
    let total: f32 = values.iter().map(|v| v.max(0.0)).sum::<f32>().max(1e-6);
    let exact: Vec<f32> = values
        .iter()
        .map(|v| v.max(0.0) / total * cells as f32)
        .collect();
    let mut counts: Vec<usize> = exact.iter().map(|e| e.floor() as usize).collect();
    let mut rest = cells.saturating_sub(counts.iter().sum());
    let mut order: Vec<usize> = (0..values.len()).collect();
    order.sort_by(|a, b| {
        (exact[*b] - exact[*b].floor()).total_cmp(&(exact[*a] - exact[*a].floor()))
    });
    for i in order {
        if rest == 0 {
            break;
        }
        counts[i] += 1;
        rest -= 1;
    }
    counts
}

/// 10 × 10 unit grid where each cell represents 1% of the whole.
#[derive(Debug, Clone)]
pub struct WaffleChart<'a> {
    base: VizBase,
    items: Vec<(Cow<'a, str>, f32)>,
}

viz_common!(WaffleChart<'a>);

impl<'a> WaffleChart<'a> {
    /// Creates a waffle chart from `(label, value)` parts.
    #[must_use]
    pub fn new<L: Into<Cow<'a, str>>>(items: impl IntoIterator<Item = (L, f32)>) -> Self {
        Self {
            base: VizBase::new(320.0, 180.0),
            items: items.into_iter().map(|(l, v)| (l.into(), v)).collect(),
        }
    }

    /// Emits the chart into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let fx = self.base.begin(arena, Reveal::Custom);
        let pal = self.base.palette(theme);
        let values: Vec<f32> = self.items.iter().map(|i| i.1).collect();
        let counts = waffle_counts(&values, 100);
        let side = self.base.h.min(self.base.w) - 4.0;
        let cell = side / 10.0;
        // Grid and legend sit in the middle together.
        let names = self.items.iter().map(|i| label_w(&i.0)).fold(0.0, f32::max);
        let legend = if self.base.labels { names + 62.0 } else { 0.0 };
        let left = ((self.base.w - side - legend) * 0.5).max(2.0);
        let mut out = Vec::with_capacity(100 + self.items.len() * 2);
        let mut hits = Vec::with_capacity(100);
        let lit = (fx.p * 100.0).ceil() as usize;
        let mut idx = 0usize;
        for (si, n) in counts.iter().enumerate() {
            let fill = pal[si % pal.len()];
            for _ in 0..*n {
                let (col, row) = (idx / 10, idx % 10);
                let (x, y) = (left + cell * col as f32, 2.0 + cell * (9 - row) as f32);
                let tone = if idx < lit {
                    fill
                } else {
                    c.border.with_alpha(0.5)
                };
                out.push(rect(arena, x, y, cell - 2.0, cell - 2.0, tone, 2.0));
                let (name, v) = &self.items[si];
                hits.push(
                    Hit::rect(x, y, cell - 2.0, cell - 2.0, name.as_ref())
                        .num("Value", *v, fill)
                        .row("Share", format!("{n}%"), fill),
                );
                idx += 1;
            }
        }
        if self.base.labels {
            let lx = left + side + 16.0;
            for (si, ((name, _), n)) in self.items.iter().zip(&counts).enumerate() {
                let y = 12.0 + si as f32 * 18.0;
                out.push(rect(arena, lx, y - 4.0, 8.0, 8.0, pal[si % pal.len()], 2.0));
                out.push(label(
                    arena,
                    lx + 14.0,
                    y,
                    format!("{name}  {n}%"),
                    c.text_muted,
                    Align::Start,
                ));
            }
        }
        self.base.finish(arena, theme, fx, out, &hits)
    }
}
