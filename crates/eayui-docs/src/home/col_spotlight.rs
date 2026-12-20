//! Home top-row "Write it → See it" code/preview card and the auto-sliding chart
//! variants carousel section.

use super::CHART_SLIDES;
use crate::DocsApp;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonSize, ButtonVariant, CandlestickChart, Card, Carousel, Chart,
    ChartCurve, ChartKind, ChartSeries, CodeEditor, FunnelChart, HeatmapChart, ProgressBar,
    SankeyChart, TreemapCanvas, TreemapItem, TreemapTone, ui,
};
use eayui_core::{NodeId, Rgba, UiArena, div, text, text_bold, text_mono, text_semibold};

const KEY: u64 = 0x484F_5350_4F54_0000;
const CHART_H: f32 = 190.0;

/// Shown verbatim in the editor; the preview below builds the same tree.
const SNIPPET: &str = r#"ui!(arena, theme =>
    Card(
        "Ship v0.14",
        subtitle: "Native + WebAssembly",
        children: [
            ProgressBar(240.0, progress),
            Badge("120 FPS", tone: BadgeTone::Success),
        ],
        footer: Button("Deploy", variant: ButtonVariant::Primary),
    )
)"#;

impl DocsApp {
    /// Top-row hero widget: a `ui!` snippet in `CodeEditor` beside its live render.
    pub(super) fn render_home_code_preview_card(
        &self,
        arena: &mut UiArena,
        tint: Rgba,
        wide: bool,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let title = text_semibold(arena, "Write it. See it.", c.text, 14.0);
        let tag = Badge::new("ui! macro")
            .tone(BadgeTone::Accent)
            .build(arena, t);
        let hdr = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([title, tag])
            .build(arena);

        let editor = CodeEditor::new(SNIPPET)
            .filename("deploy.rs")
            .language("rust")
            .height(268.0)
            .build(arena, t);

        // The bar keeps filling so the preview reads as a running deploy.
        let progress = 0.15 + 0.85 * arena.loop_phase(6.0);
        let card = ui!(arena, t =>
            Card(
                "Ship v0.14",
                subtitle: "Native + WebAssembly",
                children: [
                    ProgressBar(240.0, progress),
                    Badge("120 FPS", tone: BadgeTone::Success),
                ],
                footer: Button("Deploy", variant: ButtonVariant::Primary),
            )
        );
        let label = text_mono(arena, "LIVE PREVIEW", c.text_muted, 10.0);
        let stage = div()
            .col()
            .grow(1.0)
            .basis_0()
            .min_w(0.0)
            .gap(10.0)
            .p(16.0)
            .items_center()
            .justify_center()
            .bg(c.canvas.with_alpha(0.6))
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children([label, card])
            .build(arena);
        let editor = div()
            .col()
            .grow(1.15)
            .basis_0()
            .min_w(0.0)
            .child(editor)
            .build(arena);
        let body = if wide {
            div()
                .row()
                .w_full()
                .items_stretch()
                .gap(12.0)
                .children([editor, stage])
        } else {
            div().col().w_full().gap(12.0).children([editor, stage])
        }
        .build(arena);
        self.studio_card(arena, tint, true, vec![hdr, body])
    }

