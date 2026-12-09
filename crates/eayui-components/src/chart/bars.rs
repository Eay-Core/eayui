use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div, text, text_medium, text_mono};

use super::Chart;
use super::types::{
    ChartFillPattern, ChartKind, ChartSeries, ResolvedChartStyle, build_patterned_bar,
    compute_y_ticks, format_chart_value, normalize_chart_heights,
};

impl<'a> Chart<'a> {
    pub(super) fn build_horizontal_bars(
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

    pub(super) fn build_single_series_plot(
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

    pub(super) fn build_multi_series_plot(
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

