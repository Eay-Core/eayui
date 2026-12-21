use eayui_core::Action;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use eayui_core::{EayTheme, NodeId, UiArena, div, text, text_bold, text_medium, text_mono};

use super::Chart;
use super::primitives::{gpu_arc, gpu_line};
use super::types::{ChartPieLabelMode, ChartRadialMode, format_chart_value, slice_palette_color};

impl<'a> Chart<'a> {
    /// Renders anti-aliased GPU SDF Pie and Donut charts (solid, separator-none,
    /// outer leader labels, inside labels, legend, exploded active slice, center KPI,
    /// and concentric stacked double-ring).
    pub(super) fn build_pie_donut_chart(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        is_donut: bool,
        suffix: &str,
        spawn_t: f32,
    ) -> NodeId {
        let c = &theme.colors;
        let total: f32 = self.points.iter().map(|p| p.value).sum::<f32>().max(1.0);
        let stage_h = self.height.clamp(140.0, 230.0);
        let stage_w = self.width.max(stage_h);
        let cx = stage_w * 0.5;
        let cy = stage_h * 0.5;
        let has_outer_lbls = matches!(
            self.pie_label_mode,
            ChartPieLabelMode::Outside | ChartPieLabelMode::OutsideCustom
        );
        let outer_r = if has_outer_lbls {
            (stage_h * 0.35).clamp(40.0, 74.0)
        } else {
            (stage_h * 0.43).clamp(48.0, 86.0)
        };
        let inner_ratio = if is_donut {
            self.donut_inner_ratio.clamp(0.38, 0.78)
        } else {
            0.0
        };

        let mut layers: Vec<NodeId> = Vec::new();
        let mut acc = -FRAC_PI_2;
        for (i, pt) in self.points.iter().enumerate() {
            let sweep = ((pt.value / total) * TAU * spawn_t).max(0.01);
            let col = pt.color.unwrap_or_else(|| slice_palette_color(theme, i));
            let is_active = self.active_index == Some(i) || self.selected == Some(i);
            let mid_a = acc + sweep * 0.5;
            let explode = if is_active && self.active_index.is_some() {
                5.0
            } else {
                0.0
            };
            let scx = cx + explode * mid_a.cos();
            let scy = cy + explode * mid_a.sin();
            let slice_r = if is_active && self.active_index.is_some() {
                outer_r + 3.0
            } else {
                outer_r
            };

            layers.push(gpu_arc(
                arena,
                scx,
                scy,
                slice_r,
                inner_ratio,
                acc,
                sweep,
                self.pie_gap,
                false,
                col,
                None,
            ));

            // Outer translucent highlight ring on active exploded slice (shadcn Donut Active / Interactive)
            if is_active && self.active_index.is_some() && is_donut {
                layers.push(gpu_arc(
                    arena,
                    scx,
                    scy,
                    slice_r + 8.0,
                    (slice_r + 2.5) / (slice_r + 8.0),
                    acc,
                    sweep,
                    0.0,
                    false,
                    col.with_alpha(0.38),
                    None,
                ));
            }

            // Slice labels
            match self.pie_label_mode {
                ChartPieLabelMode::Inside => {
                    let lr = if is_donut {
                        outer_r * (inner_ratio + (1.0 - inner_ratio) * 0.5)
                    } else {
                        outer_r * 0.62
                    };
                    let lx = scx + lr * mid_a.cos();
                    let ly = scy + lr * mid_a.sin();
                    layers.push(
                        div()
                            .absolute()
                            .inset(Some(ly - 7.0), None, None, Some(lx - 22.0))
                            .w(44.0)
                            .row()
                            .justify_center()
                            .child(text_medium(arena, pt.label.as_ref(), c.on_accent, 9.5))
                            .build(arena),
                    );
                }
                ChartPieLabelMode::Outside => {
                    let p0x = scx + (outer_r + 2.0) * mid_a.cos();
                    let p0y = scy + (outer_r + 2.0) * mid_a.sin();
                    let p1x = scx + (outer_r + 12.0) * mid_a.cos();
                    let p1y = scy + (outer_r + 12.0) * mid_a.sin();
                    layers.push(gpu_line(arena, p0x, p0y, p1x, p1y, 1.0, 0.0, col));
                    let tx = scx + (outer_r + 24.0) * mid_a.cos();
                    let ty = scy + (outer_r + 22.0) * mid_a.sin();
                    layers.push(
                        div()
                            .absolute()
                            .inset(Some(ty - 7.0), None, None, Some(tx - 18.0))
                            .w(36.0)
                            .row()
                            .justify_center()
                            .child(text_mono(
                                arena,
                                format_chart_value(pt.value, suffix),
                                c.text,
                                10.0,
                            ))
                            .build(arena),
                    );
                }
                ChartPieLabelMode::OutsideCustom => {
                    let tx = scx + (outer_r + 16.0) * mid_a.cos();
                    let ty = scy + (outer_r + 15.0) * mid_a.sin();
                    layers.push(
                        div()
                            .absolute()
                            .inset(Some(ty - 7.0), None, None, Some(tx - 18.0))
                            .w(36.0)
                            .row()
                            .justify_center()
                            .child(text_mono(
                                arena,
                                format_chart_value(pt.value, suffix),
                                c.text_secondary,
                                10.0,
                            ))
                            .build(arena),
                    );
                }
                ChartPieLabelMode::None => {}
            }

            acc += sweep;
        }

        // Optional concentric inner pie ring (`Pie Chart - Stacked`)
        if !self.inner_points.is_empty() {
            let inner_total: f32 = self
                .inner_points
                .iter()
                .map(|p| p.value)
                .sum::<f32>()
                .max(1.0);
            let inner_outer_r = (outer_r * 0.56).max(20.0);
            let mut inner_acc = -FRAC_PI_2;
            for (i, pt) in self.inner_points.iter().enumerate() {
                let sw = ((pt.value / inner_total) * TAU * spawn_t).max(0.01);
                let col = pt.color.unwrap_or_else(|| slice_palette_color(theme, i));
                layers.push(gpu_arc(
                    arena,
                    cx,
                    cy,
                    inner_outer_r,
                    0.0,
                    inner_acc,
                    sw,
                    1.2,
                    false,
                    col,
                    None,
                ));
                inner_acc += sw;
            }
        }

        // Centered metric inside Donut
        if is_donut && let Some((ref main_v, ref sub_v)) = self.center_metric {
            layers.push(
                div()
                    .absolute()
                    .inset(Some(cy - 18.0), None, None, Some(cx - 46.0))
                    .w(92.0)
                    .h(36.0)
                    .col()
                    .items_center()
                    .justify_center()
                    .children([
                        text_bold(arena, main_v.as_ref(), c.text, 20.0),
                        text(arena, sub_v.as_ref(), c.text_muted, 10.5),
                    ])
                    .build(arena),
            );
        }

        let dial_stage = div().w(stage_w).h(stage_h).children(layers).build(arena);

        let show_legend = self.show_legend.unwrap_or(false);
        if !show_legend {
            return dial_stage;
        }

        let leg_items: Vec<NodeId> = self
            .points
            .iter()
            .enumerate()
            .map(|(i, pt)| {
                let col = pt.color.unwrap_or_else(|| slice_palette_color(theme, i));
                let is_sel = self.selected == Some(i) || self.active_index == Some(i);
                let mut item = div()
                    .row()
                    .items_center()
                    .gap(5.0)
                    .px(6.0)
                    .py(2.0)
                    .rounded(theme.radius.sm)
                    .hover_bg(c.hover)
                    .children([
                        div()
                            .w(8.0)
                            .h(8.0)
                            .bg(col)
                            .rounded(2.0)
                            .shrink_0()
                            .build(arena),
                        text_medium(
                            arena,
                            pt.label.as_ref(),
                            if is_sel { c.text } else { c.text_secondary },
                            11.0,
                        ),
                    ]);
                if let Some(base) = self.on_select_base {
                    item = item.on_click(Action::from_id(base + i as u64)).accessible(
                        eayui_core::Accessible::new(
                            eayui_core::AccessRole::Button,
                            if pt.label.is_empty() {
                                format!("Slice {}", i + 1)
                            } else {
                                pt.label.as_ref().to_string()
                            },
                        )
                        .selected(is_sel),
                    );
                }
                item.build(arena)
            })
            .collect();

        // Split legend into clean 2 rows when > 3 slices (matching shadcn Pie Chart - Legend)
        let legend_node = if leg_items.len() > 3 {
            let mid = leg_items.len().div_ceil(2);
            let row1 = div()
                .row()
                .justify_center()
                .gap(10.0)
                .children(leg_items[..mid].iter().copied())
                .build(arena);
            let row2 = div()
                .row()
                .justify_center()
                .gap(10.0)
                .children(leg_items[mid..].iter().copied())
                .build(arena);
            div()
                .col()
                .w(stage_w)
                .items_center()
                .gap(4.0)
                .children([row1, row2])
                .build(arena)
        } else {
            div()
                .row()
                .w(stage_w)
                .justify_center()
                .gap(12.0)
                .children(leg_items)
                .build(arena)
        };

        div()
            .col()
            .w(stage_w)
            .items_center()
            .gap(8.0)
            .children([dial_stage, legend_node])
            .build(arena)
    }

