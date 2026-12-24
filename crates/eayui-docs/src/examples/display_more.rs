use crate::DocsApp;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, Empty, IconKind, Kbd, Meter, MeterTone,
    ProgressBar, Spinner, StatTile, Table, TreemapCanvas, TreemapItem, TreemapPattern, TreemapTone,
    VirtualList, ui,
};
use eayui_core::{NodeId, ScrollId, UiArena};

mod parts;

const SCROLL_EX_VIRTUAL_EVENTS: ScrollId = 9103;

impl DocsApp {
    pub(super) fn examples_progress_bar(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        let make_labeled = |arena: &mut UiArena, lbl: &str, pct: f32| {
            ui!(arena, t =>
                Column(
                    gap: 6.0,
                    children: [
                        Row(
                            w: 340.0,
                            items_center,
                            justify_between,
                            children: [
                                Text(lbl, color: c.text, size: t.type_scale.small, weight: Medium),
                                Text(
                                    format!("{}%", (pct * 100.0).round() as u32),
                                    color: c.text_muted,
                                    size: t.type_scale.caption,
                                ),
                            ],
                        ),
                        ProgressBar(340.0, pct),
                    ],
                )
            )
        };
        let steps = ui!(arena, t =>
            Column(
                gap: t.space.md,
                children: [
                    make_labeled(arena, "Downloading WASM", 0.28),
                    make_labeled(arena, "Compiling WGSL Shaders", 0.66),
                    make_labeled(arena, "Glyph Atlas Ready", 1.0),
                ],
            )
        );

        let widths = ui!(arena, t =>
            Column(
                gap: t.space.sm,
                children: [
                    ProgressBar(180.0, 0.45),
                    ProgressBar(280.0, 0.72),
                    ProgressBar(380.0, 0.90),
                ],
            )
        );
        let modes = ui!(arena, t =>
            Column(
                gap: t.space.md,
                children: [
                    Column(
                        gap: 6.0,
                        children: [
                            Text(
                                "Determinate (55%)",
                                color: c.text,
                                size: t.type_scale.small,
                                weight: Medium,
                            ),
                            ProgressBar(340.0, 0.55),
                        ],
                    ),
                    Column(
                        gap: 6.0,
                        children: [
                            Text(
                                "Indeterminate",
                                color: c.text,
                                size: t.type_scale.small,
                                weight: Medium,
                            ),
                            ProgressBar(340.0, 0.0, indeterminate: true),
                        ],
                    ),
                ],
            )
        );

        vec![
            self.example_frame(
                arena,
                "Labeled Pipeline Progress",
                "Pair ProgressBar with title and percentage readouts for async tasks.",
                steps,
            ),
            self.example_frame(
                arena,
                "Responsive Track Widths",
                "Scales cleanly from compact inline bars to wide status meters.",
                widths,
            ),
            self.example_frame(
                arena,
                "Indeterminate",
                "Slide a short segment with arena.loop_phase when ratio is unknown.",
                modes,
            ),
        ]
    }

    pub(super) fn examples_meter(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;

        let tones = ui!(arena, t =>
            Column(
                w: 360.0,
                gap: t.space.md,
                children: [
                    Meter(
                        "CPU Utilization",
                        34.0,
                        100.0,
                        unit: "%",
                        width: 360.0,
                        tone: MeterTone::Success,
                    ),
                    Meter(
                        "Storage Quota",
                        72.0,
                        100.0,
                        unit: "GB",
                        width: 360.0,
                        tone: MeterTone::Warning,
                    ),
                    Meter(
                        "Rate Limit Burst",
                        94.0,
                        100.0,
                        unit: "%",
                        width: 360.0,
                        tone: MeterTone::Danger,
                    ),
                ],
            )
        );
        let seg_box = ui!(arena, t =>
            Column(
                gap: t.space.sm,
                children: [
                    Row(
                        gap: t.space.xs,
                        children: [
                            Button(
                                "Step Load +18%",
                                variant: ButtonVariant::Secondary,
                                size: ControlSize::Sm,
                                on_click: crate::Msg::Preview(crate::PreviewMsg::MeterStep),
                            ),
                            Button(
                                "Toggle Segments",
                                variant: ButtonVariant::Outline,
                                size: ControlSize::Sm,
                                on_click: crate::Msg::Preview(crate::PreviewMsg::MeterSegments),
                            ),
                        ],
                    ),
                    Meter(
                        "Segmented GPU Frame Budget",
                        self.preview.meter_value,
                        100.0,
                        unit: "%",
                        width: 360.0,
                        tone: MeterTone::Auto,
                        segments: 12,
                    ),
                ],
            )
        );

        vec![
            self.example_frame(
                arena,
                "Semantic Capacity Tones",
                "Success, Warning, and Danger meters with formatted units.",
                tones,
            ),
            self.example_frame(
                arena,
                "Segmented Auto-Tone Meter",
                "12-segment bar that shifts tone automatically as load crosses thresholds.",
                seg_box,
            ),
        ]
    }

