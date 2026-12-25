use std::borrow::Cow;

use eayui_core::{Action, ActionId, EayTheme, Gradient, NodeId, Rgba, UiArena, div};

#[cfg(doc)]
use super::Chart;
use crate::BORDER_W;

/// Visual style of a [`Chart`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ChartKind {
    /// Vertical rounded bars aligned to the baseline.
    #[default]
    Bar,
    /// Side-by-side multi-series comparison bars.
    GroupedBar,
    /// Vertically stacked multi-series bars.
    StackedBar,
    /// Diverging positive/negative vertical bars around a zero baseline.
    NegativeBar,
    /// Dot-capped lollipop/sparkline stems.
    Sparkline,
    /// Anti-aliased GPU line chart (smooth, linear, or step).
    Line,
    /// Anti-aliased gradient-filled GPU area chart (smooth, linear, or step).
    Area,
    /// Stacked multi-series gradient-filled GPU area chart.
    StackedArea,
    /// Smooth spline wave curve with translucent vertical gradient wash.
    Wave,
    /// Horizontal ranked bars with category label and value readout.
    HorizontalBar,
    /// Anti-aliased GPU radial Pie chart.
    Pie,
    /// Anti-aliased GPU hollow Donut chart with optional center metric.
    Donut,
    /// Anti-aliased GPU polar Radar polygon chart.
    Radar,
    /// Anti-aliased GPU concentric Radial bar / gauge chart.
    Radial,
}

/// Curve interpolation mode for Line, Area, and Wave charts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChartCurve {
    /// Smooth Catmull-Rom spline curve.
    #[default]
    Smooth,
    /// Straight polyline segments connecting consecutive points.
    Linear,
    /// Staircase step-after horizontal/vertical segments.
    Step,
}

/// Data-point marker style for Line, Area, and Radar charts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChartDotStyle {
    /// No visible point markers.
    #[default]
    None,
    /// Solid filled circular dots matching series colour.
    Dot,
    /// Hollow ring markers with surface centre and coloured stroke.
    Ring,
    /// Solid circular dots tinted individually per data point.
    Colored,
}

/// Grid geometry for [`ChartKind::Radar`] visualizations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChartRadarGrid {
    /// Concentric polygon web rings with radial axis spokes.
    #[default]
    Polygon,
    /// Concentric filled polygon bands with radial spokes.
    PolygonFilled,
    /// Outer polygon border only (no inner rings or spokes).
    PolygonOutline,
    /// Concentric circular grid rings with radial spokes.
    Circle,
    /// Concentric circular grid rings without radial spokes.
    CircleNoLines,
    /// Filled concentric circular bands behind the radar polygon.
    CircleFilled,
    /// No background grid web.
    None,
}

/// Label placement mode for [`ChartKind::Pie`] and [`ChartKind::Donut`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChartPieLabelMode {
    /// No inline or outer labels on slices.
    #[default]
    None,
    /// Outer radial leader lines with numeric value labels.
    Outside,
    /// Outer perimeter numeric values without leader ticks.
    OutsideCustom,
    /// Category names placed directly inside each slice wedge.
    Inside,
}

/// Visual layout mode for [`ChartKind::Radial`] gauges and concentric arcs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChartRadialMode {
    /// Concentric multi-ring partial arcs on subtle circular tracks.
    #[default]
    Rings,
    /// Concentric arcs with inline series labels along the left track edge.
    RingsLabel,
    /// Concentric arcs layered over polar concentric grid circles and spokes.
    RingsGrid,
    /// Single full-circle ring gauge with bold centered KPI text.
    TextGauge,
    /// Thick partial circular shape gauge with centered KPI text.
    ShapeGauge,
    /// 180-degree semi-circle dual-segment stacked arc gauge with centered metric.
    StackedHalf,
}

/// Reading direction for charts (`Ltr` or mirrored `Rtl`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChartDirection {
    /// Standard left-to-right plot orientation.
    #[default]
    Ltr,
    /// Right-to-left mirrored axes and label alignment.
    Rtl,
}

