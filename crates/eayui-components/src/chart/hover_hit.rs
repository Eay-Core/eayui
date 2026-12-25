use std::f32::consts::{FRAC_PI_2, PI, TAU};

use eayui_core::{EayTheme, Rect, Rgba};

use super::Chart;
use super::types::{ChartDirection, ChartKind, ChartRadialMode, ChartSeries, slice_palette_color};

/// Resolved hover geometry for a chart data point/category.
#[derive(Debug, Clone)]
pub(super) struct HoverHit {
    pub(super) index: usize,
    pub(super) anchor_x: f32,
    pub(super) anchor_y: f32,
    pub(super) band: Option<(f32, f32, f32, f32)>,
    pub(super) crosshair_x: Option<(f32, f32, f32)>,
    pub(super) active_dots: Vec<(f32, f32, Rgba)>,
}

impl<'a> Chart<'a> {
    /// Maps local pointer `(lx, ly)` inside `rect` to the hovered data point/category.
    pub(super) fn hit_test_plot(
        &self,
        theme: &EayTheme,
        fill: Rgba,
        spawn_t: f32,
        lx: f32,
        ly: f32,
        rect: Rect,
    ) -> Option<HoverHit> {
        let is_multi = !self.series.is_empty();
        let n_cats = if is_multi {
            self.categories.len()
        } else {
            self.points.len()
        };
        if n_cats == 0 {
            return None;
        }
        let is_rtl = self.direction == ChartDirection::Rtl;

        match self.kind {
            ChartKind::Line | ChartKind::Area | ChartKind::StackedArea | ChartKind::Wave => {
                let show_y = self.show_y_axis && self.show_grid;
                let axis_x = if show_y { 42.0 } else { 0.0 };
                let plot_w = (rect.width - axis_x).max(60.0);
                let pad_x = if n_cats <= 8 { 14.0 } else { 6.0 };
                let span = (plot_w - pad_x * 2.0).max(10.0);
                let mut t = ((lx - axis_x - pad_x) / span).clamp(0.0, 1.0);
                if is_rtl {
                    t = 1.0 - t;
                }
                let idx = if n_cats <= 1 {
                    0
                } else {
                    (t * (n_cats - 1) as f32).round() as usize
                }
                .min(n_cats - 1);
                self.hit_for_index(theme, fill, spawn_t, idx, rect)
            }
            ChartKind::HorizontalBar => {
                let row_h = (rect.height / n_cats as f32).max(12.0);
                let idx = ((ly / row_h).floor() as isize).clamp(0, n_cats as isize - 1) as usize;
                let ay = (idx as f32 + 0.5) * row_h;
                Some(HoverHit {
                    index: idx,
                    anchor_x: lx.clamp(16.0, (rect.width - 16.0).max(16.0)),
                    anchor_y: ay,
                    band: Some((0.0, idx as f32 * row_h, rect.width, (row_h - 2.0).max(12.0))),
                    crosshair_x: None,
                    active_dots: Vec::new(),
                })
            }
            ChartKind::Pie | ChartKind::Donut => {
                let total: f32 = self.points.iter().map(|p| p.value.max(0.0)).sum::<f32>();
                if total <= 0.0 {
                    return None;
                }
                let (cx, cy, outer_r) = self.pie_circle();
                let dx = lx - cx;
                let dy = ly - cy;
                let dist = (dx * dx + dy * dy).sqrt();
                if dist > outer_r + 10.0 {
                    return None;
                }
                let ang = (dy.atan2(dx) + FRAC_PI_2).rem_euclid(TAU);
                let mut acc = 0.0_f32;
                let mut idx = self.points.len() - 1;
                for (i, pt) in self.points.iter().enumerate() {
                    let sweep = (pt.value.max(0.0) / total) * TAU;
                    if ang >= acc && ang <= acc + sweep {
                        idx = i;
                        break;
                    }
                    acc += sweep;
                }
                self.hit_for_index(theme, fill, spawn_t, idx, rect)
            }
            ChartKind::Radar => {
                if n_cats < 3 {
                    return None;
                }
                let (cx, cy, max_r) = self.radar_circle();
                let dx = lx - cx;
                let dy = ly - cy;
                let dist = (dx * dx + dy * dy).sqrt();
                if dist > max_r + 36.0 {
                    return None;
                }
                let ang = (dy.atan2(dx) + FRAC_PI_2).rem_euclid(TAU);
                let idx = ((ang / TAU) * n_cats as f32).round() as usize % n_cats;
                self.hit_for_index(theme, fill, spawn_t, idx, rect)
            }
            ChartKind::Radial => {
                let (cx, cy, max_r) = self.radial_circle();
                let (dx, dy) = (lx - cx, ly - cy);
                let dist = (dx * dx + dy * dy).sqrt();
                if dist > max_r + 10.0 {
                    return None;
                }
                let idx = match self.radial_mode {
                    ChartRadialMode::TextGauge | ChartRadialMode::ShapeGauge => 0,
                    ChartRadialMode::StackedHalf => {
                        let turn = (dy.atan2(dx) + PI).rem_euclid(TAU) / PI;
                        let total = self.points.iter().map(|p| p.value).sum::<f32>().max(1.0);
                        let mut acc = 0.0;
                        self.points.iter().position(|p| {
                            acc += p.value / total;
                            turn <= acc
                        })?
                    }
                    _ => {
                        let (inner, step, n) = self.radial_rings(max_r);
                        (((dist - inner) / step).max(0.0) as usize).min(n - 1)
                    }
                };
                self.hit_for_index(theme, fill, spawn_t, idx, rect)
            }
            // Bar, GroupedBar, StackedBar, NegativeBar, Sparkline
            _ => {
                let show_y =
                    self.show_y_axis && self.show_grid && self.kind != ChartKind::NegativeBar;
                let axis_x = if show_y { 42.0 } else { 0.0 };
                let plot_w = (rect.width - axis_x).max(40.0);
                let col_w = plot_w / n_cats as f32;
                let raw_idx = (((lx - axis_x) / col_w).floor() as isize)
                    .clamp(0, n_cats as isize - 1) as usize;
                let idx = if is_rtl {
                    n_cats - 1 - raw_idx
                } else {
                    raw_idx
                };
                self.hit_for_index(theme, fill, spawn_t, idx, rect)
            }
        }
    }