    pub(super) fn examples_stat_tile(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;

        let kpis = ui!(arena, t =>
            Row(
                gap: t.space.md,
                children: [
                    StatTile("Monthly Revenue", "$48,290", tag: ("+18.4%", BadgeTone::Success)),
                    StatTile("Active Workspaces", "1,420", tag: ("+62 today", BadgeTone::Accent)),
                    StatTile("Error Budget", "0.02%", tag: ("Healthy", BadgeTone::Neutral)),
                ],
            )
        );

        let alerts = ui!(arena, t =>
            Row(
                gap: t.space.md,
                children: [
                    StatTile("P99 Latency", "14.2 ms", tag: ("Watch", BadgeTone::Warning)),
                    StatTile("Failed Builds", "3", tag: ("Action Needed", BadgeTone::Danger)),
                ],
            )
        );

        let trends = ui!(arena, t =>
            Row(
                gap: t.space.md,
                children: [
                    StatTile(
                        "Requests",
                        "12.4k",
                        tag: ("+6%", BadgeTone::Success),
                        sparkline: [4.0, 6.0, 5.0, 8.0, 7.0, 11.0, 12.0],
                    ),
                    StatTile(
                        "Error rate",
                        "0.8%",
                        tag: ("Rising", BadgeTone::Danger),
                        sparkline: [1.0, 1.2, 1.1, 2.4, 3.1, 2.8, 4.0],
                    ),
                ],
            )
        );

        vec![
            self.example_frame(
                arena,
                "Executive KPI Strip",
                "High-contrast numeric metric cards with semantic delta tags.",
                kpis,
            ),
            self.example_frame(
                arena,
                "Operational Alert Tiles",
                "Warning and Danger badge tones highlight degraded telemetry immediately.",
                alerts,
            ),
            self.example_frame(
                arena,
                "Sparklines",
                "Up and down series drawn under the value.",
                trends,
            ),
        ]
    }

    pub(super) fn examples_table(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let crates_wrap = ui!(arena, t =>
            Column(
                w: 480.0,
                child: Table(
                    ["Crate", "Role", "Target", "Status"],
                    [
                        [
                            "eayui-core",
                            "GPU Engine & Arena",
                            "Native + WASM",
                            "Stable",
                        ],
                        [
                            "eayui-components",
                            "85 UI Primitives",
                            "Native + WASM",
                            "Stable",
                        ],
                        ["eayui-docs", "Interactive Docs", "wasm32", "Live"],
                    ],
                    caption: "Workspace crate architecture overview.",
                ),
            )
        );
        let team_wrap = ui!(arena, t =>
            Column(
                w: 480.0,
                child: Table(
                    ["Member", "Role", "Region"],
                    [
                        ["Ada Lovelace", "GPU Architect", "London"],
                        ["Linus Torvalds", "Kernel Lead", "Portland"],
                        ["Grace Hopper", "Compiler Lead", "New York"],
                    ],
                ),
            )
        );

        vec![
            self.example_frame(
                arena,
                "Workspace Crate Inventory with Caption",
                "Structured 4-column table with subtle bottom caption.",
                crates_wrap,
            ),
            self.example_frame(
                arena,
                "Minimal Bordered Directory Table",
                "Clean 3-column roster without caption for compact panels.",
                team_wrap,
            ),
        ]
    }

