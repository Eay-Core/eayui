use crate::DocsApp;
use crate::anchors::{
    ANCHOR_CHART_A11Y, ANCHOR_CHART_CONFIG, ANCHOR_CHART_LEGEND, ANCHOR_CHART_RTL,
    ANCHOR_CHART_THEMING, ANCHOR_CHART_TOOLTIP,
};
use eayui_components::{
    Button, ButtonVariant, Chart, ChartConfig, ChartConfigEntry, ChartDirection, ChartKind,
    ChartLegend, ChartSeries, ChartTooltip, ChartTooltipEntry, ChartTooltipIndicator, CodeBlock,
    ControlSize, Switch, Table, chart_blue_palette, chart_dark_palette, chart_light_palette, ui,
};
use eayui_core::{NodeId, Rgba, UiArena};

use super::chart::{DESKTOP, MOBILE, MONTHS};

impl DocsApp {
    /// Renders Chart Config, Theming, Tooltip, Legend, Accessibility, and RTL sections.
    pub(super) fn examples_chart_extra(&self, arena: &mut UiArena) -> Vec<NodeId> {
        vec![
            self.chart_sec_config(arena),
            self.chart_sec_theming(arena),
            self.chart_sec_tooltip(arena),
            self.chart_sec_legend(arena),
            self.chart_sec_accessibility(arena),
            self.chart_sec_rtl(arena),
        ]
    }

