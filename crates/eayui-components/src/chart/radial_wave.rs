use std::f32::consts::TAU;

use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div, text, text_bold, text_medium, text_mono};

use crate::BORDER_W;
use super::Chart;
use super::types::{
    ResolvedChartStyle, compute_y_ticks, format_chart_value, interpolate_wave_samples,
    slice_palette_color,
};

impl<'a> Chart<'a> {
    pub(super) fn build_radial_chart(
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

    pub(super) fn build_wave_plot(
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

}
