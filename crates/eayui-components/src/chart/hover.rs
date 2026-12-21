use eayui_core::Action;
use eayui_core::{ActionId, EayTheme, NodeId, Rgba, UiArena, div};

use super::Chart;
use super::tooltip::{ChartTooltip, ChartTooltipEntry, ChartTooltipIndicator};
use super::types::{ChartKind, ChartSeries, format_chart_value, slice_palette_color};

impl<'a> Chart<'a> {
    /// Explicitly enables or disables interactive hover tooltips on this chart.
    ///
    /// When unset (`None`), inherits the global [`UiArena::chart_tooltips_enabled`] toggle.
    #[must_use]
    pub fn show_tooltip(mut self, show: bool) -> Self {
        self.show_tooltip = Some(show);
        self
    }

    /// Sets the swatch indicator style (`Dot`, `Line`, `Dashed`, `None`) for the hover tooltip.
    #[must_use]
    pub fn tooltip_indicator(mut self, indicator: ChartTooltipIndicator) -> Self {
        self.tooltip_indicator = indicator;
        self
    }

    /// Wraps `plot_node` with continuous pointer tracking and a spring-animated hover tooltip.
    pub(super) fn attach_hover_tooltip(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        fill: Rgba,
        suffix: &str,
        spawn_t: f32,
        plot_node: NodeId,
    ) -> NodeId {
        let enabled = self.show_tooltip.unwrap_or(arena.chart_tooltips_enabled);
        let hover_key = self
            .anim_id
            .map(|id| 0x4856_0000_0000_0000 ^ id)
            .unwrap_or_else(|| 0x4857_0000_0000_0000 ^ arena.next_auto_key());

        // Slice arcs overlap as boxes, so pie clicks resolve by angle on the tracked wrapper.
        let slice_base = self
            .on_select_base
            .filter(|_| matches!(self.kind, ChartKind::Pie | ChartKind::Donut));
        let live_hit = if enabled || slice_base.is_some() {
            arena
                .pointer_in(hover_key)
                .and_then(|(lx, ly, rect)| self.hit_test_plot(theme, fill, spawn_t, lx, ly, rect))
        } else {
            None
        };
        let wrap = |arena: &mut UiArena, hit: Option<usize>, layers: Vec<NodeId>| {
            let w = div().col().track_bounds(hover_key).children(layers);
            match (slice_base, hit) {
                (Some(base), Some(i)) => {
                    let lbl = self
                        .points
                        .get(i)
                        .map(|p| p.label.as_ref())
                        .unwrap_or("Chart slice");
                    w.on_click(Action::from_id(base + i as ActionId))
                        .accessible(eayui_core::Accessible::new(
                            eayui_core::AccessRole::Button,
                            lbl,
                        ))
                }
                _ => w,
            }
            .build(arena)
        };

        if !enabled {
            let _ = arena.animate_spring(hover_key ^ 0x11, 0.0);
            return match slice_base {
                Some(_) => wrap(arena, live_hit.map(|h| h.index), vec![plot_node]),
                None => plot_node,
            };
        }

        let is_hovered = live_hit.is_some();
        if let Some(ref hit) = live_hit {
            arena.set_last_hover_index(hover_key, hit.index);
        }

        let vis_key = hover_key ^ 0x11;
        let vis = arena
            .animate_spring(vis_key, if is_hovered { 1.0 } else { 0.0 })
            .clamp(0.0, 1.0);

        let x_key = hover_key ^ 0x22;
        let y_key = hover_key ^ 0x33;
        if !is_hovered && vis <= 0.015 {
            arena.spring_values.remove(&x_key);
            arena.spring_values.remove(&y_key);
        }

        let mut layers = vec![plot_node];
        let clicked = live_hit.as_ref().map(|h| h.index);

        let active_hit = live_hit.or_else(|| {
            if vis <= 0.015 {
                return None;
            }
            let rect = arena.tracked_bounds(hover_key)?;
            let idx = arena.last_hover_index(hover_key)?;
            self.hit_for_index(theme, fill, spawn_t, idx, rect)
        });

        if vis > 0.015
            && let Some(hit) = active_hit
            && let Some(rect) = arena.tracked_bounds(hover_key)
            && let Some((tooltip_node, tip_w, tip_h)) =
                self.build_hover_tooltip_card(arena, theme, fill, suffix, hit.index)
        {
            let c = &theme.colors;
            if let Some((bx, by, bw, bh)) = hit.band {
                layers.push(
                    div()
                        .absolute()
                        .inset(Some(by), None, None, Some(bx))
                        .w(bw)
                        .h(bh)
                        .bg(c.text.with_alpha(0.065 * vis))
                        .rounded(4.0)
                        .z_index(10)
                        .build(arena),
                );
            }

            if let Some((cx, top_y, bot_y)) = hit.crosshair_x {
                layers.push(
                    div()
                        .absolute()
                        .inset(Some(top_y), None, None, Some(cx - 0.5))
                        .w(1.0)
                        .h((bot_y - top_y).max(1.0))
                        .bg(c.text_muted.with_alpha(0.45 * vis))
                        .z_index(15)
                        .build(arena),
                );
            }

            for (dx, dy, col) in &hit.active_dots {
                layers.push(
                    div()
                        .absolute()
                        .inset(Some(*dy - 6.0), None, None, Some(*dx - 6.0))
                        .w(12.0)
                        .h(12.0)
                        .bg(col.with_alpha(0.24 * vis))
                        .rounded(6.0)
                        .z_index(18)
                        .build(arena),
                );
                layers.push(
                    div()
                        .absolute()
                        .inset(Some(*dy - 3.5), None, None, Some(*dx - 3.5))
                        .w(7.0)
                        .h(7.0)
                        .bg(*col)
                        .border(1.5, c.surface)
                        .rounded(3.5)
                        .opacity(vis)
                        .z_index(19)
                        .build(arena),
                );
            }

            let right_x = hit.anchor_x + 12.0;
            let left_x = hit.anchor_x - tip_w - 12.0;
            let target_x = if right_x + tip_w <= rect.width - 4.0 {
                right_x
            } else if left_x >= 4.0 {
                left_x
            } else {
                right_x.clamp(4.0, (rect.width - tip_w - 4.0).max(4.0))
            };
            let target_y =
                (hit.anchor_y - tip_h * 0.5).clamp(4.0, (rect.height - tip_h - 4.0).max(4.0));

            let glide_x = arena.animate_spring(x_key, target_x);
            let glide_y = arena.animate_spring(y_key, target_y);
            let shoom_dy = (1.0 - vis) * 9.0;

            layers.push(
                div()
                    .absolute()
                    .inset(Some(glide_y), None, None, Some(glide_x))
                    .opacity(vis)
                    .translate(0.0, shoom_dy)
                    .z_index(120)
                    .child(tooltip_node)
                    .build(arena),
            );
        }

        wrap(arena, clicked, layers)
    }

