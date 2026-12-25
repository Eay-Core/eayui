//! Extended pure-GPU visualizations: comparison, distribution, density, financial,
//! hierarchical, and flow charts.
//!
//! Every chart is a Builder that renders into a fixed `size(width, height)` box using
//! the same anti-aliased SDF primitives as [`crate::Chart`] (lines, arcs, triangles,
//! rounded rects), so they behave identically on native and WebAssembly.

use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div, text, text_no_wrap};

use crate::chart::primitives::{gpu_line, gpu_triangle};
use crate::chart::types::format_tick;

/// Generates the shared `size`, `colors`, and `show_labels` builder methods.
macro_rules! viz_common {
    ($name:ident $(<$lt:lifetime>)?) => {
        impl$(<$lt>)? $name$(<$lt>)? {
            /// Sets the plot size in logical pixels.
            #[must_use]
            pub fn size(mut self, width: f32, height: f32) -> Self {
                self.base.w = width.max(60.0);
                self.base.h = height.max(40.0);
                self
            }

            /// Overrides the colour palette (the first colour is the primary series colour).
            #[must_use]
            pub fn colors(mut self, colors: impl IntoIterator<Item = eayui_core::Rgba>) -> Self {
                self.base.colors = colors.into_iter().collect();
                self
            }

            /// Toggles axis, category, and value labels (default `true`).
            #[must_use]
            pub fn show_labels(mut self, show: bool) -> Self {
                self.base.labels = show;
                self
            }

            /// Stable identity for entrance and hover state (auto-assigned in build order when unset).
            ///
            /// Changing the id replays the entrance animation.
            #[must_use]
            pub fn id(mut self, id: u64) -> Self {
                self.base.id = Some(id);
                self
            }

            /// Plays the entrance animation on first render (default `true`).
            #[must_use]
            pub fn animate(mut self, animate: bool) -> Self {
                self.base.animate = animate;
                self
            }

            /// Enables hover tooltips; when unset follows `UiArena::chart_tooltips_enabled`.
            #[must_use]
            pub fn show_tooltip(mut self, show: bool) -> Self {
                self.base.tooltip = Some(show);
                self
            }
        }
    };
}

mod business;
mod calendar;
mod cartesian;
mod compare;
mod density;
mod distribution;
mod flow;
mod hierarchy;
mod interact;
mod layout;
mod stats;
#[cfg(test)]
mod tests;

pub use business::{CandlestickChart, FunnelChart, GanttChart, GaugeChart};
pub use calendar::{CalendarHeatmap, Weekday};
pub use cartesian::{ComposedChart, EcdfChart, HistogramChart, ScatterChart, WaterfallChart};
pub use compare::{
    BumpChart, DivergingBarChart, DumbbellChart, ErrorBarChart, LollipopChart, SlopeChart,
};
pub use density::{DensityChart, HeatmapChart, HexbinChart, VectorFieldChart};
pub use distribution::{BeeswarmChart, BoxPlot, RidgelinePlot, ViolinPlot};
pub use flow::{NetworkChart, SankeyChart, StreamChart, TreeChart};
pub use hierarchy::{MarimekkoChart, SunburstChart, WaffleChart};
pub(crate) use interact::{Hit, Reveal};

/// Font size for axis and data labels.
pub(crate) const LABEL: f32 = 10.0;

/// Estimated width of a [`label`] in logical pixels, on the generous side.
pub(crate) fn label_w(s: &str) -> f32 {
    s.chars().count() as f32 * LABEL * 0.56
}

/// Left margin that fits the longest of `names`, at most 40% of the chart.
pub(crate) fn gutter<'s>(base: &VizBase, names: impl IntoIterator<Item = &'s str>) -> f32 {
    let longest = names.into_iter().map(label_w).fold(0.0, f32::max);
    (longest + 14.0).clamp(28.0, (base.w * 0.4).max(28.0))
}

/// Size, palette, and label settings shared by every `viz` chart.
#[derive(Debug, Clone)]
pub(crate) struct VizBase {
    pub(crate) w: f32,
    pub(crate) h: f32,
    pub(crate) colors: Vec<Rgba>,
    pub(crate) labels: bool,
    pub(crate) id: Option<u64>,
    pub(crate) animate: bool,
    pub(crate) tooltip: Option<bool>,
}

