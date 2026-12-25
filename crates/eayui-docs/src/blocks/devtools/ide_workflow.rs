//! DevTools & AI Workflow blocks (`ide-01`, `workflow-01`).

use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use crate::blocks::navbar::{flag, pick, set, toggle};
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, Badge, BadgeTone, Button, ButtonVariant, ChainOfThought,
    ChainStep, CodeEditor, ControlSize, FlowEdge, FlowEdgeAnim, FlowEdgeCurve, FlowEditor,
    FlowNode, FlowNodeTone, IconKind, JsonViewer, Status, StatusKind, Terminal, TerminalLine,
    TerminalTone, ui,
};
use eayui_core::{NodeId, UiArena};

const IDE_RUST_SRC: &str = r##"use eayui::prelude::*;

pub fn render_metrics(arena: &mut UiArena, theme: &EayTheme) -> NodeId {
    ui!(arena, theme =>
        Column(gap: 10.0, children: [
            StatTile("Frame Time", "0.42 ms", tag: ("120 FPS", BadgeTone::Success)),
            JsonViewer(r#"{"backend":"wgpu","draw_calls":4}"#),
        ])
    )
}"##;

const IDE_WGSL_SRC: &str = r#"@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let dist = sd_rounded_box(in.local_pos, in.half_size, in.radii);
    let alpha = 1.0 - smoothstep(-0.5, 0.5, dist);
    return vec4<f32>(in.color.rgb, in.color.a * alpha);
}"#;

const IDE_JSON_PAYLOAD: &str = r#"{
  "status": 200,
  "pipeline": {
    "backend": "wgpu",
    "target_fps": 120,
    "draw_calls": 4
  },
  "checks": ["fmt", "clippy", "wasm32"],
  "last_error": null
}"#;

const WF_NODE_PAYLOADS: [&str; 4] = [
    r#"{"node":"webhook","event":"pr.opened","repo":"Eay-Core/eayui","sha":"ad6b8d0"}"#,
    r#"{"node":"planner","model":"gemini-2.5-pro","steps":3,"budget_tokens":8192}"#,
    r#"{"node":"sandbox","command":"cargo xtask check","exit_code":0,"duration_ms":4120}"#,
    r#"{"node":"publisher","status":"ready","artifact":"eayui_docs.wasm","size_kb":612}"#,
];

