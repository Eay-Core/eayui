use crate::DocsApp;
use eayui_components::{
    Button, ButtonVariant, CodeBlock, ControlSize, IconKind, InteractiveTabItem, InteractiveTabs,
    Status, StatusKind, StepItem, StepStatus, Steps, StepsOrientation, TabVariant, Timeline,
    TimelineItem, TimelineStatus, TreeNode, TreeView, Typeset, TypesetPreset, ui,
};
use eayui_core::{NodeId, UiArena};

impl DocsApp {
    pub(super) fn examples_status(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        let all = ui!(arena, t =>
            Row(
                items_center,
                gap: t.space.md,
                children: [
                    Status("Operational", StatusKind::Online),
                    Status("Deploying", StatusKind::Building),
                    Status("Elevated Latency", StatusKind::Degraded),
                    Status("Maintenance", StatusKind::Offline),
                ],
            )
        );

        let make_srv = |arena: &mut UiArena, name: &str, lbl: &str, kind: StatusKind| {
            ui!(arena, t =>
                Row(
                    w: 360.0,
                    items_center,
                    justify_between,
                    px: t.space.sm,
                    py: 6.0,
                    bg: c.surface,
                    border: (1.0, c.border),
                    rounded: t.radius.sm,
                    children: [
                        Text(name, color: c.text, size: t.type_scale.small, weight: Medium),
                        Status(lbl, kind),
                    ],
                )
            )
        };
        let table = ui!(arena, t =>
            Column(
                gap: t.space.xs,
                children: [
                    make_srv(arena, "WebGPU Edge Gateway", "Online", StatusKind::Online),
                    make_srv(arena, "WASM Artifact Compiler", "Building", StatusKind::Building),
                    make_srv(arena, "EU-Central Replica", "Degraded", StatusKind::Degraded),
                    make_srv(arena, "Legacy WebGL1 Node", "Offline", StatusKind::Offline),
                ],
            )
        );

        vec![
            self.example_frame(
                arena,
                "All Four Status Kinds",
                "Online, Building, Degraded, and Offline indicators with semantic dot colors.",
                all,
            ),
            self.example_frame(
                arena,
                "Service Health Checklist",
                "Right-aligned Status pills paired with infrastructure service labels.",
                table,
            ),
        ]
    }

    pub(super) fn examples_code_block(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;

        let rust_src = "use eayui_core::EayTheme;\n\n/// Ship the release build.\npub fn ship(arena: &mut UiArena, theme: &EayTheme) -> NodeId {\n    let btn = Button::new(\"Ship Release\")\n        .variant(ButtonVariant::Primary)\n        .build(arena, theme);\n    btn\n}";
        let rust_wrap = ui!(arena, t =>
            Column(
                w_full,
                max_w: 640.0,
                child: CodeBlock(
                    rust_src,
                    filename: "src/main.rs",
                    language: "rust",
                    highlighted_lines: [4, 5, 6],
                    copied: self.preview.code_block_copied,
                    on_copy: crate::Msg::Preview(crate::PreviewMsg::CodeCopy),
                ),
            )
        );

        let ts_src = "import { createPipeline } from \"@eayui/gpu\";\n\nexport async function bootRenderer(canvas: HTMLCanvasElement) {\n    const gpu = await createPipeline(canvas, { antialias: true });\n    const fps = 120;\n    gpu.renderFrame(fps);\n    return gpu;\n}";
        let ts_wrap = ui!(arena, t =>
            Column(
                w_full,
                max_w: 640.0,
                child: CodeBlock(
                    ts_src,
                    filename: "web/boot.ts",
                    language: "ts",
                    highlighted_lines: [4],
                    max_height: 180.0,
                    scroll_id: crate::previews::SCROLL_CB_LONG,
                    on_copy: crate::Msg::Preview(crate::PreviewMsg::CodeCopy),
                ),
            )
        );

        let cli_src = "cargo build --target wasm32-unknown-unknown --release\nwasm-bindgen --target web --out-dir landing/pkg \\\n  target/wasm32-unknown-unknown/release/eayui_docs.wasm";
        let cli_wrap = ui!(arena, t =>
            Column(
                w_full,
                max_w: 640.0,
                child: CodeBlock(
                    cli_src,
                    filename: "Terminal",
                    language: "bash",
                    copied: false,
                    on_copy: crate::Msg::Preview(crate::PreviewMsg::CodeCopy),
                ),
            )
        );
        let plain_wrap = ui!(arena, t =>
            Column(
                w_full,
                max_w: 420.0,
                child: CodeBlock(
                    "install    41s\ncompile    38s\nimages   3m 52s",
                    language: "text",
                    line_numbers: false,
                    highlight: false,
                ),
            )
        );

        vec![
            self.example_frame(
                arena,
                "Highlighted Rust + Emphasized Lines",
                "Exact monospace indentation, token highlighting, hairline gutter, and line focus bands.",
                rust_wrap,
            ),
            self.example_frame(
                arena,
                "TypeScript + Scrollable Viewport",
                "Multi-language syntax palette with optional max_height scrolling and copy action.",
                ts_wrap,
            ),
            self.example_frame(
                arena,
                "Shell commands",
                "Bash keywords and paths stay readable for install guides.",
                cli_wrap,
            ),
            self.example_frame(
                arena,
                "Plain log dump",
                "Disable highlight and line numbers for raw agent output.",
                plain_wrap,
            ),
        ]
    }