    /// Computes exact anchor, crosshair, spotlight band, and highlight dot(s) for category `idx`.
    pub(super) fn hit_for_index(
        &self,
        theme: &EayTheme,
        fill: Rgba,
        spawn_t: f32,
        idx: usize,
        rect: Rect,
    ) -> Option<HoverHit> {
        let is_multi = !self.series.is_empty();
        let n_cats = if is_multi {
            self.categories.len()
        } else {
            self.points.len()
        };
        if n_cats == 0 || idx >= n_cats {
            return None;
        }
        let is_rtl = self.direction == ChartDirection::Rtl;

        match self.kind {
            ChartKind::Line | ChartKind::Area | ChartKind::StackedArea | ChartKind::Wave => {
                let show_y = self.show_y_axis && self.show_grid;
                let axis_x = if show_y { 42.0 } else { 0.0 };
                let plot_w = (rect.width - axis_x).max(60.0);
                let plot_h = self.height.max(60.0);
                let pad_x = if n_cats <= 8 { 14.0 } else { 6.0 };
                let top_pad = if self.show_values || self.custom_labels {
                    18.0
                } else {
                    8.0
                };
                let usable_h = (plot_h - top_pad - 4.0).max(24.0);
                let base_y = plot_h - 2.0;

                let t = if n_cats <= 1 {
                    0.5
                } else {
                    idx as f32 / (n_cats - 1) as f32
                };
                let t = if is_rtl { 1.0 - t } else { t };
                let ax = axis_x + pad_x + t * (plot_w - pad_x * 2.0).max(10.0);

                let visible: Vec<&ChartSeries<'_>> =
                    self.series.iter().filter(|ser| !ser.hidden).collect();
                let is_stacked = self.kind == ChartKind::StackedArea && is_multi;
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

                let mut dots = Vec::new();
                let mut sum_y = 0.0_f32;
                if is_multi {
                    let mut acc = 0.0_f32;
                    for ser in &visible {
                        let v = ser.values.get(idx).copied().unwrap_or(0.0);
                        let tv = if is_stacked {
                            acc += v;
                            acc
                        } else {
                            v
                        };
                        let y = base_y - ((tv / peak) * spawn_t).clamp(0.0, 1.0) * usable_h;
                        dots.push((ax, y, ser.color));
                        sum_y += y;
                    }
                } else if let Some(pt) = self.points.get(idx) {
                    let y = base_y - ((pt.value / peak) * spawn_t).clamp(0.0, 1.0) * usable_h;
                    dots.push((ax, y, pt.color.unwrap_or(fill)));
                    sum_y = y;
                }
                let ay = if dots.is_empty() {
                    plot_h * 0.45
                } else {
                    sum_y / dots.len() as f32
                };

                Some(HoverHit {
                    index: idx,
                    anchor_x: ax,
                    anchor_y: ay,
                    band: None,
                    crosshair_x: Some((ax, top_pad, base_y)),
                    active_dots: dots,
                })
            }
            ChartKind::HorizontalBar => {
                let row_h = (rect.height / n_cats as f32).max(12.0);
                let ay = (idx as f32 + 0.5) * row_h;
                Some(HoverHit {
                    index: idx,
                    anchor_x: rect.width * 0.52,
                    anchor_y: ay,
                    band: Some((0.0, idx as f32 * row_h, rect.width, (row_h - 2.0).max(12.0))),
                    crosshair_x: None,
                    active_dots: Vec::new(),
                })
            }
            ChartKind::Pie | ChartKind::Donut => {
                let total: f32 = self
                    .points
                    .iter()
                    .map(|p| p.value.max(0.0))
                    .sum::<f32>()
                    .max(1.0);
                let (cx, cy, outer_r) = self.pie_circle();
                let mut acc = -FRAC_PI_2;
                for (i, pt) in self.points.iter().enumerate() {
                    let sweep = (pt.value.max(0.0) / total) * TAU;
                    if i == idx {
                        let mid = acc + sweep * 0.5;
                        let r = outer_r * 0.68;
                        let ax = cx + r * mid.cos();
                        let ay = cy + r * mid.sin();
                        let col = pt.color.unwrap_or_else(|| slice_palette_color(theme, i));
                        return Some(HoverHit {
                            index: idx,
                            anchor_x: ax,
                            anchor_y: ay,
                            band: None,
                            crosshair_x: None,
                            active_dots: vec![(ax, ay, col)],
                        });
                    }
                    acc += sweep;
                }
                None
            }
            ChartKind::Radar => {
                let (cx, cy, max_r) = self.radar_circle();
                let ang = -FRAC_PI_2 + (idx as f32 / n_cats as f32) * TAU;
                let visible: Vec<&ChartSeries<'_>> =
                    self.series.iter().filter(|ser| !ser.hidden).collect();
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
                let mut dots = Vec::new();
                if is_multi {
                    for ser in &visible {
                        let v = ser.values.get(idx).copied().unwrap_or(0.0);
                        let r = ((v / peak) * spawn_t).clamp(0.05, 1.0) * max_r;
                        dots.push((cx + r * ang.cos(), cy + r * ang.sin(), ser.color));
                    }
                } else if let Some(pt) = self.points.get(idx) {
                    let r = ((pt.value / peak) * spawn_t).clamp(0.05, 1.0) * max_r;
                    dots.push((
                        cx + r * ang.cos(),
                        cy + r * ang.sin(),
                        pt.color.unwrap_or(fill),
                    ));
                }
                let ax = cx + max_r * 0.7 * ang.cos();
                let ay = cy + max_r * 0.7 * ang.sin();
                Some(HoverHit {
                    index: idx,
                    anchor_x: ax,
                    anchor_y: ay,
                    band: None,
                    crosshair_x: None,
                    active_dots: dots,
                })
            }
            ChartKind::Radial => {
                let (cx, cy, max_r) = self.radial_circle();
                let col = self
                    .points
                    .get(idx)
                    .and_then(|p| p.color)
                    .unwrap_or_else(|| slice_palette_color(theme, idx));
                let (ax, ay) = match self.radial_mode {
                    ChartRadialMode::TextGauge | ChartRadialMode::ShapeGauge => {
                        (cx, cy - max_r * 0.86)
                    }
                    ChartRadialMode::StackedHalf => {
                        let total = self.points.iter().map(|p| p.value).sum::<f32>().max(1.0);
                        let before: f32 = self.points[..idx].iter().map(|p| p.value).sum();
                        let mid = PI + (before + self.points[idx].value * 0.5) / total * PI;
                        (cx + max_r * 0.83 * mid.cos(), cy + max_r * 0.83 * mid.sin())
                    }
                    // Every ring starts at 6 o'clock.
                    _ => {
                        let (inner, step, n) = self.radial_rings(max_r);
                        (cx, cy + inner + (idx.min(n - 1) as f32 + 0.64) * step)
                    }
                };
                Some(HoverHit {
                    index: idx,
                    anchor_x: ax,
                    anchor_y: ay,
                    band: None,
                    crosshair_x: None,
                    active_dots: vec![(ax, ay, col)],
                })
            }
            // Bar, GroupedBar, StackedBar, NegativeBar, Sparkline
            _ => {
                let show_y =
                    self.show_y_axis && self.show_grid && self.kind != ChartKind::NegativeBar;
                let axis_x = if show_y { 42.0 } else { 0.0 };
                let plot_w = (rect.width - axis_x).max(40.0);
                let col_w = plot_w / n_cats as f32;
                let vis_idx = if is_rtl { n_cats - 1 - idx } else { idx };
                let bx = axis_x + vis_idx as f32 * col_w;
                let ax = bx + col_w * 0.5;
                let band_h = self.height.min(rect.height).max(24.0);
                Some(HoverHit {
                    index: idx,
                    anchor_x: ax,
                    anchor_y: band_h * 0.36,
                    band: Some((bx + 1.0, 0.0, (col_w - 2.0).max(6.0), band_h)),
                    crosshair_x: None,
                    active_dots: Vec::new(),
                })
            }
        }
    }
}