/// Fill texture pattern applied to bar/horizontal-bar charts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChartFillPattern {
    /// Clean solid fill (default).
    #[default]
    Solid,
    /// Segmented horizontal stripe texture.
    Striped,
    /// Subtle dot-matrix texture inside the bar body.
    Dotted,
    /// Multi-stop vertical luminance gradient from bright crest to deeper base.
    Gradient,
}

/// A single labeled numeric data point for [`Chart`].
#[derive(Debug, Clone)]
pub struct ChartPoint<'a> {
    /// X-axis category or slice label (e.g. `"Jan"`, `"Chrome"`).
    pub label: Cow<'a, str>,
    /// Numeric value (non-negative via `new`, or signed via `signed`).
    pub value: f32,
    /// Optional per-point colour override (used in Pie/Donut/Mixed/Colored dots).
    pub color: Option<Rgba>,
}

impl<'a> ChartPoint<'a> {
    /// Creates a new non-negative [`ChartPoint`].
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, value: f32) -> Self {
        Self {
            label: label.into(),
            value: value.max(0.0),
            color: None,
        }
    }

    /// Creates a signed [`ChartPoint`] preserving negative values (e.g. for `NegativeBar`).
    #[must_use]
    pub fn signed(label: impl Into<Cow<'a, str>>, value: f32) -> Self {
        Self {
            label: label.into(),
            value,
            color: None,
        }
    }

    /// Overrides the colour for this individual point or slice.
    #[must_use]
    pub fn color(mut self, color: Rgba) -> Self {
        self.color = Some(color);
        self
    }
}

/// A named numeric series for multi-series [`Chart`] visualizations.
#[derive(Debug, Clone)]
pub struct ChartSeries<'a> {
    /// Series display name shown in the legend and tooltip.
    pub name: Cow<'a, str>,
    /// Series accent colour.
    pub color: Rgba,
    /// Numeric values aligned with the chart's category labels.
    pub values: Vec<f32>,
    /// Whether this series is currently hidden (toggled off via legend).
    pub hidden: bool,
    /// Optional action dispatched when this series's legend pill is clicked.
    pub on_toggle: Option<ActionId>,
}

impl<'a> ChartSeries<'a> {
    /// Creates a visible [`ChartSeries`] with `name`, `color`, and `values`.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'a, str>>,
        color: Rgba,
        values: impl IntoIterator<Item = f32>,
    ) -> Self {
        Self {
            name: name.into(),
            color,
            values: values.into_iter().map(|v| v.max(0.0)).collect(),
            hidden: false,
            on_toggle: None,
        }
    }

    /// Sets whether this series is currently hidden.
    #[must_use]
    pub fn hidden(mut self, hidden: bool) -> Self {
        self.hidden = hidden;
        self
    }

    /// Attaches a click action ID to this series's legend pill.
    #[must_use]
    pub fn on_toggle(mut self, action: impl Into<Action>) -> Self {
        self.on_toggle = Some(action.into().id());
        self
    }
}

/// Per-instance style overrides for [`Chart`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ChartStyle {
    /// Override card background colour.
    pub bg: Option<Rgba>,
    /// Override card border colour.
    pub border: Option<Rgba>,
    /// Override subtle gridline colour.
    pub grid: Option<Rgba>,
    /// Override outer corner radius in logical pixels.
    pub radius: Option<f32>,
    /// Override bar corner radius in logical pixels.
    pub bar_radius: Option<f32>,
    /// Override bar fill texture pattern.
    pub pattern: Option<ChartFillPattern>,
}

/// Fully resolved visual properties for [`Chart`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedChartStyle {
    /// Card background colour.
    pub bg: Rgba,
    /// Card border colour.
    pub border: Rgba,
    /// Gridline colour.
    pub grid: Rgba,
    /// Outer corner radius in logical pixels.
    pub radius: f32,
    /// Bar corner radius in logical pixels.
    pub bar_radius: f32,
    /// Fill pattern for bars.
    pub pattern: ChartFillPattern,
}

