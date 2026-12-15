use crate::{DocsApp, FocusedField};
use eayui_components::{
    CURRENCIES, EMOJI_CATALOG, EmojiCategory, EmojiTone, GanttZoom, PHONE_COUNTRIES, RichBlock,
    RichBlockKind, SignatureStroke, generate_strong_password, sample_signature_strokes,
};
use eayui_core::ActionId;

mod parts;
#[allow(unused_imports)]
pub(crate) use parts::*;

// Action IDs for Pillar 2 (Spatial Tools) & Pillar 3 (Authoring Inputs): 14_000..14_500
pub(crate) const ACT_SA_FLOW_NODE_BASE: ActionId = 14_000; // +0..16
pub(crate) const ACT_SA_FLOW_DRAG: ActionId = 14_020;
pub(crate) const ACT_SA_FLOW_ZOOM_OUT: ActionId = 14_021;
pub(crate) const ACT_SA_FLOW_ZOOM_IN: ActionId = 14_022;
pub(crate) const ACT_SA_FLOW_ADD: ActionId = 14_023;
pub(crate) const ACT_SA_FLOW_RESET: ActionId = 14_024;

pub(crate) const ACT_SA_GANTT_SELECT_BASE: ActionId = 14_040; // +0..12
pub(crate) const ACT_SA_GANTT_ZOOM_BASE: ActionId = 14_055; // +0..3
pub(crate) const ACT_SA_GANTT_ADVANCE: ActionId = 14_059;
/// Flow node draggables (`+ node`).
pub(crate) const ACT_SA_FLOW_NODE_DRAG_BASE: ActionId = 14_400; // +0..16
/// Gantt bar drags (`+ row`, resize handles at `+ GANTT_RESIZE_OFFSET + row`).
pub(crate) const ACT_SA_GANTT_DRAG_BASE: ActionId = 14_430; // ..14_954
/// Initial `(start_day, duration_days)` of the six Gantt demo rows.
pub(crate) const GANTT_DEMO_SCHEDULE: [(f32, f32); 6] = [
    (0.0, 4.0),
    (3.0, 5.0),
    (5.0, 7.0),
    (8.0, 6.0),
    (13.0, 4.0),
    (17.5, 1.0),
];

pub(crate) const ACT_SA_SHEET_CELL_BASE: ActionId = 14_070; // +0..48
pub(crate) const ACT_SA_SHEET_FX_FOCUS: ActionId = 14_120;
pub(crate) const ACT_SA_SHEET_PRESET_BASE: ActionId = 14_121; // +0..3

pub(crate) const ACT_SA_SIG_DRAG: ActionId = 14_140;
pub(crate) const ACT_SA_SIG_COLOR_BASE: ActionId = 14_141; // +0..4
pub(crate) const ACT_SA_SIG_WIDTH_BASE: ActionId = 14_145; // +0..3
pub(crate) const ACT_SA_SIG_UNDO: ActionId = 14_148;
pub(crate) const ACT_SA_SIG_CLEAR: ActionId = 14_149;
pub(crate) const ACT_SA_SIG_SAMPLE: ActionId = 14_150;

pub(crate) const ACT_SA_RICH_BLK_BASE: ActionId = 14_170; // +0..20
pub(crate) const ACT_SA_RICH_CHK_BASE: ActionId = 14_190; // +0..20
pub(crate) const ACT_SA_RICH_FMT_BASE: ActionId = 14_210; // +0..7
pub(crate) const ACT_SA_RICH_BOLD: ActionId = 14_218;
pub(crate) const ACT_SA_RICH_ADD: ActionId = 14_219;
pub(crate) const ACT_SA_RICH_SLASH: ActionId = 14_220;

pub(crate) const ACT_SA_PW_FOCUS: ActionId = 14_230;
pub(crate) const ACT_SA_PW_REVEAL: ActionId = 14_231;
pub(crate) const ACT_SA_PW_GEN: ActionId = 14_232;

pub(crate) const ACT_SA_PHONE_FOCUS: ActionId = 14_240;
pub(crate) const ACT_SA_PHONE_DROPDOWN: ActionId = 14_241;
pub(crate) const ACT_SA_PHONE_COUNTRY_BASE: ActionId = 14_242; // +0..10
pub(crate) const ACT_SA_PHONE_CLEAR: ActionId = 14_255;

