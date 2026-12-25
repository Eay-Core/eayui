use eayui_core::Action;
use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div, text, text_mono};

use super::Chart;
use super::primitives::{gpu_area_trap, gpu_line, sample_curve_points};
use super::types::{
    ChartDirection, ChartDotStyle, ChartKind, ChartSeries, ResolvedChartStyle, compute_y_ticks,
    format_chart_value, format_tick, slice_palette_color,
};

impl<'a> Chart<'a> {
    /// Renders anti-aliased GPU Line, Area, StackedArea, and Wave plots (single- and multi-series).
    pub(super) fn build_cartesian_curve_plot(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        s: &ResolvedChartStyle,
        fill: Rgba,
        suffix: &str,
        spawn_t: f32,
    ) -> NodeId {
        let c = &theme.colors;
        let is_multi = !self.series.is_empty();
        let is_area = matches!(
            self.kind,
            ChartKind::Area | ChartKind::StackedArea | ChartKind::Wave
        );
        let is_stacked = self.kind == ChartKind::StackedArea && is_multi;
        let is_rtl = self.direction == ChartDirection::Rtl;

        let visible: Vec<&ChartSeries<'_>> = self.series.iter().filter(|ser| !ser.hidden).collect();
        let n_cats = if is_multi {
            self.categories.len()
        } else {
            self.points.len()
        };
        if n_cats == 0 {
            return div().w(self.width).h(self.height).build(arena);
        }

        // Compute peak across single or multi/stacked series
        let peak = if is_stacked {
            (0..n_cats)
                .map(|i| {
                    visible
                        .iter()
                        .map(|ser| ser.values.get(i).copied().unwrap_or(0.0))
                        .sum::<f32>()
                })
                .fold(0.0_f32, f32::max)
                .max(1.0)
        } else if is_multi {
            visible
                .iter()
                .flat_map(|ser| ser.values.iter().copied())
                .fold(0.0_f32, f32::max)
                .max(1.0)
        } else {
            self.points
                .iter()
                .map(|p| p.value)
                .fold(0.0_f32, f32::max)
                .max(1.0)
        };
        let peak = self.axis_top(peak);

        let show_y = self.show_y_axis && self.show_grid;
        let y_axis_w = if show_y { 36.0 } else { 0.0 };
        let plot_w = (self.width - y_axis_w - if show_y { 6.0 } else { 0.0 }).max(100.0);
        let plot_h = self.height.max(60.0);
        let pad_x = if n_cats <= 8 { 14.0 } else { 6.0 };
        let top_pad = if self.show_values || self.custom_labels {
            18.0
        } else {
            8.0
        };
        let usable_h = (plot_h - top_pad - 4.0).max(24.0);
        let base_y = plot_h - 2.0;

        let x_for = |idx: usize| -> f32 {
            let t = if n_cats <= 1 {
                0.5
            } else {
                idx as f32 / (n_cats - 1) as f32
            };
            let t = if is_rtl { 1.0 - t } else { t };
            pad_x + t * (plot_w - pad_x * 2.0).max(10.0)
        };
        let y_for = |val: f32| -> f32 {
            let frac = ((val / peak) * spawn_t).clamp(0.0, 1.0);
            base_y - frac * usable_h
        };

        let mut layers: Vec<NodeId> = Vec::new();

        // Horizontal reference gridlines
        if self.show_grid {
            for frac in [0.0_f32, 0.5, 1.0] {
                let gy = top_pad + frac * usable_h;
                layers.push(gpu_line(arena, 0.0, gy, plot_w, gy, 1.0, 0.0, s.grid));
            }
        }

        // Build per-series coordinate arrays (stacked or overlaid)
        let mut series_coords: Vec<(Vec<(f32, f32)>, Rgba)> = Vec::new();
        if is_multi {
            let mut accum = vec![0.0_f32; n_cats];
            for ser in &visible {
                let mut pts = Vec::with_capacity(n_cats);
                for (i, acc) in accum.iter_mut().enumerate().take(n_cats) {
                    let v = ser.values.get(i).copied().unwrap_or(0.0);
                    let total_v = if is_stacked {
                        *acc += v;
                        *acc
                    } else {
                        v
                    };
                    pts.push((x_for(i), y_for(total_v)));
                }
                series_coords.push((pts, ser.color));
            }
        } else {
            let pts: Vec<(f32, f32)> = self
                .points
                .iter()
                .enumerate()
                .map(|(i, pt)| (x_for(i), y_for(pt.value)))
                .collect();
            series_coords.push((pts, fill));
        }

        // Draw areas back-to-front (for stacked, draw top cumulative layer first!)
        if is_area {
            let iter_indices: Vec<usize> = if is_stacked {
                (0..series_coords.len()).rev().collect()
            } else {
                (0..series_coords.len()).collect()
            };
            for s_idx in iter_indices {
                let (ref pts, col) = series_coords[s_idx];
                let sampled = sample_curve_points(pts, self.curve, top_pad, base_y);
                let top_col = col.with_alpha(if is_stacked { 0.42 } else { 0.38 });
                let bot_col = col.with_alpha(0.03);
                for seg in sampled.windows(2) {
                    layers.push(gpu_area_trap(
                        arena, seg[0].0, seg[0].1, seg[1].0, seg[1].1, base_y, top_col, bot_col,
                    ));
                }
            }
        }

        // Draw crisp anti-aliased strokes
        let stroke_w = if n_cats > 20 { 1.75 } else { 2.2 };
        for (pts, col) in &series_coords {
            let sampled = sample_curve_points(pts, self.curve, top_pad, base_y);
            for seg in sampled.windows(2) {
                layers.push(gpu_line(
                    arena, seg[0].0, seg[0].1, seg[1].0, seg[1].1, stroke_w, 0.0, *col,
                ));
            }
        }

        // Vertical guide line on selected index
        if let Some(sel) = self.selected
            && sel < n_cats
        {
            let sx = x_for(sel);
            layers.push(gpu_line(
                arena,
                sx,
                top_pad,
                sx,
                base_y,
                1.0,
                3.0,
                c.border_strong,
            ));
        }

        // Data-point dots & value/custom labels
        for (s_idx, (pts, col)) in series_coords.iter().enumerate() {
            for (i, &(px, py)) in pts.iter().enumerate() {
                let is_sel = self.selected == Some(i);
                let dot_col = match self.dot_style {
                    ChartDotStyle::Colored => self
                        .points
                        .get(i)
                        .and_then(|p| p.color)
                        .unwrap_or_else(|| slice_palette_color(theme, i)),
                    _ => *col,
                };
                let draw_dot = self.dot_style != ChartDotStyle::None || is_sel;
                if draw_dot {
                    let r = if is_sel || self.dot_style == ChartDotStyle::Ring {
                        4.5
                    } else {
                        3.5
                    };
                    let mut dot = div()
                        .absolute()
                        .inset(Some(py - r), None, None, Some(px - r))
                        .w(r * 2.0)
                        .h(r * 2.0)
                        .rounded(99.0);
                    if self.dot_style == ChartDotStyle::Ring {
                        dot = dot.bg(s.bg).border(2.0, dot_col);
                    } else {
                        dot = dot.bg(dot_col);
                        if is_sel {
                            dot = dot.border(1.5, s.bg);
                        }
                    }
                    layers.push(dot.build(arena));
                }

                // Point value / custom category label (top series only for clarity)
                if s_idx == 0 && (self.show_values || self.custom_labels) && n_cats <= 10 {
                    let lbl_txt = if self.custom_labels && !is_multi {
                        self.points
                            .get(i)
                            .map(|p| p.label.as_ref().to_string())
                            .unwrap_or_default()
                    } else if !is_multi {
                        self.points
                            .get(i)
                            .map(|p| format_chart_value(p.value, suffix))
                            .unwrap_or_default()
                    } else {
                        visible
                            .first()
                            .and_then(|ser| ser.values.get(i))
                            .map(|&v| format_chart_value(v, suffix))
                            .unwrap_or_default()
                    };
                    let lbl_node = div()
                        .absolute()
                        .inset(
                            Some((py - 18.0).max(0.0)),
                            None,
                            None,
                            Some((px - 18.0).max(0.0)),
                        )
                        .w(36.0)
                        .row()
                        .justify_center()
                        .child(text_mono(arena, lbl_txt, c.text_secondary, 9.5))
                        .build(arena);
                    layers.push(lbl_node);
                }
            }
        }

        // Invisible click-to-select columns over the plot
        if let Some(base) = self.on_select_base {
            let slot_w = (plot_w / n_cats as f32).max(4.0);
            for i in 0..n_cats {
                let visual_i = if is_rtl { n_cats - 1 - i } else { i };
                let pt_lbl = if is_multi {
                    self.categories.get(i).map(|s| s.as_ref())
                } else {
                    self.points.get(i).map(|p| p.label.as_ref())
                }
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .unwrap_or_else(|| format!("Data point {}", i + 1));
                let hit = div()
                    .absolute()
                    .inset(Some(0.0), None, None, Some(visual_i as f32 * slot_w))
                    .w(slot_w)
                    .h(plot_h)
                    .on_click(Action::from_id(base + i as u64))
                    .accessible(
                        eayui_core::Accessible::new(eayui_core::AccessRole::Button, pt_lbl)
                            .selected(self.selected == Some(i)),
                    )
                    .build(arena);
                layers.push(hit);
            }
        }

        let canvas = div()
            .w(plot_w)
            .h(plot_h)
            .clip()
            .children(layers)
            .build(arena);

        // X-axis tick labels (skip intermediate ticks on dense time series)
        let mut stack_children = vec![canvas];
        if self.show_x_axis {
            let stride = if n_cats > 14 { (n_cats / 6).max(1) } else { 1 };
            let mut x_nodes = Vec::new();
            let indices: Vec<usize> = if is_rtl {
                (0..n_cats).rev().collect()
            } else {
                (0..n_cats).collect()
            };
            for i in indices {
                if i % stride != 0 && i + 1 != n_cats {
                    continue;
                }
                let lbl_str = if is_multi {
                    self.categories.get(i).map(|s| s.as_ref()).unwrap_or("")
                } else {
                    self.points.get(i).map(|p| p.label.as_ref()).unwrap_or("")
                };
                let is_sel = self.selected == Some(i);
                x_nodes.push(text(
                    arena,
                    lbl_str,
                    if is_sel { c.text } else { c.text_muted },
                    10.5,
                ));
            }
            let x_axis = div()
                .row()
                .w(plot_w)
                .px(if n_cats <= 8 { 6.0 } else { 2.0 })
                .justify_between()
                .children(x_nodes)
                .build(arena);
            stack_children.push(x_axis);
        }

        let plot_col = div()
            .col()
            .w(plot_w)
            .gap(6.0)
            .children(stack_children)
            .build(arena);

        if !show_y {
            return plot_col;
        }

        let ticks = compute_y_ticks(peak);
        let y_nodes: Vec<NodeId> = ticks
            .iter()
            .map(|&v| text_mono(arena, format_tick(v, ticks[1], suffix), c.text_muted, 10.0))
            .collect();
        let y_axis = div()
            .col()
            .w(36.0)
            .h(plot_h)
            .items_end()
            .justify_between()
            .children(y_nodes)
            .build(arena);

        if is_rtl {
            div()
                .row()
                .w(self.width)
                .items_start()
                .gap(6.0)
                .children([plot_col, y_axis])
                .build(arena)
        } else {
            div()
                .row()
                .w(self.width)
                .items_start()
                .gap(6.0)
                .children([y_axis, plot_col])
                .build(arena)
        }
    }
}