impl VizBase {
    pub(crate) const fn new(w: f32, h: f32) -> Self {
        Self {
            w,
            h,
            colors: Vec::new(),
            labels: true,
            id: None,
            animate: true,
            tooltip: None,
        }
    }

    /// Custom colours, or the theme's 5-stop chart palette.
    pub(crate) fn palette(&self, theme: &EayTheme) -> Vec<Rgba> {
        if !self.colors.is_empty() {
            return self.colors.clone();
        }
        theme.colors.chart.to_vec()
    }

    /// First custom colour, or the theme's first chart colour.
    pub(crate) fn primary(&self, theme: &EayTheme) -> Rgba {
        self.colors
            .first()
            .copied()
            .unwrap_or(theme.colors.chart[0])
    }
}

/// Inner plotting rectangle (after axis-label margins) with linear value mapping.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Plot {
    pub(crate) l: f32,
    pub(crate) t: f32,
    pub(crate) r: f32,
    pub(crate) b: f32,
}

impl Plot {
    /// Reserves `left` / `bottom` margins for labels (a small pad when labels are off).
    pub(crate) fn inset(base: &VizBase, left: f32, bottom: f32) -> Self {
        let (l, b) = if base.labels {
            (left, bottom)
        } else {
            (4.0, 4.0)
        };
        Self {
            l,
            t: 6.0,
            r: base.w - 6.0,
            b: base.h - b,
        }
    }

    pub(crate) fn w(&self) -> f32 {
        (self.r - self.l).max(1.0)
    }

    pub(crate) fn h(&self) -> f32 {
        (self.b - self.t).max(1.0)
    }

    pub(crate) fn x(&self, v: f32, lo: f32, hi: f32) -> f32 {
        self.l + (v - lo) / (hi - lo).max(1e-6) * self.w()
    }

    pub(crate) fn y(&self, v: f32, lo: f32, hi: f32) -> f32 {
        self.b - (v - lo) / (hi - lo).max(1e-6) * self.h()
    }
}

/// Rounds `lo..hi` outward to a "nice" 1/2/2.5/5 × 10ⁿ step; returns `(lo, hi, step)`.
pub(crate) fn nice_scale(lo: f32, hi: f32, ticks: usize) -> (f32, f32, f32) {
    let (lo, hi) = if (hi - lo).abs() < 1e-6 {
        (lo - 1.0, hi + 1.0)
    } else {
        (lo.min(hi), lo.max(hi))
    };
    let raw = (hi - lo) / ticks.max(1) as f32;
    let mag = 10f32.powf(raw.log10().floor());
    let norm = raw / mag;
    let step = mag
        * if norm <= 1.0 {
            1.0
        } else if norm <= 2.0 {
            2.0
        } else if norm <= 2.5 {
            2.5
        } else if norm <= 5.0 {
            5.0
        } else {
            10.0
        };
    ((lo / step).floor() * step, (hi / step).ceil() * step, step)
}

/// Horizontal label anchor relative to the given `x`.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Align {
    Start,
    Center,
    End,
}

/// Single-line label vertically centred on `y` and anchored at `x`.
pub(crate) fn label(
    arena: &mut UiArena,
    x: f32,
    y: f32,
    content: impl Into<String>,
    color: Rgba,
    align: Align,
) -> NodeId {
    const BOX_W: f32 = 140.0;
    let node = text(arena, content, color, LABEL);
    let node = text_no_wrap(arena, node);
    let (left, row) = match align {
        Align::Start => (x, div().row()),
        Align::Center => (x - BOX_W * 0.5, div().row().justify_center()),
        Align::End => (x - BOX_W, div().row().justify_end()),
    };
    row.absolute()
        .inset(Some(y - LABEL), None, None, Some(left))
        .w(BOX_W)
        .h(LABEL * 2.0)
        .items_center()
        .child(node)
        .build(arena)
}

pub(crate) fn rect(
    arena: &mut UiArena,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    color: Rgba,
    radius: f32,
) -> NodeId {
    let (x, w) = if w < 0.0 { (x + w, -w) } else { (x, w) };
    let (y, h) = if h < 0.0 { (y + h, -h) } else { (y, h) };
    div()
        .absolute()
        .inset(Some(y), None, None, Some(x))
        .w(w.max(0.5))
        .h(h.max(0.5))
        .bg(color)
        .rounded(radius.min(w * 0.5).min(h * 0.5).max(0.0))
        .build(arena)
}

