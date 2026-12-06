//! GPU Data Visualization & Charts gallery (`/charts`) mirroring `v3.shadcn.com/charts`.

use crate::previews::ACT_PREVIEW_TREEMAP_BASE;
use crate::{DocsApp, SCROLL_MAIN};
use eayui_components::{
    Badge, BadgeTone, Chart, ChartKind, ChartPoint, Separator, TreemapCanvas, TreemapItem,
    TreemapTone,
};
use eayui_core::{NodeId, UiArena, div, text, text_bold, text_semibold};

impl DocsApp {
    /// Renders the `/charts` gallery showcasing Bar, Line, Sparkline, and Treemap GPU visuals.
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

        let header = div()
            .col()
            .w_full()
            .gap(t.space.xs)
            .children([
                Badge::new("Pure Rust GPU Charts")
                    .tone(BadgeTone::Neutral)
                    .build(arena, t),
                text_bold(arena, "Beautiful GPU Charts", c.text, 30.0),
                text(
                    arena,
                    "Instanced SDF Bar, Line, Sparkline, and Treemap visualizations running at 120 FPS with zero DOM overhead.",
                    c.text_muted,
                    t.type_scale.body,
                ),
            ])
            .build(arena);

        let bar_chart = Chart::new([
            ChartPoint::new("Jan", 186.0),
            ChartPoint::new("Feb", 305.0),
            ChartPoint::new("Mar", 237.0),
            ChartPoint::new("Apr", 173.0),
            ChartPoint::new("May", 289.0),
            ChartPoint::new("Jun", 340.0),
        ])
        .kind(ChartKind::Bar)
        .size(chart_w, 140.0)
        .title("Bar Chart — Monthly Active Developers")
        .build(arena, t);

        let line_chart = Chart::new([
            ChartPoint::new("Jan", 120.0),
            ChartPoint::new("Feb", 168.0),
            ChartPoint::new("Mar", 152.0),
            ChartPoint::new("Apr", 224.0),
            ChartPoint::new("May", 268.0),
            ChartPoint::new("Jun", 318.0),
        ])
        .kind(ChartKind::Line)
        .color(c.success)
        .size(chart_w, 140.0)
        .title("Line & Area Trend — Throughput (k ops/s)")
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
        .color(c.warning)
        .size(chart_w, 120.0)
        .title("Sparkline — Daily Build Velocity")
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

        let row1 = if is_wide {
            div()
                .row()
                .w_full()
                .gap(t.space.lg)
                .children([bar_chart, line_chart])
                .build(arena)
        } else {
            div()
                .col()
                .w_full()
                .gap(t.space.lg)
                .children([bar_chart, line_chart])
                .build(arena)
        };

        let row2 = if is_wide {
            div()
                .row()
                .w_full()
                .gap(t.space.lg)
                .children([spark_chart, treemap_card])
                .build(arena)
        } else {
            div()
                .col()
                .w_full()
                .gap(t.space.lg)
                .children([spark_chart, treemap_card])
                .build(arena)
        };

        let container = div()
            .col()
            .w_full()
            .max_w(1280.0)
            .gap(t.space.lg)
            .px(page_px)
            .py(t.space.lg)
            .children([header, Separator::horizontal().build(arena, t), row1, row2])
            .build(arena);

        div()
            .col()
            .w_full()
            .grow(1.0)
            .items_center()
            .scroll_y(SCROLL_MAIN)
            .child(container)
            .build(arena)
    }
}