    fn chart_sec_config(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let config = ChartConfig::new([
            ChartConfigEntry::new("desktop", "Desktop", Rgba::hex(0x2563EB))
                .theme(Rgba::hex(0x2563EB), Rgba::hex(0x3B82F6)),
            ChartConfigEntry::new("mobile", "Mobile", Rgba::hex(0x60A5FA))
                .theme(Rgba::hex(0x60A5FA), Rgba::hex(0x93C5FD)),
        ]);

        let body = ui!(arena, t =>
            Column(
                w_full,
                items_center,
                gap: t.space.md,
                children: [
                    Chart::multi_series(
                        MONTHS,
                        [
                            config.series("desktop", t, DESKTOP),
                            config.series("mobile", t, MOBILE),
                        ],
                    )
                    .kind(ChartKind::GroupedBar)
                    .legend_bottom(true)
                    .show_y_axis(false)
                    .size(420.0, 130.0)
                    .title("Driven by Decoupled ChartConfig")
                    .subtitle(
                        "Automatically adapts light & dark palette entries to the active EayTheme",
                    )
                    .id(3209),
                    CodeBlock(
                        "let chart_config = ChartConfig::new([\n    ChartConfigEntry::new(\"desktop\", \"Desktop\", Rgba::hex(0x2563EB))\n        .theme(Rgba::hex(0x2563EB), Rgba::hex(0x3B82F6)),\n    ChartConfigEntry::new(\"mobile\", \"Mobile\", Rgba::hex(0x60A5FA))\n        .theme(Rgba::hex(0x60A5FA), Rgba::hex(0x93C5FD)),\n]);",
                        language: "rust",
                    ),
                ],
            )
        );

        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CHART_CONFIG,
                child: self.example_frame(
                    arena,
                    "Chart Config",
                    "Decouple human-readable labels and light/dark colour tokens from raw data arrays so config can be shared across charts, tooltips, and legends.",
                    body,
                ),
            )
        )
    }

    fn chart_sec_theming(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let build_palette_row = |arena: &mut UiArena, title: &str, pal: [Rgba; 5]| -> NodeId {
            ui!(arena, t =>
                Column(
                    items_center,
                    gap: 6.0,
                    children: [
                        Text(
                            title,
                            color: c.text,
                            size: t.type_scale.caption,
                            weight: SemiBold,
                        ),
                        Row(
                            gap: t.space.sm,
                            children: [
                                for (i, &col) in pal.iter().enumerate() {
                                    Column(
                                        items_center,
                                        gap: 4.0,
                                        children: [
                                            Container(
                                                w: 52.0,
                                                h: 30.0,
                                                bg: col,
                                                rounded: t.radius.md,
                                                border: (1.0, c.border),
                                            ),
                                            Text(
                                                format!("--chart-{}", i + 1),
                                                color: c.text_muted,
                                                size: 9.5,
                                                family: Mono,
                                            ),
                                        ],
                                    )
                                }
                            ],
                        ),
                    ],
                )
            )
        };

        let body = ui!(arena, t =>
            Column(
                w_full,
                items_center,
                gap: t.space.md,
                children: [
                    build_palette_row(
                        arena,
                        "Blue Scale (chart_blue_palette)",
                        chart_blue_palette(),
                    ),
                    build_palette_row(
                        arena,
                        "Light Tokens (chart_light_palette)",
                        chart_light_palette(),
                    ),
                    build_palette_row(
                        arena,
                        "Dark Tokens (chart_dark_palette)",
                        chart_dark_palette(),
                    ),
                    CodeBlock(
                        "// 1. Palette tokens\nlet light = chart_light_palette();\nlet dark  = chart_dark_palette();\n\n// 2. Direct Rgba hex or theme-aware pair\nlet cfg = ChartConfig::new([\n    ChartConfigEntry::new(\"chrome\", \"Chrome\", Rgba::hex(0x2563EB)).theme(light[0], dark[0]),\n    ChartConfigEntry::new(\"safari\", \"Safari\", Rgba::hex(0x60A5FA)).theme(light[1], dark[1]),\n]);\n\n// 3. Per-point colour override inside ChartData\nChartPoint::new(\"Chrome\", 275.0).color(cfg.color_for(\"chrome\", theme, light[0]))",
                        language: "rust",
                    ),
                ],
            )
        );

        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CHART_THEMING,
                child: self.example_frame(
                    arena,
                    "Theming & Color Tokens",
                    "Use built-in 5-stop Light, Dark, and Blue token palettes, or supply custom Rgba::hex values and per-point overrides.",
                    body,
                ),
            )
        )
    }

    fn chart_sec_tooltip(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let pal = chart_blue_palette();
        let cs = &self.preview.charts;

        let ind_modes = [
            ("Dot", ChartTooltipIndicator::Dot),
            ("Line", ChartTooltipIndicator::Line),
            ("Dashed", ChartTooltipIndicator::Dashed),
            ("None", ChartTooltipIndicator::None),
        ];
        let active_ind = cs.doc_tooltip_indicator % ind_modes.len();

        let tip_body = ui!(arena, t =>
            Column(
                w_full,
                items_center,
                gap: t.space.md,
                children: [
                    Switch(
                        if cs.tooltips_enabled {
                            "Interactive Hover Tooltips: ON"
                        } else {
                            "Interactive Hover Tooltips: OFF"
                        },
                        cs.tooltips_enabled,
                        size: ControlSize::Sm,
                        on_click: crate::Msg::Demo(crate::DemoMsg::Charts(
                            crate::ChartsMsg::ToggleTooltips,
                        )),
                    ),
                    Row(
                        wrap,
                        gap: 6.0,
                        children: [
                            for (i, (lbl, _)) in ind_modes.iter().enumerate() {
                                Button(
                                    *lbl,
                                    variant: if i == active_ind {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Outline
                                    },
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Chart(
                                        crate::ChartMsg::DocTooltipInd(i),
                                    )),
                                )
                            }
                        ],
                    ),
                    Row(
                        wrap,
                        gap: 6.0,
                        children: [
                            Button(
                                if cs.doc_tooltip_hide_label {
                                    "hideLabel: true"
                                } else {
                                    "hideLabel: false"
                                },
                                variant: ButtonVariant::Secondary,
                                size: ControlSize::Sm,
                                on_click: crate::Msg::Demo(crate::DemoMsg::Chart(
                                    crate::ChartMsg::DocTooltipHideLbl,
                                )),
                            ),
                            Button(
                                if cs.doc_tooltip_hide_indicator {
                                    "hideIndicator: true"
                                } else {
                                    "hideIndicator: false"
                                },
                                variant: ButtonVariant::Secondary,
                                size: ControlSize::Sm,
                                on_click: crate::Msg::Demo(crate::DemoMsg::Chart(
                                    crate::ChartMsg::DocTooltipHideInd,
                                )),
                            ),
                        ],
                    ),
                    Chart::multi_series(
                        MONTHS,
                        [
                            ChartSeries::new("Desktop", pal[2], DESKTOP),
                            ChartSeries::new("Mobile", pal[0], MOBILE),
                        ],
                    )
                    .kind(ChartKind::Area)
                    .tooltip_indicator(ind_modes[active_ind].1)
                    .legend_bottom(true)
                    .size(420.0, 145.0)
                    .title("Live Hover Tooltip Demo")
                    .subtitle("Hover across the chart to inspect points — toggle ON/OFF above")
                    .id(3210),
                    ChartTooltip(
                        [
                            ChartTooltipEntry::new("Desktop", "237", pal[2]),
                            ChartTooltipEntry::new("Mobile", "120", pal[0]),
                        ],
                        heading: "Total Visitors - Mar 2024",
                        indicator: ind_modes[active_ind].1,
                        hide_label: cs.doc_tooltip_hide_label,
                        hide_indicator: cs.doc_tooltip_hide_indicator,
                        total: ("Total", "357"),
                        width: 220.0,
                    ),
                    Table(
                        ["Prop", "Type", "Description"],
                        [
                            [
                                "heading (labelKey)",
                                "Into<Cow<str>>",
                                "Top label or custom config key for tooltip heading.",
                            ],
                            [
                                "entries (nameKey)",
                                "ChartTooltipEntry",
                                "Series rows resolved from data or ChartConfig::tooltip_entry.",
                            ],
                            [
                                "indicator",
                                "Dot | Line | Dashed | None",
                                "Indicator visual style beside each series row.",
                            ],
                            [
                                "hide_label",
                                "bool",
                                "Whether to hide the top heading label (hideLabel).",
                            ],
                            [
                                "hide_indicator",
                                "bool",
                                "Whether to hide the coloured indicator swatch (hideIndicator).",
                            ],
                            [
                                "total",
                                "(label, value)",
                                "Optional separated summary total footer row.",
                            ],
                        ],
                        caption: "ChartTooltip customization props",
                    ),
                    CodeBlock(
                        "let tip = ChartTooltip::new([\n    config.tooltip_entry(\"chrome\", \"275\", theme),\n    config.tooltip_entry(\"safari\", \"200\", theme),\n])\n.heading(\"Total Visitors\")\n.indicator(ChartTooltipIndicator::Dashed)\n.total(\"Total\", \"475\")\n.build(arena, theme);",
                        language: "rust",
                    ),
                ],
            )
        );

        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CHART_TOOLTIP,
                child: self.example_frame(
                arena,
                "Tooltip (Props, Indicator & Custom Keys)",
                "A chart tooltip contains a label, name, indicator, value, and optional total row. Toggle options live below.",
                tip_body,
                ),
            )
        )
    }

    fn chart_sec_legend(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let pal = chart_blue_palette();
        let cs = &self.preview.charts;

        let browser_cfg = ChartConfig::new([
            ChartConfigEntry::new("chrome", "Chrome", pal[0]),
            ChartConfigEntry::new("safari", "Safari", pal[1]),
            ChartConfigEntry::new("firefox", "Firefox", pal[2]),
            ChartConfigEntry::new("edge", "Edge", pal[3]),
        ]);

        let body = ui!(arena, t =>
            Column(
                w_full,
                items_center,
                gap: t.space.md,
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
                    .kind(ChartKind::StackedBar)
                    .legend_bottom(true)
                    .show_y_axis(false)
                    .size(420.0, 140.0)
                    .title("Interactive Built-In Legend")
                    .subtitle("Click Desktop or Mobile items below to toggle series visibility")
                    .id(3207),
                    ChartLegend::from_config(&browser_cfg, t),
                    CodeBlock(
                        "// Standalone legend automatically themed from ChartConfig\nlet legend = ChartLegend::from_config(&browser_config, theme).build(arena, theme);",
                        language: "rust",
                    ),
                ],
            )
        );

        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CHART_LEGEND,
                child: self.example_frame(
                arena,
                "Legend",
                "Use built-in interactive series legends or mount a standalone ChartLegend::from_config for custom key mappings.",
                body,
                ),
            )
        )
    }

    fn chart_sec_accessibility(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let body = ui!(arena, t =>
            Column(
                w_full,
                gap: t.space.sm,
                children: [
                    Text(
                        "Every Chart bar, line column, pie slice, and legend item exposes interactive message callbacks (.on_select) and high-contrast numeric readouts for keyboard and pointer accessibility.",
                        color: c.text_secondary,
                        size: t.type_scale.small,
                    ),
                    CodeBlock(
                        "Chart::new(points)\n    .kind(ChartKind::Line)\n    .selected(Some(active_idx))\n    .on_select(|i| Msg::SelectPoint(i)) // Keyboard & pointer inspection\n    .show_values(true)                // High-contrast numeric readout\n    .build(arena, theme)",
                        language: "rust",
                    ),
                ],
            )
        );

        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CHART_A11Y,
                child: self.example_frame(
                    arena,
                    "Accessibility",
                    "Interactive selection targets, clear focus contrast, and explicit numeric labels ensure data remains accessible.",
                    body,
                ),
            )
        )
    }

    fn chart_sec_rtl(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let pal = chart_blue_palette();
        let cs = &self.preview.charts;

        let rtl_dir = if cs.doc_rtl_enabled {
            ChartDirection::Rtl
        } else {
            ChartDirection::Ltr
        };

        let rtl_body = ui!(arena, t =>
            Column(
                w_full,
                items_center,
                gap: t.space.md,
                children: [
                    Button(
                        if cs.doc_rtl_enabled {
                            "Direction: RTL (Switch to LTR)"
                        } else {
                            "Direction: LTR (Switch to RTL)"
                        },
                        variant: ButtonVariant::Outline,
                        size: ControlSize::Sm,
                        on_click: crate::Msg::Demo(crate::DemoMsg::Chart(crate::ChartMsg::DocRtlToggle)),
                    ),
                    Chart::multi_series(
                        MONTHS,
                        [
                            ChartSeries::new("Desktop", pal[2], DESKTOP),
                            ChartSeries::new("Mobile", pal[0], MOBILE),
                        ],
                    )
                    .kind(ChartKind::GroupedBar)
                    .direction(rtl_dir)
                    .show_y_axis(true)
                    .legend_bottom(true)
                    .size(420.0, 145.0)
                    .title(if cs.doc_rtl_enabled {
                        "RTL Mirrored Plot (Jun -> Jan, Trailing Y-Axis)"
                    } else {
                        "LTR Standard Plot (Jan -> Jun, Leading Y-Axis)"
                    })
                    .id(3208),
                    CodeBlock(
                        "Chart::multi_series(months, series)\n    .direction(ChartDirection::Rtl)\n    .show_y_axis(true)\n    .build(arena, theme)",
                        language: "rust",
                    ),
                ],
            )
        );

        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CHART_RTL,
                child: self.example_frame(
                    arena,
                    "RTL",
                    "Set .direction(ChartDirection::Rtl) to mirror category order and anchor the Y-axis on the trailing edge.",
                    rtl_body,
                ),
            )
        )
    }
}
