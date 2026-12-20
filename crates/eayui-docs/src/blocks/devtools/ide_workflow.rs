//! DevTools & AI Workflow blocks (`ide-01`, `workflow-01`).

use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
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
        let b = &self.blocks;
        let preview_w = self.block_preview_width(arena, 13, max_w);
        let wide = preview_w >= 760.0;

        let tab = b.ide_tab % 3;
        let (filename, lang, src) = match tab {
            1 => ("quad.wgsl", "wgsl", IDE_WGSL_SRC),
            2 => ("response.json", "json", IDE_JSON_PAYLOAD),
            _ => ("main.rs", "rust", IDE_RUST_SRC),
        };

        let editor_raw = CodeEditor::new(src)
            .filename(filename)
            .language(lang)
            .cursor(3, 12)
            .copied(b.ide_copied)
            .on_copy(crate::Msg::from(
                crate::block_msg::ExplorerBlockMsg::BlocksIdeCopy,
            ))
            .build(arena, t);
        let editor = AnimatedSwitcher::new(0xB13_0001, tab as u64, editor_raw)
            .preset(AnimatePreset::Fade)
            .motion(t.motion)
            .build(arena);

        let run_msg = format!(
            "PASS #{}: 198 component tests · 0 clippy warnings · 0.42ms/frame",
            b.ide_runs
        );
        let term = Terminal::new(
            "cargo xtask check",
            [
                TerminalLine::command("cargo xtask check --full"),
                TerminalLine::toned("   Compiling eayui-components v0.15.0", TerminalTone::Muted),
                TerminalLine::toned(run_msg.as_str(), TerminalTone::Success),
            ],
        )
        .cwd("~/eayui")
        .build(arena, t);

        let json_inspector = JsonViewer::new(IDE_JSON_PAYLOAD)
            .title("api_response.json")
            .copied(b.ide_copied)
            .on_copy(crate::Msg::from(
                crate::block_msg::ExplorerBlockMsg::BlocksIdeCopy,
            ))
            .build(arena, t);

        let left_col = ui!(arena, t =>
            Column(
                grow: 1.35,
                basis_0,
                gap: 10.0,
                children: [editor, term],
            )
        );
        let right_col = ui!(arena, t =>
            Column(
                grow: 1.0,
                basis_0,
                gap: 10.0,
                children: [json_inspector],
            )
        );

        let header = ui!(arena, t =>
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
                            for (i, lbl) in ["main.rs", "quad.wgsl", "response.json"].into_iter().enumerate() {
                                Button(
                                    lbl,
                                    variant: if tab == i { ButtonVariant::Primary } else { ButtonVariant::Ghost },
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::from(crate::block_msg::ExplorerBlockMsg::BlocksIdeTabBase((i as u64) as usize)),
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
                                on_click: crate::Msg::from(crate::block_msg::ExplorerBlockMsg::BlocksIdeRun),
                            ),
                        ],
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
                    header,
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
                description: "Multi-file GPU CodeEditor paired with a live build Terminal and zero-config collapsible JsonViewer.",
                code: "",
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
        let b = &self.blocks;
        let preview_w = self.block_preview_width(arena, 14, max_w);
        let wide = preview_w >= 780.0;
        let sel = b.wf_selected_node.min(3);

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
        let smooth_zoom = arena.animate_spring(0xB14_0001, b.wf_zoom);
        let flow = FlowEditor::new(&nodes, &edges)
            .selected(Some(sel))
            .zoom(smooth_zoom)
            .size(flow_w, 268.0)
            .edge_curve(FlowEdgeCurve::Soft)
            .edge_anim(FlowEdgeAnim::Flow)
            .snap_to_grid(true)
            .on_zoom(
                crate::Msg::Block(crate::BlockMsg::Explorer(
                    crate::block_msg::ExplorerBlockMsg::BlocksWfZoomOut,
                )),
                crate::Msg::Block(crate::BlockMsg::Explorer(
                    crate::block_msg::ExplorerBlockMsg::BlocksWfZoomIn,
                )),
            )
            .build(arena, t);

        let trace = ChainOfThought::new("Executed pipeline in 3 steps")
            .id(0x424C_4B57_4601)
            .open(b.wf_trace_open)
            .on_toggle(crate::Msg::from(
                crate::block_msg::ExplorerBlockMsg::BlocksWfTraceToggle,
            ))
            .step(ChainStep::new("Parsed pull request diff (4 files)").badge("github.com"))
            .step(ChainStep::new("Verified cargo clippy + 198 unit tests").badge("0 warnings"))
            .step(ChainStep::new("Built release eayui_docs.wasm bundle").badge("612 KB"))
            .build(arena, t);

        let payload_raw = JsonViewer::new(WF_NODE_PAYLOADS[sel])
            .title("selected_node.json")
            .show_line_numbers(false)
            .build(arena, t);
        let payload = AnimatedSwitcher::new(0xB14_0002, sel as u64, payload_raw)
            .preset(AnimatePreset::SlideUp)
            .distance(8.0)
            .motion(t.motion)
            .build(arena);

        let node_picker = ui!(arena, t =>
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
                            for (i, lbl) in ["Webhook", "Planner", "Sandbox", "Publisher"].into_iter().enumerate() {
                                Button(
                                    lbl,
                                    variant: if sel == i { ButtonVariant::Primary } else { ButtonVariant::Outline },
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::from(crate::block_msg::ExplorerBlockMsg::BlocksWfNodeBase((i as u64) as usize)),
                                )
                            }
                        ],
                    ),
                    Status("Pipeline Ready", StatusKind::Online),
                ],
            )
        );

        let right_inspector = ui!(arena, t =>
            Column(
                grow: 1.0,
                basis_0,
                gap: 10.0,
                children: [trace, payload],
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
                    node_picker,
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
                description: "Animated FlowEditor node graph synced with ChainOfThought reasoning trace and live JsonViewer payload inspection.",
                code: "",
            },
            stagger_order,
            preview_w,
            max_w,
            preview,
        )
    }
}
