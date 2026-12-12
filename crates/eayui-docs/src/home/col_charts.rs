//! Home Bento Charts: Full-bleed Frameless GPU Area, Donut & Interactive Bar Charts.

use super::state::{
    ACT_HOME_AREA_RANGE_TOGGLE, ACT_HOME_BAR_SELECT_BASE, ACT_HOME_DONUT_SLICE_BASE,
};
use super::studio_card;
use crate::DocsApp;
use eayui_components::{
    Button, ButtonSize, ButtonVariant, Chart, ChartCurve, ChartKind, ChartPoint, ChartSeries,
    chart_dark_palette, chart_light_palette,
};
use eayui_core::{NodeId, Rgba, UiArena, div, text, text_bold, text_mono, text_semibold};

impl DocsApp {
    /// Row 1 Left Marquee: Full-bleed native GPU Area chart (`framed(false)` — zero nested box).
    pub(super) fn render_home_area_chart_card(
        &self,
        arena: &mut UiArena,
        tint: Rgba,
        chart_w: f32,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let h = &self.home;

        let hdr = div()
            .row()
            .w_full()
            .items_start()
            .justify_between()
            .gap(8.0)
            .children([
                div()
                    .col()
                    .gap(3.0)
                    .children([
                        text(
                            arena,
                            "Frame Throughput · WebGPU Pipeline",
                            c.text_muted,
                            11.5,
                        ),
                        div()
                            .row()
                            .items_center()
                            .gap(10.0)
                            .children([
                                text_bold(
                                    arena,
                                    if h.area_30d { "119.4 FPS" } else { "120.0 FPS" },
                                    c.text,
                                    24.0,
                                ),
                                text_mono(
                                    arena,
                                    if h.area_30d {
                                        "0.84 ms avg"
                                    } else {
                                        "0.78 ms avg"
                                    },
                                    c.success,
                                    11.5,
                                ),
                            ])
                            .build(arena),
                    ])
                    .build(arena),
                div()
                    .row()
                    .items_center()
                    .gap(4.0)
                    .children([
                        Button::new("7D")
                            .variant(if !h.area_30d {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Ghost
                            })
                            .size(ButtonSize::Xs)
                            .on_click(ACT_HOME_AREA_RANGE_TOGGLE)
                            .build(arena, t),
                        Button::new("30D")
                            .variant(if h.area_30d {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Ghost
                            })
                            .size(ButtonSize::Xs)
                            .on_click(ACT_HOME_AREA_RANGE_TOGGLE)
                            .build(arena, t),
                    ])
                    .build(arena),
            ])
            .build(arena);

        let labels = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
        let gpu_vals: [f32; 7] = if h.area_30d {
            [86.0, 98.0, 108.0, 102.0, 117.0, 113.0, 120.0]
        } else {
            [94.0, 106.0, 101.0, 118.0, 112.0, 120.0, 119.0]
        };
        let chart = Chart::multi_series(labels, [ChartSeries::new("GPU", tint, gpu_vals)])
            .kind(ChartKind::Area)
            .curve(ChartCurve::Smooth)
            .framed(false)
            .show_y_axis(false)
            .show_legend(false)
            .size(chart_w, 162.0)
            .id(901)
            .build(arena, t);

        studio_card(arena, t, tint, true, vec![hdr, chart])
    }

    /// Row 2 Left: Interactive frameless GPU Donut chart (`106 Widgets`).
    pub(super) fn render_home_donut_chart_card(
        &self,
        arena: &mut UiArena,
        tint: Rgba,
        chart_w: f32,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let h = &self.home;
        let pal = if self.theme_studio.mode.is_dark() {
            chart_dark_palette()
        } else {
            chart_light_palette()
        };

        let slices = [
            ("Inputs & Forms", 34.0, tint),
            ("Overlays & Nav", 28.0, pal[1]),
            ("Data & Charts", 24.0, pal[2]),
            ("Layout & FX", 20.0, pal[3]),
        ];
        let (active_lbl, active_val, _) = slices[h.donut_active % slices.len()];

        let hdr = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(6.0)
            .children([
                text_semibold(arena, "Component Coverage", c.text, 14.0),
                text_mono(
                    arena,
                    format!("{active_lbl} · {}", active_val as u32),
                    c.text_muted,
                    11.0,
                ),
            ])
            .build(arena);

        let donut = Chart::new(
            slices
                .into_iter()
                .map(|(lbl, val, col)| ChartPoint::new(lbl, val).color(col)),
        )
        .kind(ChartKind::Donut)
        .framed(false)
        .active_index(Some(h.donut_active))
        .center_metric("106", "Widgets")
        .show_legend(true)
        .size(chart_w, 174.0)
        .on_select_base(ACT_HOME_DONUT_SLICE_BASE)
        .id(902)
        .build(arena, t);

        studio_card(arena, t, tint, false, vec![hdr, donut])
    }

    /// Frameless interactive WASM shader build bar chart embedded in Row 3 Right.
    pub(super) fn render_home_builds_bars(
        &self,
        arena: &mut UiArena,
        tint: Rgba,
        chart_w: f32,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let h = &self.home;

        let days = [
            ("Mon", 42.0),
            ("Tue", 68.0),
            ("Wed", 55.0),
            ("Thu", 84.0),
            ("Fri", 96.0),
            ("Sat", 61.0),
            ("Sun", 74.0),
        ];
        let (sel_day, sel_val) = days[h.bar_selected % days.len()];
        let hdr = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([
                text_semibold(arena, "Shader Pipeline Runs", c.text, 14.0),
                text_mono(
                    arena,
                    format!("{sel_day} · {} builds", sel_val as u32),
                    c.text_muted,
                    11.0,
                ),
            ])
            .build(arena);

        let bars = Chart::new(days.into_iter().enumerate().map(|(i, (day, val))| {
            let col = if i == h.bar_selected {
                tint
            } else {
                tint.with_alpha(0.38)
            };
            ChartPoint::new(day, val).color(col)
        }))
        .kind(ChartKind::Bar)
        .framed(false)
        .show_y_axis(false)
        .size(chart_w, 108.0)
        .selected(Some(h.bar_selected))
        .on_select_base(ACT_HOME_BAR_SELECT_BASE)
        .id(903)
        .build(arena, t);

        div()
            .col()
            .w_full()
            .gap(6.0)
            .children([hdr, bars])
            .build(arena)
    }
}
