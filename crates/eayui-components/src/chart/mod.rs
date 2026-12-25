//! Pure-GPU SDF [`Chart`] supporting Area, Bar (Vertical, Grouped, Stacked,
//! Negative, Horizontal, Active), Line (Smooth, Linear, Step, Dots), Pie, Donut,
//! Radar, Radial, Wave, and Sparkline visualizations, plus [`ChartTooltip`].

mod a11y;
mod bars;
mod bars_extra;
mod cartesian;
mod config;
mod hover;
mod hover_hit;
mod pie_radial;
pub(crate) mod primitives;
mod radar;
#[cfg(test)]
mod tests;
mod tooltip;
pub(crate) mod types;

pub use config::{
    ChartConfig, ChartConfigEntry, ChartLegend, ChartLegendItem, chart_dark_palette,
    chart_light_palette,
};
pub use primitives::gpu_trending_up_icon;
pub use tooltip::{ChartTooltip, ChartTooltipEntry, ChartTooltipIndicator};
pub use types::{
    ChartCurve, ChartDirection, ChartDotStyle, ChartFillPattern, ChartKind, ChartPieLabelMode,
    ChartPoint, ChartRadarGrid, ChartRadialMode, ChartSeries, ChartStyle, ResolvedChartStyle,
    chart_blue_palette, compute_y_ticks, format_chart_value, interpolate_wave_samples,
    normalize_chart_heights, resolve_chart_style,
};

use std::borrow::Cow;

use eayui_core::{
    Action, ActionId, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium, text_mono,
    text_semibold,
};

use crate::BORDER_W;

/// Pure-GPU SDF chart supporting single- and multi-series Area, Bar, Line, Pie,
/// Donut, Radar, Radial, Wave, HorizontalBar, NegativeBar, and Sparkline plots.
#[derive(Debug, Clone)]
pub struct Chart<'a> {
    pub(super) points: Vec<ChartPoint<'a>>,
    pub(super) inner_points: Vec<ChartPoint<'a>>,
    pub(super) categories: Vec<Cow<'a, str>>,
    pub(super) series: Vec<ChartSeries<'a>>,
    pub(super) kind: ChartKind,
    pub(super) curve: ChartCurve,
    pub(super) dot_style: ChartDotStyle,
    pub(super) radar_grid: ChartRadarGrid,
    pub(super) radar_fill_alpha: f32,
    pub(super) pie_label_mode: ChartPieLabelMode,
    pub(super) pie_gap: f32,
    pub(super) donut_inner_ratio: f32,
    pub(super) radial_mode: ChartRadialMode,
    pub(super) center_metric: Option<(Cow<'a, str>, Cow<'a, str>)>,
    pub(super) direction: ChartDirection,
    pub(super) pattern: Option<ChartFillPattern>,
    pub(super) anim_id: Option<u64>,
    pub(super) animate: bool,
    pub(super) framed: bool,
    pub(super) width: f32,
    pub(super) height: f32,
    pub(super) bar_color: Option<Rgba>,
    pub(super) title: Option<Cow<'a, str>>,
    pub(super) subtitle: Option<Cow<'a, str>>,
    pub(super) value_suffix: Cow<'a, str>,
    pub(super) show_grid: bool,
    pub(super) show_x_axis: bool,
    pub(super) show_y_axis: bool,
    pub(super) show_values: bool,
    pub(super) custom_labels: bool,
    pub(super) show_legend: Option<bool>,
    pub(super) legend_bottom: bool,
    pub(super) active_index: Option<usize>,
    pub(super) selected: Option<usize>,
    pub(super) on_select_base: Option<ActionId>,
    pub(super) show_tooltip: Option<bool>,
    pub(super) tooltip_indicator: ChartTooltipIndicator,
    pub(super) style: ChartStyle,
}