    pub(super) fn examples_tree_view(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let ws_wrap = ui!(arena, t =>
            Column(
                w: 420.0,
                child: TreeView(
                    [
                        TreeNode::branch(
                            "src",
                            self.preview.tree_expanded[0],
                            crate::Msg::Preview(crate::PreviewMsg::TreeToggle(0)),
                            [
                                TreeNode::leaf(
                                    "lib.rs",
                                    crate::Msg::Preview(crate::PreviewMsg::TreeSelect(0)),
                                )
                                .selected(self.preview.tree_selected == 0)
                                .badge("pub"),
                                TreeNode::leaf(
                                    "renderer.rs",
                                    crate::Msg::Preview(crate::PreviewMsg::TreeSelect(1)),
                                )
                                .selected(self.preview.tree_selected == 1)
                                .badge("wgpu"),
                                TreeNode::leaf(
                                    "theme.rs",
                                    crate::Msg::Preview(crate::PreviewMsg::TreeSelect(2)),
                                )
                                .selected(self.preview.tree_selected == 2),
                            ],
                        ),
                        TreeNode::branch(
                            "tests",
                            self.preview.tree_expanded[1],
                            crate::Msg::Preview(crate::PreviewMsg::TreeToggle(1)),
                            [
                                TreeNode::leaf(
                                    "layout_spec.rs",
                                    crate::Msg::Preview(crate::PreviewMsg::TreeSelect(3)),
                                )
                                .selected(self.preview.tree_selected == 3)
                                .badge("12"),
                                TreeNode::leaf(
                                    "contrast_spec.rs",
                                    crate::Msg::Preview(crate::PreviewMsg::TreeSelect(4)),
                                )
                                .selected(self.preview.tree_selected == 4)
                                .badge("AA"),
                            ],
                        ),
                    ],
                ),
            )
        );
        let tok_wrap = ui!(arena, t =>
            Column(
                w: 420.0,
                child: TreeView(
                    [TreeNode::branch(
                        "tokens",
                        true,
                        crate::previews::ACT_PREVIEW_SECONDARY,
                        [
                            TreeNode::leaf("colors.canvas", crate::previews::ACT_PREVIEW_SECONDARY)
                                .badge("#09090B"),
                            TreeNode::leaf(
                                "colors.surface",
                                crate::previews::ACT_PREVIEW_SECONDARY,
                            )
                            .badge("#121215"),
                            TreeNode::leaf("colors.accent", crate::previews::ACT_PREVIEW_SECONDARY)
                                .badge("#FAFAFA"),
                        ],
                    )],
                ),
            )
        );

        vec![
            self.example_frame(
                arena,
                "Interactive Crate File Explorer",
                "Click folders to expand/collapse and click files to change selection.",
                ws_wrap,
            ),
            self.example_frame(
                arena,
                "Design Token Inspector Tree",
                "Pairs leaf labels with right-aligned token value badges.",
                tok_wrap,
            ),
        ]
    }

