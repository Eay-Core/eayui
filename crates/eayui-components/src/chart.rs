//! Pure-GPU SDF [`Chart`] supporting Bar, GroupedBar, Line, Area, Sparkline,
//! and HorizontalBar visualizations with Y-axis gridlines, interactive legend
//! toggles, and live selection readouts.

use std::borrow::Cow;

use eayui_core::{
    ActionId, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium, text_mono, text_semibold,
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
    /// Horizontal ranked bars with category label and right-aligned value.
    HorizontalBar,
}

/// A single labeled numeric data point for [`Chart`].
#[derive(Debug, Clone)]
pub struct ChartPoint<'a> {
    /// X-axis category label (e.g. `"Jan"`).
    pub label: Cow<'a, str>,
    /// Numeric value (`>= 0.0`).
    pub value: f32,
}

impl<'a> ChartPoint<'a> {
    /// Creates a new [`ChartPoint`].
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, value: f32) -> Self {
        Self {
            label: label.into(),
            value: value.max(0.0),
        }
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

/// Pure-GPU chart supporting single- and multi-series Bar, GroupedBar, Line,
/// Area, Sparkline, and HorizontalBar visualizations.
#[derive(Debug, Clone)]
pub struct Chart<'a> {
    points: Vec<ChartPoint<'a>>,
    categories: Vec<Cow<'a, str>>,
    series: Vec<ChartSeries<'a>>,
    kind: ChartKind,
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

    /// Sets the chart kind (`Bar`, `GroupedBar`, `Line`, `Area`, `Sparkline`, `HorizontalBar`).
    #[must_use]
    pub fn kind(mut self, kind: ChartKind) -> Self {
        self.kind = kind;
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

    /// Highlights category index `selected` and displays its readout pill in the header.
    #[must_use]
    pub fn selected(mut self, selected: Option<usize>) -> Self {
        self.selected = selected;
        self
    }

    /// Enables click-to-select on each category (`base + category_index`).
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
        let s = resolve_chart_style(theme, self.style);
        let fill = self.bar_color.unwrap_or(c.accent);
        let suffix = self.value_suffix.as_ref();
        let is_multi = !self.series.is_empty();

        // Build header: title + subtitle on left, interactive readout pill on right.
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

        // Interactive Legend for multi-series charts.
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

        // Plot body
        let plot_node = if self.kind == ChartKind::HorizontalBar {
            self.build_horizontal_bars(arena, theme, fill, suffix)
        } else if is_multi {
            self.build_multi_series_plot(arena, theme, &s, suffix)
        } else {
            self.build_single_series_plot(arena, theme, &s, fill, suffix)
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

    fn build_horizontal_bars(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        fill: Rgba,
        suffix: &str,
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
                let ratio = (pt.value / peak).clamp(0.02, 1.0);
                let bar_w = (ratio * max_bar_w).max(6.0);
                let bar_col = if is_sel { fill } else { fill.with_alpha(0.82) };

                let label = text_medium(
                    arena,
                    pt.label.as_ref(),
                    if is_sel { c.text } else { c.text_secondary },
                    theme.type_scale.caption,
                );
                let lbl_box = div().row().w(84.0).items_center().child(label).build(arena);

                let fill_bar = div()
                    .w(bar_w)
                    .h(14.0)
                    .bg(bar_col)
                    .rounded(theme.radius.sm)
                    .build(arena);
                let track = div()
                    .row()
                    .w(max_bar_w)
                    .h(14.0)
                    .bg(c.elevated)
                    .rounded(theme.radius.sm)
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
    ) -> NodeId {
        let c = &theme.colors;
        let peak = self.points.iter().map(|p| p.value).fold(0.0_f32, f32::max);
        let heights = normalize_chart_heights(&self.points, self.height);

        let cols: Vec<NodeId> = self
            .points
            .iter()
            .zip(heights)
            .enumerate()
            .map(|(idx, (pt, h))| {
                let is_sel = self.selected == Some(idx);
                let bar_col = if is_sel { fill } else { fill.with_alpha(0.84) };

                let visual = match self.kind {
                    ChartKind::Bar | ChartKind::GroupedBar | ChartKind::HorizontalBar => {
                        let mut b = div()
                            .w_full()
                            .h(h)
                            .bg(bar_col)
                            .hover_bg(fill)
                            .rounded(theme.radius.sm);
                        if is_sel {
                            b = b.border(BORDER_W, c.text);
                        }
                        b.build(arena)
                    }
                    ChartKind::Sparkline => {
                        let dot = div()
                            .w(if is_sel { 9.0 } else { 7.0 })
                            .h(if is_sel { 9.0 } else { 7.0 })
                            .bg(fill)
                            .rounded(theme.radius.full)
                            .build(arena);
                        let stem = div()
                            .w(2.0)
                            .h((h - 7.0).max(2.0))
                            .bg(if is_sel { fill } else { c.border_strong })
                            .build(arena);
                        div()
                            .col()
                            .items_center()
                            .gap(2.0)
                            .children([dot, stem])
                            .build(arena)
                    }
                    ChartKind::Line | ChartKind::Area => {
                        let cap = div().w_full().h(2.0).bg(fill).rounded(1.0).build(arena);
                        let dot = div()
                            .w(if is_sel { 8.0 } else { 6.0 })
                            .h(if is_sel { 8.0 } else { 6.0 })
                            .bg(fill)
                            .rounded(theme.radius.full)
                            .build(arena);
                        let alpha = if self.kind == ChartKind::Area {
                            if is_sel { 0.32 } else { 0.22 }
                        } else if is_sel {
                            0.22
                        } else {
                            0.12
                        };
                        let area = div()
                            .w_full()
                            .h((h - 6.0).max(2.0))
                            .bg(fill.with_alpha(alpha))
                            .rounded(2.0)
                            .build(arena);
                        div()
                            .col()
                            .w_full()
                            .items_center()
                            .children([dot, cap, area])
                            .build(arena)
                    }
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
                        let h = if peak <= f32::EPSILON {
                            4.0
                        } else {
                            ((v / peak) * h_max).max(4.0)
                        };
                        let col_fill = if is_sel {
                            ser.color
                        } else {
                            ser.color.with_alpha(0.84)
                        };
                        div()
                            .grow(1.0)
                            .h(h)
                            .bg(col_fill)
                            .hover_bg(ser.color)
                            .rounded(theme.radius.sm)
                            .build(arena)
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
    fn compute_y_ticks_and_format_value_should_format_cleanly() {
        assert_eq!(compute_y_ticks(340.0), [340.0, 170.0, 0.0]);
        assert_eq!(format_chart_value(1_250.0, ""), "1.2k");
        assert_eq!(format_chart_value(340.0, " ms"), "340 ms");
        assert_eq!(format_chart_value(14.5, "%"), "14.5%");
    }

    #[test]
    fn multi_series_and_horizontal_charts_should_build_without_panic() {
        let mut arena = UiArena::default();
        let t = EayTheme::dark();

        let grouped = Chart::multi_series(
            ["Jan", "Feb", "Mar"],
            [
                ChartSeries::new("Desktop", t.colors.accent, [186.0, 305.0, 237.0]).on_toggle(1),
                ChartSeries::new("Mobile", t.colors.success, [80.0, 200.0, 120.0]).on_toggle(2),
            ],
        )
        .title("Traffic")
        .selected(Some(1))
        .on_select_base(10)
        .build(&mut arena, &t);
        assert!(arena.nodes[grouped].children.len() >= 3);

        let horiz = Chart::new([
            ChartPoint::new("Chrome", 64.0),
            ChartPoint::new("Safari", 22.0),
        ])
        .kind(ChartKind::HorizontalBar)
        .value_suffix("%")
        .selected(Some(0))
        .build(&mut arena, &t);
        assert!(!arena.nodes[horiz].children.is_empty());
    }
}