impl<'a> Chart<'a> {
    /// Creates a new single-series [`Chart`] from `points`.
    #[must_use]
    pub fn new(points: impl IntoIterator<Item = ChartPoint<'a>>) -> Self {
        Self {
            points: points.into_iter().collect(),
            inner_points: Vec::new(),
            categories: Vec::new(),
            series: Vec::new(),
            kind: ChartKind::Bar,
            curve: ChartCurve::Smooth,
            dot_style: ChartDotStyle::None,
            radar_grid: ChartRadarGrid::Polygon,
            radar_fill_alpha: 0.42,
            pie_label_mode: ChartPieLabelMode::None,
            pie_gap: 1.5,
            donut_inner_ratio: 0.56,
            radial_mode: ChartRadialMode::Rings,
            center_metric: None,
            direction: ChartDirection::Ltr,
            pattern: None,
            anim_id: None,
            animate: true,
            framed: true,
            width: 360.0,
            height: 120.0,
            bar_color: None,
            title: None,
            subtitle: None,
            value_suffix: Cow::Borrowed(""),
            show_grid: true,
            show_x_axis: true,
            show_y_axis: true,
            show_values: false,
            custom_labels: false,
            show_legend: None,
            legend_bottom: false,
            active_index: None,
            selected: None,
            on_select_base: None,
            show_tooltip: None,
            tooltip_indicator: ChartTooltipIndicator::Dot,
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
        let mut chart = Self::new([]);
        chart.categories = categories.into_iter().map(Into::into).collect();
        chart.series = series.into_iter().map(Into::into).collect();
        chart.kind = ChartKind::GroupedBar;
        chart.width = 420.0;
        chart.height = 140.0;
        chart.show_legend = Some(true);
        chart
    }

    /// Sets the chart kind (`Bar`, `GroupedBar`, `StackedBar`, `NegativeBar`,
    /// `Line`, `Area`, `StackedArea`, `Wave`, `Sparkline`, `HorizontalBar`,
    /// `Pie`, `Donut`, `Radar`, `Radial`).
    #[must_use]
    pub fn kind(mut self, kind: ChartKind) -> Self {
        self.kind = kind;
        self
    }

    /// Sets the curve interpolation mode (`Smooth`, `Linear`, or `Step`) for Line/Area charts.
    #[must_use]
    pub fn curve(mut self, curve: ChartCurve) -> Self {
        self.curve = curve;
        self
    }

    /// Sets the data-point dot marker style (`None`, `Dot`, `Ring`, `Colored`).
    #[must_use]
    pub fn dot_style(mut self, dot_style: ChartDotStyle) -> Self {
        self.dot_style = dot_style;
        self
    }

    /// Sets the polar background grid style for [`ChartKind::Radar`].
    #[must_use]
    pub fn radar_grid(mut self, grid: ChartRadarGrid) -> Self {
        self.radar_grid = grid;
        self
    }

    /// Sets the polygon fill opacity for [`ChartKind::Radar`] (`0.0` for lines-only).
    #[must_use]
    pub fn radar_fill_alpha(mut self, alpha: f32) -> Self {
        self.radar_fill_alpha = alpha.clamp(0.0, 0.9);
        self
    }

    /// Sets the slice label placement for [`ChartKind::Pie`] and [`ChartKind::Donut`].
    #[must_use]
    pub fn pie_labels(mut self, mode: ChartPieLabelMode) -> Self {
        self.pie_label_mode = mode;
        self
    }

    /// Sets the separator gap in pixels between adjacent pie/donut slices (`0.0` = Separator None).
    #[must_use]
    pub fn pie_gap(mut self, gap_px: f32) -> Self {
        self.pie_gap = gap_px.max(0.0);
        self
    }

    /// Sets the inner hollow radius ratio (`0.38..=0.78`) for [`ChartKind::Donut`].
    #[must_use]
    pub fn donut_inner_ratio(mut self, ratio: f32) -> Self {
        self.donut_inner_ratio = ratio.clamp(0.38, 0.78);
        self
    }

    /// Adds a concentric inner slice ring for `Pie Chart - Stacked`.
    #[must_use]
    pub fn inner_ring(mut self, points: impl IntoIterator<Item = ChartPoint<'a>>) -> Self {
        self.inner_points = points.into_iter().collect();
        self
    }

    /// Sets the visual layout mode for [`ChartKind::Radial`].
    #[must_use]
    pub fn radial_mode(mut self, mode: ChartRadialMode) -> Self {
        self.radial_mode = mode;
        self
    }

    /// Sets a bold centered KPI value and subtitle for Donut / Radial gauges (e.g. `"1,125"`, `"Visitors"`).
    #[must_use]
    pub fn center_metric(
        mut self,
        value: impl Into<Cow<'a, str>>,
        subtitle: impl Into<Cow<'a, str>>,
    ) -> Self {
        self.center_metric = Some((value.into(), subtitle.into()));
        self
    }

    /// Sets reading direction (`Ltr` or mirrored `Rtl`).
    #[must_use]
    pub fn direction(mut self, direction: ChartDirection) -> Self {
        self.direction = direction;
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

    /// Toggles the outer surface card frame (`false` when embedding inside a custom card).
    #[must_use]
    pub fn framed(mut self, framed: bool) -> Self {
        self.framed = framed;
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

    /// Overrides the single-series colour (the theme's first chart colour).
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

    /// Toggles horizontal reference gridlines (default `true`).
    #[must_use]
    pub fn show_grid(mut self, show: bool) -> Self {
        self.show_grid = show;
        self
    }

    /// Toggles X-axis category ticks (default `true`).
    #[must_use]
    pub fn show_x_axis(mut self, show: bool) -> Self {
        self.show_x_axis = show;
        self
    }

    /// Toggles Y-axis numeric ticks (default `true`).
    #[must_use]
    pub fn show_y_axis(mut self, show: bool) -> Self {
        self.show_y_axis = show;
        self
    }

    /// Toggles compact numeric labels above each bar/point (default `false`).
    #[must_use]
    pub fn show_values(mut self, show: bool) -> Self {
        self.show_values = show;
        self
    }

    /// Enables custom labels (inside horizontal bars, category names on line points,
    /// or dual-metric vertex headers on Radar).
    #[must_use]
    pub fn custom_labels(mut self, enabled: bool) -> Self {
        self.custom_labels = enabled;
        self
    }

    /// Explicitly shows or hides the interactive series legend.
    #[must_use]
    pub fn show_legend(mut self, show: bool) -> Self {
        self.show_legend = Some(show);
        self
    }

    /// Places the multi-series legend below the plot (centered, shadcn style).
    #[must_use]
    pub fn legend_bottom(mut self, bottom: bool) -> Self {
        self.legend_bottom = bottom;
        self
    }

    /// Highlights a specific bar or explodes a specific Donut/Pie slice with an active outline.
    #[must_use]
    pub fn active_index(mut self, index: Option<usize>) -> Self {
        self.active_index = index;
        self
    }

    /// Highlights category/slice index `selected` and displays its readout pill when framed.
    #[must_use]
    pub fn selected(mut self, selected: Option<usize>) -> Self {
        self.selected = selected;
        self
    }

    /// Enables click-to-select on each category/slice (`base + index`).
    #[must_use]
    pub fn on_select<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_select_base = Some(eayui_core::indexed(make));
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: ChartStyle) -> Self {
        self.style = style;
        self
    }

    pub(super) fn build_chart(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let mut s = resolve_chart_style(theme, self.style);
        if let Some(p) = self.pattern {
            s.pattern = p;
        }
        let fill = self.bar_color.unwrap_or(c.chart[0]);
        let suffix = self.value_suffix.as_ref();
        let is_multi = !self.series.is_empty();

        let spawn_t = if self.animate
            && let Some(id) = self.anim_id
        {
            arena.animate_from(0x4348_0000_0000_0000 ^ id, 0.05, 1.0)
        } else {
            1.0
        };

        let readout_text = self.selected.and_then(|idx| {
            if !self.framed {
                return None;
            }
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
                    Some(format!("{cat} - {}", parts.join(" | ")))
                }
            } else {
                let pt = self.points.get(idx)?;
                Some(format!(
                    "{} - {}",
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

        let show_legend = self.show_legend.unwrap_or(is_multi);
        let legend_node = if show_legend && is_multi {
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
                        .rounded(2.0)
                        .shrink_0()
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
                        .rounded(theme.radius.sm)
                        .hover_bg(c.hover)
                        .children([swatch, lbl]);
                    if !self.legend_bottom {
                        pill = pill
                            .bg(if ser.hidden { c.canvas } else { c.elevated })
                            .border(BORDER_W, c.border);
                    }
                    if let Some(act) = ser.on_toggle {
                        let a11y = eayui_core::Accessible::new(
                            eayui_core::AccessRole::Button,
                            format!("Toggle series {}", ser.name),
                        )
                        .checked(!ser.hidden);
                        pill = pill.on_click(Action::from_id(act)).accessible(a11y);
                    }
                    pill.build(arena)
                })
                .collect();
            let mut row = div()
                .row()
                .w_full()
                .items_center()
                .gap(theme.space.xs)
                .children(pills);
            if self.legend_bottom {
                row = row.justify_center();
            }
            Some(row.build(arena))
        } else {
            None
        };

        if !self.legend_bottom
            && let Some(leg) = legend_node
        {
            wrapper_children.push(leg);
        }

        let plot_node = match self.kind {
            ChartKind::HorizontalBar => {
                self.build_horizontal_bars(arena, theme, &s, fill, suffix, spawn_t)
            }
            ChartKind::NegativeBar => {
                self.build_negative_bars(arena, theme, &s, fill, suffix, spawn_t)
            }
            ChartKind::Pie => self.build_pie_donut_chart(arena, theme, false, suffix, spawn_t),
            ChartKind::Donut => self.build_pie_donut_chart(arena, theme, true, suffix, spawn_t),
            ChartKind::Radar => self.build_radar_chart(arena, theme, fill, spawn_t),
            ChartKind::Radial => self.build_radial_gauge_chart(arena, theme, spawn_t),
            ChartKind::Line | ChartKind::Area | ChartKind::StackedArea | ChartKind::Wave => {
                self.build_cartesian_curve_plot(arena, theme, &s, fill, suffix, spawn_t)
            }
            _ if is_multi => self.build_multi_series_plot(arena, theme, &s, suffix, spawn_t),
            _ => self.build_single_series_plot(arena, theme, &s, fill, suffix, spawn_t),
        };
        let plot_node = self.attach_hover_tooltip(arena, theme, fill, suffix, spawn_t, plot_node);
        wrapper_children.push(plot_node);

        if self.legend_bottom
            && let Some(leg) = legend_node
        {
            wrapper_children.push(leg);
        }

        if !self.framed {
            return div()
                .col()
                .gap(theme.space.sm)
                .children(wrapper_children)
                .build(arena);
        }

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
}