/// Pure style-resolution function for [`Chart`].
#[must_use]
pub fn resolve_chart_style(theme: &EayTheme, overrides: ChartStyle) -> ResolvedChartStyle {
    let c = &theme.colors;
    ResolvedChartStyle {
        bg: overrides.bg.unwrap_or(c.surface),
        border: overrides.border.unwrap_or(c.border),
        grid: overrides.grid.unwrap_or(c.border.with_alpha(0.55)),
        radius: overrides.radius.unwrap_or(theme.radius.lg),
        bar_radius: overrides.bar_radius.unwrap_or(theme.radius.sm),
        pattern: overrides.pattern.unwrap_or(ChartFillPattern::Solid),
    }
}

/// Returns the 5-step shadcn Blue chart palette (`--chart-1` .. `--chart-5`).
#[must_use]
pub fn chart_blue_palette() -> [Rgba; 5] {
    [
        Rgba::hex(0x93C5FD), // chart-1 sky-300
        Rgba::hex(0x3B82F6), // chart-2 blue-500
        Rgba::hex(0x2563EB), // chart-3 blue-600
        Rgba::hex(0x1D4ED8), // chart-4 blue-700
        Rgba::hex(0x1E40AF), // chart-5 blue-800
    ]
}

/// Normalizes `points` values into bar pixel heights within `[4.0, max_height]`.
#[must_use]
pub fn normalize_chart_heights(points: &[ChartPoint<'_>], max_height: f32) -> Vec<f32> {
    let peak = points.iter().map(|p| p.value.abs()).fold(0.0_f32, f32::max);
    let h = max_height.max(8.0);
    if peak <= f32::EPSILON {
        return vec![4.0; points.len()];
    }
    points
        .iter()
        .map(|p| ((p.value.abs() / peak) * h).max(4.0))
        .collect()
}

/// Generates smooth cosine-interpolated wave heights between `points`.
#[must_use]
pub fn interpolate_wave_samples(
    points: &[ChartPoint<'_>],
    max_height: f32,
    subdivisions: usize,
) -> Vec<(f32, usize)> {
    if points.is_empty() {
        return Vec::new();
    }
    let heights = normalize_chart_heights(points, max_height);
    if heights.len() == 1 {
        return vec![(heights[0], 0)];
    }
    let steps = subdivisions.max(2);
    let mut out = Vec::with_capacity((heights.len() - 1) * steps + 1);
    for i in 0..(heights.len() - 1) {
        let a = heights[i];
        let b = heights[i + 1];
        for s in 0..steps {
            let t = s as f32 / steps as f32;
            let mu = (1.0 - (t * std::f32::consts::PI).cos()) * 0.5;
            let h = a + (b - a) * mu;
            let owner = if t < 0.5 { i } else { i + 1 };
            out.push((h.max(4.0), owner));
        }
    }
    out.push((heights[heights.len() - 1], heights.len() - 1));
    out
}

/// Computes three round Y-axis tick values `[top, mid, 0.0]`, with `top` at or just above `peak`.
#[must_use]
pub fn compute_y_ticks(peak: f32) -> [f32; 3] {
    if peak <= f32::EPSILON {
        return [100.0, 50.0, 0.0];
    }
    let mag = 10f32.powf(peak.log10().floor());
    // Every top halves to a round number too, so the middle tick stays readable.
    let top = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 8.0]
        .into_iter()
        .map(|step| step * mag)
        .find(|top| *top >= peak * 0.999)
        .unwrap_or(10.0 * mag);
    [top, top * 0.5, 0.0]
}

/// Formats an axis tick with as many decimals as its `step` needs, so that neighbouring ticks
/// never read the same.
pub(crate) fn format_tick(value: f32, step: f32, suffix: &str) -> String {
    let (value, step, unit) = if value.abs() >= 1_000.0 {
        (value / 1_000.0, step / 1_000.0, "k")
    } else {
        (value, step, "")
    };
    let decimals = (0..4)
        .find(|d| {
            let scaled = step * 10f32.powi(*d);
            scaled >= 0.99 && (scaled - scaled.round()).abs() < 1e-2
        })
        .unwrap_or(4) as usize;
    // Sums of steps can land just beside zero.
    let value = if value.abs() < step * 1e-3 {
        0.0
    } else {
        value
    };
    format!("{value:.decimals$}{unit}{suffix}")
}

/// Formats a chart numeric value cleanly with an optional unit `suffix`.
#[must_use]
pub fn format_chart_value(value: f32, suffix: &str) -> String {
    let sign = if value < 0.0 { "-" } else { "" };
    let abs = value.abs();
    let base = if abs >= 1_000.0 {
        format!("{sign}{:.1}k", abs / 1_000.0)
    } else if (abs - abs.round()).abs() < 0.05 {
        format!("{sign}{:.0}", abs.round())
    } else {
        format!("{sign}{abs:.1}")
    };
    if suffix.is_empty() {
        base
    } else {
        format!("{base}{suffix}")
    }
}

/// Default slice colour when per-point colour is not set: the theme's `chart` palette.
pub(super) fn slice_palette_color(theme: &EayTheme, idx: usize) -> Rgba {
    let palette = theme.colors.chart;
    palette[idx % palette.len()]
}

/// Renders a single vertical bar body with the selected [`ChartFillPattern`].
pub(super) fn build_patterned_bar(
    arena: &mut UiArena,
    height: f32,
    fill: Rgba,
    hover_fill: Rgba,
    radius: f32,
    pattern: ChartFillPattern,
    border: Option<Rgba>,
) -> NodeId {
    let h = height.max(4.0);
    match pattern {
        ChartFillPattern::Solid => {
            let mut b = div()
                .w_full()
                .h(h)
                .bg(fill)
                .hover_bg(hover_fill)
                .rounded(radius);
            if let Some(bd) = border {
                b = b.border(BORDER_W, bd);
            }
            b.build(arena)
        }
        ChartFillPattern::Striped => {
            let stripe_h = 5.0_f32;
            let gap = 2.0_f32;
            let count = ((h / (stripe_h + gap)).floor() as usize).clamp(1, 200);
            let stripes: Vec<NodeId> = (0..count)
                .map(|i| {
                    let alpha = if i == 0 { 1.0 } else { 0.82 };
                    div()
                        .w_full()
                        .h(stripe_h)
                        .bg(fill.with_alpha(fill.a * alpha))
                        .rounded(1.5)
                        .build(arena)
                })
                .collect();
            let mut b = div()
                .col()
                .w_full()
                .h(h)
                .justify_end()
                .gap(gap)
                .bg(fill.with_alpha(0.14))
                .hover_bg(fill.with_alpha(0.28))
                .rounded(radius)
                .clip()
                .children(stripes);
            if let Some(bd) = border {
                b = b.border(BORDER_W, bd);
            }
            b.build(arena)
        }
        ChartFillPattern::Dotted => {
            let rows_count = ((h / 9.0).floor() as usize).clamp(1, 16);
            let dot_rows: Vec<NodeId> = (0..rows_count)
                .map(|_| {
                    let dots: Vec<NodeId> = (0..3)
                        .map(|_| {
                            div()
                                .w(3.0)
                                .h(3.0)
                                .bg(fill.with_alpha(0.95))
                                .rounded(99.0)
                                .build(arena)
                        })
                        .collect();
                    div()
                        .row()
                        .w_full()
                        .justify_center()
                        .gap(5.0)
                        .children(dots)
                        .build(arena)
                })
                .collect();
            let cap = div().w_full().h(3.0).bg(fill).build(arena);
            let mut children = Vec::with_capacity(dot_rows.len() + 1);
            children.push(cap);
            children.extend(dot_rows);
            let mut b = div()
                .col()
                .w_full()
                .h(h)
                .gap(5.0)
                .bg(fill.with_alpha(0.22))
                .hover_bg(fill.with_alpha(0.36))
                .border(BORDER_W, border.unwrap_or_else(|| fill.with_alpha(0.55)))
                .rounded(radius)
                .clip()
                .children(children);
            if let Some(bd) = border {
                b = b.border(BORDER_W, bd);
            }
            b.build(arena)
        }
        ChartFillPattern::Gradient => {
            let mut b = div()
                .w_full()
                .h(h)
                .bg_gradient(Gradient::linear(
                    180.0,
                    fill,
                    fill.with_alpha(fill.a * 0.25),
                ))
                .hover_bg(hover_fill.with_alpha(0.35))
                .rounded(radius);
            if let Some(bd) = border {
                b = b.border(BORDER_W, bd);
            }
            b.build(arena)
        }
    }
}