    pub(super) fn examples_steps(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let cur = self.preview.steps_current;

        let make_items = || {
            [
                ("Account", "Workspace profile"),
                ("Theme", "Tokens & contrast"),
                ("Deploy", "Build WASM"),
                ("Live", "Verify edge"),
            ]
            .into_iter()
            .enumerate()
            .map(|(i, (ttl, desc))| {
                let st = if i < cur {
                    StepStatus::Completed
                } else if i == cur {
                    StepStatus::Current
                } else {
                    StepStatus::Upcoming
                };
                StepItem::new(ttl, st)
                    .description(desc)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::Steps(i)))
            })
            .collect::<Vec<_>>()
        };
        let h_wrap = ui!(arena, t =>
            Column(
                w: 480.0,
                child: Steps(make_items(), orientation: StepsOrientation::Horizontal),
            )
        );
        let v_wrap = ui!(arena, t =>
            Column(
                w: 340.0,
                child: Steps(make_items(), orientation: StepsOrientation::Vertical),
            )
        );

        vec![
            self.example_frame(
                arena,
                "Horizontal Checkout Stepper",
                "Click any step to move the active marker across Completed, Current, and Upcoming.",
                h_wrap,
            ),
            self.example_frame(
                arena,
                "Vertical Onboarding Checklist",
                "StepsOrientation::Vertical stacks titles and helper copy cleanly.",
                v_wrap,
            ),
        ]
    }

    pub(super) fn examples_timeline(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let rel_wrap = ui!(arena, t =>
            Column(
                w: 460.0,
                child: Timeline(
                    [
                        TimelineItem::new("Production Rollout Complete", "2m ago")
                            .description("100% traffic served from global WASM edge bundles.")
                            .status(TimelineStatus::Completed)
                            .badge("Healthy"),
                        TimelineItem::new("Canary Verification", "18m ago")
                            .description("Frame time P99 held at 0.45ms across 12,000 sessions.")
                            .status(TimelineStatus::Active)
                            .badge("Canary"),
                        TimelineItem::new("Build Queued", "35m ago")
                            .description("Triggered by commit a4f91c2 on main branch.")
                            .status(TimelineStatus::Neutral),
                    ],
                ),
            )
        );
        let inc_wrap = ui!(arena, t =>
            Column(
                w: 460.0,
                child: Timeline(
                    [
                        TimelineItem::new("Root Cause Mitigated", "14:22 UTC")
                            .description("Reverted glyph atlas eviction threshold to 4096 glyphs.")
                            .status(TimelineStatus::Completed),
                        TimelineItem::new("Monitoring Recovery", "14:30 UTC")
                            .description("Watching shader compile latency for 30 minutes.")
                            .status(TimelineStatus::Active),
                    ],
                ),
            )
        );

        vec![
            self.example_frame(
                arena,
                "Deployment Release Feed",
                "Combines Completed, Active, and Neutral nodes with status badges.",
                rel_wrap,
            ),
            self.example_frame(
                arena,
                "Compact Incident Audit Log",
                "Minimal timestamped timeline without badges for dense sidebars.",
                inc_wrap,
            ),
        ]
    }

    pub(super) fn examples_interactive_tabs(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let active = self.preview.itabs_active.min(2);

        let make_tabs = |arena: &mut UiArena, variant: TabVariant| {
            let p0 = ui!(arena, t =>
                Column(
                    gap: 4.0,
                    children: [
                        Text(
                            "Overview Metrics",
                            color: c.text,
                            size: t.type_scale.small,
                            weight: SemiBold,
                        ),
                        Text(
                            "Real-time GPU frame budget and layout timing.",
                            color: c.text_muted,
                            size: t.type_scale.caption,
                        ),
                    ],
                )
            );
            let p1 = ui!(arena, t =>
                Column(
                    gap: 4.0,
                    children: [
                        Text(
                            "WGSL Shaders",
                            color: c.text,
                            size: t.type_scale.small,
                            weight: SemiBold,
                        ),
                        Text(
                            "Instanced rounded quads, borders, and crisp shadows.",
                            color: c.text_muted,
                            size: t.type_scale.caption,
                        ),
                    ],
                )
            );
            let p2 = ui!(arena, t =>
                Column(
                    gap: 4.0,
                    children: [
                        Text(
                            "Design Tokens",
                            color: c.text,
                            size: t.type_scale.small,
                            weight: SemiBold,
                        ),
                        Text(
                            "WCAG AA monochrome roles with live preset switching.",
                            color: c.text_muted,
                            size: t.type_scale.caption,
                        ),
                    ],
                )
            );
            ui!(arena, t =>
                InteractiveTabs(
                    [
                        InteractiveTabItem::new(
                            "Overview",
                            crate::Msg::Preview(crate::PreviewMsg::ItabsSelect(0)),
                        )
                        .icon(IconKind::Grid)
                        .badge("85")
                        .panel(p0),
                        InteractiveTabItem::new(
                            "Shaders",
                            crate::Msg::Preview(crate::PreviewMsg::ItabsSelect(1)),
                        )
                        .icon(IconKind::Sparkles)
                        .panel(p1),
                        InteractiveTabItem::new(
                            "Tokens",
                            crate::Msg::Preview(crate::PreviewMsg::ItabsSelect(2)),
                        )
                        .icon(IconKind::Settings)
                        .panel(p2),
                    ],
                    active,
                    variant: variant,
                    size: ControlSize::Sm,
                )
            )
        };

        let u_wrap = ui!(arena, t =>
            Column(w: 460.0, child: make_tabs(arena, TabVariant::Underline))
        );
        let p_wrap = ui!(arena, t => Column(w: 460.0, child: make_tabs(arena, TabVariant::Pill)));
        let e_wrap = ui!(arena, t =>
            Column(w: 460.0, child: make_tabs(arena, TabVariant::Enclosed))
        );

        vec![
            self.example_frame(
                arena,
                "Underline Variant",
                "Crisp bottom indicator bar with icons and numeric count badges.",
                u_wrap,
            ),
            self.example_frame(
                arena,
                "Pill Variant",
                "Segmented capsule tabs suited for dashboard filters.",
                p_wrap,
            ),
            self.example_frame(
                arena,
                "Enclosed Editor Variant",
                "Attached tab cards resembling IDE and browser tab strips.",
                e_wrap,
            ),
        ]
    }

    pub(super) fn examples_typeset(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        let article_md = "\
### Typography Scale & Rhythm

> Good interface typography disappears so the reader focuses entirely on meaning.

- **Headings** scale harmoniously from a single base font size.
- **Inline code** like `Typeset::markdown` inherits monospace metrics automatically.
";
        let article_box = ui!(arena, t =>
            Column(
                w: 480.0,
                gap: t.space.md,
                children: [
                    Row(
                        gap: 4.0,
                        children: [
                            for (i, &p) in TypesetPreset::ALL.iter().enumerate() {
                                Button(
                                    p.label(),
                                    variant: if self.preview.typeset_preview_preset == p {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Outline
                                    },
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Preview(crate::PreviewMsg::TypesetPreset(i)),
                                )
                            }
                        ],
                    ),
                    Column(
                        w_full,
                        p: t.space.md,
                        bg: c.surface,
                        border: (1.0, c.border),
                        rounded: t.radius.md,
                        child: Typeset::markdown(article_md)
                            .preset(self.preview.typeset_preview_preset),
                    ),
                ],
            )
        );

        let changelog_md = "\
#### Release Notes — v0.10.0

1. Exhaustive **85-component** Examples & Variants coverage.
2. Zero generic fallback panels across every docs route.
3. Strict 600-line file hygiene with `0` Rust warnings.
";
        let cl_box = ui!(arena, t =>
            Column(
                w: 480.0,
                p: t.space.md,
                bg: c.surface,
                border: (1.0, c.border),
                rounded: t.radius.md,
                child: Typeset::markdown(changelog_md).preset(TypesetPreset::Docs),
            )
        );

        vec![
            self.example_frame(
                arena,
                "Interactive Preset Switcher (Blockquotes & Lists)",
                "Switch presets live to inspect leading, measure, and vertical rhythm.",
                article_box,
            ),
            self.example_frame(
                arena,
                "Structured Docs Changelog",
                "Ordered lists, bold emphasis, and inline code rendered natively via cosmic-text.",
                cl_box,
            ),
        ]
    }
}
