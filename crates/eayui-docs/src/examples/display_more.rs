use crate::DocsApp;
use crate::previews::{
    ACT_PREVIEW_METER_SEGMENTS, ACT_PREVIEW_METER_STEP, ACT_PREVIEW_PRIMARY, ACT_PREVIEW_SECONDARY,
    ACT_PREVIEW_TREEMAP_BASE,
};
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, Empty, IconKind, Kbd, Meter, MeterTone,
    ProgressBar, Spinner, StatTile, Table, TreemapCanvas, TreemapItem, TreemapPattern, TreemapTone,
    VirtualList,
};
use eayui_core::{NodeId, ScrollId, UiArena, div, text, text_medium};

const SCROLL_EX_VIRTUAL_EVENTS: ScrollId = 9103;

impl DocsApp {
    pub(super) fn examples_progress_bar(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        let make_labeled = |arena: &mut UiArena, lbl: &str, pct: f32| {
            let hdr = div()
                .row()
                .w(340.0)
                .items_center()
                .justify_between()
                .children([
                    text_medium(arena, lbl, c.text, t.type_scale.small),
                    text(
                        arena,
                        format!("{}%", (pct * 100.0).round() as u32),
                        c.text_muted,
                        t.type_scale.caption,
                    ),
                ])
                .build(arena);
            let bar = ProgressBar::new(340.0, pct).build(arena, t);
            div().col().gap(6.0).children([hdr, bar]).build(arena)
        };

        let s1 = make_labeled(arena, "Downloading WASM", 0.28);
        let s2 = make_labeled(arena, "Compiling WGSL Shaders", 0.66);
        let s3 = make_labeled(arena, "Glyph Atlas Ready", 1.0);
        let steps = div()
            .col()
            .gap(t.space.md)
            .children([s1, s2, s3])
            .build(arena);

        let widths = div()
            .col()
            .gap(t.space.sm)
            .children([
                ProgressBar::new(180.0, 0.45).build(arena, t),
                ProgressBar::new(280.0, 0.72).build(arena, t),
                ProgressBar::new(380.0, 0.90).build(arena, t),
            ])
            .build(arena);

        let det = ProgressBar::new(340.0, 0.55).build(arena, t);
        let indet = ProgressBar::new(340.0, 0.0)
            .indeterminate(true)
            .build(arena, t);
        let modes = div()
            .col()
            .gap(t.space.md)
            .children([
                div()
                    .col()
                    .gap(6.0)
                    .children([
                        text_medium(arena, "Determinate (55%)", c.text, t.type_scale.small),
                        det,
                    ])
                    .build(arena),
                div()
                    .col()
                    .gap(6.0)
                    .children([
                        text_medium(arena, "Indeterminate", c.text, t.type_scale.small),
                        indet,
                    ])
                    .build(arena),
            ])
            .build(arena);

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

        let tones = div()
            .col()
            .w(360.0)
            .gap(t.space.md)
            .children([
                Meter::new("CPU Utilization", 34.0, 100.0)
                    .unit("%")
                    .width(360.0)
                    .tone(MeterTone::Success)
                    .build(arena, t),
                Meter::new("Storage Quota", 72.0, 100.0)
                    .unit("GB")
                    .width(360.0)
                    .tone(MeterTone::Warning)
                    .build(arena, t),
                Meter::new("Rate Limit Burst", 94.0, 100.0)
                    .unit("%")
                    .width(360.0)
                    .tone(MeterTone::Danger)
                    .build(arena, t),
            ])
            .build(arena);

        let step_btn = Button::new("Step Load +18%")
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_METER_STEP)
            .build(arena, t);
        let seg_btn = Button::new("Toggle Segments")
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_METER_SEGMENTS)
            .build(arena, t);
        let seg_meter = Meter::new(
            "Segmented GPU Frame Budget",
            self.preview.meter_value,
            100.0,
        )
        .unit("%")
        .width(360.0)
        .tone(MeterTone::Auto)
        .segments(12)
        .build(arena, t);
        let seg_box = div()
            .col()
            .gap(t.space.sm)
            .children([
                div()
                    .row()
                    .gap(t.space.xs)
                    .children([step_btn, seg_btn])
                    .build(arena),
                seg_meter,
            ])
            .build(arena);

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

        let kpis = div()
            .row()
            .gap(t.space.md)
            .children([
                StatTile::new("Monthly Revenue", "$48,290")
                    .tag("+18.4%", BadgeTone::Success)
                    .build(arena, t),
                StatTile::new("Active Workspaces", "1,420")
                    .tag("+62 today", BadgeTone::Accent)
                    .build(arena, t),
                StatTile::new("Error Budget", "0.02%")
                    .tag("Healthy", BadgeTone::Neutral)
                    .build(arena, t),
            ])
            .build(arena);

        let alerts = div()
            .row()
            .gap(t.space.md)
            .children([
                StatTile::new("P99 Latency", "14.2 ms")
                    .tag("Watch", BadgeTone::Warning)
                    .build(arena, t),
                StatTile::new("Failed Builds", "3")
                    .tag("Action Needed", BadgeTone::Danger)
                    .build(arena, t),
            ])
            .build(arena);

        let trends = div()
            .row()
            .gap(t.space.md)
            .children([
                StatTile::new("Requests", "12.4k")
                    .tag("+6%", BadgeTone::Success)
                    .sparkline([4.0, 6.0, 5.0, 8.0, 7.0, 11.0, 12.0])
                    .build(arena, t),
                StatTile::new("Error rate", "0.8%")
                    .tag("Rising", BadgeTone::Danger)
                    .sparkline([1.0, 1.2, 1.1, 2.4, 3.1, 2.8, 4.0])
                    .build(arena, t),
            ])
            .build(arena);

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

        let crates_tbl = Table::new(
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
        )
        .caption("Workspace crate architecture overview.")
        .build(arena, t);
        let crates_wrap = div().col().w(480.0).child(crates_tbl).build(arena);

        let team_tbl = Table::new(
            ["Member", "Role", "Region"],
            [
                ["Ada Lovelace", "GPU Architect", "London"],
                ["Linus Torvalds", "Kernel Lead", "Portland"],
                ["Grace Hopper", "Compiler Lead", "New York"],
            ],
        )
        .build(arena, t);
        let team_wrap = div().col().w(480.0).child(team_tbl).build(arena);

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
            TreemapItem::new("eayui-components", 420.0).subtitle("140 UI widgets").delta("+3.4%").tone(TreemapTone::Accent).on_click(ACT_PREVIEW_TREEMAP_BASE),
            TreemapItem::new("cosmic-text", 280.0).subtitle("Shaping & atlas").delta("-1.8%").tone(TreemapTone::Info).on_click(ACT_PREVIEW_TREEMAP_BASE + 1),
            TreemapItem::new("taffy", 160.0).subtitle("Flex/Grid layout").tone(TreemapTone::Success).on_click(ACT_PREVIEW_TREEMAP_BASE + 2),
            TreemapItem::new("wgpu-core", 140.0).subtitle("GPU command encoder").delta("+0.9%").tone(TreemapTone::Violet).on_click(ACT_PREVIEW_TREEMAP_BASE + 3),
            TreemapItem::new("shaders", 85.0).subtitle("SDF kernels").tone(TreemapTone::Warning).on_click(ACT_PREVIEW_TREEMAP_BASE + 4),
        ];
        let bundle_map = TreemapCanvas::new(&bundle_items, 520.0, 210.0)
            .title("WASM Bundle Footprint").unit("KB").pattern(TreemapPattern::Hatched)
            .selected(self.preview.treemap_selected).show_inspector(true).build(arena, t);

        let disk_items = [
            TreemapItem::new("WGSL Shaders", 520.0).subtitle("Compiled pipelines").value_label("520 KB").tone(TreemapTone::Violet),
            TreemapItem::new("Inter & Mono", 300.0).subtitle("Embedded TTF glyphs").value_label("300 KB").tone(TreemapTone::Info),
            TreemapItem::new("SDF Icons", 180.0).subtitle("Vector atlas").value_label("180 KB").tone(TreemapTone::Success),
            TreemapItem::new("Theme Presets", 90.0).subtitle("17 token palettes").value_label("90 KB").tone(TreemapTone::Warning),
        ];
        let disk_map = TreemapCanvas::new(&disk_items, 520.0, 160.0)
            .pattern(TreemapPattern::Auto).show_legend(true).build(arena, t);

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

        let list = VirtualList::new(
            50_000,
            30.0,
            180.0,
            SCROLL_EX_VIRTUAL_EVENTS,
            |a, th, idx| {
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
                div()
                    .row()
                    .w(440.0)
                    .h(30.0)
                    .items_center()
                    .justify_between()
                    .px(th.space.sm)
                    .bg(bg)
                    .children([
                        text(
                            a,
                            format!("evt_{idx:05} · GET /api/v1/workspaces"),
                            th.colors.text,
                            th.type_scale.caption,
                        ),
                        Badge::new(label).tone(tone).build(a, th),
                    ])
                    .build(a)
            },
        )
        .build(arena, t);

        let wrap = div()
            .col()
            .gap(t.space.xs)
            .children([
                text(
                    arena,
                    "50,000 structured audit events — scroll smoothly with O(visible) GPU nodes",
                    c.text_muted,
                    t.type_scale.caption,
                ),
                list,
            ])
            .build(arena);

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

        let scale = div()
            .row()
            .items_center()
            .gap(t.space.lg)
            .children([
                Spinner::new().size(14.0).build(arena, t),
                Spinner::new().size(18.0).color(c.accent).build(arena, t),
                Spinner::new().size(24.0).color(c.success).build(arena, t),
                Spinner::new().size(32.0).color(c.warning).build(arena, t),
            ])
            .build(arena);

        let inline_btn = div()
            .row()
            .items_center()
            .gap(t.space.sm)
            .px(t.space.md)
            .py(t.space.sm)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children([
                Spinner::new().size(15.0).color(c.text).build(arena, t),
                text_medium(arena, "Deploying to Edge...", c.text, t.type_scale.small),
            ])
            .build(arena);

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

        let search_empty = Empty::new("No matching components")
            .description("Try clearing filters or searching for another primitive name.")
            .icon(IconKind::Search)
            .actions([Button::new("Clear Filters")
                .variant(ButtonVariant::Outline)
                .size(ControlSize::Sm)
                .on_click(ACT_PREVIEW_SECONDARY)
                .build(arena, t)])
            .build(arena, t);
        let search_wrap = div().col().w(440.0).child(search_empty).build(arena);

        let project_empty = Empty::new("No deployments yet")
            .description("Push a commit or trigger a manual WASM build to see releases here.")
            .icon(IconKind::Sparkles)
            .actions([
                Button::new("New Deployment")
                    .variant(ButtonVariant::Primary)
                    .size(ControlSize::Sm)
                    .on_click(ACT_PREVIEW_PRIMARY)
                    .build(arena, t),
                Button::new("Read Docs")
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm)
                    .on_click(ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
            ])
            .build(arena, t);
        let proj_wrap = div().col().w(440.0).child(project_empty).build(arena);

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

    pub(super) fn examples_kbd(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        let chords = div()
            .row()
            .items_center()
            .gap(t.space.lg)
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(4.0)
                    .children([
                        Kbd::new("Cmd").build(arena, t),
                        text(arena, "+", c.text_muted, t.type_scale.caption),
                        Kbd::new("K").build(arena, t),
                    ])
                    .build(arena),
                div()
                    .row()
                    .items_center()
                    .gap(4.0)
                    .children([
                        Kbd::new("Shift").build(arena, t),
                        text(arena, "+", c.text_muted, t.type_scale.caption),
                        Kbd::new("Cmd").build(arena, t),
                        text(arena, "+", c.text_muted, t.type_scale.caption),
                        Kbd::new("P").build(arena, t),
                    ])
                    .build(arena),
                Kbd::new("Esc").build(arena, t),
            ])
            .build(arena);

        let legend = div()
            .col()
            .w(320.0)
            .gap(t.space.xs)
            .children([
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .children([
                        text(arena, "Open Command Palette", c.text, t.type_scale.small),
                        Kbd::new("Cmd+K").build(arena, t),
                    ])
                    .build(arena),
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .children([
                        text(arena, "Toggle Sidebar", c.text, t.type_scale.small),
                        Kbd::new("Cmd+B").build(arena, t),
                    ])
                    .build(arena),
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .children([
                        text(arena, "Save Workspace", c.text, t.type_scale.small),
                        Kbd::new("Cmd+S").build(arena, t),
                    ])
                    .build(arena),
            ])
            .build(arena);

        vec![
            self.example_frame(
                arena,
                "Modifier Key Chords",
                "Combine individual Kbd chips with + separators for multi-key bindings.",
                chords,
            ),
            self.example_frame(
                arena,
                "Shortcut Reference Legend",
                "Right-aligned keycaps inside a help sheet or command menu.",
                legend,
            ),
        ]
    }
}
