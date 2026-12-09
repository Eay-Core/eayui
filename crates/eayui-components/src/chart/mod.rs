//! Pure-GPU SDF [`Chart`] supporting Bar, GroupedBar, Line, Area, Wave,
//! Sparkline, HorizontalBar, Pie, and Donut visualizations.

mod bars;
mod radial_wave;
mod types;
#[cfg(test)]
mod tests;

pub use types::{
    ChartFillPattern, ChartKind, ChartPoint, ChartSeries, ChartStyle, ResolvedChartStyle,
    compute_y_ticks, format_chart_value, interpolate_wave_samples, normalize_chart_heights,
    resolve_chart_style,
};

use std::borrow::Cow;

use eayui_core::{
    ActionId, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium, text_mono,
    text_semibold,
};

use crate::BORDER_W;

/// Pure-GPU chart supporting single- and multi-series Bar, GroupedBar, Line,
/// Area, Wave, Sparkline, HorizontalBar, Pie, and Donut visualizations.
#[derive(Debug, Clone)]
pub struct Chart<'a> {
    pub(super) points: Vec<ChartPoint<'a>>,
    pub(super) categories: Vec<Cow<'a, str>>,
    pub(super) series: Vec<ChartSeries<'a>>,
    pub(super) kind: ChartKind,
    pub(super) pattern: Option<ChartFillPattern>,
    pub(super) anim_id: Option<u64>,
    pub(super) animate: bool,
    pub(super) width: f32,
    pub(super) height: f32,
    pub(super) bar_color: Option<Rgba>,
    pub(super) title: Option<Cow<'a, str>>,
    pub(super) subtitle: Option<Cow<'a, str>>,
    pub(super) value_suffix: Cow<'a, str>,
    pub(super) show_grid: bool,
    pub(super) show_values: bool,
    pub(super) show_legend: Option<bool>,
    pub(super) selected: Option<usize>,
    pub(super) on_select_base: Option<ActionId>,
    pub(super) style: ChartStyle,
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

}