    pub(super) fn examples_treemap(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let bundle_items = [
            TreemapItem::new("eayui-components", 420.0)
                .subtitle(format!("{} UI widgets", crate::stats::COMPONENT_COUNT))
                .delta("+3.4%")
                .tone(TreemapTone::Accent)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::Treemap(0))),
            TreemapItem::new("cosmic-text", 280.0)
                .subtitle("Shaping & atlas")
                .delta("-1.8%")
                .tone(TreemapTone::Info)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::Treemap(1))),
            TreemapItem::new("taffy", 160.0)
                .subtitle("Flex/Grid layout")
                .tone(TreemapTone::Success)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::Treemap(2))),
            TreemapItem::new("wgpu-core", 140.0)
                .subtitle("GPU command encoder")
                .delta("+0.9%")
                .tone(TreemapTone::Violet)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::Treemap(3))),
            TreemapItem::new("shaders", 85.0)
                .subtitle("SDF kernels")
                .tone(TreemapTone::Warning)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::Treemap(4))),
        ];
        let bundle_map = ui!(arena, t =>
            TreemapCanvas(
                &bundle_items,
                520.0,
                210.0,
                title: "WASM Bundle Footprint",
                unit: "KB",
                pattern: TreemapPattern::Hatched,
                selected: self.preview.treemap_selected,
                show_inspector: true,
            )
        );

        let disk_items = [
            TreemapItem::new("WGSL Shaders", 520.0)
                .subtitle("Compiled pipelines")
                .value_label("520 KB")
                .tone(TreemapTone::Violet),
            TreemapItem::new("Geist & Mono", 300.0)
                .subtitle("Embedded TTF glyphs")
                .value_label("300 KB")
                .tone(TreemapTone::Info),
            TreemapItem::new("SDF Icons", 180.0)
                .subtitle("Vector atlas")
                .value_label("180 KB")
                .tone(TreemapTone::Success),
            TreemapItem::new("Theme Presets", 90.0)
                .subtitle("17 token palettes")
                .value_label("90 KB")
                .tone(TreemapTone::Warning),
        ];
        let disk_map = ui!(arena, t =>
            TreemapCanvas(
                &disk_items,
                520.0,
                160.0,
                pattern: TreemapPattern::Auto,
                show_legend: true,
            )
        );

        vec![
            self.example_frame(
                arena,
                "Interactive WASM Bundle Breakdown",
                "Squarified tiles with directional gradients, delta badges, share bars, and live inspector.",
                bundle_map,
            ),
            self.example_frame(
                arena,
                "Asset Allocation with Interactive Legend",
                "Multi-tone proportional storage breakdown with compact colour-keyed legend strip.",
                disk_map,
            ),
        ]
    }

    pub(super) fn examples_virtual_list(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        let wrap = ui!(arena, t =>
            Column(
                gap: t.space.xs,
                children: [
                    Text(
                        "50,000 structured audit events — scroll smoothly with O(visible) GPU nodes",
                        color: c.text_muted,
                        size: t.type_scale.caption,
                    ),
                    VirtualList(
                        50_000,
                        30.0,
                        180.0,
                        SCROLL_EX_VIRTUAL_EVENTS,
                        |arena, th, idx| {
                            let bg = if idx % 2 == 0 {
                                th.colors.surface
                            } else {
                                th.colors.elevated
                            };
                            let tone = match idx % 3 {
                                0 => BadgeTone::Success,
                                1 => BadgeTone::Accent,
                                _ => BadgeTone::Neutral,
                            };
                            let label = match idx % 3 {
                                0 => "200 OK",
                                1 => "CACHE",
                                _ => "TRACE",
                            };
                            ui!(arena, t =>
                                Row(
                                    w: 440.0,
                                    h: 30.0,
                                    items_center,
                                    justify_between,
                                    px: th.space.sm,
                                    bg: bg,
                                    children: [
                                        Text(
                                            format!("evt_{idx:05} · GET /api/v1/workspaces"),
                                            color: th.colors.text,
                                            size: th.type_scale.caption,
                                        ),
                                        Badge::new(label).tone(tone).build(arena, th),
                                    ],
                                )
                            )
                        },
                    ),
                ],
            )
        );

        vec![self.example_frame(
            arena,
            "Structured Audit Log Stream (50k Rows)",
            "Renders only visible rows with alternating zebra backgrounds and status badges.",
            wrap,
        )]
    }

    pub(super) fn examples_spinner(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        let scale = ui!(arena, t =>
            Row(
                items_center,
                gap: t.space.lg,
                children: [
                    Spinner(size: 14.0),
                    Spinner(size: 18.0, color: c.accent),
                    Spinner(size: 24.0, color: c.success),
                    Spinner(size: 32.0, color: c.warning),
                ],
            )
        );

        let inline_btn = ui!(arena, t =>
            Row(
                items_center,
                gap: t.space.sm,
                px: t.space.md,
                py: t.space.sm,
                bg: c.surface,
                border: (1.0, c.border),
                rounded: t.radius.md,
                children: [
                    Spinner(size: 15.0, color: c.text),
                    Text(
                        "Deploying to Edge...",
                        color: c.text,
                        size: t.type_scale.small,
                        weight: Medium,
                    ),
                ],
            )
        );

        vec![
            self.example_frame(
                arena,
                "Sizes & Semantic Colors",
                "14px to 32px GPU-animated spinners tinted with theme color roles.",
                scale,
            ),
            self.example_frame(
                arena,
                "Inline Loading Pill",
                "Pairs a 15px spinner with status copy for non-blocking feedback.",
                inline_btn,
            ),
        ]
    }

    pub(super) fn examples_empty(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let search_wrap = ui!(arena, t =>
            Column(
                w: 440.0,
                child: Empty(
                    "No matching components",
                    description: "Try clearing filters or searching for another primitive name.",
                    icon: IconKind::Search,
                    actions: [
                        Button(
                            "Clear Filters",
                            variant: ButtonVariant::Outline,
                            size: ControlSize::Sm,
                            on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                        ),
                    ],
                ),
            )
        );
        let proj_wrap = ui!(arena, t =>
            Column(
                w: 440.0,
                child: Empty(
                    "No deployments yet",
                    description: "Push a commit or trigger a manual WASM build to see releases here.",
                    icon: IconKind::Sparkles,
                    actions: [
                        Button(
                            "New Deployment",
                            variant: ButtonVariant::Primary,
                            size: ControlSize::Sm,
                            on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
                        ),
                        Button(
                            "Read Docs",
                            variant: ButtonVariant::Ghost,
                            size: ControlSize::Sm,
                            on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                        ),
                    ],
                ),
            )
        );

        vec![
            self.example_frame(
                arena,
                "Zero Search Results",
                "Single-action recovery state for empty search and filter queries.",
                search_wrap,
            ),
            self.example_frame(
                arena,
                "First-Run Onboarding with Dual Actions",
                "Pairs a primary creation CTA with a secondary documentation link.",
                proj_wrap,
            ),
        ]
    }
}