pub(crate) fn dot(arena: &mut UiArena, cx: f32, cy: f32, r: f32, color: Rgba) -> NodeId {
    rect(arena, cx - r, cy - r, r * 2.0, r * 2.0, color, r)
}

/// Hollow ring marker: `fill` centre with a `color` stroke.
pub(crate) fn ring(
    arena: &mut UiArena,
    cx: f32,
    cy: f32,
    r: f32,
    color: Rgba,
    fill: Rgba,
) -> NodeId {
    div()
        .absolute()
        .inset(Some(cy - r), None, None, Some(cx - r))
        .w(r * 2.0)
        .h(r * 2.0)
        .rounded(r)
        .bg(fill)
        .border(1.5, color)
        .build(arena)
}

pub(crate) fn line(
    arena: &mut UiArena,
    a: (f32, f32),
    b: (f32, f32),
    thickness: f32,
    color: Rgba,
) -> NodeId {
    gpu_line(arena, a.0, a.1, b.0, b.1, thickness, 0.0, color)
}

pub(crate) fn polyline(
    arena: &mut UiArena,
    pts: &[(f32, f32)],
    thickness: f32,
    color: Rgba,
    out: &mut Vec<NodeId>,
) {
    for w in pts.windows(2) {
        out.push(line(arena, w[0], w[1], thickness, color));
    }
}

/// Filled ribbon between two equally long polylines `a` and `b` (two triangles per step).
pub(crate) fn band(
    arena: &mut UiArena,
    a: &[(f32, f32)],
    b: &[(f32, f32)],
    color: Rgba,
    out: &mut Vec<NodeId>,
) {
    // Opaque triangles reach a little over their neighbours, which hides the seams between their
    // soft edges. On transparent ones the overlap would show, and the seams hardly do.
    let grow: f32 = if color.a >= 1.0 { 0.6 } else { 0.0 };
    let mut add = |t: [(f32, f32); 3]| {
        let mid_x = (t[0].0 + t[1].0 + t[2].0) / 3.0;
        let mid_y = (t[0].1 + t[1].1 + t[2].1) / 3.0;
        let [p, q, r] =
            t.map(|(x, y)| (x + grow.copysign(x - mid_x), y + grow.copysign(y - mid_y)));
        out.push(gpu_triangle(arena, p, q, r, color));
    };
    for i in 0..a.len().min(b.len()).saturating_sub(1) {
        add([a[i], a[i + 1], b[i + 1]]);
        add([a[i], b[i + 1], b[i]]);
    }
}

/// Faint horizontal gridlines with left value labels for a `lo..=hi` scale.
#[allow(clippy::too_many_arguments)]
pub(crate) fn y_axis(
    arena: &mut UiArena,
    theme: &EayTheme,
    base: &VizBase,
    plot: &Plot,
    lo: f32,
    hi: f32,
    step: f32,
    out: &mut Vec<NodeId>,
) {
    let c = &theme.colors;
    let count = ((hi - lo) / step.max(1e-6)).round() as usize;
    for i in 0..=count.min(12) {
        let v = lo + step * i as f32;
        let y = plot.y(v, lo, hi);
        out.push(line(
            arena,
            (plot.l, y),
            (plot.r, y),
            1.0,
            c.border.with_alpha(0.7),
        ));
        if base.labels {
            let txt = format_tick(v, step, "");
            out.push(label(arena, plot.l - 6.0, y, txt, c.text_muted, Align::End));
        }
    }
}

/// Category labels centred under `plot` at the given x positions.
pub(crate) fn x_labels<'s>(
    arena: &mut UiArena,
    theme: &EayTheme,
    base: &VizBase,
    plot: &Plot,
    items: impl IntoIterator<Item = (f32, &'s str)>,
    out: &mut Vec<NodeId>,
) {
    if !base.labels {
        return;
    }
    let y = plot.b + 10.0;
    for (x, s) in items {
        out.push(label(
            arena,
            x,
            y,
            s,
            theme.colors.text_muted,
            Align::Center,
        ));
    }
}

/// Min / max of finite values, or `(0, 1)` when empty.
pub(crate) fn extent(values: impl IntoIterator<Item = f32>) -> (f32, f32) {
    let (lo, hi) = values
        .into_iter()
        .filter(|v| v.is_finite())
        .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), v| {
            (lo.min(v), hi.max(v))
        });
    if lo.is_finite() { (lo, hi) } else { (0.0, 1.0) }
}
