use crate::DocsApp;
use eayui_components::{
    Button, ButtonVariant, CodeBlock, ControlSize, IconKind, InteractiveTabItem, InteractiveTabs,
    Status, StatusKind, StepItem, StepStatus, Steps, StepsOrientation, TabVariant, Timeline,
    TimelineItem, TimelineStatus, TreeNode, TreeView, Typeset, TypesetPreset,
};
use eayui_core::{NodeId, UiArena, div, text, text_medium, text_semibold};

impl DocsApp {
    pub(super) fn examples_status(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        let all = div()
            .row()
            .items_center()
            .gap(t.space.md)
            .children([
                Status::new("Operational", StatusKind::Online).build(arena, t),
                Status::new("Deploying", StatusKind::Building).build(arena, t),
                Status::new("Elevated Latency", StatusKind::Degraded).build(arena, t),
                Status::new("Maintenance", StatusKind::Offline).build(arena, t),
            ])
            .build(arena);

        let make_srv = |arena: &mut UiArena, name: &str, lbl: &str, kind: StatusKind| {
            div()
                .row()
                .w(360.0)
                .items_center()
                .justify_between()
                .px(t.space.sm)
                .py(6.0)
                .bg(c.surface)
                .border(1.0, c.border)
                .rounded(t.radius.sm)
                .children([
                    text_medium(arena, name, c.text, t.type_scale.small),
                    Status::new(lbl, kind).build(arena, t),
                ])
                .build(arena)
        };
        let r1 = make_srv(arena, "WebGPU Edge Gateway", "Online", StatusKind::Online);
        let r2 = make_srv(
            arena,
            "WASM Artifact Compiler",
            "Building",
            StatusKind::Building,
        );
        let r3 = make_srv(
            arena,
            "EU-Central Replica",
            "Degraded",
            StatusKind::Degraded,
        );
        let r4 = make_srv(arena, "Legacy WebGL1 Node", "Offline", StatusKind::Offline);
        let table = div()
            .col()
            .gap(t.space.xs)
            .children([r1, r2, r3, r4])
            .build(arena);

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
        let rust_cb = CodeBlock::new(rust_src)
            .filename("src/main.rs")
            .language("rust")
            .highlighted_lines([4, 5, 6])
            .copied(self.preview.code_block_copied)
            .on_copy(crate::Msg::Preview(crate::PreviewMsg::CodeCopy))
            .build(arena, t);
        let rust_wrap = div()
            .col()
            .w_full()
            .max_w(640.0)
            .child(rust_cb)
            .build(arena);

        let ts_src = "import { createPipeline } from \"@eayui/gpu\";\n\nexport async function bootRenderer(canvas: HTMLCanvasElement) {\n    const gpu = await createPipeline(canvas, { antialias: true });\n    const fps = 120;\n    gpu.renderFrame(fps);\n    return gpu;\n}";
        let ts_cb = CodeBlock::new(ts_src)
            .filename("web/boot.ts")
            .language("ts")
            .highlighted_lines([4])
            .max_height(180.0)
            .scroll_id(crate::previews::SCROLL_CB_LONG)
            .on_copy(crate::Msg::Preview(crate::PreviewMsg::CodeCopy))
            .build(arena, t);
        let ts_wrap = div().col().w_full().max_w(640.0).child(ts_cb).build(arena);

        let cli_src = "cargo build --target wasm32-unknown-unknown --release\nwasm-bindgen --target web --out-dir landing/pkg \\\n  target/wasm32-unknown-unknown/release/eayui_docs.wasm";
        let cli_cb = CodeBlock::new(cli_src)
            .filename("Terminal")
            .language("bash")
            .copied(false)
            .on_copy(crate::Msg::Preview(crate::PreviewMsg::CodeCopy))
            .build(arena, t);
        let cli_wrap = div().col().w_full().max_w(640.0).child(cli_cb).build(arena);

        let plain = CodeBlock::new("install    41s\ncompile    38s\nimages   3m 52s")
            .language("text")
            .line_numbers(false)
            .highlight(false)
            .build(arena, t);
        let plain_wrap = div().col().w_full().max_w(420.0).child(plain).build(arena);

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

        let workspace_tree = TreeView::new([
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
        ])
        .build(arena, t);
        let ws_wrap = div().col().w(420.0).child(workspace_tree).build(arena);

        let token_tree = TreeView::new([TreeNode::branch(
            "tokens",
            true,
            crate::previews::ACT_PREVIEW_SECONDARY,
            [
                TreeNode::leaf("colors.canvas", crate::previews::ACT_PREVIEW_SECONDARY)
                    .badge("#09090B"),
                TreeNode::leaf("colors.surface", crate::previews::ACT_PREVIEW_SECONDARY)
                    .badge("#121215"),
                TreeNode::leaf("colors.accent", crate::previews::ACT_PREVIEW_SECONDARY)
                    .badge("#FAFAFA"),
            ],
        )])
        .build(arena, t);
        let tok_wrap = div().col().w(420.0).child(token_tree).build(arena);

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

        let horiz = Steps::new(make_items())
            .orientation(StepsOrientation::Horizontal)
            .build(arena, t);
        let h_wrap = div().col().w(480.0).child(horiz).build(arena);

        let vert = Steps::new(make_items())
            .orientation(StepsOrientation::Vertical)
            .build(arena, t);
        let v_wrap = div().col().w(340.0).child(vert).build(arena);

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

        let release_tl = Timeline::new([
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
        ])
        .build(arena, t);
        let rel_wrap = div().col().w(460.0).child(release_tl).build(arena);

        let incident_tl = Timeline::new([
            TimelineItem::new("Root Cause Mitigated", "14:22 UTC")
                .description("Reverted glyph atlas eviction threshold to 4096 glyphs.")
                .status(TimelineStatus::Completed),
            TimelineItem::new("Monitoring Recovery", "14:30 UTC")
                .description("Watching shader compile latency for 30 minutes.")
                .status(TimelineStatus::Active),
        ])
        .build(arena, t);
        let inc_wrap = div().col().w(460.0).child(incident_tl).build(arena);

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
            let p0 = div()
                .col()
                .gap(4.0)
                .children([
                    text_semibold(arena, "Overview Metrics", c.text, t.type_scale.small),
                    text(
                        arena,
                        "Real-time GPU frame budget and layout timing.",
                        c.text_muted,
                        t.type_scale.caption,
                    ),
                ])
                .build(arena);
            let p1 = div()
                .col()
                .gap(4.0)
                .children([
                    text_semibold(arena, "WGSL Shaders", c.text, t.type_scale.small),
                    text(
                        arena,
                        "Instanced rounded quads, borders, and crisp shadows.",
                        c.text_muted,
                        t.type_scale.caption,
                    ),
                ])
                .build(arena);
            let p2 = div()
                .col()
                .gap(4.0)
                .children([
                    text_semibold(arena, "Design Tokens", c.text, t.type_scale.small),
                    text(
                        arena,
                        "WCAG AA monochrome roles with live preset switching.",
                        c.text_muted,
                        t.type_scale.caption,
                    ),
                ])
                .build(arena);
            InteractiveTabs::new(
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
            )
            .variant(variant)
            .size(ControlSize::Sm)
            .build(arena, t)
        };

