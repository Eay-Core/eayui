//! Pure-GPU SDF [`Chart`] supporting Bar, GroupedBar, Line, Area, Wave,
//! Sparkline, HorizontalBar, Pie, and Donut visualizations with customizable
//! fill patterns (`Solid`, `Striped`, `Dotted`, `Gradient`), spawn/hover
//! animations, Y-axis gridlines, interactive legend toggles, and live readouts.

use std::borrow::Cow;
use std::f32::consts::TAU;

use eayui_core::{
    ActionId, EayTheme, NodeId, Rgba, UiArena, div, text, text_bold, text_medium, text_mono,
    text_semibold,
};

use crate::BORDER_W;

/// Visual style of a [`Chart`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChartKind {
    /// Vertical rounded bars aligned to the baseline.
    #[default]
    Bar,
    /// Side-by-side multi-series comparison bars.
    GroupedBar,
    /// Dot-capped lollipop/sparkline stems.
    Sparkline,
    /// Connected line-trend dots with subtle shaded area wash.
    Line,
    /// Shaded area columns with crisp top stroke and point markers.
    Area,
    /// Smooth cosine-interpolated wave curve with layered translucent wash.
    Wave,
    /// Horizontal ranked bars with category label and right-aligned value.
    HorizontalBar,
    /// Radial segmented Pie chart with interactive slice legend.
    Pie,
    /// Hollow radial Donut chart with center KPI readout and slice legend.
    Donut,
}

/// Fill texture pattern applied to bar/area/horizontal-bar charts.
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
    /// Numeric value (`>= 0.0`).
    pub value: f32,
    /// Optional per-point colour override (used in Pie/Donut or custom bars).
    pub color: Option<Rgba>,
}