    /// "Charts" section: header + auto-sliding, draggable carousel of popular chart types.
    pub(super) fn render_home_chart_section(
        &self,
        arena: &mut UiArena,
        content_w: f32,
        wide: bool,
        tint: Rgba,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let pal = self.theme.colors.chart;
        let basis = if wide { 0.5 } else { 1.0 };
        let chart_w = (content_w * basis - 12.0).max(260.0) - 40.0;

        let days = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
        let hours = [
            "00", "02", "04", "06", "08", "10", "12", "14", "16", "18", "20", "22",
        ];
        let heat = (0..days.len() * hours.len()).map(|i| {
            let (d, h) = ((i / 12) as f32, (i % 12) as f32);
            let workday = if d < 5.0 { 1.0 } else { 0.35 };
            (workday
                * (1.0 - ((h - 6.5) / 4.0).powi(2)).max(0.05)
                * (0.7 + 0.3 * (d * 1.7 + h).sin().abs()))
                * 40.0
        });
        let bundle = [
            ("eayui-core", 1840.0, TreemapTone::Accent, "1.84 MB"),
            ("components", 2620.0, TreemapTone::Violet, "2.62 MB"),
            ("viz", 980.0, TreemapTone::Info, "980 KB"),
            ("fonts", 1310.0, TreemapTone::Warning, "1.31 MB"),
            ("shaders", 420.0, TreemapTone::Success, "420 KB"),
            ("docs", 760.0, TreemapTone::Neutral, "760 KB"),
        ]
        .map(|(label, w, tone, size)| TreemapItem::new(label, w).tone(tone).value_label(size));
        let ohlc: Vec<(String, f32, f32, f32, f32)> = (0..24)
            .map(|i| {
                let x = i as f32;
                let o = 100.0 + x * 1.6 + (x * 0.9).sin() * 6.0;
                let cl = o + (x * 1.3).cos() * 5.0;
                (
                    format!("D{}", i + 1),
                    o,
                    o.max(cl) + 3.0,
                    o.min(cl) - 3.0,
                    cl,
                )
            })
            .collect();

        let id = |i: u64| KEY ^ i;
        let slides: [(&str, &str, NodeId); CHART_SLIDES] = [
            (
                "Commit activity",
                "Heatmap",
                HeatmapChart::new(days, hours, heat)
                    .size(chart_w, CHART_H)
                    .id(id(1))
                    .build(arena, t),
            ),
            (
                "Bundle profiler",
                "Treemap",
                TreemapCanvas::new(&bundle, chart_w, CHART_H).build(arena, t),
            ),
            (
                "Visitor flow",
                "Sankey",
                SankeyChart::new(
                    [
                        "Search",
                        "Social",
                        "Docs",
                        "Components",
                        "Blocks",
                        "Install",
                    ],
                    [
                        (0, 2, 46.0),
                        (1, 2, 22.0),
                        (1, 4, 14.0),
                        (2, 3, 40.0),
                        (2, 4, 18.0),
                        (3, 5, 30.0),
                        (4, 5, 16.0),
                    ],
                )
                .colors(pal)
                .size(chart_w, CHART_H)
                .id(id(3))
                .build(arena, t),
            ),
            (
                "EAY / USD",
                "Candlestick",
                CandlestickChart::new(
                    ohlc.iter()
                        .map(|(l, o, h, lo, cl)| (l.as_str(), *o, *h, *lo, *cl)),
                )
                .size(chart_w, CHART_H)
                .id(id(4))
                .build(arena, t),
            ),
            (
                "Adoption funnel",
                "Funnel",
                FunnelChart::new([
                    ("Visited docs", 48_200.0),
                    ("Ran an example", 21_400.0),
                    ("Added dependency", 9_800.0),
                    ("Shipped an app", 3_100.0),
                ])
                .colors(pal)
                .size(chart_w, CHART_H)
                .id(id(5))
                .build(arena, t),
            ),
            (
                "Frame throughput",
                "Area",
                Chart::multi_series(
                    days,
                    [ChartSeries::new(
                        "GPU",
                        tint,
                        [94.0, 106.0, 101.0, 118.0, 112.0, 120.0, 119.0],
                    )],
                )
                .kind(ChartKind::Area)
                .curve(ChartCurve::Smooth)
                .framed(false)
                .show_y_axis(false)
                .size(chart_w, CHART_H)
                .id(id(6))
                .build(arena, t),
            ),
        ];
        let slides: Vec<NodeId> = slides
            .into_iter()
            .enumerate()
            .map(|(i, (title, kind, chart))| {
                let title = text_semibold(arena, title, c.text, 14.0);
                let kind = text_mono(arena, kind, c.text_muted, 10.5);
                let hdr = div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .children([title, kind])
                    .build(arena);
                let chart = div().w(chart_w).h(CHART_H).clip().child(chart).build(arena);
                self.studio_card(arena, tint, i == 0, vec![hdr, chart])
            })
            .collect();

        const AUTOPLAY_SECS: f32 = 4.5;
        let h = &self.home;
        // Mirror Carousel's autoplay index so manual nav continues from what is on screen.
        let shown = if h.chart_paused {
            h.chart_slide
        } else {
            (h.chart_slide + (arena.elapsed_secs / AUTOPLAY_SECS) as usize) % CHART_SLIDES
        };
        h.chart_shown.set(shown);
        let carousel = Carousel::new(
            slides,
            h.chart_slide,
            crate::Msg::Page(crate::PageMsg::Home(
                crate::page_msg::HomePageMsg::HomeChartPrev,
            )),
            crate::Msg::Page(crate::PageMsg::Home(
                crate::page_msg::HomePageMsg::HomeChartNext,
            )),
        )
        .id(KEY ^ 0xCA)
        .size(content_w, CHART_H + 110.0)
        .basis(basis)
        .spacing(12.0)
        .autoplay(AUTOPLAY_SECS, h.chart_paused)
        .on_scrub(crate::Msg::Page(crate::PageMsg::Home(
            crate::page_msg::HomePageMsg::HomeChartScrub,
        )))
        .build(arena, t);

        let title = text_bold(arena, "Charts that keep up", c.text, 22.0);
        let sub = text(
            arena,
            "Heatmaps, treemaps, Sankey flows, candlesticks, funnels — 30+ SDF-drawn chart types. Drag to browse.",
            c.text_muted,
            t.type_scale.small,
        );
        let copy = div().col().gap(6.0).children([title, sub]).build(arena);
        let open = Button::new("Open chart gallery")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Sm)
            .on_click(crate::Msg::Nav(crate::Nav::Charts))
            .build(arena, t);
        let head = div()
            .row()
            .w_full()
            .items_end()
            .justify_between()
            .gap(12.0)
            .pt(12.0)
            .children([copy, open])
            .build(arena);
        div()
            .col()
            .w_full()
            .gap(16.0)
            .children([head, carousel])
            .build(arena)
    }
}
