use crate::DocsApp;
use crate::catalog::ComponentId;
use eayui_components::{
    CurrencyInput, EmojiCategory, EmojiPicker, EmojiTone, FlowEdge, FlowEdgeAnim, FlowEdgeCurve,
    FlowEditor, FlowNode, FlowNodeTone, FlowNodeVariant, GanttBoard, GanttTask, GanttTaskTone,
    GanttZoom, MentionCandidate, MentionInput, PasswordInput, PhoneInput, RichBlock, RichBlockKind,
    RichTextEditor, SignaturePad, Spreadsheet, sample_signature_strokes, ui,
};
use eayui_core::{NodeId, UiArena};

impl DocsApp {
    /// Renders secondary "Examples & Variants" cards for all 10 Spatial Tools & Authoring Inputs.
    pub(super) fn examples_spatial_authoring(
        &self,
        arena: &mut UiArena,
        id: ComponentId,
    ) -> Vec<NodeId> {
        let t = &self.theme;
        match id {
            ComponentId::FlowEditor => {
                let nodes = [
                    FlowNode::new("src", "CSV Stream", "Input", 24.0, 80.0)
                        .subtitle("10k rows/sec")
                        .tone(FlowNodeTone::Accent)
                        .ports(0, 1),
                    FlowNode::new("trn", "Normalize", "Transform", 240.0, 48.0)
                        .subtitle("Clamp & scale")
                        .tone(FlowNodeTone::Warning)
                        .ports(1, 1),
                    FlowNode::new("out", "GPU Chart", "Sink", 456.0, 112.0)
                        .subtitle("Instanced SDF")
                        .tone(FlowNodeTone::Success)
                        .ports(1, 0),
                ];
                let edges = [
                    FlowEdge::new(0, 1)
                        .label("raw")
                        .active(true)
                        .curve(FlowEdgeCurve::Soft)
                        .anim(FlowEdgeAnim::Flow),
                    FlowEdge::new(1, 2)
                        .label("clean")
                        .active(true)
                        .curve(FlowEdgeCurve::Smooth)
                        .anim(FlowEdgeAnim::Dash),
                ];
                let soft = ui!(arena, t =>
                    FlowEditor(
                        &nodes,
                        &edges,
                        size: (640.0, 260.0),
                        show_grid: false,
                        selected: Some(1),
                        edge_curve: FlowEdgeCurve::Soft,
                        edge_anim: FlowEdgeAnim::Flow,
                    )
                );
                let kinds = [
                    (FlowNodeVariant::Card, "Card", FlowNodeTone::Accent),
                    (FlowNodeVariant::Compact, "Compact", FlowNodeTone::Neutral),
                    (FlowNodeVariant::Stripe, "Stripe", FlowNodeTone::Success),
                    (FlowNodeVariant::Solid, "Solid", FlowNodeTone::Warning),
                    (FlowNodeVariant::Outline, "Outline", FlowNodeTone::Danger),
                ];
                let gallery: Vec<FlowNode<'_>> = kinds
                    .iter()
                    .enumerate()
                    .map(|(i, &(v, name, tone))| {
                        let (x, y) = (24.0 + (i % 3) as f32 * 210.0, 24.0 + (i / 3) as f32 * 120.0);
                        FlowNode::new(name, name, "variant", x, y)
                            .subtitle("FlowNodeVariant")
                            .tone(tone)
                            .variant(v)
                    })
                    .collect();
                let links = [
                    FlowEdge::new(0, 1).curve(FlowEdgeCurve::Orthogonal),
                    FlowEdge::new(1, 2)
                        .active(true)
                        .curve(FlowEdgeCurve::Soft)
                        .anim(FlowEdgeAnim::Pulse),
                    FlowEdge::new(3, 4)
                        .dashed(true)
                        .label("optional")
                        .curve(FlowEdgeCurve::Step),
                ];
                let variants = ui!(arena, t =>
                    FlowEditor(
                        &gallery,
                        &links,
                        size: (640.0, 280.0),
                        edge_curve: FlowEdgeCurve::Orthogonal,
                        edge_anim: FlowEdgeAnim::None,
                    )
                );
                let straight = ui!(arena, t =>
                    FlowEditor(
                        &nodes,
                        &edges,
                        size: (640.0, 240.0),
                        node_variant: FlowNodeVariant::Compact,
                        edge_curve: FlowEdgeCurve::Straight,
                        edge_anim: FlowEdgeAnim::None,
                        show_grid: false,
                    )
                );
                vec![
                    self.example_frame(
                        arena,
                        "Soft Bezier · Flow + Dash Motion",
                        "Flexible cubic connectors with traveling packet and marching-dash animation.",
                        soft,
                    ),
                    self.example_frame(
                        arena,
                        "Node Variants · Orthogonal / Soft / Step",
                        "Polished Card–Outline cards; mixed curve styles and optional dashed edges.",
                        variants,
                    ),
                    self.example_frame(
                        arena,
                        "Compact Nodes · Straight Edges",
                        "Editor-wide node_variant(Compact) with straight edge_curve.",
                        straight,
                    ),
                ]
            }
            ComponentId::GanttBoard => {
                let tasks = [
                    GanttTask::new("S-01", "Audit Design Tokens", "Design", 0.0, 3.0)
                        .progress(1.0)
                        .tone(GanttTaskTone::Success),
                    GanttTask::new("S-02", "Build WASM Pipeline", "Infra", 2.0, 6.0)
                        .progress(0.6)
                        .tone(GanttTaskTone::Accent),
                    GanttTask::new("GA", "Public Launch", "All", 8.5, 1.0)
                        .milestone(true)
                        .tone(GanttTaskTone::Warning),
                ];
                let sprint = ui!(arena, t =>
                    GanttBoard(
                        "Compact Sprint Overview",
                        &tasks,
                        total_days: 14,
                        today_day: 4.0,
                        zoom: GanttZoom::Sprint,
                        scroll_x_id: 0x6A47_0002,
                    )
                );
                vec![self.example_frame(
                    arena,
                    "Sprint Zoom Mode",
                    "Condensed horizontal day scale for high-level release tracking.",
                    sprint,
                )]
            }
            ComponentId::Spreadsheet => {
                let mini_rows = vec![
                    vec!["Metric".into(), "Q1".into(), "Q2".into(), "Delta".into()],
                    vec!["FPS".into(), "60".into(), "120".into(), "=C2-B2".into()],
                    vec![
                        "Draw Calls".into(),
                        "18".into(),
                        "4".into(),
                        "=C3-B3".into(),
                    ],
                    vec![
                        "Avg".into(),
                        "=AVG(B2:B3)".into(),
                        "=AVG(C2:C3)".into(),
                        "=MAX(D2:D3)".into(),
                    ],
                ];
                let mini = ui!(arena, t =>
                    Spreadsheet(&mini_rows, active_cell: (3, 3), scroll_x_id: 0x5350_0002)
                );
                vec![self.example_frame(
                    arena,
                    "KPI Delta Sheet",
                    "Supports cell arithmetic (`=C2-B2`) alongside `=AVG` and `=MAX` range formulas.",
                    mini,
                )]
            }
            ComponentId::SignaturePad => {
                let empty_pad = ui!(arena, t => SignaturePad(&[], size: (480.0, 150.0)));
                let sample = ui!(arena, t =>
                    SignaturePad(
                        &sample_signature_strokes(),
                        size: (480.0, 150.0),
                        active_color: 1,
                    )
                );
                vec![
                    self.example_frame(
                        arena,
                        "Empty Signature Prompt",
                        "Clean baseline guide prompting the signer before ink strokes are drawn.",
                        empty_pad,
                    ),
                    self.example_frame(
                        arena,
                        "Signed Vector Capture",
                        "Crisp multi-stroke GPU vector rendering independent of DPI scaling.",
                        sample,
                    ),
                ]
            }
            ComponentId::RichTextEditor => {
                let blocks = vec![
                    RichBlock::new(RichBlockKind::Heading2, "Meeting Action Items"),
                    RichBlock::new(
                        RichBlockKind::Bullet,
                        "Review 2D horizontal scroll containers",
                    ),
                    RichBlock::new(
                        RichBlockKind::Checklist,
                        "Verify keyboard copy/paste shortcuts",
                    )
                    .checked(true),
                ];
                let card = ui!(arena, t => RichTextEditor(&blocks, active_block: 1));
                vec![self.example_frame(
                    arena,
                    "Checklist & Bullet Spec",
                    "Mix headings, bullets, checklists, quotes, and code blocks in a single canvas.",
                    card,
                )]
            }
            ComponentId::PasswordInput => {
                let weak = ui!(arena, t =>
                    Container(
                        w: 380.0,
                        child: PasswordInput("abc12", label: "Weak Example", revealed: true),
                    )
                );
                let strong = ui!(arena, t =>
                    Container(
                        w: 380.0,
                        child: PasswordInput(
                            "K9#vR2!mQ8xL$p4Z",
                            label: "Strong Generated Key",
                            revealed: true,
                        ),
                    )
                );
                vec![
                    self.example_frame(
                        arena,
                        "Weak Password Feedback",
                        "Highlights missing policy requirements and low entropy.",
                        weak,
                    ),
                    self.example_frame(
                        arena,
                        "Strong Password Verified",
                        "All four segments and checklist rules pass cleanly.",
                        strong,
                    ),
                ]
            }
            ComponentId::PhoneInput => {
                let us = ui!(arena, t =>
                    Container(
                        w: 380.0,
                        child: PhoneInput("4155550192", 1, label: "US Format (+1)"),
                    )
                );
                let sg = ui!(arena, t =>
                    Container(
                        w: 380.0,
                        child: PhoneInput("91234567", 2, label: "Singapore Format (+65)"),
                    )
                );
                vec![
                    self.example_frame(
                        arena,
                        "US National Mask",
                        "Automatically formats `(415) 555-0192` and validates E.164.",
                        us,
                    ),
                    self.example_frame(
                        arena,
                        "Singapore 8-Digit Mask",
                        "Formats `9123 4567` with live country dial prefix.",
                        sg,
                    ),
                ]
            }
            ComponentId::CurrencyInput => {
                let usd = ui!(arena, t =>
                    Container(
                        w: 400.0,
                        child: CurrencyInput("12450.75", 0, label: "USD Invoice"),
                    )
                );
                let jpy = ui!(arena, t =>
                    Container(
                        w: 400.0,
                        child: CurrencyInput("850000", 3, label: "JPY Settlement"),
                    )
                );
                vec![
                    self.example_frame(
                        arena,
                        "USD Decimal Formatting",
                        "Groups thousands with commas and preserves 2 decimal places.",
                        usd,
                    ),
                    self.example_frame(
                        arena,
                        "Zero-Decimal Currency (JPY)",
                        "Suppresses decimals automatically for zero-decimal currencies.",
                        jpy,
                    ),
                ]
            }
            ComponentId::MentionInput => {
                let cands = [MentionCandidate::channel(
                    "gpu-core",
                    "gpu-core",
                    "Shader engineering",
                )];
                let pop = ui!(arena, t =>
                    Container(
                        w: 440.0,
                        child: MentionInput("Deploying update to #gpu", &cands, focused: false),
                    )
                );
                vec![self.example_frame(
                    arena,
                    "Active `#channel` Suggestion Popup",
                    "Typing `#` triggers a floating filtered channel picker automatically.",
                    pop,
                )]
            }
            ComponentId::EmojiPicker => {
                let ocean = ui!(arena, t =>
                    EmojiPicker(
                        "",
                        category: EmojiCategory::Arrows,
                        tone: EmojiTone::Ocean,
                        selected: Some(18),
                    )
                );
                vec![self.example_frame(
                    arena,
                    "Ocean Tone · Arrows Category",
                    "Category filtering combined with unified accent tone theming.",
                    ocean,
                )]
            }
            _ => Vec::new(),
        }
    }
}
