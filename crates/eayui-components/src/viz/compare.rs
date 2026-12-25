//! Comparison charts: lollipop, dumbbell, slope, bump, diverging bar, and error bars.

use std::borrow::Cow;

use eayui_core::{EayTheme, NodeId, Rgba, UiArena};

use super::{
    Align, Hit, Plot, Reveal, VizBase, dot, extent, gutter, label, line, nice_scale, polyline,
    rect, ring, x_labels, y_axis,
};
use crate::chart::primitives::readable_on;
use crate::chart::types::format_tick;
use crate::format_chart_value;

fn labelled<'a, L: Into<Cow<'a, str>>, T>(
    items: impl IntoIterator<Item = (L, T)>,
) -> Vec<(Cow<'a, str>, T)> {
    items.into_iter().map(|(l, v)| (l.into(), v)).collect()
}

/// Thin stems capped with a dot, one per category.
#[derive(Debug, Clone)]
pub struct LollipopChart<'a> {
    base: VizBase,
    items: Vec<(Cow<'a, str>, f32)>,
}

viz_common!(LollipopChart<'a>);

impl<'a> LollipopChart<'a> {
    /// Creates a lollipop chart from `(label, value)` rows.
    #[must_use]
    pub fn new<L: Into<Cow<'a, str>>>(items: impl IntoIterator<Item = (L, f32)>) -> Self {
        Self {
            base: VizBase::new(360.0, 200.0),
            items: labelled(items),
        }
    }

    /// Emits the chart into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let fx = self.base.begin(arena, Reveal::Wipe);
        let (_, peak) = extent(self.items.iter().map(|i| i.1));
        let (lo, hi, step) = nice_scale(0.0, peak, 4);
        let plot = Plot::inset(&self.base, 30.0, 18.0);
        let mut out = Vec::new();
        let mut hits = Vec::with_capacity(self.items.len());
        y_axis(arena, theme, &self.base, &plot, lo, hi, step, &mut out);
        let slot = plot.w() / self.items.len().max(1) as f32;
        let col = self.base.primary(theme);
        for (i, (name, v)) in self.items.iter().enumerate() {
            let x = plot.l + slot * (i as f32 + 0.5);
            let y = plot.y(*v, lo, hi);
            out.push(line(arena, (x, plot.b), (x, y), 1.6, col.with_alpha(0.7)));
            out.push(dot(arena, x, y, 4.0, col));
            hits.push(
                Hit::rect(x - slot * 0.5, plot.t, slot, plot.h(), name.as_ref())
                    .num("Value", *v, col),
            );
        }
        x_labels(
            arena,
            theme,
            &self.base,
            &plot,
            self.items
                .iter()
                .enumerate()
                .map(|(i, it)| (plot.l + slot * (i as f32 + 0.5), it.0.as_ref())),
            &mut out,
        );
        self.base.finish(arena, theme, fx, out, &hits)
    }
}

/// Horizontal before/after comparison: two dots joined by a bar per row.
#[derive(Debug, Clone)]
pub struct DumbbellChart<'a> {
    base: VizBase,
    items: Vec<(Cow<'a, str>, (f32, f32))>,
}