        let underline = make_tabs(arena, TabVariant::Underline);
        let pill = make_tabs(arena, TabVariant::Pill);
        let enclosed = make_tabs(arena, TabVariant::Enclosed);

        let u_wrap = div().col().w(460.0).child(underline).build(arena);
        let p_wrap = div().col().w(460.0).child(pill).build(arena);
        let e_wrap = div().col().w(460.0).child(enclosed).build(arena);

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

        let preset_btns: Vec<NodeId> = TypesetPreset::ALL
            .iter()
            .enumerate()
            .map(|(i, &p)| {
                Button::new(p.label())
                    .variant(if self.preview.typeset_preview_preset == p {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Outline
                    })
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::TypesetPreset(i)))
                    .build(arena, t)
            })
            .collect();

        let article_md = "\
### Typography Scale & Rhythm

> Good interface typography disappears so the reader focuses entirely on meaning.

- **Headings** scale harmoniously from a single base font size.
- **Inline code** like `Typeset::markdown` inherits monospace metrics automatically.
";
        let prose = Typeset::markdown(article_md)
            .preset(self.preview.typeset_preview_preset)
            .build(arena, t);
        let article_box = div()
            .col()
            .w(480.0)
            .gap(t.space.md)
            .children([
                div().row().gap(4.0).children(preset_btns).build(arena),
                div()
                    .col()
                    .w_full()
                    .p(t.space.md)
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .rounded(t.radius.md)
                    .child(prose)
                    .build(arena),
            ])
            .build(arena);

        let changelog_md = "\
#### Release Notes — v0.10.0

1. Exhaustive **85-component** Examples & Variants coverage.
2. Zero generic fallback panels across every docs route.
3. Strict 600-line file hygiene with `0` Rust warnings.
";
        let cl_prose = Typeset::markdown(changelog_md)
            .preset(TypesetPreset::Docs)
            .build(arena, t);
        let cl_box = div()
            .col()
            .w(480.0)
            .p(t.space.md)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .child(cl_prose)
            .build(arena);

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