pub(crate) const ACT_SA_CURR_FOCUS: ActionId = 14_260;
pub(crate) const ACT_SA_CURR_CODE_BASE: ActionId = 14_261; // +0..6
pub(crate) const ACT_SA_CURR_QUICK_BASE: ActionId = 14_270; // +0..4

pub(crate) const ACT_SA_MENTION_FOCUS: ActionId = 14_280;
pub(crate) const ACT_SA_MENTION_PICK_BASE: ActionId = 14_281; // +0..10
pub(crate) const ACT_SA_MENTION_AT: ActionId = 14_295;
pub(crate) const ACT_SA_MENTION_HASH: ActionId = 14_296;
pub(crate) const ACT_SA_MENTION_CLEAR: ActionId = 14_297;

pub(crate) const ACT_SA_EMOJI_SEARCH: ActionId = 14_310;
pub(crate) const ACT_SA_EMOJI_CAT_BASE: ActionId = 14_311; // +0..6
pub(crate) const ACT_SA_EMOJI_TONE_BASE: ActionId = 14_320; // +0..5
pub(crate) const ACT_SA_EMOJI_PICK_BASE: ActionId = 14_330; // +0..40

// FocusedField::SpatialAuthoring(slot) slots:
pub(crate) const SLOT_SPREADSHEET: u8 = 0;
pub(crate) const SLOT_RICH_TEXT: u8 = 1;
pub(crate) const SLOT_PASSWORD: u8 = 2;
pub(crate) const SLOT_PHONE: u8 = 3;
pub(crate) const SLOT_CURRENCY: u8 = 4;
pub(crate) const SLOT_MENTION: u8 = 5;
pub(crate) const SLOT_EMOJI_SEARCH: u8 = 6;

/// Persistent node record for the live `FlowEditor` demo.
#[derive(Debug, Clone)]
pub(crate) struct DemoFlowNode {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub kind: String,
    pub x: f32,
    pub y: f32,
    pub tone_idx: u8,
    pub inputs: u8,
    pub outputs: u8,
}

/// Interactive demo state for all 10 Spatial Tools & Authoring Inputs pages.
pub(crate) struct SpatialAuthoringState {
    pub active_slot: Option<u8>,
    // FlowEditor
    pub flow_nodes: Vec<DemoFlowNode>,
    pub flow_selected: Option<usize>,
    pub flow_zoom: f32,
    // GanttBoard
    pub gantt_selected: Option<usize>,
    pub gantt_zoom: GanttZoom,
    pub gantt_progress: [f32; 6],
    pub gantt_sched: [(f32, f32); 6],
    // DragDrop page
    pub drag_drop: super::drag_drop_demo::DragDropDemo,
    // Spreadsheet
    pub sheet_rows: Vec<Vec<String>>,
    pub sheet_row: usize,
    pub sheet_col: usize,
    // SignaturePad
    pub sig_strokes: Vec<SignatureStroke>,
    pub sig_drawing: bool,
    pub sig_color: usize,
    pub sig_width: f32,
    // RichTextEditor
    pub rich_blocks: Vec<RichBlock>,
    pub rich_active: usize,
    pub rich_slash_open: bool,
    // PasswordInput
    pub pw_value: String,
    pub pw_revealed: bool,
    pub pw_seed: u64,
    // PhoneInput
    pub phone_digits: String,
    pub phone_country: usize,
    pub phone_dropdown: bool,
    // CurrencyInput
    pub curr_amount: String,
    pub curr_idx: usize,
    // MentionInput
    pub mention_value: String,
    // EmojiPicker
    pub emoji_query: String,
    pub emoji_cat: EmojiCategory,
    pub emoji_tone: EmojiTone,
    pub emoji_selected: Option<usize>,
    pub emoji_recent: Vec<usize>,
}

fn mk_flow(
    id: &str,
    title: &str,
    subtitle: &str,
    kind: &str,
    x: f32,
    y: f32,
    tone_idx: u8,
    inputs: u8,
    outputs: u8,
) -> DemoFlowNode {
    DemoFlowNode {
        id: id.into(),
        title: title.into(),
        subtitle: subtitle.into(),
        kind: kind.into(),
        x,
        y,
        tone_idx,
        inputs,
        outputs,
    }
}