viz_common!(DumbbellChart<'a>);

impl<'a> DumbbellChart<'a> {
    /// Creates a dumbbell chart from `(label, start, end)` rows.
    #[must_use]
    pub fn new<L: Into<Cow<'a, str>>>(items: impl IntoIterator<Item = (L, f32, f32)>) -> Self {
        Self {
            base: VizBase::new(360.0, 200.0),
            items: labelled(items.into_iter().map(|(l, a, b)| (l, (a, b)))),
        }
    }

    /// Emits the chart into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let fx = self.base.begin(arena, Reveal::Wipe);
        let mut hits = Vec::with_capacity(self.items.len());
        let pal = self.base.palette(theme);
        let (v0, v1) = extent(self.items.iter().flat_map(|i| [i.1.0, i.1.1]));
        let (lo, hi, step) = nice_scale(v0, v1, 4);
        let left = gutter(&self.base, self.items.iter().map(|i| i.0.as_ref()));
        let mut plot = Plot::inset(&self.base, left, 18.0);
        plot.r -= 4.0;
        let mut out = Vec::new();
        for i in 0..=((hi - lo) / step).round() as usize {
            let v = lo + step * i as f32;
            let x = plot.x(v, lo, hi);
            out.push(line(
                arena,
                (x, plot.t),
                (x, plot.b),
                1.0,
                c.border.with_alpha(0.7),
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
        let row = plot.h() / self.items.len().max(1) as f32;
        let (ca, cb) = (pal[0], pal[1 % pal.len()]);
        for (i, (name, (a, b))) in self.items.iter().enumerate() {
            let y = plot.t + row * (i as f32 + 0.5);
            let (xa, xb) = (plot.x(*a, lo, hi), plot.x(*b, lo, hi));
            out.push(line(arena, (xa, y), (xb, y), 2.5, c.border_strong));
            out.push(dot(arena, xa, y, 4.5, ca));
            out.push(dot(arena, xb, y, 4.5, cb));
            hits.push(
                Hit::rect(plot.l, y - row * 0.5, plot.w(), row, name.as_ref())
                    .num("Before", *a, ca)
                    .num("After", *b, cb)
                    .num("Change", b - a, c.text_muted),
            );
            if self.base.labels {
                let lbl = label(
                    arena,
                    plot.l - 8.0,
                    y,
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

/// Moves label positions apart until neighbours are `gap` away, without passing `bottom`.
pub(super) fn spread(ys: &mut [f32], gap: f32, bottom: f32) {
    let mut order: Vec<usize> = (0..ys.len()).collect();
    order.sort_by(|a, b| ys[*a].total_cmp(&ys[*b]));
    for w in order.windows(2) {
        ys[w[1]] = ys[w[1]].max(ys[w[0]] + gap);
    }
    let mut limit = bottom;
    for i in order.into_iter().rev() {
        ys[i] = ys[i].min(limit);
        limit = ys[i] - gap;
    }
}

/// Two-column slope graph showing how each item moved between two states.
#[derive(Debug, Clone)]
pub struct SlopeChart<'a> {
    base: VizBase,
    titles: (Cow<'a, str>, Cow<'a, str>),
    items: Vec<(Cow<'a, str>, (f32, f32))>,
}

viz_common!(SlopeChart<'a>);

impl<'a> SlopeChart<'a> {
    /// Creates a slope chart with column `titles` and `(label, before, after)` rows.
    #[must_use]
    pub fn new<L: Into<Cow<'a, str>>>(
        titles: (impl Into<Cow<'a, str>>, impl Into<Cow<'a, str>>),
        items: impl IntoIterator<Item = (L, f32, f32)>,
    ) -> Self {
        Self {
            base: VizBase::new(360.0, 200.0),
            titles: (titles.0.into(), titles.1.into()),
            items: labelled(items.into_iter().map(|(l, a, b)| (l, (a, b)))),
        }
    }

    /// Emits the chart into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let fx = self.base.begin(arena, Reveal::Rise);
        let mut hits = Vec::with_capacity(self.items.len() * 2);
        let (lo, hi) = extent(self.items.iter().flat_map(|i| [i.1.0, i.1.1]));
        let w = self.base.w;
        let (xa, xb) = (w * 0.32, w * 0.68);
        let (top, bot) = (24.0, self.base.h - 8.0);
        let y = |v: f32| bot - (v - lo) / (hi - lo).max(1e-6) * (bot - top);
        let col = self.base.primary(theme);
        let mut out = vec![
            line(arena, (xa, top - 4.0), (xa, bot + 2.0), 1.0, c.border),
            line(arena, (xb, top - 4.0), (xb, bot + 2.0), 1.0, c.border),
        ];
        if self.base.labels {
            out.push(label(
                arena,
                xa,
                8.0,
                self.titles.0.as_ref(),
                c.text,
                Align::Center,
            ));
            out.push(label(
                arena,
                xb,
                8.0,
                self.titles.1.as_ref(),
                c.text,
                Align::Center,
            ));
        }
        let mut left_y: Vec<f32> = self.items.iter().map(|i| y(i.1.0)).collect();
        let mut right_y: Vec<f32> = self.items.iter().map(|i| y(i.1.1)).collect();
        spread(&mut left_y, 12.0, bot);
        spread(&mut right_y, 12.0, bot);
        for (i, (name, (a, b))) in self.items.iter().enumerate() {
            let (ya, yb) = (y(*a), y(*b));
            let tone = if b >= a { col } else { c.text_muted };
            out.push(line(arena, (xa, ya), (xb, yb), 1.6, tone.with_alpha(0.85)));
            out.push(dot(arena, xa, ya, 3.0, tone));
            out.push(dot(arena, xb, yb, 3.0, tone));
            let pct = format!("{:+.1}%", (b - a) / a.abs().max(1e-6) * 100.0);
            for (px, py) in [(xa, ya), (xb, yb)] {
                hits.push(
                    Hit::circle(px, py, 5.0, name.as_ref())
                        .num(self.titles.0.as_ref(), *a, c.text_muted)
                        .num(self.titles.1.as_ref(), *b, tone)
                        .row("Change", pct.as_str(), tone),
                );
            }
            if self.base.labels {
                let left = format!("{name} {}", format_chart_value(*a, ""));
                let right = format!("{} {name}", format_chart_value(*b, ""));
                out.push(label(
                    arena,
                    xa - 6.0,
                    left_y[i],
                    left,
                    c.text_muted,
                    Align::End,
                ));
                out.push(label(
                    arena,
                    xb + 6.0,
                    right_y[i],
                    right,
                    c.text_muted,
                    Align::Start,
                ));
            }
        }
        self.base.finish(arena, theme, fx, out, &hits)
    }
}

/// Rank-over-time chart (`1` = top) with one line per series.
#[derive(Debug, Clone)]
pub struct BumpChart<'a> {
    base: VizBase,
    periods: Vec<Cow<'a, str>>,
    series: Vec<(Cow<'a, str>, Vec<u32>)>,
}

viz_common!(BumpChart<'a>);

impl<'a> BumpChart<'a> {
    /// Creates a bump chart from period labels and `(name, ranks)` series.
    #[must_use]
    pub fn new<P: Into<Cow<'a, str>>, L: Into<Cow<'a, str>>>(
        periods: impl IntoIterator<Item = P>,
        series: impl IntoIterator<Item = (L, Vec<u32>)>,
    ) -> Self {
        Self {
            base: VizBase::new(360.0, 200.0),
            periods: periods.into_iter().map(Into::into).collect(),
            series: labelled(series),
        }
    }

    /// Emits the chart into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let fx = self.base.begin(arena, Reveal::Wipe);
        let mut hits = Vec::new();
        let pal = self.base.palette(theme);
        let ranks = self.series.len().max(1) as f32;
        let mut plot = Plot::inset(&self.base, 26.0, 18.0);
        plot.r -= if self.base.labels { 62.0 } else { 0.0 };
        let cols = self.periods.len().max(2) as f32 - 1.0;
        let x = |i: usize| plot.l + plot.w() * i as f32 / cols;
        let y = |r: u32| plot.t + (r.max(1) as f32 - 0.5) / ranks * plot.h();
        let mut out = Vec::new();
        for (si, (name, rs)) in self.series.iter().enumerate() {
            let col = pal[si % pal.len()];
            let pts: Vec<(f32, f32)> = rs.iter().enumerate().map(|(i, r)| (x(i), y(*r))).collect();
            polyline(arena, &pts, 2.2, col, &mut out);
            for (i, (p, r)) in pts.iter().zip(rs).enumerate() {
                out.push(ring(arena, p.0, p.1, 4.0, col, c.surface));
                let period = self.periods.get(i).map_or("", |s| s.as_ref());
                hits.push(Hit::circle(p.0, p.1, 4.0, name.as_ref()).row(
                    period,
                    format!("#{r}"),
                    col,
                ));
            }
            if self.base.labels
                && let Some(last) = pts.last()
            {
                out.push(label(
                    arena,
                    last.0 + 9.0,
                    last.1,
                    name.as_ref(),
                    col,
                    Align::Start,
                ));
            }
        }
        if self.base.labels {
            for r in 1..=self.series.len() as u32 {
                let txt = format!("#{r}");
                out.push(label(
                    arena,
                    plot.l - 10.0,
                    y(r),
                    txt,
                    c.text_muted,
                    Align::End,
                ));
            }
        }
        x_labels(
            arena,
            theme,
            &self.base,
            &plot,
            self.periods
                .iter()
                .enumerate()
                .map(|(i, p)| (x(i), p.as_ref())),
            &mut out,
        );
        self.base.finish(arena, theme, fx, out, &hits)
    }
}

/// Centred stacked bars for Likert-style scales (negative left, positive right).
#[derive(Debug, Clone)]
pub struct DivergingBarChart<'a> {
    base: VizBase,
    rows: Vec<(Cow<'a, str>, Vec<f32>)>,
}

viz_common!(DivergingBarChart<'a>);

impl<'a> DivergingBarChart<'a> {
    /// Creates a diverging chart from `(label, segments)` rows. Segments before the
    /// midpoint sit left of zero; an odd middle segment straddles zero.
    #[must_use]
    pub fn new<L: Into<Cow<'a, str>>>(rows: impl IntoIterator<Item = (L, Vec<f32>)>) -> Self {
        Self {
            base: VizBase::new(360.0, 200.0),
            rows: labelled(rows),
        }
    }

    fn tone(theme: &EayTheme, primary: Rgba, i: usize, n: usize) -> Rgba {
        let mid = (n as f32 - 1.0) * 0.5;
        let d = (i as f32 - mid) / mid.max(1.0);
        if d.abs() < 1e-3 {
            theme.colors.border_strong
        } else if d < 0.0 {
            theme.colors.danger.with_alpha(0.45 + 0.5 * -d)
        } else {
            primary.with_alpha(0.45 + 0.5 * d)
        }
    }

    /// Emits the chart into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let fx = self.base.begin(arena, Reveal::Wipe);
        let mut hits = Vec::with_capacity(self.rows.len());
        let primary = self.base.primary(theme);
        let split = |v: &[f32]| {
            let half = v.len() / 2;
            let centre = if v.len() % 2 == 1 { v[half] * 0.5 } else { 0.0 };
            (
                v[..half].iter().sum::<f32>() + centre,
                v[v.len().div_ceil(2)..].iter().sum::<f32>() + centre,
            )
        };
        let reach = self
            .rows
            .iter()
            .map(|r| {
                let (l, rr) = split(&r.1);
                l.max(rr)
            })
            .fold(1.0f32, f32::max);
        let left = gutter(&self.base, self.rows.iter().map(|r| r.0.as_ref()));
        let mut plot = Plot::inset(&self.base, left, 18.0);
        plot.r -= 4.0;
        let zero = (plot.l + plot.r) * 0.5;
        let scale = plot.w() * 0.5 / reach;
        let mut out = vec![line(
            arena,
            (zero, plot.t),
            (zero, plot.b),
            1.0,
            c.border_strong,
        )];
        let row_h = plot.h() / self.rows.len().max(1) as f32;
        for (ri, (name, segs)) in self.rows.iter().enumerate() {
            let y = plot.t + row_h * ri as f32 + row_h * 0.18;
            let h = row_h * 0.64;
            let hit = Hit::rect(plot.l, y, plot.w(), h, name.as_ref());
            hits.push(segs.iter().enumerate().fold(hit, |hit, (i, v)| {
                hit.row(
                    format!("Level {}", i + 1),
                    format!("{v:.0}%"),
                    Self::tone(theme, primary, i, segs.len()),
                )
            }));
            let (left, _) = split(segs);
            let mut x = zero - left * scale;
            for (i, v) in segs.iter().enumerate() {
                let w = v * scale;
                let tone = Self::tone(theme, primary, i, segs.len());
                out.push(rect(arena, x, y, w - 1.0, h, tone, 2.0));
                if self.base.labels && w > 26.0 {
                    let txt = format!("{v:.0}%");
                    out.push(label(
                        arena,
                        x + w * 0.5,
                        y + h * 0.5,
                        txt,
                        readable_on(theme, tone),
                        Align::Center,
                    ));
                }
                x += w;
            }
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
        self.base.finish(arena, theme, fx, out, &hits)
    }
}

/// Mean markers with low/high whiskers (confidence or min–max intervals).
#[derive(Debug, Clone)]
pub struct ErrorBarChart<'a> {
    base: VizBase,
    items: Vec<(Cow<'a, str>, (f32, f32, f32))>,
}

viz_common!(ErrorBarChart<'a>);

impl<'a> ErrorBarChart<'a> {
    /// Creates an error-bar chart from `(label, mean, low, high)` rows.
    #[must_use]
    pub fn new<L: Into<Cow<'a, str>>>(items: impl IntoIterator<Item = (L, f32, f32, f32)>) -> Self {
        Self {
            base: VizBase::new(360.0, 200.0),
            items: labelled(items.into_iter().map(|(l, m, a, b)| (l, (m, a, b)))),
        }
    }

    /// Emits the chart into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let fx = self.base.begin(arena, Reveal::Wipe);
        let (v0, v1) = extent(self.items.iter().flat_map(|i| [i.1.1, i.1.2]));
        let (lo, hi, step) = nice_scale(v0, v1, 4);
        let plot = Plot::inset(&self.base, 32.0, 18.0);
        let mut out = Vec::new();
        let mut hits = Vec::with_capacity(self.items.len());
        y_axis(arena, theme, &self.base, &plot, lo, hi, step, &mut out);
        let slot = plot.w() / self.items.len().max(1) as f32;
        let col = self.base.primary(theme);
        for (i, (name, (m, a, b))) in self.items.iter().enumerate() {
            let x = plot.l + slot * (i as f32 + 0.5);
            let (ya, yb) = (plot.y(*a, lo, hi), plot.y(*b, lo, hi));
            hits.push(
                Hit::rect(x - slot * 0.5, plot.t, slot, plot.h(), name.as_ref())
                    .num("Mean", *m, col)
                    .num("Low", *a, theme.colors.text_muted)
                    .num("High", *b, theme.colors.text_muted),
            );
            out.push(line(arena, (x, ya), (x, yb), 1.4, col.with_alpha(0.8)));
            out.push(line(
                arena,
                (x - 5.0, ya),
                (x + 5.0, ya),
                1.4,
                col.with_alpha(0.8),
            ));
            out.push(line(
                arena,
                (x - 5.0, yb),
                (x + 5.0, yb),
                1.4,
                col.with_alpha(0.8),
            ));
            out.push(ring(
                arena,
                x,
                plot.y(*m, lo, hi),
                3.8,
                col,
                theme.colors.surface,
            ));
        }
        x_labels(
            arena,
            theme,
            &self.base,
            &plot,
            self.items
                .iter()
                .enumerate()
                .map(|(i, it)| (plot.l + slot * (i as f32 + 0.5), it.0.as_ref())),
            &mut out,
        );
        self.base.finish(arena, theme, fx, out, &hits)
    }
}
