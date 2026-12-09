//! GPU Data Visualization & Charts gallery (`/charts`) mirroring `v3.shadcn.com/charts`.

use crate::previews::{
    ACT_PREVIEW_CHART_HORIZ_BASE, ACT_PREVIEW_CHART_PATTERN_BASE, ACT_PREVIEW_CHART_PIE_BASE,
    ACT_PREVIEW_CHART_SELECT_BASE, ACT_PREVIEW_CHART_SERIES_BASE, ACT_PREVIEW_TREEMAP_BASE,
};
use crate::{DocsApp, SCROLL_MAIN};
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, Chart, ChartFillPattern, ChartKind, ChartPoint,
    ChartSeries, ControlSize, Separator, TreemapCanvas, TreemapItem, TreemapTone,
};
use eayui_core::{NodeId, UiArena, div, text, text_bold, text_semibold};

impl DocsApp {
    /// Renders the `/charts` gallery showcasing Patterned Bar, Grouped Bar, Wave,
    /// Donut, Pie, Area, Horizontal Bar, Sparkline, and Treemap GPU visualizations.
    pub(crate) fn render_charts_page(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let vw = arena.viewport_width;
        let is_wide = vw >= 1040.0;
        let page_px = if vw < 800.0 { t.space.md } else { t.space.xl };
        let chart_w = if is_wide {
            480.0
        } else {
            (vw - 96.0).clamp(240.0, 460.0)
        };

        let pattern_names = ["Solid", "Striped", "Dotted", "Gradient"];
        let active_pattern = match self.preview.chart_pattern_idx % 4 {
            1 => ChartFillPattern::Striped,
            2 => ChartFillPattern::Dotted,
            3 => ChartFillPattern::Gradient,
            _ => ChartFillPattern::Solid,
        };

        let pat_btns: Vec<NodeId> = pattern_names
            .iter()
            .enumerate()
            .map(|(i, lbl)| {
                Button::new(*lbl)
                    .variant(if self.preview.chart_pattern_idx % 4 == i {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Secondary
                    })
                    .size(ControlSize::Sm)
                    .on_click(ACT_PREVIEW_CHART_PATTERN_BASE + i as u64)
                    .build(arena, t)
            })
            .collect();

        let pattern_bar = div()
            .row()
            .items_center()
            .gap(t.space.xs)
            .children(pat_btns)
            .build(arena);

        let header = div()
            .col()
            .w_full()
            .gap(t.space.sm)
            .children([
                Badge::new("Pure Rust GPU Charts")
                    .tone(BadgeTone::Neutral)
                    .build(arena, t),
                text_bold(arena, "Beautiful GPU Charts", c.text, 30.0),
                text(
                    arena,
                    "Spawn-animated SDF Bar (Solid / Striped / Dotted / Gradient), Wave, Donut, Pie, Area, Horizontal Bar, Sparkline, and Treemap charts.",
                    c.text_muted,
                    t.type_scale.body,
                ),
                div()
                    .row()
                    .items_center()
                    .gap(t.space.sm)
                    .children([
                        text(arena, "Bar Pattern:", c.text_secondary, t.type_scale.small),
                        pattern_bar,
                    ])
                    .build(arena),
            ])
            .build(arena);

        let grouped_chart = Chart::multi_series(
            ["Jan", "Feb", "Mar", "Apr", "May", "Jun"],
            [
                ChartSeries::new(
                    "Desktop",
                    c.accent,
                    [186.0, 305.0, 237.0, 173.0, 289.0, 340.0],
                )
                .hidden(self.preview.chart_series_hidden[0])
                .on_toggle(ACT_PREVIEW_CHART_SERIES_BASE),
                ChartSeries::new(
                    "Mobile",
                    c.success,
                    [80.0, 200.0, 120.0, 190.0, 160.0, 210.0],
                )
                .hidden(self.preview.chart_series_hidden[1])
                .on_toggle(ACT_PREVIEW_CHART_SERIES_BASE + 1),
            ],
        )
        .id(201)
        .pattern(active_pattern)
        .size(chart_w, 140.0)
        .title("Grouped Bar — Desktop vs Mobile")
        .subtitle("Click legend pills to toggle series or switch bar pattern above")
        .selected(self.preview.chart_selected)
        .on_select_base(ACT_PREVIEW_CHART_SELECT_BASE)
        .build(arena, t);

        let wave_chart = Chart::new([
            ChartPoint::new("Jan", 110.0),
            ChartPoint::new("Feb", 248.0),
            ChartPoint::new("Mar", 172.0),
            ChartPoint::new("Apr", 312.0),
            ChartPoint::new("May", 226.0),
            ChartPoint::new("Jun", 342.0),
        ])
        .kind(ChartKind::Wave)
        .id(202)
        .color(c.success)
        .value_suffix("k")
        .size(chart_w, 140.0)
        .title("Wave Chart — Smooth Signal Curve")
        .subtitle("Cosine-interpolated GPU wave with spawn animation")
        .selected(self.preview.chart_selected)
        .on_select_base(ACT_PREVIEW_CHART_SELECT_BASE)
        .build(arena, t);

        let donut_chart = Chart::new([
            ChartPoint::new("Desktop", 54.0),
            ChartPoint::new("Mobile", 28.0),
            ChartPoint::new("Tablet", 12.0),
            ChartPoint::new("CLI", 6.0),
        ])
        .kind(ChartKind::Donut)
        .id(203)
        .value_suffix("%")
        .size(chart_w, 150.0)
        .title("Donut Chart — Platform Distribution")
        .subtitle("Click any slice or legend item to highlight")
        .selected(self.preview.chart_pie_selected)
        .on_select_base(ACT_PREVIEW_CHART_PIE_BASE)
        .build(arena, t);

        let pie_chart = Chart::new([
            ChartPoint::new("eayui-core", 42.0),
            ChartPoint::new("components", 31.0),
            ChartPoint::new("eayui-docs", 18.0),
            ChartPoint::new("shaders", 9.0),
        ])
        .kind(ChartKind::Pie)
        .id(204)
        .value_suffix("%")
        .size(chart_w, 150.0)
        .title("Pie Chart — Workspace Crate Footprint")
        .subtitle("Radial GPU SDF pie slices with interactive legend")
        .selected(self.preview.chart_pie_selected)
        .on_select_base(ACT_PREVIEW_CHART_PIE_BASE)
        .build(arena, t);

        let bar_chart = Chart::new([
            ChartPoint::new("Jan", 186.0),
            ChartPoint::new("Feb", 305.0),
            ChartPoint::new("Mar", 237.0),
            ChartPoint::new("Apr", 173.0),
            ChartPoint::new("May", 289.0),
            ChartPoint::new("Jun", 340.0),
        ])
        .kind(ChartKind::Bar)
        .id(205)
        .pattern(active_pattern)
        .show_values(true)
        .size(chart_w, 130.0)
        .title("Bar Chart — Monthly Active Developers")
        .subtitle("Supports Solid, Striped, Dotted, and Gradient fills")
        .selected(self.preview.chart_selected)
        .on_select_base(ACT_PREVIEW_CHART_SELECT_BASE)
        .build(arena, t);

        let horiz_chart = Chart::new([
            ChartPoint::new("eayui-core", 42.0),
            ChartPoint::new("components", 31.0),
            ChartPoint::new("eayui-docs", 18.0),
            ChartPoint::new("shaders", 9.0),
        ])
        .kind(ChartKind::HorizontalBar)
        .id(206)
        .pattern(active_pattern)
        .color(c.warning)
        .value_suffix("%")
        .size(chart_w, 130.0)
        .title("Horizontal Bar — Ranked Breakdown")
        .subtitle("Click any bar to inspect breakdown")
        .selected(self.preview.chart_horiz_selected)
        .on_select_base(ACT_PREVIEW_CHART_HORIZ_BASE)
        .build(arena, t);

        let spark_chart = Chart::new([
            ChartPoint::new("M", 42.0),
            ChartPoint::new("T", 68.0),
            ChartPoint::new("W", 54.0),
            ChartPoint::new("T", 81.0),
            ChartPoint::new("F", 96.0),
            ChartPoint::new("S", 74.0),
            ChartPoint::new("S", 88.0),
        ])
        .kind(ChartKind::Sparkline)
        .id(207)
        .color(c.warning)
        .size(chart_w, 120.0)
        .title("Sparkline — Daily Build Velocity")
        .subtitle("Compact lollipop telemetry stems")
        .selected(self.preview.chart_selected)
        .on_select_base(ACT_PREVIEW_CHART_SELECT_BASE)
        .build(arena, t);

        let tm_items = [
            TreemapItem::new("eayui-core", 42.0)
                .tone(TreemapTone::Accent)
                .on_click(ACT_PREVIEW_TREEMAP_BASE),
            TreemapItem::new("eayui-components", 28.0)
                .tone(TreemapTone::Success)
                .on_click(ACT_PREVIEW_TREEMAP_BASE + 1),
            TreemapItem::new("eayui-docs", 18.0)
                .tone(TreemapTone::Neutral)
                .on_click(ACT_PREVIEW_TREEMAP_BASE + 2),
            TreemapItem::new("wgpu-shaders", 12.0)
                .tone(TreemapTone::Warning)
                .on_click(ACT_PREVIEW_TREEMAP_BASE + 3),
        ];
        let treemap_card = div()
            .col()
            .gap(t.space.sm)
            .p(t.space.md)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                text_semibold(
                    arena,
                    "TreemapCanvas — Interactive Workspace Footprint",
                    c.text,
                    t.type_scale.small,
                ),
                TreemapCanvas::new(&tm_items, chart_w, 140.0)
                    .selected(self.preview.treemap_selected)
                    .build(arena, t),
            ])
            .build(arena);

        let pair_row = |a: NodeId, b: NodeId, arena: &mut UiArena| -> NodeId {
            if is_wide {
                div()
                    .row()
                    .w_full()
                    .gap(t.space.lg)
                    .children([a, b])
                    .build(arena)
            } else {
                div()
                    .col()
                    .w_full()
                    .gap(t.space.lg)
                    .children([a, b])
                    .build(arena)
            }
        };

        let row1 = pair_row(grouped_chart, wave_chart, arena);
        let row2 = pair_row(donut_chart, pie_chart, arena);
        let row3 = pair_row(bar_chart, horiz_chart, arena);
        let row4 = pair_row(spark_chart, treemap_card, arena);

        let container = div()
            .col()
            .w_full()
            .max_w(1280.0)
            .gap(t.space.lg)
            .px(page_px)
            .py(t.space.lg)
            .children([
                header,
                Separator::horizontal().build(arena, t),
                row1,
                row2,
                row3,
                row4,
            ])
            .build(arena);

        let body_h = (arena.viewport_height - 56.0).max(120.0);
        div()
            .col()
            .w_full()
            .h(body_h)
            .min_h(0.0)
            .items_center()
            .scroll_y(SCROLL_MAIN + 103)
            .child(container)
            .build(arena)
    }
}