impl<'a> ChartPoint<'a> {
    /// Creates a new [`ChartPoint`].
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, value: f32) -> Self {
        Self {
            label: label.into(),
            value: value.max(0.0),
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
    /// Series display name shown in the legend and selection readout.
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
    pub fn on_toggle(mut self, action: ActionId) -> Self {
        self.on_toggle = Some(action);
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

/// Normalizes `points` values into bar pixel heights within `[4.0, max_height]`.
#[must_use]
pub fn normalize_chart_heights(points: &[ChartPoint<'_>], max_height: f32) -> Vec<f32> {
    let peak = points.iter().map(|p| p.value).fold(0.0_f32, f32::max);
    let h = max_height.max(8.0);
    if peak <= f32::EPSILON {
        return vec![4.0; points.len()];
    }
    points
        .iter()
        .map(|p| ((p.value / peak) * h).max(4.0))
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

/// Computes three clean Y-axis tick values `[top, mid, 0.0]` for `peak`.
#[must_use]
pub fn compute_y_ticks(peak: f32) -> [f32; 3] {
    if peak <= f32::EPSILON {
        return [100.0, 50.0, 0.0];
    }
    let top = peak.ceil();
    [top, (top * 0.5).round(), 0.0]
}

/// Formats a chart numeric value cleanly with an optional unit `suffix`.
#[must_use]
pub fn format_chart_value(value: f32, suffix: &str) -> String {
    let base = if value >= 1_000.0 {
        format!("{:.1}k", value / 1_000.0)
    } else if (value - value.round()).abs() < 0.05 {
        format!("{:.0}", value.round())
    } else {
        format!("{value:.1}")
    };
    if suffix.is_empty() {
        base
    } else {
        format!("{base}{suffix}")
    }
}

/// Default semantic palette for Pie / Donut slices when per-point colour is not set.
fn slice_palette_color(theme: &EayTheme, idx: usize) -> Rgba {
    let c = &theme.colors;
    let palette = [
        c.accent,
        c.success,
        c.warning,
        c.danger,
        Rgba::hex(0x6366F1), // indigo
        Rgba::hex(0x14B8A6), // teal
    ];
    palette[idx % palette.len()]
}

/// Renders a single vertical bar body with the selected [`ChartFillPattern`].
fn build_patterned_bar(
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
            let count = ((h / (stripe_h + gap)).floor() as usize).clamp(1, 24);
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
            let bands = 5usize;
            let band_h = (h / bands as f32).max(2.0);
            let stops: Vec<NodeId> = (0..bands)
                .map(|i| {
                    let t = i as f32 / (bands - 1) as f32;
                    let alpha = (1.0 - t * 0.65).clamp(0.25, 1.0);
                    div()
                        .w_full()
                        .h(band_h)
                        .bg(fill.with_alpha(fill.a * alpha))
                        .build(arena)
                })
                .collect();
            let mut b = div()
                .col()
                .w_full()
                .h(h)
                .hover_bg(hover_fill.with_alpha(0.35))
                .rounded(radius)
                .clip()
                .children(stops);
            if let Some(bd) = border {
                b = b.border(BORDER_W, bd);
            }
            b.build(arena)
        }
    }
}

/// Pure-GPU chart supporting single- and multi-series Bar, GroupedBar, Line,
/// Area, Wave, Sparkline, HorizontalBar, Pie, and Donut visualizations.
#[derive(Debug, Clone)]
pub struct Chart<'a> {
    points: Vec<ChartPoint<'a>>,
    categories: Vec<Cow<'a, str>>,
    series: Vec<ChartSeries<'a>>,
    kind: ChartKind,
    pattern: Option<ChartFillPattern>,
    anim_id: Option<u64>,
    animate: bool,
    width: f32,
    height: f32,
    bar_color: Option<Rgba>,
    title: Option<Cow<'a, str>>,
    subtitle: Option<Cow<'a, str>>,
    value_suffix: Cow<'a, str>,
    show_grid: bool,
    show_values: bool,
    show_legend: Option<bool>,
    selected: Option<usize>,
    on_select_base: Option<ActionId>,
    style: ChartStyle,
}

impl<'a> Chart<'a> {
    /// Creates a new single-series [`Chart`] from `points`.
    #[must_use]
    pub fn new(points: impl IntoIterator<Item = ChartPoint<'a>>) -> Self {
        Self {
            points: points.into_iter().collect(),
            categories: Vec::new(),
            series: Vec::new(),
            kind: ChartKind::Bar,
            pattern: None,
            anim_id: None,
            animate: true,
            width: 360.0,
            height: 120.0,
            bar_color: None,
            title: None,
            subtitle: None,
            value_suffix: Cow::Borrowed(""),
            show_grid: true,
            show_values: false,
            show_legend: None,
            selected: None,
            on_select_base: None,
            style: ChartStyle::default(),
        }
    }

    /// Creates a multi-series [`Chart`] with shared `categories` and named `series`.
    #[must_use]
    pub fn multi_series<C, S>(
        categories: impl IntoIterator<Item = C>,
        series: impl IntoIterator<Item = S>,
    ) -> Self
    where
        C: Into<Cow<'a, str>>,
        S: Into<ChartSeries<'a>>,
    {
        Self {
            points: Vec::new(),
            categories: categories.into_iter().map(Into::into).collect(),
            series: series.into_iter().map(Into::into).collect(),
            kind: ChartKind::GroupedBar,
            pattern: None,
            anim_id: None,
            animate: true,
            width: 420.0,
            height: 140.0,
            bar_color: None,
            title: None,
            subtitle: None,
            value_suffix: Cow::Borrowed(""),
            show_grid: true,
            show_values: false,
            show_legend: Some(true),
            selected: None,
            on_select_base: None,
            style: ChartStyle::default(),
        }
    }

    /// Sets the chart kind (`Bar`, `GroupedBar`, `Line`, `Area`, `Wave`, `Sparkline`, `HorizontalBar`, `Pie`, `Donut`).
    #[must_use]
    pub fn kind(mut self, kind: ChartKind) -> Self {
        self.kind = kind;
        self
    }

    /// Sets the fill texture pattern (`Solid`, `Striped`, `Dotted`, `Gradient`).
    #[must_use]
    pub fn pattern(mut self, pattern: ChartFillPattern) -> Self {
        self.pattern = Some(pattern);
        self
    }

    /// Assigns a stable animation ID enabling smooth spawn-in transitions.
    #[must_use]
    pub fn id(mut self, id: u64) -> Self {
        self.anim_id = Some(id);
        self
    }

    /// Enables or disables spawn entrance animation (default `true` when `id` is set).
    #[must_use]
    pub fn animate(mut self, animate: bool) -> Self {
        self.animate = animate;
        self
    }

    /// Sets plot dimensions in logical pixels.
    #[must_use]
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = width.max(120.0);
        self.height = height.max(48.0);
        self
    }

    /// Sets an optional title above the chart.
    #[must_use]
    pub fn title(mut self, title: impl Into<Cow<'a, str>>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets an optional subtitle beneath the chart title.
    #[must_use]
    pub fn subtitle(mut self, subtitle: impl Into<Cow<'a, str>>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Overrides the single-series accent colour.
    #[must_use]
    pub fn color(mut self, color: Rgba) -> Self {
        self.bar_color = Some(color);
        self
    }

    /// Appends a unit suffix to formatted tick and readout values (e.g. `"k"`, `" ms"`, `"%"`).
    #[must_use]
    pub fn value_suffix(mut self, suffix: impl Into<Cow<'a, str>>) -> Self {
        self.value_suffix = suffix.into();
        self
    }

    /// Toggles Y-axis ticks and horizontal reference gridlines (default `true`).
    #[must_use]
    pub fn show_grid(mut self, show: bool) -> Self {
        self.show_grid = show;
        self
    }

    /// Toggles compact numeric labels above each bar/point (default `false`).
    #[must_use]
    pub fn show_values(mut self, show: bool) -> Self {
        self.show_values = show;
        self
    }

    /// Explicitly shows or hides the interactive series legend.
    #[must_use]
    pub fn show_legend(mut self, show: bool) -> Self {
        self.show_legend = Some(show);
        self
    }

    /// Highlights category/slice index `selected` and displays its readout pill in the header.
    #[must_use]
    pub fn selected(mut self, selected: Option<usize>) -> Self {
        self.selected = selected;
        self
    }

    /// Enables click-to-select on each category/slice (`base + index`).
    #[must_use]
    pub fn on_select_base(mut self, base: ActionId) -> Self {
        self.on_select_base = Some(base);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: ChartStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the chart into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let mut s = resolve_chart_style(theme, self.style);
        if let Some(p) = self.pattern {
            s.pattern = p;
        }
        let fill = self.bar_color.unwrap_or(c.accent);
        let suffix = self.value_suffix.as_ref();
        let is_multi = !self.series.is_empty();

        // Smooth spawn animation factor (0.0 -> 1.0) keyed by chart ID.
        let spawn_t = if self.animate
            && let Some(id) = self.anim_id
        {
            arena.animate_from(0x4348_0000_0000_0000 ^ id, 0.05, 1.0)
        } else {
            1.0
        };

        // Header readout pill
        let readout_text = self.selected.and_then(|idx| {
            if is_multi {
                let cat = self.categories.get(idx)?;
                let parts: Vec<String> = self
                    .series
                    .iter()
                    .filter(|ser| !ser.hidden)
                    .map(|ser| {
                        let v = ser.values.get(idx).copied().unwrap_or(0.0);
                        format!("{} {}", ser.name, format_chart_value(v, suffix))
                    })
                    .collect();
                if parts.is_empty() {
                    None
                } else {
                    Some(format!("{cat} · {}", parts.join("  |  ")))
                }
            } else {
                let pt = self.points.get(idx)?;
                Some(format!(
                    "{} · {}",
                    pt.label,
                    format_chart_value(pt.value, suffix)
                ))
            }
        });

        let mut wrapper_children: Vec<NodeId> = Vec::new();

        if self.title.is_some() || self.subtitle.is_some() || readout_text.is_some() {
            let mut left_col = Vec::new();
            if let Some(ref ttl) = self.title {
                left_col.push(text_semibold(
                    arena,
                    ttl.as_ref(),
                    c.text,
                    theme.type_scale.small,
                ));
            }
            if let Some(ref sub) = self.subtitle {
                left_col.push(text(
                    arena,
                    sub.as_ref(),
                    c.text_muted,
                    theme.type_scale.caption,
                ));
            }
            let title_group = div().col().gap(2.0).children(left_col).build(arena);

            let mut hdr_row = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(theme.space.sm)
                .child(title_group);

            if let Some(readout) = readout_text {
                let pill_txt = text_mono(arena, readout, c.text, theme.type_scale.caption);
                let pill = div()
                    .row()
                    .items_center()
                    .px(theme.space.sm)
                    .py(3.0)
                    .bg(c.elevated)
                    .border(BORDER_W, c.border_strong)
                    .rounded(theme.radius.sm)
                    .child(pill_txt)
                    .build(arena);
                hdr_row = hdr_row.child(pill);
            }
            wrapper_children.push(hdr_row.build(arena));
        }

        // Interactive Legend for multi-series charts
        let show_legend = self.show_legend.unwrap_or(is_multi);
        if show_legend && is_multi {
            let pills: Vec<NodeId> = self
                .series
                .iter()
                .map(|ser| {
                    let dot_color = if ser.hidden {
                        c.border_strong
                    } else {
                        ser.color
                    };
                    let txt_color = if ser.hidden {
                        c.text_muted
                    } else {
                        c.text_secondary
                    };
                    let swatch = div()
                        .w(8.0)
                        .h(8.0)
                        .bg(dot_color)
                        .rounded(theme.radius.full)
                        .build(arena);
                    let lbl = text_medium(
                        arena,
                        ser.name.as_ref(),
                        txt_color,
                        theme.type_scale.caption,
                    );
                    let mut pill = div()
                        .row()
                        .items_center()
                        .gap(6.0)
                        .px(theme.space.sm)
                        .py(3.0)
                        .bg(if ser.hidden { c.canvas } else { c.elevated })
                        .border(BORDER_W, c.border)
                        .rounded(theme.radius.full)
                        .hover_bg(c.hover)
                        .children([swatch, lbl]);
                    if let Some(act) = ser.on_toggle {
                        pill = pill.on_click(act);
                    }
                    pill.build(arena)
                })
                .collect();
            wrapper_children.push(
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .gap(theme.space.xs)
                    .children(pills)
                    .build(arena),
            );
        }

        // Plot body dispatch
        let plot_node = match self.kind {
            ChartKind::HorizontalBar => {
                self.build_horizontal_bars(arena, theme, &s, fill, suffix, spawn_t)
            }
            ChartKind::Pie => self.build_radial_chart(arena, theme, false, suffix, spawn_t),
            ChartKind::Donut => self.build_radial_chart(arena, theme, true, suffix, spawn_t),
            ChartKind::Wave => self.build_wave_plot(arena, theme, &s, fill, suffix, spawn_t),
            _ if is_multi => self.build_multi_series_plot(arena, theme, &s, suffix, spawn_t),
            _ => self.build_single_series_plot(arena, theme, &s, fill, suffix, spawn_t),
        };
        wrapper_children.push(plot_node);

        div()
            .col()
            .gap(theme.space.sm)
            .p(theme.space.md)
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(s.radius)
            .children(wrapper_children)
            .build(arena)
    }

    fn build_radial_chart(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        is_donut: bool,
        suffix: &str,
        spawn_t: f32,
    ) -> NodeId {
        let c = &theme.colors;
        let total: f32 = self.points.iter().map(|p| p.value).sum::<f32>().max(1.0);
        let diameter = self.height.clamp(110.0, 170.0);
        let center = diameter * 0.5;
        let outer_r = diameter * 0.42;
        let inner_r = if is_donut { diameter * 0.25 } else { 0.0 };

        // Build cumulative angle ranges for each slice
        let mut ranges: Vec<(f32, f32, usize, Rgba)> = Vec::with_capacity(self.points.len());
        let mut acc = 0.0_f32;
        for (i, pt) in self.points.iter().enumerate() {
            let sweep = (pt.value / total) * TAU * spawn_t;
            let col = pt.color.unwrap_or_else(|| slice_palette_color(theme, i));
            ranges.push((acc, acc + sweep, i, col));
            acc += sweep;
        }

        // Render concentric SDF polar dots to form crisp GPU radial pie/donut slices
        let ring_count: usize = if is_donut { 3 } else { 5 };
        let steps_per_ring: usize = 64;
        let mut segments = Vec::with_capacity(ring_count * steps_per_ring + 2);

        for r_idx in 0..ring_count {
            let frac = if ring_count == 1 {
                0.5
            } else {
                r_idx as f32 / (ring_count - 1) as f32
            };
            let base_r = inner_r + (outer_r - inner_r) * (0.18 + frac * 0.82);
            let dot_size = ((outer_r - inner_r) / ring_count as f32 * 1.45).clamp(5.0, 14.0);

            for step in 0..steps_per_ring {
                let angle = (step as f32 / steps_per_ring as f32) * TAU;
                if let Some(&(_, _, slice_idx, slice_col)) = ranges
                    .iter()
                    .find(|&&(start, end, _, _)| angle >= start && angle < end)
                {
                    let is_sel = self.selected == Some(slice_idx);
                    let r = if is_sel { base_r + 4.0 } else { base_r };
                    let theta = angle - std::f32::consts::FRAC_PI_2;
                    let px = center + r * theta.cos() - dot_size * 0.5;
                    let py = center + r * theta.sin() - dot_size * 0.5;
                    let mut seg = div()
                        .absolute()
                        .inset(Some(py), None, None, Some(px))
                        .w(dot_size)
                        .h(dot_size)
                        .bg(if is_sel {
                            slice_col
                        } else {
                            slice_col.with_alpha(0.86)
                        })
                        .rounded(theme.radius.full);
                    if let Some(base) = self.on_select_base {
                        seg = seg.on_click(base + slice_idx as u64);
                    }
                    segments.push(seg.build(arena));
                }
            }
        }

        if is_donut {
            let (center_val, center_sub) = match self.selected.and_then(|i| self.points.get(i)) {
                Some(pt) => (
                    format!("{:.0}%", (pt.value / total) * 100.0),
                    pt.label.as_ref().to_string(),
                ),
                None => (format_chart_value(total, suffix), "Total".to_string()),
            };
            let kpi = div()
                .col()
                .items_center()
                .justify_center()
                .children([
                    text_bold(arena, center_val, c.text, theme.type_scale.label),
                    text(arena, center_sub, c.text_muted, 10.0),
                ])
                .build(arena);
            segments.push(kpi);
        }

        let dial = div()
            .col()
            .w(diameter)
            .h(diameter)
            .items_center()
            .justify_center()
            .children(segments)
            .build(arena);

        // Interactive slice legend beside the dial
        let legend_rows: Vec<NodeId> = self
            .points
            .iter()
            .enumerate()
            .map(|(idx, pt)| {
                let is_sel = self.selected == Some(idx);
                let col = pt.color.unwrap_or_else(|| slice_palette_color(theme, idx));
                let pct = (pt.value / total) * 100.0;
                let swatch = div()
                    .w(9.0)
                    .h(9.0)
                    .bg(col)
                    .rounded(theme.radius.sm)
                    .build(arena);
                let name = text_medium(
                    arena,
                    pt.label.as_ref(),
                    if is_sel { c.text } else { c.text_secondary },
                    theme.type_scale.caption,
                );
                let left = div()
                    .row()
                    .items_center()
                    .gap(6.0)
                    .children([swatch, name])
                    .build(arena);
                let val = text_mono(
                    arena,
                    format!("{:.0}%", pct),
                    if is_sel { c.text } else { c.text_muted },
                    theme.type_scale.caption,
                );
                let mut row = div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .px(theme.space.sm)
                    .py(4.0)
                    .rounded(theme.radius.sm)
                    .hover_bg(c.hover)
                    .children([left, val]);
                if is_sel {
                    row = row.bg(c.accent.with_alpha(0.10)).border(BORDER_W, c.border);
                }
                if let Some(base) = self.on_select_base {
                    row = row.on_click(base + idx as u64);
                }
                row.build(arena)
            })
            .collect();

        let legend = div()
            .col()
            .grow(1.0)
            .gap(4.0)
            .children(legend_rows)
            .build(arena);

        div()
            .row()
            .w(self.width)
            .items_center()
            .gap(theme.space.lg)
            .children([dial, legend])
            .build(arena)
    }

    fn build_wave_plot(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        s: &ResolvedChartStyle,
        fill: Rgba,
        suffix: &str,
        spawn_t: f32,
    ) -> NodeId {
        let c = &theme.colors;
        let peak = self.points.iter().map(|p| p.value).fold(0.0_f32, f32::max);
        let samples = interpolate_wave_samples(&self.points, self.height, 4);

        let wave_cols: Vec<NodeId> = samples
            .into_iter()
            .map(|(raw_h, owner_idx)| {
                let h = (raw_h * spawn_t).max(4.0);
                let is_sel = self.selected == Some(owner_idx);
                let crest = div()
                    .w_full()
                    .h(if is_sel { 3.5 } else { 2.5 })
                    .bg(fill)
                    .rounded(2.0)
                    .build(arena);
                let wash = div()
                    .w_full()
                    .h((h - 3.0).max(2.0))
                    .bg(fill.with_alpha(if is_sel { 0.34 } else { 0.18 }))
                    .hover_bg(fill.with_alpha(0.38))
                    .build(arena);
                let mut col = div().col().grow(1.0).items_center().children([crest, wash]);
                if let Some(base) = self.on_select_base {
                    col = col.on_click(base + owner_idx as u64);
                }
                col.build(arena)
            })
            .collect();

        let plot_w = if self.show_grid {
            (self.width - 42.0).max(100.0)
        } else {
            self.width
        };

        let wave_row = div()
            .row()
            .w(plot_w)
            .h(self.height)
            .items_end()
            .gap(1.0)
            .children(wave_cols)
            .build(arena);

        let x_labels: Vec<NodeId> = self
            .points
            .iter()
            .enumerate()
            .map(|(i, pt)| {
                let is_sel = self.selected == Some(i);
                div()
                    .row()
                    .grow(1.0)
                    .justify_center()
                    .child(text(
                        arena,
                        pt.label.as_ref(),
                        if is_sel { c.text } else { c.text_muted },
                        theme.type_scale.caption,
                    ))
                    .build(arena)
            })
            .collect();
        let x_axis = div().row().w(plot_w).children(x_labels).build(arena);

        let wave_stack = div()
            .col()
            .w(plot_w)
            .gap(theme.space.xs)
            .children([wave_row, x_axis])
            .build(arena);

        if !self.show_grid {
            return wave_stack;
        }

        let ticks = compute_y_ticks(peak);
        let tick_nodes: Vec<NodeId> = ticks
            .iter()
            .map(|&v| text_mono(arena, format_chart_value(v, suffix), c.text_muted, 10.0))
            .collect();
        let y_axis = div()
            .col()
            .w(36.0)
            .h(self.height)
            .items_end()
            .justify_between()
            .children(tick_nodes)
            .build(arena);

        let top_line = div()
            .absolute()
            .inset(Some(0.0), Some(0.0), None, Some(0.0))
            .h(1.0)
            .bg(s.grid)
            .build(arena);
        let mid_line = div()
            .absolute()
            .inset(Some(self.height * 0.5), Some(0.0), None, Some(0.0))
            .h(1.0)
            .bg(s.grid)
            .build(arena);
        let base_line = div()
            .absolute()
            .inset(Some(self.height), Some(0.0), None, Some(0.0))
            .h(1.0)
            .bg(c.border_strong)
            .build(arena);

        let with_grid = div()
            .col()
            .w(plot_w)
            .children([top_line, mid_line, base_line, wave_stack])
            .build(arena);

        div()
            .row()
            .w(self.width)
            .items_start()
            .gap(6.0)
            .children([y_axis, with_grid])
            .build(arena)
    }

    fn build_horizontal_bars(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        s: &ResolvedChartStyle,
        fill: Rgba,
        suffix: &str,
        spawn_t: f32,
    ) -> NodeId {
        let c = &theme.colors;
        let peak = self
            .points
            .iter()
            .map(|p| p.value)
            .fold(0.0_f32, f32::max)
            .max(1.0);
        let max_bar_w = (self.width - 150.0).max(80.0);

        let rows: Vec<NodeId> = self
            .points
            .iter()
            .enumerate()
            .map(|(idx, pt)| {
                let is_sel = self.selected == Some(idx);
                let ratio = (pt.value / peak).clamp(0.02, 1.0) * spawn_t;
                let bar_w = (ratio * max_bar_w).max(6.0);
                let pt_fill = pt.color.unwrap_or(fill);
                let bar_col = if is_sel {
                    pt_fill
                } else {
                    pt_fill.with_alpha(0.84)
                };

                let label = text_medium(
                    arena,
                    pt.label.as_ref(),
                    if is_sel { c.text } else { c.text_secondary },
                    theme.type_scale.caption,
                );
                let lbl_box = div().row().w(84.0).items_center().child(label).build(arena);

                let fill_bar = match s.pattern {
                    ChartFillPattern::Striped => {
                        let count = ((bar_w / 8.0).floor() as usize).clamp(1, 32);
                        let segs: Vec<NodeId> = (0..count)
                            .map(|_| div().w(5.0).h(14.0).bg(bar_col).rounded(1.5).build(arena))
                            .collect();
                        div()
                            .row()
                            .w(bar_w)
                            .h(14.0)
                            .gap(2.0)
                            .bg(bar_col.with_alpha(0.15))
                            .rounded(s.bar_radius)
                            .clip()
                            .children(segs)
                            .build(arena)
                    }
                    _ => div()
                        .w(bar_w)
                        .h(14.0)
                        .bg(bar_col)
                        .rounded(s.bar_radius)
                        .build(arena),
                };

                let track = div()
                    .row()
                    .w(max_bar_w)
                    .h(14.0)
                    .bg(c.elevated)
                    .rounded(s.bar_radius)
                    .child(fill_bar)
                    .build(arena);

                let val = text_mono(
                    arena,
                    format_chart_value(pt.value, suffix),
                    if is_sel { c.text } else { c.text_muted },
                    theme.type_scale.caption,
                );
                let val_box = div()
                    .row()
                    .w(54.0)
                    .justify_end()
                    .items_center()
                    .child(val)
                    .build(arena);

                let mut row = div()
                    .row()
                    .w(self.width)
                    .items_center()
                    .gap(theme.space.xs)
                    .py(3.0)
                    .px(4.0)
                    .rounded(theme.radius.sm)
                    .hover_bg(c.hover)
                    .children([lbl_box, track, val_box]);
                if is_sel {
                    row = row.bg(c.accent.with_alpha(0.08));
                }
                if let Some(base) = self.on_select_base {
                    row = row.on_click(base + idx as u64);
                }
                row.build(arena)
            })
            .collect();

        div()
            .col()
            .w(self.width)
            .gap(theme.space.xs)
            .children(rows)
            .build(arena)
    }

    fn build_single_series_plot(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        s: &ResolvedChartStyle,
        fill: Rgba,
        suffix: &str,
        spawn_t: f32,
    ) -> NodeId {
        let c = &theme.colors;
        let peak = self.points.iter().map(|p| p.value).fold(0.0_f32, f32::max);
        let heights = normalize_chart_heights(&self.points, self.height);

        let cols: Vec<NodeId> = self
            .points
            .iter()
            .zip(heights)
            .enumerate()
            .map(|(idx, (pt, raw_h))| {
                let h = (raw_h * spawn_t).max(4.0);
                let is_sel = self.selected == Some(idx);
                let pt_fill = pt.color.unwrap_or(fill);
                let bar_col = if is_sel {
                    pt_fill
                } else {
                    pt_fill.with_alpha(0.84)
                };

                let visual = match self.kind {
                    ChartKind::Bar | ChartKind::GroupedBar => build_patterned_bar(
                        arena,
                        h,
                        bar_col,
                        pt_fill,
                        s.bar_radius,
                        s.pattern,
                        is_sel.then_some(c.text),
                    ),
                    ChartKind::Sparkline => {
                        let dot = div()
                            .w(if is_sel { 9.0 } else { 7.0 })
                            .h(if is_sel { 9.0 } else { 7.0 })
                            .bg(pt_fill)
                            .rounded(theme.radius.full)
                            .build(arena);
                        let stem = div()
                            .w(2.0)
                            .h((h - 7.0).max(2.0))
                            .bg(if is_sel { pt_fill } else { c.border_strong })
                            .build(arena);
                        div()
                            .col()
                            .items_center()
                            .gap(2.0)
                            .children([dot, stem])
                            .build(arena)
                    }
                    ChartKind::Line | ChartKind::Area => {
                        let cap = div().w_full().h(2.0).bg(pt_fill).rounded(1.0).build(arena);
                        let dot = div()
                            .w(if is_sel { 8.0 } else { 6.0 })
                            .h(if is_sel { 8.0 } else { 6.0 })
                            .bg(pt_fill)
                            .rounded(theme.radius.full)
                            .build(arena);
                        let alpha = if self.kind == ChartKind::Area {
                            if is_sel { 0.34 } else { 0.22 }
                        } else if is_sel {
                            0.22
                        } else {
                            0.12
                        };
                        let area = div()
                            .w_full()
                            .h((h - 6.0).max(2.0))
                            .bg(pt_fill.with_alpha(alpha))
                            .hover_bg(pt_fill.with_alpha(0.36))
                            .rounded(2.0)
                            .build(arena);
                        div()
                            .col()
                            .w_full()
                            .items_center()
                            .children([dot, cap, area])
                            .build(arena)
                    }
                    ChartKind::Wave
                    | ChartKind::HorizontalBar
                    | ChartKind::Pie
                    | ChartKind::Donut => div().build(arena),
                };

                let mut col_items = Vec::with_capacity(3);
                if self.show_values || is_sel {
                    col_items.push(text_mono(
                        arena,
                        format_chart_value(pt.value, suffix),
                        if is_sel { c.text } else { c.text_muted },
                        10.0,
                    ));
                }
                col_items.push(visual);
                col_items.push(text(
                    arena,
                    pt.label.as_ref(),
                    if is_sel { c.text } else { c.text_muted },
                    theme.type_scale.caption,
                ));

                let mut col = div()
                    .col()
                    .grow(1.0)
                    .items_center()
                    .gap(theme.space.xs)
                    .children(col_items);
                if let Some(base) = self.on_select_base {
                    col = col.on_click(base + idx as u64);
                }
                col.build(arena)
            })
            .collect();

        self.wrap_with_y_axis(arena, theme, s, peak, suffix, cols)
    }

    fn build_multi_series_plot(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        s: &ResolvedChartStyle,
        suffix: &str,
        spawn_t: f32,
    ) -> NodeId {
        let c = &theme.colors;
        let visible_series: Vec<&ChartSeries<'_>> =
            self.series.iter().filter(|ser| !ser.hidden).collect();
        let peak = visible_series
            .iter()
            .flat_map(|ser| ser.values.iter().copied())
            .fold(0.0_f32, f32::max);
        let h_max = self.height.max(48.0);

        let cols: Vec<NodeId> = self
            .categories
            .iter()
            .enumerate()
            .map(|(cat_idx, cat_lbl)| {
                let is_sel = self.selected == Some(cat_idx);
                let bars: Vec<NodeId> = visible_series
                    .iter()
                    .map(|ser| {
                        let v = ser.values.get(cat_idx).copied().unwrap_or(0.0);
                        let raw_h = if peak <= f32::EPSILON {
                            4.0
                        } else {
                            ((v / peak) * h_max).max(4.0)
                        };
                        let h = (raw_h * spawn_t).max(4.0);
                        let col_fill = if is_sel {
                            ser.color
                        } else {
                            ser.color.with_alpha(0.84)
                        };
                        let inner = build_patterned_bar(
                            arena,
                            h,
                            col_fill,
                            ser.color,
                            s.bar_radius,
                            s.pattern,
                            None,
                        );
                        div().col().grow(1.0).child(inner).build(arena)
                    })
                    .collect();

                let bar_group = if bars.is_empty() {
                    div().w_full().h(4.0).bg(c.elevated).build(arena)
                } else {
                    div()
                        .row()
                        .w_full()
                        .items_end()
                        .gap(3.0)
                        .children(bars)
                        .build(arena)
                };

                let lbl = text(
                    arena,
                    cat_lbl.as_ref(),
                    if is_sel { c.text } else { c.text_muted },
                    theme.type_scale.caption,
                );

                let mut col = div()
                    .col()
                    .grow(1.0)
                    .items_center()
                    .gap(theme.space.xs)
                    .children([bar_group, lbl]);
                if is_sel {
                    col = col.bg(c.accent.with_alpha(0.06)).rounded(theme.radius.sm);
                }
                if let Some(base) = self.on_select_base {
                    col = col.on_click(base + cat_idx as u64);
                }
                col.build(arena)
            })
            .collect();

        self.wrap_with_y_axis(arena, theme, s, peak, suffix, cols)
    }

    fn wrap_with_y_axis(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        s: &ResolvedChartStyle,
        peak: f32,
        suffix: &str,
        cols: Vec<NodeId>,
    ) -> NodeId {
        let c = &theme.colors;
        let show_axis = self.show_grid && self.kind != ChartKind::Sparkline;
        let plot_w = if show_axis {
            (self.width - 42.0).max(100.0)
        } else {
            self.width
        };

        let plot_row = div()
            .row()
            .w(plot_w)
            .items_end()
            .gap(theme.space.sm)
            .children(cols)
            .build(arena);

        if !show_axis {
            return plot_row;
        }

        let ticks = compute_y_ticks(peak);
        let tick_nodes: Vec<NodeId> = ticks
            .iter()
            .map(|&v| text_mono(arena, format_chart_value(v, suffix), c.text_muted, 10.0))
            .collect();
        let y_axis = div()
            .col()
            .w(36.0)
            .h(self.height)
            .items_end()
            .justify_between()
            .children(tick_nodes)
            .build(arena);

        let top_line = div()
            .absolute()
            .inset(Some(0.0), Some(0.0), None, Some(0.0))
            .h(1.0)
            .bg(s.grid)
            .build(arena);
        let mid_line = div()
            .absolute()
            .inset(Some(self.height * 0.5), Some(0.0), None, Some(0.0))
            .h(1.0)
            .bg(s.grid)
            .build(arena);
        let base_line = div()
            .absolute()
            .inset(Some(self.height), Some(0.0), None, Some(0.0))
            .h(1.0)
            .bg(c.border_strong)
            .build(arena);

        let plot_with_grid = div()
            .col()
            .w(plot_w)
            .children([top_line, mid_line, base_line, plot_row])
            .build(arena);

        div()
            .row()
            .w(self.width)
            .items_start()
            .gap(6.0)
            .children([y_axis, plot_with_grid])
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_chart_heights_should_scale_relative_to_peak() {
        let pts = [ChartPoint::new("A", 50.0), ChartPoint::new("B", 100.0)];
        let h = normalize_chart_heights(&pts, 100.0);
        assert!((h[0] - 50.0).abs() < 1e-3);
        assert!((h[1] - 100.0).abs() < 1e-3);
    }

    #[test]
    fn interpolate_wave_samples_should_produce_smooth_points() {
        let pts = [
            ChartPoint::new("A", 20.0),
            ChartPoint::new("B", 100.0),
            ChartPoint::new("C", 40.0),
        ];
        let samples = interpolate_wave_samples(&pts, 100.0, 4);
        assert_eq!(samples.len(), 9);
    }

    #[test]
    fn compute_y_ticks_and_format_value_should_format_cleanly() {
        assert_eq!(compute_y_ticks(340.0), [340.0, 170.0, 0.0]);
        assert_eq!(format_chart_value(1_250.0, ""), "1.2k");
        assert_eq!(format_chart_value(340.0, " ms"), "340 ms");
        assert_eq!(format_chart_value(14.5, "%"), "14.5%");
    }

    #[test]
    fn pie_donut_wave_and_patterned_bar_charts_should_build_without_panic() {
        let mut arena = UiArena::default();
        let t = EayTheme::dark();

        for pattern in [
            ChartFillPattern::Solid,
            ChartFillPattern::Striped,
            ChartFillPattern::Dotted,
            ChartFillPattern::Gradient,
        ] {
            let bar = Chart::new([ChartPoint::new("A", 50.0), ChartPoint::new("B", 100.0)])
                .pattern(pattern)
                .id(1)
                .build(&mut arena, &t);
            assert!(!arena.nodes[bar].children.is_empty());
        }

        let wave = Chart::new([
            ChartPoint::new("Jan", 40.0),
            ChartPoint::new("Feb", 90.0),
            ChartPoint::new("Mar", 60.0),
        ])
        .kind(ChartKind::Wave)
        .id(2)
        .build(&mut arena, &t);
        assert!(!arena.nodes[wave].children.is_empty());

        let donut = Chart::new([
            ChartPoint::new("Desktop", 62.0),
            ChartPoint::new("Mobile", 28.0),
            ChartPoint::new("Tablet", 10.0),
        ])
        .kind(ChartKind::Donut)
        .selected(Some(0))
        .id(3)
        .build(&mut arena, &t);
        assert!(!arena.nodes[donut].children.is_empty());

        let pie = Chart::new([ChartPoint::new("Rust", 80.0), ChartPoint::new("WGSL", 20.0)])
            .kind(ChartKind::Pie)
            .id(4)
            .build(&mut arena, &t);
        assert!(!arena.nodes[pie].children.is_empty());
    }
}
