use eayui_core::Action;
use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div, text, text_mono};

use super::Chart;
use super::types::{
    ChartDirection, ChartKind, ChartSeries, ResolvedChartStyle, build_patterned_bar,
    compute_y_ticks, format_chart_value, format_tick,
};

/// Widest a single bar gets, so a few categories on a wide chart do not turn into blocks.
pub(super) const MAX_BAR_W: f32 = 64.0;

impl<'a> Chart<'a> {
    /// Value at the top of the plot: a round tick when the axis is shown, else the highest value.
    /// Printed values need some room above the highest bar.
    pub(super) fn axis_top(&self, peak: f32) -> f32 {
        let peak = if self.show_values { peak * 1.12 } else { peak };
        if self.show_grid && self.show_y_axis && self.kind != ChartKind::Sparkline {
            compute_y_ticks(peak)[0]
        } else {
            peak
        }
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
        let is_rtl = self.direction == ChartDirection::Rtl;
        let peak = self.points.iter().map(|p| p.value).fold(0.0_f32, f32::max);
        let top = self.axis_top(peak).max(f32::EPSILON);
        let plot_h = self.height.max(48.0);
        let dense = self.points.len() > 14;
        let stride = if dense {
            (self.points.len() / 6).max(1)
        } else {
            1
        };

        let mut pairs: Vec<(usize, &super::types::ChartPoint<'a>, f32)> = self
            .points
            .iter()
            .enumerate()
            .map(|(i, p)| (i, p, p.value / top * plot_h))
            .collect();
        if is_rtl {
            pairs.reverse();
        }

        let cols: Vec<NodeId> = pairs
            .into_iter()
            .map(|(idx, pt, raw_h)| {
                let h = (raw_h * spawn_t).max(4.0);
                let is_sel = self.selected == Some(idx);
                let is_active = self.active_index == Some(idx);
                let pt_fill = pt.color.unwrap_or(fill);
                let bar_col = if is_sel || is_active {
                    pt_fill
                } else {
                    pt_fill.with_alpha(0.86)
                };

                let visual = match self.kind {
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
                    _ => {
                        let inner = build_patterned_bar(
                            arena,
                            h,
                            bar_col,
                            pt_fill,
                            if dense { 2.0 } else { s.bar_radius },
                            s.pattern,
                            if is_active {
                                Some(c.text)
                            } else if is_sel {
                                Some(c.text_secondary)
                            } else {
                                None
                            },
                        );
                        if is_active {
                            div()
                                .w_full()
                                .max_w(MAX_BAR_W)
                                .p(2.0)
                                .border(1.5, pt_fill)
                                .rounded(s.bar_radius + 2.0)
                                .child(inner)
                                .build(arena)
                        } else {
                            div().w_full().max_w(MAX_BAR_W).child(inner).build(arena)
                        }
                    }
                };

                let mut bar_items = Vec::with_capacity(2);
                if (self.show_values || (is_sel && !dense)) && !dense {
                    bar_items.push(text_mono(
                        arena,
                        format_chart_value(pt.value, suffix),
                        if is_sel { c.text } else { c.text_muted },
                        10.0,
                    ));
                }
                bar_items.push(visual);
                let mut col_items = vec![bar_slot(arena, plot_h, bar_items)];
                if self.show_x_axis {
                    let show_lbl = !dense || idx % stride == 0;
                    col_items.push(text(
                        arena,
                        if show_lbl { pt.label.as_ref() } else { " " },
                        if is_sel { c.text } else { c.text_muted },
                        if dense { 9.5 } else { theme.type_scale.caption },
                    ));
                }

                let mut col = div()
                    .col()
                    .grow(1.0)
                    .items_center()
                    .gap(if dense { 4.0 } else { theme.space.xs })
                    .children(col_items);
                if let Some(base) = self.on_select_base {
                    col = col.on_click(Action::from_id(base + idx as u64)).accessible(
                        eayui_core::Accessible::new(
                            eayui_core::AccessRole::Button,
                            if pt.label.is_empty() {
                                format!("Bar {}", idx + 1)
                            } else {
                                pt.label.as_ref().to_string()
                            },
                        )
                        .selected(is_sel),
                    );
                }
                col.build(arena)
            })
            .collect();

        self.wrap_with_y_axis(arena, theme, s, peak, suffix, cols, dense)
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
        let is_stacked = self.kind == ChartKind::StackedBar;
        let is_rtl = self.direction == ChartDirection::Rtl;
        let visible_series: Vec<&ChartSeries<'_>> =
            self.series.iter().filter(|ser| !ser.hidden).collect();
        let peak = if is_stacked {
            (0..self.categories.len())
                .map(|i| {
                    visible_series
                        .iter()
                        .map(|ser| ser.values.get(i).copied().unwrap_or(0.0))
                        .sum::<f32>()
                })
                .fold(0.0_f32, f32::max)
        } else {
            visible_series
                .iter()
                .flat_map(|ser| ser.values.iter().copied())
                .fold(0.0_f32, f32::max)
        };
        let h_max = self.height.max(48.0);
        let top = self.axis_top(peak);

        let mut indices: Vec<usize> = (0..self.categories.len()).collect();
        if is_rtl {
            indices.reverse();
        }

        let cols: Vec<NodeId> = indices
            .into_iter()
            .map(|cat_idx| {
                let cat_lbl = &self.categories[cat_idx];
                let is_sel = self.selected == Some(cat_idx);
                let bars: Vec<NodeId> = visible_series
                    .iter()
                    .map(|ser| {
                        let v = ser.values.get(cat_idx).copied().unwrap_or(0.0);
                        let raw_h = if peak <= f32::EPSILON {
                            4.0
                        } else {
                            ((v / top) * h_max).max(4.0)
                        };
                        let h = (raw_h * spawn_t).max(4.0);
                        let col_fill = if is_sel {
                            ser.color
                        } else {
                            ser.color.with_alpha(0.86)
                        };
                        let inner = build_patterned_bar(
                            arena,
                            h,
                            col_fill,
                            ser.color,
                            if is_stacked { 3.0 } else { s.bar_radius },
                            s.pattern,
                            None,
                        );
                        if is_stacked {
                            return inner;
                        }
                        let mut items = Vec::with_capacity(2);
                        if self.show_values {
                            let value = format_chart_value(v, suffix);
                            items.push(text_mono(arena, value, c.text_muted, 9.5));
                        }
                        items.push(inner);
                        div()
                            .col()
                            .grow(1.0)
                            .basis_0()
                            .items_center()
                            .gap(4.0)
                            .children(items)
                            .build(arena)
                    })
                    .collect();

                let bar_group = if bars.is_empty() {
                    div().w_full().h(4.0).bg(c.elevated).build(arena)
                } else if is_stacked {
                    div()
                        .col()
                        .w_full()
                        .max_w(MAX_BAR_W)
                        .items_center()
                        .gap(1.5)
                        .children(bars.into_iter().rev())
                        .build(arena)
                } else {
                    div()
                        .row()
                        .w_full()
                        .max_w(MAX_BAR_W * 0.6 * bars.len() as f32)
                        .items_end()
                        .gap(3.0)
                        .children(bars)
                        .build(arena)
                };

                let mut slot = Vec::with_capacity(2);
                if is_stacked && self.show_values {
                    let total: f32 = visible_series
                        .iter()
                        .filter_map(|ser| ser.values.get(cat_idx))
                        .sum();
                    let total = format_chart_value(total, suffix);
                    slot.push(text_mono(arena, total, c.text_muted, 10.0));
                }
                slot.push(bar_group);
                let mut col_children = vec![bar_slot(arena, h_max, slot)];
                if self.show_x_axis {
                    col_children.push(text(
                        arena,
                        cat_lbl.as_ref(),
                        if is_sel { c.text } else { c.text_muted },
                        theme.type_scale.caption,
                    ));
                }

                let mut col = div()
                    .col()
                    .grow(1.0)
                    .items_center()
                    .gap(theme.space.xs)
                    .children(col_children);
                if is_sel {
                    col = col.bg(c.accent.with_alpha(0.06)).rounded(theme.radius.sm);
                }
                if let Some(base) = self.on_select_base {
                    let cat_lbl = self
                        .categories
                        .get(cat_idx)
                        .filter(|s| !s.is_empty())
                        .map(|s| s.as_ref().to_string())
                        .unwrap_or_else(|| format!("Category {}", cat_idx + 1));
                    col = col
                        .on_click(Action::from_id(base + cat_idx as u64))
                        .accessible(
                            eayui_core::Accessible::new(eayui_core::AccessRole::Button, cat_lbl)
                                .selected(is_sel),
                        );
                }
                col.build(arena)
            })
            .collect();

        self.wrap_with_y_axis(arena, theme, s, peak, suffix, cols, false)
    }

    #[allow(clippy::too_many_arguments)]
    fn wrap_with_y_axis(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        s: &ResolvedChartStyle,
        peak: f32,
        suffix: &str,
        cols: Vec<NodeId>,
        dense: bool,
    ) -> NodeId {
        let c = &theme.colors;
        let show_grid = self.show_grid && self.kind != ChartKind::Sparkline;
        let show_y = show_grid && self.show_y_axis;
        let is_rtl = self.direction == ChartDirection::Rtl;
        let plot_w = if show_y {
            (self.width - 42.0).max(100.0)
        } else {
            self.width
        };

        let plot_row = div()
            .row()
            .w(plot_w)
            .items_end()
            .gap(if dense { 2.0 } else { theme.space.sm })
            .children(cols)
            .build(arena);

        if !show_grid {
            return plot_row;
        }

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

        if !show_y {
            return plot_with_grid;
        }

        let ticks = compute_y_ticks(self.axis_top(peak));
        let tick_nodes: Vec<NodeId> = ticks
            .iter()
            .map(|&v| text_mono(arena, format_tick(v, ticks[1], suffix), c.text_muted, 10.0))
            .collect();
        let y_axis = div()
            .col()
            .w(36.0)
            .h(self.height)
            .items_end()
            .justify_between()
            .children(tick_nodes)
            .build(arena);

        let pair = if is_rtl {
            [plot_with_grid, y_axis]
        } else {
            [y_axis, plot_with_grid]
        };
        div()
            .row()
            .w(self.width)
            .items_start()
            .gap(6.0)
            .children(pair)
            .build(arena)
    }
}

/// Fixed-height box that stands its bar on the baseline, whatever the other bars measure.
fn bar_slot(arena: &mut UiArena, height: f32, items: Vec<NodeId>) -> NodeId {
    div()
        .col()
        .w_full()
        .h(height)
        .shrink_0()
        .items_center()
        .justify_end()
        .gap(4.0)
        .children(items)
        .build(arena)
}