impl DocsApp {
    /// Renders `ide-01`: Developer IDE & API Inspector combining `CodeEditor`,
    /// interactive `Terminal`, and collapsible `JsonViewer`.
    pub(crate) fn render_block_ide_01(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        stagger_order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let runs = pick(arena, 13, 1, 1000, 1);
        // What was copied last: 1 to 3 is a file, 4 the response.
        let copied = pick(arena, 13, 2, 5, 0);
        let preview_w = self.block_preview_width(arena, 13, max_w);
        let wide = preview_w >= 760.0;

        let tab = pick(arena, 13, 0, 3, 0) % 3;
        let (filename, lang, src) = match tab {
            1 => ("quad.wgsl", "wgsl", IDE_WGSL_SRC),
            2 => ("response.json", "json", IDE_JSON_PAYLOAD),
            _ => ("main.rs", "rust", IDE_RUST_SRC),
        };

        arena.copy_on_action(set(13, 2, tab + 1).id(), src);
        arena.copy_on_action(set(13, 2, 4).id(), IDE_JSON_PAYLOAD);

        let run_msg = format!(
            "PASS #{}: 198 component tests · 0 clippy warnings · 0.42ms/frame",
            runs
        );

        let left_col = ui!(arena, t =>
            Column(
                grow: 1.35,
                basis_0,
                gap: 10.0,
                children: [
                    AnimatedSwitcher(
                        0xB13_0001,
                        tab as u64,
                        CodeEditor(
                            src,
                            filename: filename,
                            language: lang,
                            cursor: (3, 12),
                            copied: copied == tab + 1,
                            on_copy: set(13, 2, tab + 1),
                        ),
                        preset: AnimatePreset::Fade,
                        motion: t.motion,
                    ),
                    Terminal(
                        "cargo xtask check",
                        [
                            TerminalLine::command("cargo xtask check --full"),
                            TerminalLine::toned(
                                "   Compiling eayui-components v0.15.0",
                                TerminalTone::Muted,
                            ),
                            TerminalLine::toned(run_msg.as_str(), TerminalTone::Success),
                        ],
                        cwd: "~/eayui",
                    ),
                ],
            )
        );
        let right_col = ui!(arena, t =>
            Column(
                grow: 1.0,
                basis_0,
                gap: 10.0,
                children: [
                    JsonViewer(
                        IDE_JSON_PAYLOAD,
                        title: "api_response.json",
                        copied: copied == 4,
                        on_copy: set(13, 2, 4),
                    ),
                ],
            )
        );

        let preview = ui!(arena, t =>
            Column(
                w_full,
                bg: c.surface,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                clip,
                children: [
                    Row(
                        w_full,
                        wrap,
                        items_center,
                        justify_between,
                        gap: 8.0,
                        px: 14.0,
                        py: 10.0,
                        bg: c.elevated,
                        border_bottom: (1.0, c.border),
                        children: [
                            Row(
                                wrap,
                                items_center,
                                gap: 6.0,
                                children: [
                                    for (i, lbl) in ["main.rs", "quad.wgsl", "response.json"]
                                        .into_iter()
                                        .enumerate()
                                    {
                                        Button(
                                            lbl,
                                            variant: if tab == i {
                                                ButtonVariant::Primary
                                            } else {
                                                ButtonVariant::Ghost
                                            },
                                            size: ControlSize::Sm,
                                            on_click: set(13, 0, i),
                                        )
                                    }
                                ],
                            ),
                            Row(
                                items_center,
                                gap: 8.0,
                                children: [
                                    Status("wgpu · 120 FPS", StatusKind::Online),
                                    Button(
                                        "Run Check",
                                        leading_icon: IconKind::Play,
                                        variant: ButtonVariant::Primary,
                                        size: ControlSize::Sm,
                                        on_click: set(13, 1, runs + 1),
                                    ),
                                ],
                            ),
                        ],
                    ),
                    if wide {
                        Row(w_full, gap: 12.0, p: 14.0, children: [left_col, right_col])
                    } else {
                        Column(w_full, gap: 12.0, p: 14.0, children: [left_col, right_col])
                    }
                ],
            )
        );

        self.block_frame(
            arena,
            BlockMeta {
                index: 13,
                slug: "ide-01",
                title: "Developer IDE & API Inspector",
            },
            stagger_order,
            preview_w,
            max_w,
            preview,
        )
    }