pub(crate) fn default_flow_nodes() -> Vec<DemoFlowNode> {
    vec![
        mk_flow(
            "n-1",
            "Webhook Input",
            "POST /v1/infer",
            "Trigger",
            28.0,
            120.0,
            1,
            0,
            1,
        ),
        mk_flow(
            "n-2",
            "Prompt Router",
            "Classify intent",
            "Router",
            245.0,
            44.0,
            3,
            1,
            2,
        ),
        mk_flow(
            "n-3",
            "Vector Search",
            "Top-5 embeddings",
            "Memory",
            245.0,
            196.0,
            0,
            1,
            1,
        ),
        mk_flow(
            "n-4",
            "GPU Renderer",
            "Stream 60fps UI",
            "Output",
            472.0,
            120.0,
            2,
            2,
            0,
        ),
    ]
}

pub(crate) fn default_sheet_rows() -> Vec<Vec<String>> {
    vec![
        vec![
            "Item".into(),
            "Qty".into(),
            "Unit $".into(),
            "Subtotal".into(),
            "Share".into(),
        ],
        vec![
            "wgpu Shaders".into(),
            "4".into(),
            "120".into(),
            "=B2*C2".into(),
            "=D2/D6*100".into(),
        ],
        vec![
            "Text Atlas".into(),
            "3".into(),
            "95".into(),
            "=B3*C3".into(),
            "=D3/D6*100".into(),
        ],
        vec![
            "Layout Core".into(),
            "5".into(),
            "80".into(),
            "=B4*C4".into(),
            "=D4/D6*100".into(),
        ],
        vec![
            "WASM Bundle".into(),
            "2".into(),
            "150".into(),
            "=B5*C5".into(),
            "=D5/D6*100".into(),
        ],
        vec![
            "TOTAL".into(),
            "=SUM(B2:B5)".into(),
            "=AVG(C2:C5)".into(),
            "=SUM(D2:D5)".into(),
            "=SUM(E2:E5)".into(),
        ],
    ]
}

impl Default for SpatialAuthoringState {
    fn default() -> Self {
        Self {
            active_slot: None,
            flow_nodes: default_flow_nodes(),
            flow_selected: Some(1),
            flow_zoom: 1.0,
            gantt_selected: Some(1),
            gantt_zoom: GanttZoom::Days,
            gantt_progress: [1.0, 0.72, 0.45, 0.20, 0.0, 0.0],
            gantt_sched: GANTT_DEMO_SCHEDULE,
            drag_drop: Default::default(),
            sheet_rows: default_sheet_rows(),
            sheet_row: 5,
            sheet_col: 3,
            sig_strokes: sample_signature_strokes(),
            sig_drawing: false,
            sig_color: 0,
            sig_width: 2.8,
            rich_blocks: vec![
                RichBlock::new(RichBlockKind::Heading1, "Release Notes — v0.76"),
                RichBlock::new(
                    RichBlockKind::Paragraph,
                    "Pure Rust GPU authoring tools with dynamic cursors, 2D scroll, and clipboard shortcuts.",
                ),
                RichBlock::new(
                    RichBlockKind::Quote,
                    "Zero DOM nodes. Crisp 60fps SDF rendering on native & WASM.",
                ),
                RichBlock::new(
                    RichBlockKind::Checklist,
                    "Ship FlowEditor, GanttBoard, Spreadsheet & SignaturePad",
                )
                .checked(true),
                RichBlock::new(
                    RichBlockKind::Checklist,
                    "Enable Cmd/Ctrl + A/C/X/V clipboard sync",
                )
                .checked(false),
                RichBlock::new(RichBlockKind::Code, "cargo xtask check && npm run build"),
            ],
            rich_active: 1,
            rich_slash_open: false,
            pw_value: "EayUI#2026!Gpu".to_string(),
            pw_revealed: false,
            pw_seed: 42,
            phone_digits: "81234567890".to_string(),
            phone_country: 0,
            phone_dropdown: false,
            curr_amount: "2450000".to_string(),
            curr_idx: 1,
            mention_value: "Shipping v0.76 with @nadia in #design-systems — try typing @"
                .to_string(),
            emoji_query: String::new(),
            emoji_cat: EmojiCategory::All,
            emoji_tone: EmojiTone::Vibrant,
            emoji_selected: Some(0),
            emoji_recent: vec![0, 1, 2, 6, 12],
        }
    }
}
