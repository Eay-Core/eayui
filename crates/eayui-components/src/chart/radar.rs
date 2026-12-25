use eayui_core::Action;
use std::f32::consts::{FRAC_PI_2, TAU};

use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div, text, text_mono};

use super::Chart;
use super::primitives::{gpu_arc, gpu_line, gpu_triangle};
use super::types::{ChartDotStyle, ChartRadarGrid, ChartSeries, format_chart_value};

impl<'a> Chart<'a> {
    /// Centre and radius of the radar grid.
    pub(super) fn radar_circle(&self) -> (f32, f32, f32) {
        let h = self.dial_height();
        // The names stand outside the grid.
        let r = h * 0.5 - if self.custom_labels { 42.0 } else { 28.0 };
        (self.width.max(h) * 0.5, h * 0.5, r)
    }

    /// Renders anti-aliased GPU SDF Radar polygon charts supporting all 12 shadcn
    /// variants (polygon/circle/filled/outline/none grids, dots, lines-only,
    /// custom dual-metric vertex labels, multi-series, and legend).
    pub(super) fn build_radar_chart(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        fill: Rgba,
        spawn_t: f32,
    ) -> NodeId {
        let c = &theme.colors;
        let is_multi = !self.series.is_empty();
        let visible: Vec<&ChartSeries<'_>> = self.series.iter().filter(|ser| !ser.hidden).collect();
        let labels: Vec<&str> = if is_multi {
            self.categories.iter().map(|s| s.as_ref()).collect()
        } else {
            self.points.iter().map(|p| p.label.as_ref()).collect()
        };
        let n = labels.len();
        let stage_h = self.dial_height();
        let stage_w = self.width.max(stage_h);
        if n < 3 {
            return div().w(stage_w).h(stage_h).build(arena);
        }

        let (cx, cy, max_r) = self.radar_circle();
        let grid_col = c.border_strong.with_alpha(0.7);
        let grid_fill = c.accent.with_alpha(0.06);

        let peak = if is_multi {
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

        let angle_for = |i: usize| -> f32 { -FRAC_PI_2 + (i as f32 / n as f32) * TAU };
        let vertex = |i: usize, r: f32| -> (f32, f32) {
            let a = angle_for(i);
            (cx + r * a.cos(), cy + r * a.sin())
        };

        let mut layers: Vec<NodeId> = Vec::new();
        let rings = [0.25_f32, 0.50, 0.75, 1.0];

        // 1. Background polar grid
        match self.radar_grid {
            ChartRadarGrid::None => {}
            ChartRadarGrid::PolygonOutline => {
                for i in 0..n {
                    let a = vertex(i, max_r);
                    let b = vertex((i + 1) % n, max_r);
                    layers.push(gpu_line(arena, a.0, a.1, b.0, b.1, 1.0, 0.0, grid_col));
                }
            }
            ChartRadarGrid::Polygon | ChartRadarGrid::PolygonFilled => {
                if self.radar_grid == ChartRadarGrid::PolygonFilled {
                    for &rf in rings.iter().rev() {
                        let r = max_r * rf;
                        for i in 0..n {
                            let a = vertex(i, r);
                            let b = vertex((i + 1) % n, r);
                            layers.push(gpu_triangle(arena, (cx, cy), a, b, grid_fill));
                        }
                    }
                }
                for &rf in &rings {
                    let r = max_r * rf;
                    for i in 0..n {
                        let a = vertex(i, r);
                        let b = vertex((i + 1) % n, r);
                        layers.push(gpu_line(arena, a.0, a.1, b.0, b.1, 1.0, 0.0, grid_col));
                    }
                }
                for i in 0..n {
                    let tip = vertex(i, max_r);
                    layers.push(gpu_line(arena, cx, cy, tip.0, tip.1, 1.0, 0.0, grid_col));
                }
            }
            ChartRadarGrid::Circle
            | ChartRadarGrid::CircleNoLines
            | ChartRadarGrid::CircleFilled => {
                if self.radar_grid == ChartRadarGrid::CircleFilled {
                    for &rf in rings.iter().rev() {
                        layers.push(gpu_arc(
                            arena,
                            cx,
                            cy,
                            max_r * rf,
                            0.0,
                            0.0,
                            TAU,
                            0.0,
                            false,
                            grid_fill,
                            None,
                        ));
                    }
                }
                for &rf in &rings {
                    let r = max_r * rf;
                    let inner_ratio = ((r - 1.2) / r).clamp(0.85, 0.985);
                    layers.push(gpu_arc(
                        arena,
                        cx,
                        cy,
                        r,
                        inner_ratio,
                        0.0,
                        TAU,
                        0.0,
                        false,
                        grid_col,
                        None,
                    ));
                }
                if self.radar_grid != ChartRadarGrid::CircleNoLines {
                    for i in 0..n {
                        let tip = vertex(i, max_r);
                        layers.push(gpu_line(arena, cx, cy, tip.0, tip.1, 1.0, 0.0, grid_col));
                    }
                }
            }
        }

        // 2. Data series polygons (filled triangles + anti-aliased perimeter + optional dots)
        let mut datasets: Vec<(Vec<f32>, Rgba)> = Vec::new();
        if is_multi {
            for ser in &visible {
                datasets.push((ser.values.clone(), ser.color));
            }
        } else {
            datasets.push((self.points.iter().map(|p| p.value).collect(), fill));
        }

        let fill_alpha = self.radar_fill_alpha;
        for (vals, col) in &datasets {
            let pts: Vec<(f32, f32)> = (0..n)
                .map(|i| {
                    let v = vals.get(i).copied().unwrap_or(0.0);
                    let r = ((v / peak) * max_r * spawn_t).max(6.0);
                    vertex(i, r)
                })
                .collect();

            if fill_alpha > 0.01 {
                let poly_fill = col.with_alpha(fill_alpha);
                for i in 0..n {
                    layers.push(gpu_triangle(
                        arena,
                        (cx, cy),
                        pts[i],
                        pts[(i + 1) % n],
                        poly_fill,
                    ));
                }
            }

            let stroke_w = if fill_alpha <= 0.01 { 2.0 } else { 1.6 };
            for i in 0..n {
                let a = pts[i];
                let b = pts[(i + 1) % n];
                layers.push(gpu_line(arena, a.0, a.1, b.0, b.1, stroke_w, 0.0, *col));
            }

            if self.dot_style != ChartDotStyle::None {
                for &(px, py) in &pts {
                    layers.push(
                        div()
                            .absolute()
                            .inset(Some(py - 3.2), None, None, Some(px - 3.2))
                            .w(6.4)
                            .h(6.4)
                            .bg(*col)
                            .rounded(99.0)
                            .build(arena),
                    );
                }
            }
        }

        // 3. Perimeter vertex labels (standard or dual-metric custom labels like `186 / 80`)
        for (i, lbl) in labels.iter().enumerate() {
            let lbl_r = max_r + if self.custom_labels { 22.0 } else { 16.0 };
            let (lx, ly) = vertex(i, lbl_r);
            let is_sel = self.selected == Some(i);
            let mut lbl_box = if self.custom_labels && is_multi && visible.len() >= 2 {
                let v0 = visible[0].values.get(i).copied().unwrap_or(0.0);
                let v1 = visible[1].values.get(i).copied().unwrap_or(0.0);
                let metrics = format!(
                    "{}/{}",
                    format_chart_value(v0, ""),
                    format_chart_value(v1, "")
                );
                div()
                    .absolute()
                    .inset(Some(ly - 13.0), None, None, Some(lx - 26.0))
                    .w(52.0)
                    .col()
                    .items_center()
                    .children([
                        text_mono(arena, metrics, c.text, 9.5),
                        text(arena, *lbl, c.text_muted, 9.5),
                    ])
            } else {
                div()
                    .absolute()
                    .inset(Some(ly - 7.0), None, None, Some(lx - 24.0))
                    .w(48.0)
                    .row()
                    .justify_center()
                    .child(text(
                        arena,
                        *lbl,
                        if is_sel { c.text } else { c.text_muted },
                        10.5,
                    ))
            };
            if let Some(base) = self.on_select_base {
                lbl_box = lbl_box
                    .on_click(Action::from_id(base + i as u64))
                    .accessible(
                        eayui_core::Accessible::new(
                            eayui_core::AccessRole::Button,
                            if lbl.is_empty() {
                                format!("Axis {}", i + 1)
                            } else {
                                (*lbl).to_string()
                            },
                        )
                        .selected(is_sel),
                    );
            }
            layers.push(lbl_box.build(arena));
        }

        div().w(stage_w).h(stage_h).children(layers).build(arena)
    }
}