    /// Builds the floating shadcn [`ChartTooltip`] node and its estimated `(width, height)`.
    fn build_hover_tooltip_card(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        fill: Rgba,
        suffix: &str,
        idx: usize,
    ) -> Option<(NodeId, f32, f32)> {
        let is_multi = !self.series.is_empty();
        let is_stacked = matches!(self.kind, ChartKind::StackedBar | ChartKind::StackedArea);
        let is_pie = matches!(self.kind, ChartKind::Pie | ChartKind::Donut);

        if is_multi {
            let heading = self.categories.get(idx)?.as_ref();
            let visible: Vec<&ChartSeries<'_>> =
                self.series.iter().filter(|ser| !ser.hidden).collect();
            if visible.is_empty() {
                return None;
            }
            let mut entries = Vec::with_capacity(visible.len());
            let mut sum = 0.0_f32;
            for ser in &visible {
                let v = ser.values.get(idx).copied().unwrap_or(0.0);
                sum += v;
                entries.push(ChartTooltipEntry::new(
                    ser.name.as_ref(),
                    format_chart_value(v, suffix),
                    ser.color,
                ));
            }
            let tip_w = 164.0_f32;
            let has_total = is_stacked && visible.len() > 1;
            let tip_h = 34.0 + entries.len() as f32 * 19.0 + if has_total { 24.0 } else { 0.0 };
            let mut tip = ChartTooltip::new(entries)
                .heading(heading)
                .indicator(self.tooltip_indicator)
                .width(tip_w);
            if has_total {
                tip = tip.total("Total", format_chart_value(sum, suffix));
            }
            Some((tip.build(arena, theme), tip_w, tip_h))
        } else {
            let pt = self.points.get(idx)?;
            let col = pt.color.unwrap_or_else(|| {
                if is_pie || self.kind == ChartKind::Radial {
                    slice_palette_color(theme, idx)
                } else {
                    fill
                }
            });
            let val_str = if is_pie {
                let total: f32 = self
                    .points
                    .iter()
                    .map(|p| p.value.max(0.0))
                    .sum::<f32>()
                    .max(1.0);
                let pct = (pt.value.max(0.0) / total) * 100.0;
                format!("{} ({pct:.0}%)", format_chart_value(pt.value, suffix))
            } else {
                format_chart_value(pt.value, suffix)
            };
            let metric_label = self
                .title
                .as_deref()
                .filter(|t| t.len() <= 16)
                .unwrap_or("Value");
            let tip_w = if is_pie { 164.0 } else { 148.0 };
            let tip_h = 52.0;
            let tip = ChartTooltip::new([ChartTooltipEntry::new(metric_label, val_str, col)])
                .heading(pt.label.as_ref())
                .indicator(self.tooltip_indicator)
                .width(tip_w)
                .build(arena, theme);
            Some((tip, tip_w, tip_h))
        }
    }
}