    /// Renders all 6 GPU SDF [`ChartKind::Radial`] variants: concentric rings,
    /// inline-labeled rings, polar-grid rings, full text gauge, thick shape gauge,
    /// and 180-degree stacked half-circle gauge.
    pub(super) fn build_radial_gauge_chart(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        spawn_t: f32,
    ) -> NodeId {
        let c = &theme.colors;
        let stage_h = self.height.clamp(140.0, 220.0);
        let stage_w = self.width.max(stage_h);
        let cx = stage_w * 0.5;
        let cy = if self.radial_mode == ChartRadialMode::StackedHalf {
            stage_h * 0.72
        } else {
            stage_h * 0.5
        };
        let max_r = if self.radial_mode == ChartRadialMode::StackedHalf {
            (stage_h * 0.58).clamp(52.0, 96.0)
        } else {
            (stage_h * 0.43).clamp(48.0, 84.0)
        };
        let track_col = c.border.with_alpha(0.32);

        let mut layers: Vec<NodeId> = Vec::new();
        match self.radial_mode {
            ChartRadialMode::Rings | ChartRadialMode::RingsLabel | ChartRadialMode::RingsGrid => {
                let n = self.points.len().clamp(1, 6);
                let peak = self
                    .points
                    .iter()
                    .map(|p| p.value)
                    .fold(0.0_f32, f32::max)
                    .max(1.0);
                let inner_min = max_r * 0.24;
                let step_r = (max_r - inner_min) / n as f32;
                let thick = (step_r * 0.72).clamp(5.0, 12.0);

                // Optional polar radial grid lines (`Radial Chart - Grid`)
                if self.radial_mode == ChartRadialMode::RingsGrid {
                    for s in 0..8 {
                        let a = (s as f32 / 8.0) * TAU;
                        layers.push(gpu_line(
                            arena,
                            cx + inner_min * a.cos(),
                            cy + inner_min * a.sin(),
                            cx + max_r * a.cos(),
                            cy + max_r * a.sin(),
                            1.0,
                            0.0,
                            c.border.with_alpha(0.35),
                        ));
                    }
                }

                for (i, pt) in self.points.iter().take(n).enumerate() {
                    let r_out = inner_min + (i as f32 + 1.0) * step_r;
                    let r_in = (r_out - thick).max(4.0);
                    let in_ratio = (r_in / r_out).clamp(0.1, 0.92);
                    let col = pt.color.unwrap_or_else(|| slice_palette_color(theme, i));
                    let frac = (pt.value / (peak * 1.15)).clamp(0.12, 0.92) * spawn_t;
                    let sweep = frac * TAU;

                    // Full circular subtle background track
                    layers.push(gpu_arc(
                        arena, cx, cy, r_out, in_ratio, 0.0, TAU, 0.0, false, track_col, None,
                    ));
                    // Colored partial arc starting at 6 o'clock clockwise (matching shadcn Radial)
                    layers.push(gpu_arc(
                        arena,
                        cx,
                        cy,
                        r_out,
                        in_ratio,
                        FRAC_PI_2,
                        sweep,
                        0.0,
                        true,
                        col,
                        self.on_select_base.map(|b| b + i as u64),
                    ));

                    if self.radial_mode == ChartRadialMode::RingsLabel {
                        let mid_r = (r_out + r_in) * 0.5;
                        let ly = cy + mid_r - 6.0;
                        layers.push(
                            div()
                                .absolute()
                                .inset(Some(ly), None, None, Some(cx - 56.0))
                                .w(52.0)
                                .row()
                                .justify_end()
                                .child(text_medium(arena, pt.label.as_ref(), c.text, 9.0))
                                .build(arena),
                        );
                    }
                }
            }
            ChartRadialMode::TextGauge | ChartRadialMode::ShapeGauge => {
                let is_shape = self.radial_mode == ChartRadialMode::ShapeGauge;
                let frac = self
                    .points
                    .first()
                    .map(|p| (p.value / 100.0).clamp(0.05, 1.0))
                    .unwrap_or(0.72)
                    * spawn_t;
                let col = self
                    .points
                    .first()
                    .and_then(|p| p.color)
                    .unwrap_or_else(|| slice_palette_color(theme, 1));
                let in_ratio = if is_shape { 0.72 } else { 0.80 };
                // Background track
                layers.push(gpu_arc(
                    arena, cx, cy, max_r, in_ratio, 0.0, TAU, 0.0, false, track_col, None,
                ));
                // Inner subtle surface disk for crisp radial shape contrast
                if is_shape {
                    layers.push(gpu_arc(
                        arena,
                        cx,
                        cy,
                        max_r * (in_ratio - 0.03),
                        0.0,
                        0.0,
                        TAU,
                        0.0,
                        false,
                        c.elevated.with_alpha(0.55),
                        None,
                    ));
                }
                // Active gauge arc
                let start = if is_shape { -FRAC_PI_2 } else { 0.0 };
                layers.push(gpu_arc(
                    arena,
                    cx,
                    cy,
                    max_r,
                    in_ratio,
                    start,
                    frac * TAU,
                    0.0,
                    !is_shape,
                    col,
                    self.on_select_base,
                ));
                if let Some((ref val_s, ref sub_s)) = self.center_metric {
                    layers.push(
                        div()
                            .absolute()
                            .inset(Some(cy - 20.0), None, None, Some(cx - 50.0))
                            .w(100.0)
                            .h(40.0)
                            .col()
                            .items_center()
                            .justify_center()
                            .children([
                                text_bold(arena, val_s.as_ref(), c.text, 24.0),
                                text(arena, sub_s.as_ref(), c.text_muted, 11.0),
                            ])
                            .build(arena),
                    );
                }
            }
            ChartRadialMode::StackedHalf => {
                // 180-degree semi-circle stacked dual-segment gauge (angles PI .. 2*PI = top arch!)
                let total: f32 = self.points.iter().map(|p| p.value).sum::<f32>().max(1.0);
                let in_ratio = 0.66;
                layers.push(gpu_arc(
                    arena, cx, cy, max_r, in_ratio, PI, PI, 0.0, false, track_col, None,
                ));
                let mut acc = PI;
                for (i, pt) in self.points.iter().enumerate() {
                    let sw = ((pt.value / total) * PI * spawn_t).max(0.02);
                    let col = pt.color.unwrap_or_else(|| slice_palette_color(theme, i));
                    layers.push(gpu_arc(
                        arena,
                        cx,
                        cy,
                        max_r,
                        in_ratio,
                        acc,
                        sw,
                        1.5,
                        false,
                        col,
                        self.on_select_base.map(|b| b + i as u64),
                    ));
                    acc += sw;
                }
                if let Some((ref val_s, ref sub_s)) = self.center_metric {
                    layers.push(
                        div()
                            .absolute()
                            .inset(Some(cy - 34.0), None, None, Some(cx - 52.0))
                            .w(104.0)
                            .h(40.0)
                            .col()
                            .items_center()
                            .justify_center()
                            .children([
                                text_bold(arena, val_s.as_ref(), c.text, 22.0),
                                text(arena, sub_s.as_ref(), c.text_muted, 11.0),
                            ])
                            .build(arena),
                    );
                }
            }
        }

        div().w(stage_w).h(stage_h).children(layers).build(arena)
    }
}