    /// Renders `workflow-01`: AI Agent Pipeline & Trace Studio combining `FlowEditor`,
    /// `ChainOfThought`, and live `JsonViewer` node payload inspection.
    pub(crate) fn render_block_workflow_01(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        stagger_order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        const ZOOM: [f32; 6] = [0.7, 0.85, 1.0, 1.15, 1.3, 1.4];
        let zoom = pick(arena, 14, 2, ZOOM.len(), 2);
        let trace_open = flag(arena, 14, 1, true);
        let preview_w = self.block_preview_width(arena, 14, max_w);
        let wide = preview_w >= 780.0;
        let sel = pick(arena, 14, 0, 4, 1);

        let nodes = [
            FlowNode::new("n0", "PR Webhook", "Trigger", 24.0, 44.0)
                .subtitle("github · trigger")
                .tone(FlowNodeTone::Accent)
                .ports(0, 1),
            FlowNode::new("n1", "Agent Planner", "LLM", 214.0, 26.0)
                .subtitle("gemini-2.5-pro")
                .tone(FlowNodeTone::Neutral)
                .ports(1, 2),
            FlowNode::new("n2", "Cargo Sandbox", "Tool", 214.0, 150.0)
                .subtitle("xtask check")
                .tone(FlowNodeTone::Warning)
                .ports(1, 1),
            FlowNode::new("n3", "WASM Publisher", "Deploy", 418.0, 86.0)
                .subtitle("deploy · edge")
                .tone(FlowNodeTone::Success)
                .ports(2, 0),
        ];
        let edges = [
            FlowEdge::new(0, 1)
                .label("diff")
                .active(true)
                .curve(FlowEdgeCurve::Soft),
            FlowEdge::new(1, 2)
                .label("patch")
                .active(true)
                .curve(FlowEdgeCurve::Smooth),
            FlowEdge::new(1, 3)
                .label("summary")
                .curve(FlowEdgeCurve::Soft),
            FlowEdge::new(2, 3)
                .label("verified")
                .active(true)
                .curve(FlowEdgeCurve::Smooth),
        ];
        let flow_w = if wide {
            (preview_w * 0.58).clamp(360.0, 660.0)
        } else {
            (preview_w - 28.0).clamp(280.0, 660.0)
        };
        let smooth_zoom = arena.animate_spring(0xB14_0001, ZOOM[zoom]);
        let flow = ui!(arena, t =>
            FlowEditor(
                &nodes,
                &edges,
                selected: Some(sel),
                zoom: smooth_zoom,
                size: (flow_w, 268.0),
                edge_curve: FlowEdgeCurve::Soft,
                edge_anim: FlowEdgeAnim::Flow,
                snap_to_grid: true,
                on_zoom: (set(14, 2, zoom.saturating_sub(1)), set(14, 2, zoom + 1)),
            )
        );

        let right_inspector = ui!(arena, t =>
            Column(
                grow: 1.0,
                basis_0,
                gap: 10.0,
                children: [
                    ChainOfThought(
                        "Executed pipeline in 3 steps",
                        id: 0x424C_4B57_4601,
                        open: trace_open,
                        on_toggle: toggle(14, 1),
                        step: ChainStep::new("Parsed pull request diff (4 files)").badge("github.com"),
                        step: ChainStep::new("Verified cargo clippy + 198 unit tests")
                            .badge("0 warnings"),
                        step: ChainStep::new("Built release eayui_docs.wasm bundle").badge("612 KB"),
                    ),
                    AnimatedSwitcher(
                        0xB14_0002,
                        sel as u64,
                        JsonViewer(
                            WF_NODE_PAYLOADS[sel],
                            title: "selected_node.json",
                            show_line_numbers: false,
                        ),
                        preset: AnimatePreset::SlideUp,
                        distance: 8.0,
                        motion: t.motion,
                    ),
                ],
            )
        );

        let preview = ui!(arena, t =>
            Column(
                w_full,
                bg: c.surface,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                clip,
                children: [
                    Row(
                        w_full,
                        wrap,
                        items_center,
                        justify_between,
                        gap: 8.0,
                        px: 14.0,
                        py: 10.0,
                        bg: c.elevated,
                        border_bottom: (1.0, c.border),
                        children: [
                            Row(
                                wrap,
                                items_center,
                                gap: 6.0,
                                children: [
                                    Badge("Agent Graph", tone: BadgeTone::Accent),
                                    for (i, lbl) in ["Webhook", "Planner", "Sandbox", "Publisher"]
                                        .into_iter()
                                        .enumerate()
                                    {
                                        Button(
                                            lbl,
                                            variant: if sel == i {
                                                ButtonVariant::Primary
                                            } else {
                                                ButtonVariant::Outline
                                            },
                                            size: ControlSize::Sm,
                                            on_click: set(14, 0, i),
                                        )
                                    }
                                ],
                            ),
                            Status("Pipeline Ready", StatusKind::Online),
                        ],
                    ),
                    if wide {
                        Row(w_full, gap: 12.0, p: 14.0, children: [flow, right_inspector])
                    } else {
                        Column(w_full, gap: 12.0, p: 14.0, children: [flow, right_inspector])
                    }
                ],
            )
        );

        self.block_frame(
            arena,
            BlockMeta {
                index: 14,
                slug: "workflow-01",
                title: "AI Agent Pipeline & Trace Studio",
            },
            stagger_order,
            preview_w,
            max_w,
            preview,
        )
    }
}
