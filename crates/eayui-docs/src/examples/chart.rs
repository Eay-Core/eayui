use crate::DocsApp;
use crate::anchors::{ANCHOR_CHART_COMPONENT, ANCHOR_CHART_FIRST};
use eayui_components::{
    AlertBanner, BadgeTone, Button, ButtonVariant, Chart, ChartCurve, ChartDotStyle, ChartKind,
    ChartPoint, ChartRadialMode, ChartSeries, ChartTooltip, ChartTooltipEntry, CodeBlock,
    ControlSize, chart_blue_palette, ui,
};
use eayui_core::{NodeId, UiArena};

pub(super) const MONTHS: [&str; 6] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];
pub(super) const DESKTOP: [f32; 6] = [186.0, 305.0, 237.0, 73.0, 209.0, 214.0];
pub(super) const MOBILE: [f32; 6] = [80.0, 200.0, 120.0, 190.0, 130.0, 140.0];

impl DocsApp {
    /// Renders comprehensive anchored Chart documentation sections mirroring shadcn/ui Chart docs.
    pub(super) fn examples_chart(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let mut sections = vec![
            self.chart_sec_component(arena),
            self.chart_sec_first_chart(arena),
        ];
        sections.extend(self.examples_chart_extra(arena));
        sections
    }

    fn chart_sec_component(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let checklist_items = [
            "- Use chart_blue_palette(), chart_light_palette(), or chart_dark_palette() tokens instead of hardcoding colours.",
            "- Keep persistent active bar/slice selection in your app state via .active_index(Some(idx)) and .on_select(|i| Msg::Base(i)).",
            "- Provide explicit .size(width, height) dimensions so the GPU plot measures cleanly on first frame.",
            "- Pass .framed(false) when embedding a Chart inside your own Card layout.",
        ];

        let body = ui!(arena, t =>
            Column(
                w_full,
                gap: t.space.md,
                children: [
                    AlertBanner(
                        "Updated: Pure-GPU SDF Engine + ChartConfig",
                        "Charts now render crisp WGSL SDF arcs, splines, area gradients, and radar polygons with decoupled ChartConfig, ChartTooltip, and ChartLegend composition.",
                        tone: BadgeTone::Accent,
                    ),
                    Column(
                        w_full,
                        gap: 6.0,
                        children: [
                            Text(
                                "Charts are designed to look great out of the box and compose cleanly with ChartConfig, ChartTooltip, and ChartLegend only when and where you need them.",
                                color: c.text_secondary,
                                size: t.type_scale.small,
                            ),
                            Row(
                                child: Button(
                                    "Browse the Charts Library ->",
                                    variant: ButtonVariant::Primary,
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Nav(crate::Nav::Charts),
                                ),
                            ),
                        ],
                    ),
                    CodeBlock(
                        "use eayui_components::{Chart, ChartConfig, ChartConfigEntry, ChartKind, ChartTooltip, chart_blue_palette};\n\nlet pal = chart_blue_palette();\nlet config = ChartConfig::new([\n    ChartConfigEntry::new(\"desktop\", \"Desktop\", pal[2]),\n    ChartConfigEntry::new(\"mobile\",  \"Mobile\",  pal[0]),\n]);\nlet chart = Chart::multi_series(\n    [\"Jan\", \"Feb\", \"Mar\", \"Apr\", \"May\", \"Jun\"],\n    [\n        config.series(\"desktop\", theme, [186.0, 305.0, 237.0, 73.0, 209.0, 214.0]),\n        config.series(\"mobile\",  theme, [80.0, 200.0, 120.0, 190.0, 130.0, 140.0]),\n    ],\n)\n.kind(ChartKind::GroupedBar)\n.size(440.0, 180.0)\n.build(arena, theme);",
                        language: "rust",
                    ),
                    Column(
                        w_full,
                        gap: 4.0,
                        p: t.space.md,
                        bg: c.surface,
                        border: (1.0, c.border),
                        rounded: t.radius.md,
                        children: [
                            Text(
                                "Best Practices & Upgrading",
                                color: c.text,
                                size: t.type_scale.small,
                                weight: SemiBold,
                            ),
                            for line in checklist_items {
                                Text(line, color: c.text_muted, size: t.type_scale.caption)
                            }
                        ],
                    ),
                ],
            )
        );

        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CHART_COMPONENT,
                child: self.example_frame(
                    arena,
                    "Component & Composition",
                    "Composable Pure-GPU charting primitives: build plots with Chart and bring in ChartConfig, ChartTooltip, and ChartLegend as needed.",
                    body,
                ),
            )
        )
    }

    fn chart_sec_first_chart(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let pal = chart_blue_palette();
        let cs = &self.preview.charts;

        let step = cs.doc_first_step.min(4);
        let step_labels = [
            "1. Base Chart",
            "2. Add a Grid",
            "3. Add an Axis",
            "4. Add Tooltip",
            "5. Add Legend",
        ];

        let sel_idx = cs.doc_selected_bar % 6;

        let step_caption = match step {
            0 => {
                "Step 1 - Base: Minimal grouped bar chart without gridlines, axis ticks, tooltip, or legend."
            }
            1 => {
                "Step 2 - Add a Grid: Enable horizontal Cartesian reference gridlines via .show_grid(true)."
            }
            2 => {
                "Step 3 - Add an Axis: Display formatted 3-letter month ticks along the X-axis via .show_x_axis(true)."
            }
            3 => {
                "Step 4 - Add Tooltip: Attach click/select inspection (.on_select) and floating ChartTooltip. Click any month bar!"
            }
            _ => {
                "Step 5 - Add Legend: Enable interactive series legend (.show_legend(true).legend_bottom(true)). Click Desktop or Mobile!"
            }
        };

        let step_code = match step {
            0 => {
                "Chart::multi_series(months, [desktop, mobile])\n    .kind(ChartKind::GroupedBar)\n    .show_grid(false)\n    .show_x_axis(false)\n    .show_legend(false)\n    .size(440.0, 160.0)\n    .build(arena, theme)"
            }
            1 => {
                "Chart::multi_series(months, [desktop, mobile])\n    .kind(ChartKind::GroupedBar)\n    .show_grid(true) // <-- Horizontal CartesianGrid\n    .show_x_axis(false)\n    .show_legend(false)\n    .build(arena, theme)"
            }
            2 => {
                "Chart::multi_series(months, [desktop, mobile])\n    .kind(ChartKind::GroupedBar)\n    .show_grid(true)\n    .show_x_axis(true) // <-- XAxis month ticks (Jan..Jun)\n    .show_legend(false)\n    .build(arena, theme)"
            }
            3 => {
                "let tooltip = ChartTooltip::new([\n    config.tooltip_entry(\"desktop\", \"237\", theme),\n    config.tooltip_entry(\"mobile\", \"120\", theme),\n])\n.heading(\"Mar\")\n.build(arena, theme);"
            }
            _ => {
                "Chart::multi_series(months, [\n    config.series(\"desktop\", theme, DESKTOP).on_toggle(ACT_TOGGLE_DESK),\n    config.series(\"mobile\",  theme, MOBILE).on_toggle(ACT_TOGGLE_MOB),\n])\n.show_grid(true)\n.show_x_axis(true)\n.show_legend(true)\n.legend_bottom(true)\n.build(arena, theme)"
            }
        };

        let first_body = ui!(arena, t =>
            Column(
                w_full,
                items_center,
                gap: t.space.md,
                children: [
                    Row(
                        gap: 6.0,
                        children: [
                            for (i, lbl) in step_labels.iter().enumerate() {
                                Button(
                                    *lbl,
                                    variant: if i == step {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Outline
                                    },
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Chart(
                                        crate::ChartMsg::DocStep(i),
                                    )),
                                )
                            }
                        ],
                    ),
                    Text(step_caption, color: c.text_secondary, size: t.type_scale.caption),
                    Column(
                        children: [
                            Chart::multi_series(
                                MONTHS,
                                [
                                    ChartSeries::new("Desktop", pal[2], DESKTOP)
                                        .hidden(cs.doc_series_hidden[0])
                                        .on_toggle(crate::Msg::Demo(crate::DemoMsg::Chart(
                                            crate::demo_msg::ChartMsg::DocSeries(0),
                                        ))),
                                    ChartSeries::new("Mobile", pal[0], MOBILE)
                                        .hidden(cs.doc_series_hidden[1])
                                        .on_toggle(crate::Msg::Demo(crate::DemoMsg::Chart(
                                            crate::ChartMsg::DocSeries(1),
                                        ))),
                                ],
                            )
                            .kind(ChartKind::GroupedBar)
                            .show_grid(step >= 1)
                            .show_x_axis(step >= 2)
                            .show_y_axis(false)
                            .show_legend(step >= 4)
                            .legend_bottom(true)
                            .selected(if step >= 3 { Some(sel_idx) } else { None })
                            .on_select(|i| {
                                crate::Msg::Demo(crate::DemoMsg::Chart(crate::ChartMsg::DocBarSel(
                                    i,
                                )))
                            })
                            .framed(false)
                            .size(440.0, 155.0)
                            .id(3201),
                            if step >= 3 {
                                Container(
                                    absolute,
                                    inset: (Some(4.0), Some(8.0), None, None),
                                    child: ChartTooltip(
                                        [
                                            ChartTooltipEntry::new(
                                                "Desktop",
                                                format!("{:.0}", DESKTOP[sel_idx]),
                                                pal[2],
                                            ),
                                            ChartTooltipEntry::new(
                                                "Mobile",
                                                format!("{:.0}", MOBILE[sel_idx]),
                                                pal[0],
                                            ),
                                        ],
                                        heading: MONTHS[sel_idx],
                                    ),
                                )
                            }
                        ],
                    ),
                    CodeBlock(step_code, language: "rust"),
                    AlertBanner(
                        "Important: Explicit Chart Dimensions",
                        "Always set .size(width, height) (e.g. .size(440.0, 160.0)) so the GPU canvas reserves height on the first frame.",
                        tone: BadgeTone::Warning,
                    ),
                    Column(
                        items_center,
                        gap: t.space.sm,
                        children: [
                            Row(
                                gap: t.space.sm,
                                children: [
                                    // Compact family gallery preview right under "Your First Chart"
                                    Chart(
                                        MONTHS
                                            .iter()
                                            .zip(DESKTOP)
                                            .map(|(m, v)| ChartPoint::new(*m, v)),
                                        kind: ChartKind::Area,
                                        curve: ChartCurve::Smooth,
                                        color: pal[1],
                                        show_y_axis: false,
                                        size: (195.0, 105.0),
                                        title: "Area",
                                        id: 3202,
                                    ),
                                    Chart(
                                        MONTHS
                                            .iter()
                                            .zip(DESKTOP)
                                            .map(|(m, v)| ChartPoint::new(*m, v)),
                                        kind: ChartKind::Line,
                                        curve: ChartCurve::Smooth,
                                        dot_style: ChartDotStyle::Dot,
                                        color: pal[2],
                                        show_y_axis: false,
                                        size: (195.0, 105.0),
                                        title: "Line",
                                        id: 3203,
                                    ),
                                ],
                            ),
                            Row(
                                gap: t.space.sm,
                                children: [
                                    Chart(
                                        [
                                            ChartPoint::new("Chrome", 275.0).color(pal[0]),
                                            ChartPoint::new("Safari", 200.0).color(pal[1]),
                                            ChartPoint::new("Firefox", 187.0).color(pal[2]),
                                            ChartPoint::new("Edge", 173.0).color(pal[3]),
                                        ],
                                        kind: ChartKind::Donut,
                                        center_metric: ("835", "Visitors"),
                                        size: (195.0, 130.0),
                                        title: "Donut",
                                        id: 3204,
                                    ),
                                    Chart(
                                        MONTHS
                                            .iter()
                                            .zip(DESKTOP)
                                            .map(|(m, v)| ChartPoint::new(*m, v)),
                                        kind: ChartKind::Radar,
                                        color: pal[1],
                                        size: (195.0, 130.0),
                                        title: "Radar",
                                        id: 3205,
                                    ),
                                    Chart(
                                        [
                                            ChartPoint::new("Desktop", 1260.0).color(pal[0]),
                                            ChartPoint::new("Mobile", 570.0).color(pal[2]),
                                        ],
                                        kind: ChartKind::Radial,
                                        radial_mode: ChartRadialMode::StackedHalf,
                                        center_metric: ("1,830", "Visitors"),
                                        size: (195.0, 130.0),
                                        title: "Radial",
                                        id: 3206,
                                    ),
                                ],
                            ),
                        ],
                    ),
                ],
            )
        );

        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CHART_FIRST,
                child: self.example_frame(
                    arena,
                    "Your First Chart (Base -> Grid -> Axis -> Tooltip -> Legend)",
                    "Step through each layer interactively to see how gridlines, X-axis ticks, tooltips, and legends compose.",
                    first_body,
                ),
            )
        )
    }
}
