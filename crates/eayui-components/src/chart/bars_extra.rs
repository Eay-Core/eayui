use eayui_core::Action;
use eayui_core::{EayTheme, Gradient, NodeId, Rgba, UiArena, div, text, text_medium, text_mono};

use super::Chart;
use super::primitives::{gpu_line, readable_on};
use super::types::{ChartDirection, ChartFillPattern, ResolvedChartStyle, format_chart_value};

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
        let is_rtl = self.direction == ChartDirection::Rtl;
        let peak = self
            .points
            .iter()
            .map(|p| p.value)
            .fold(0.0_f32, f32::max)
            .max(1.0);
        let inside_lbl = self.custom_labels;
        // The names get the room they need, up to a third of the chart.
        let longest = self.points.iter().map(|p| p.label.chars().count()).max();
        let lbl_w = (longest.unwrap_or(0) as f32 * 6.6).clamp(32.0, (self.width * 0.34).max(32.0));
        let max_bar_w = if inside_lbl {
            (self.width - 56.0).max(90.0)
        } else {
            (self.width - lbl_w - 64.0).max(80.0)
        };
        // The rows share the height; each has 10 px around its bar.
        let row_h = self.height / self.points.len().max(1) as f32;
        let bar_h = (row_h - 10.0).clamp(if inside_lbl { 24.0 } else { 18.0 }, 44.0);

        let rows: Vec<NodeId> = self
            .points
            .iter()
            .enumerate()
            .map(|(idx, pt)| {
                let is_sel = self.selected == Some(idx);
                let ratio = (pt.value / peak).clamp(0.04, 1.0) * spawn_t;
                let bar_w = (ratio * max_bar_w).max(if inside_lbl { 52.0 } else { 8.0 });
                let pt_fill = pt.color.unwrap_or(fill);
                let bar_col = if is_sel || self.active_index == Some(idx) {
                    pt_fill
                } else if self.active_index.is_some() {
                    pt_fill.with_alpha(0.3)
                } else {
                    pt_fill.with_alpha(0.88)
                };

                let fill_bar = if inside_lbl {
                    div()
                        .row()
                        .w(bar_w)
                        .h(bar_h)
                        .px(8.0)
                        .items_center()
                        .bg(bar_col)
                        .rounded(s.bar_radius)
                        .child(text_medium(
                            arena,
                            pt.label.as_ref(),
                            readable_on(theme, bar_col),
                            11.0,
                        ))
                        .build(arena)
                } else {
                    match s.pattern {
                        ChartFillPattern::Striped => {
                            let count = ((bar_w / 7.0).ceil() as usize).clamp(1, 400);
                            let segs: Vec<NodeId> = (0..count)
                                .map(|_| {
                                    div()
                                        .w(5.0)
                                        .h(bar_h)
                                        .shrink_0()
                                        .bg(bar_col)
                                        .rounded(1.5)
                                        .build(arena)
                                })
                                .collect();
                            div()
                                .row()
                                .w(bar_w)
                                .h(bar_h)
                                .gap(2.0)
                                .bg(bar_col.with_alpha(0.15))
                                .rounded(s.bar_radius)
                                .clip()
                                .children(segs)
                                .build(arena)
                        }
                        ChartFillPattern::Gradient => div()
                            .w(bar_w)
                            .h(bar_h)
                            .bg_gradient(Gradient::linear(
                                90.0,
                                bar_col.with_alpha(bar_col.a * 0.25),
                                bar_col,
                            ))
                            .rounded(s.bar_radius)
                            .build(arena),
                        _ => div()
                            .w(bar_w)
                            .h(bar_h)
                            .bg(bar_col)
                            .rounded(s.bar_radius)
                            .build(arena),
                    }
                };

                let val = text_mono(
                    arena,
                    format_chart_value(pt.value, suffix),
                    if is_sel { c.text } else { c.text_muted },
                    11.0,
                );
                let val_box = div()
                    .row()
                    .w(44.0)
                    .justify_end()
                    .items_center()
                    .child(val)
                    .build(arena);

                let track = div()
                    .row()
                    .w(max_bar_w)
                    .h(bar_h)
                    .items_center()
                    .justify_start()
                    .rounded(s.bar_radius)
                    .child(fill_bar)
                    .build(arena);

                let items: Vec<NodeId> = if inside_lbl {
                    if is_rtl {
                        vec![val_box, track]
                    } else {
                        vec![track, val_box]
                    }
                } else {
                    let lbl_box = div()
                        .row()
                        .w(lbl_w)
                        .shrink_0()
                        .items_center()
                        .child(text_medium(
                            arena,
                            pt.label.as_ref(),
                            if is_sel { c.text } else { c.text_secondary },
                            11.0,
                        ))
                        .build(arena);
                    if is_rtl {
                        vec![val_box, track, lbl_box]
                    } else {
                        vec![lbl_box, track, val_box]
                    }
                };

                let mut row = div()
                    .row()
                    .w(self.width)
                    .items_center()
                    .gap(6.0)
                    .py(2.0)
                    .px(2.0)
                    .rounded(theme.radius.sm)
                    .hover_bg(c.hover)
                    .children(items);
                if is_sel {
                    row = row.bg(c.accent.with_alpha(0.08));
                }
                if let Some(base) = self.on_select_base {
                    row = row.on_click(Action::from_id(base + idx as u64)).accessible(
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
                row.build(arena)
            })
            .collect();

        div()
            .col()
            .w(self.width)
            .gap(6.0)
            .children(rows)
            .build(arena)
    }

    pub(super) fn build_negative_bars(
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
            .map(|p| p.value.abs())
            .fold(0.0_f32, f32::max)
            .max(1.0);
        let half_h = (self.height * 0.5).max(32.0);
        let cols: Vec<NodeId> = self
            .points
            .iter()
            .enumerate()
            .map(|(idx, pt)| {
                let is_sel = self.selected == Some(idx);
                let is_pos = pt.value >= 0.0;
                let bh = ((pt.value.abs() / peak) * (half_h - 16.0) * spawn_t).max(4.0);
                let bar_col = pt
                    .color
                    .unwrap_or(if is_pos { fill } else { fill.with_alpha(0.65) });
                let bar_node = div()
                    .w_full()
                    .max_w(super::bars::MAX_BAR_W)
                    .h(bh)
                    .bg(if is_sel {
                        bar_col
                    } else {
                        bar_col.with_alpha(0.88)
                    })
                    .hover_bg(bar_col)
                    .rounded(s.bar_radius)
                    .build(arena);
                let lbl_txt = text(arena, pt.label.as_ref(), c.text_muted, 10.0);
                let val_txt = text_mono(
                    arena,
                    format_chart_value(pt.value, suffix),
                    c.text_secondary,
                    9.5,
                );

                let top_slot = if is_pos {
                    let mut items = Vec::new();
                    if self.show_values {
                        items.push(val_txt);
                    }
                    items.push(bar_node);
                    div()
                        .col()
                        .w_full()
                        .h(half_h)
                        .items_center()
                        .justify_end()
                        .gap(3.0)
                        .children(items)
                        .build(arena)
                } else {
                    div()
                        .col()
                        .w_full()
                        .h(half_h)
                        .items_center()
                        .justify_end()
                        .py(3.0)
                        .child(lbl_txt)
                        .build(arena)
                };

                let bot_slot = if !is_pos {
                    let mut items = vec![bar_node];
                    if self.show_values {
                        items.push(val_txt);
                    }
                    div()
                        .col()
                        .w_full()
                        .h(half_h)
                        .items_center()
                        .justify_start()
                        .gap(3.0)
                        .children(items)
                        .build(arena)
                } else {
                    div()
                        .col()
                        .w_full()
                        .h(half_h)
                        .items_center()
                        .justify_start()
                        .py(3.0)
                        .child(lbl_txt)
                        .build(arena)
                };

                let mut col = div()
                    .col()
                    .grow(1.0)
                    .items_center()
                    .children([top_slot, bot_slot]);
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

        let zero_line = gpu_line(
            arena,
            0.0,
            half_h,
            self.width,
            half_h,
            1.0,
            0.0,
            c.border_strong,
        );
        let row = div()
            .row()
            .w(self.width)
            .h(half_h * 2.0)
            .gap(theme.space.sm)
            .children(cols)
            .build(arena);
        div()
            .col()
            .w(self.width)
            .h(half_h * 2.0)
            .children([zero_line, row])
            .build(arena)
    }
}
