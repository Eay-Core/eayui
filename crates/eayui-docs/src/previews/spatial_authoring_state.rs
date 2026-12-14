use crate::{DocsApp, FocusedField};
use eayui_components::{
    CURRENCIES, EMOJI_CATALOG, EmojiCategory, EmojiTone, GanttZoom, PHONE_COUNTRIES, RichBlock,
    RichBlockKind, SignatureStroke, generate_strong_password, sample_signature_strokes,
};
use eayui_core::ActionId;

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
        mk_flow("n-1", "Webhook Input", "POST /v1/infer", "Trigger", 28.0, 120.0, 1, 0, 1),
        mk_flow("n-2", "Prompt Router", "Classify intent", "Router", 245.0, 44.0, 3, 1, 2),
        mk_flow("n-3", "Vector Search", "Top-5 embeddings", "Memory", 245.0, 196.0, 0, 1, 1),
        mk_flow("n-4", "GPU Renderer", "Stream 60fps UI", "Output", 472.0, 120.0, 2, 2, 0),
    ]
}

pub(crate) fn default_sheet_rows() -> Vec<Vec<String>> {
    vec![
        vec!["Item".into(), "Qty".into(), "Unit $".into(), "Subtotal".into(), "Share".into()],
        vec!["wgpu Shaders".into(), "4".into(), "120".into(), "=B2*C2".into(), "=D2/D6*100".into()],
        vec!["Text Atlas".into(), "3".into(), "95".into(), "=B3*C3".into(), "=D3/D6*100".into()],
        vec!["Layout Core".into(), "5".into(), "80".into(), "=B4*C4".into(), "=D4/D6*100".into()],
        vec!["WASM Bundle".into(), "2".into(), "150".into(), "=B5*C5".into(), "=D5/D6*100".into()],
        vec!["TOTAL".into(), "=SUM(B2:B5)".into(), "=AVG(C2:C5)".into(), "=SUM(D2:D5)".into(), "=SUM(E2:E5)".into()],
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
                RichBlock::new(RichBlockKind::Quote, "Zero DOM nodes. Crisp 60fps SDF rendering on native & WASM."),
                RichBlock::new(RichBlockKind::Checklist, "Ship FlowEditor, GanttBoard, Spreadsheet & SignaturePad").checked(true),
                RichBlock::new(RichBlockKind::Checklist, "Enable Cmd/Ctrl + A/C/X/V clipboard sync").checked(false),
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
            mention_value: "Shipping v0.76 with @nadia in #design-systems — try typing @".to_string(),
            emoji_query: String::new(),
            emoji_cat: EmojiCategory::All,
            emoji_tone: EmojiTone::Vibrant,
            emoji_selected: Some(0),
            emoji_recent: vec![0, 1, 2, 6, 12],
        }
    }
}

impl DocsApp {
    /// Handles click actions for all 10 Spatial Tools & Authoring Inputs components.
    pub(crate) fn handle_spatial_authoring_action(&mut self, action_id: ActionId) -> bool {
        let sa = &mut self.preview.spatial_authoring;
        match action_id {
            id if (ACT_SA_FLOW_NODE_BASE..ACT_SA_FLOW_NODE_BASE + 16).contains(&id) => {
                let idx = (id - ACT_SA_FLOW_NODE_BASE) as usize;
                if idx < sa.flow_nodes.len() {
                    sa.flow_selected = Some(idx);
                }
            }
            ACT_SA_FLOW_ZOOM_OUT => sa.flow_zoom = (sa.flow_zoom - 0.1).clamp(0.7, 1.3),
            ACT_SA_FLOW_ZOOM_IN => sa.flow_zoom = (sa.flow_zoom + 0.1).clamp(0.7, 1.3),
            ACT_SA_FLOW_ADD => {
                if sa.flow_nodes.len() < 8 {
                    let n = sa.flow_nodes.len() + 1;
                    sa.flow_nodes.push(DemoFlowNode {
                        id: format!("n-{n}"),
                        title: format!("Stage {n}"),
                        subtitle: "Custom GPU step".into(),
                        kind: "Worker".into(),
                        x: 80.0 + ((n as f32) * 52.0) % 420.0,
                        y: 40.0 + ((n as f32) * 64.0) % 200.0,
                        tone_idx: (n % 5) as u8,
                        inputs: 1,
                        outputs: 1,
                    });
                    sa.flow_selected = Some(sa.flow_nodes.len() - 1);
                }
            }
            ACT_SA_FLOW_RESET => {
                sa.flow_nodes = default_flow_nodes();
                sa.flow_selected = Some(1);
                sa.flow_zoom = 1.0;
            }
            id if (ACT_SA_GANTT_SELECT_BASE..ACT_SA_GANTT_SELECT_BASE + 12).contains(&id) => {
                sa.gantt_selected = Some(((id - ACT_SA_GANTT_SELECT_BASE) as usize).min(5));
            }
            id if (ACT_SA_GANTT_ZOOM_BASE..ACT_SA_GANTT_ZOOM_BASE + 3).contains(&id) => {
                sa.gantt_zoom = match id - ACT_SA_GANTT_ZOOM_BASE {
                    0 => GanttZoom::Sprint,
                    2 => GanttZoom::Detailed,
                    _ => GanttZoom::Days,
                };
            }
            ACT_SA_GANTT_ADVANCE => {
                if let Some(idx) = sa.gantt_selected
                    && let Some(p) = sa.gantt_progress.get_mut(idx)
                {
                    *p = if *p >= 0.99 { 0.1 } else { (*p + 0.1).min(1.0) };
                }
            }
            id if (ACT_SA_SHEET_CELL_BASE..ACT_SA_SHEET_CELL_BASE + 48).contains(&id) => {
                let flat = (id - ACT_SA_SHEET_CELL_BASE) as usize;
                let cols = sa.sheet_rows.first().map_or(5, Vec::len).max(1);
                let r = flat / cols;
                let c = flat % cols;
                if r < sa.sheet_rows.len() && c < cols {
                    sa.sheet_row = r;
                    sa.sheet_col = c;
                    sa.active_slot = Some(SLOT_SPREADSHEET);
                    self.focused_field = Some(FocusedField::SpatialAuthoring(SLOT_SPREADSHEET));
                }
            }
            ACT_SA_SHEET_FX_FOCUS => {
                sa.active_slot = Some(SLOT_SPREADSHEET);
                self.focused_field = Some(FocusedField::SpatialAuthoring(SLOT_SPREADSHEET));
            }
            id if (ACT_SA_SHEET_PRESET_BASE..ACT_SA_SHEET_PRESET_BASE + 3).contains(&id) => {
                let which = id - ACT_SA_SHEET_PRESET_BASE;
                if which == 2 {
                    sa.sheet_rows = default_sheet_rows();
                } else if let Some(cell) = sa.sheet_rows.get_mut(sa.sheet_row).and_then(|r| r.get_mut(sa.sheet_col)) {
                    *cell = if which == 0 { "=SUM(D2:D5)".into() } else { "=AVG(C2:C5)".into() };
                }
            }
            id if (ACT_SA_SIG_COLOR_BASE..ACT_SA_SIG_COLOR_BASE + 4).contains(&id) => {
                sa.sig_color = (id - ACT_SA_SIG_COLOR_BASE) as usize;
            }
            id if (ACT_SA_SIG_WIDTH_BASE..ACT_SA_SIG_WIDTH_BASE + 3).contains(&id) => {
                sa.sig_width = match id - ACT_SA_SIG_WIDTH_BASE {
                    0 => 1.8,
                    2 => 4.4,
                    _ => 2.8,
                };
            }
            ACT_SA_SIG_UNDO => {
                sa.sig_strokes.pop();
            }
            ACT_SA_SIG_CLEAR => sa.sig_strokes.clear(),
            ACT_SA_SIG_SAMPLE => sa.sig_strokes = sample_signature_strokes(),
            id if (ACT_SA_RICH_BLK_BASE..ACT_SA_RICH_BLK_BASE + 20).contains(&id) => {
                let idx = (id - ACT_SA_RICH_BLK_BASE) as usize;
                if idx < sa.rich_blocks.len() {
                    sa.rich_active = idx;
                    sa.active_slot = Some(SLOT_RICH_TEXT);
                    self.focused_field = Some(FocusedField::SpatialAuthoring(SLOT_RICH_TEXT));
                }
            }
            id if (ACT_SA_RICH_CHK_BASE..ACT_SA_RICH_CHK_BASE + 20).contains(&id) => {
                let idx = (id - ACT_SA_RICH_CHK_BASE) as usize;
                if let Some(blk) = sa.rich_blocks.get_mut(idx) {
                    blk.checked = !blk.checked;
                }
            }
            id if (ACT_SA_RICH_FMT_BASE..ACT_SA_RICH_FMT_BASE + 7).contains(&id) => {
                let kind = match id - ACT_SA_RICH_FMT_BASE {
                    0 => RichBlockKind::Heading1,
                    1 => RichBlockKind::Heading2,
                    3 => RichBlockKind::Quote,
                    4 => RichBlockKind::Bullet,
                    5 => RichBlockKind::Checklist,
                    6 => RichBlockKind::Code,
                    _ => RichBlockKind::Paragraph,
                };
                if let Some(blk) = sa.rich_blocks.get_mut(sa.rich_active) {
                    blk.kind = kind;
                }
                sa.rich_slash_open = false;
            }
            ACT_SA_RICH_BOLD => {
                if let Some(blk) = sa.rich_blocks.get_mut(sa.rich_active) {
                    blk.bold = !blk.bold;
                }
            }
            ACT_SA_RICH_ADD => {
                if sa.rich_blocks.len() < 12 {
                    sa.rich_blocks.push(RichBlock::new(RichBlockKind::Paragraph, ""));
                    sa.rich_active = sa.rich_blocks.len() - 1;
                    sa.active_slot = Some(SLOT_RICH_TEXT);
                    self.focused_field = Some(FocusedField::SpatialAuthoring(SLOT_RICH_TEXT));
                }
            }
            ACT_SA_RICH_SLASH => sa.rich_slash_open = !sa.rich_slash_open,
            ACT_SA_PW_FOCUS => {
                sa.active_slot = Some(SLOT_PASSWORD);
                self.focused_field = Some(FocusedField::SpatialAuthoring(SLOT_PASSWORD));
            }
            ACT_SA_PW_REVEAL => sa.pw_revealed = !sa.pw_revealed,
            ACT_SA_PW_GEN => {
                sa.pw_seed = sa.pw_seed.wrapping_add(13);
                sa.pw_value = generate_strong_password(sa.pw_seed);
                sa.pw_revealed = true;
            }
            ACT_SA_PHONE_FOCUS => {
                sa.phone_dropdown = false;
                sa.active_slot = Some(SLOT_PHONE);
                self.focused_field = Some(FocusedField::SpatialAuthoring(SLOT_PHONE));
            }
            ACT_SA_PHONE_DROPDOWN => sa.phone_dropdown = !sa.phone_dropdown,
            id if (ACT_SA_PHONE_COUNTRY_BASE..ACT_SA_PHONE_COUNTRY_BASE + 10).contains(&id) => {
                sa.phone_country = ((id - ACT_SA_PHONE_COUNTRY_BASE) as usize) % PHONE_COUNTRIES.len();
                sa.phone_dropdown = false;
            }
            ACT_SA_PHONE_CLEAR => sa.phone_digits.clear(),
            ACT_SA_CURR_FOCUS => {
                sa.active_slot = Some(SLOT_CURRENCY);
                self.focused_field = Some(FocusedField::SpatialAuthoring(SLOT_CURRENCY));
            }
            id if (ACT_SA_CURR_CODE_BASE..ACT_SA_CURR_CODE_BASE + 6).contains(&id) => {
                sa.curr_idx = ((id - ACT_SA_CURR_CODE_BASE) as usize) % CURRENCIES.len();
            }
            id if (ACT_SA_CURR_QUICK_BASE..ACT_SA_CURR_QUICK_BASE + 4).contains(&id) => {
                let cur: f64 = sa.curr_amount.parse().unwrap_or(0.0);
                let next = match id - ACT_SA_CURR_QUICK_BASE {
                    0 => cur + 100.0,
                    1 => cur + 1000.0,
                    2 => (cur * 2.0).min(999_999_999.0),
                    _ => 0.0,
                };
                sa.curr_amount = if next <= 0.0 { String::new() } else { format!("{:.0}", next) };
            }
            ACT_SA_MENTION_FOCUS => {
                sa.active_slot = Some(SLOT_MENTION);
                self.focused_field = Some(FocusedField::SpatialAuthoring(SLOT_MENTION));
            }
            ACT_SA_MENTION_AT => {
                if !sa.mention_value.is_empty() && !sa.mention_value.ends_with(' ') {
                    sa.mention_value.push(' ');
                }
                sa.mention_value.push('@');
                sa.active_slot = Some(SLOT_MENTION);
                self.focused_field = Some(FocusedField::SpatialAuthoring(SLOT_MENTION));
            }
            ACT_SA_MENTION_HASH => {
                if !sa.mention_value.is_empty() && !sa.mention_value.ends_with(' ') {
                    sa.mention_value.push(' ');
                }
                sa.mention_value.push('#');
                sa.active_slot = Some(SLOT_MENTION);
                self.focused_field = Some(FocusedField::SpatialAuthoring(SLOT_MENTION));
            }
            ACT_SA_MENTION_CLEAR => sa.mention_value.clear(),
            id if (ACT_SA_MENTION_PICK_BASE..ACT_SA_MENTION_PICK_BASE + 10).contains(&id) => {
                let idx = (id - ACT_SA_MENTION_PICK_BASE) as usize;
                let handles = ["@nadia", "@rafi", "@siti", "@alex", "#design-systems", "#gpu-core", "#releases"];
                if let Some(tok) = handles.get(idx) {
                    if let Some(pos) = sa.mention_value.rfind(['@', '#']) {
                        sa.mention_value.truncate(pos);
                    }
                    sa.mention_value.push_str(tok);
                    sa.mention_value.push(' ');
                }
            }
            ACT_SA_EMOJI_SEARCH => {
                sa.active_slot = Some(SLOT_EMOJI_SEARCH);
                self.focused_field = Some(FocusedField::SpatialAuthoring(SLOT_EMOJI_SEARCH));
            }
            id if (ACT_SA_EMOJI_CAT_BASE..ACT_SA_EMOJI_CAT_BASE + 6).contains(&id) => {
                sa.emoji_cat = match id - ACT_SA_EMOJI_CAT_BASE {
                    1 => EmojiCategory::Reactions,
                    2 => EmojiCategory::Status,
                    3 => EmojiCategory::Symbols,
                    4 => EmojiCategory::Arrows,
                    5 => EmojiCategory::Shapes,
                    _ => EmojiCategory::All,
                };
            }
            id if (ACT_SA_EMOJI_TONE_BASE..ACT_SA_EMOJI_TONE_BASE + 5).contains(&id) => {
                sa.emoji_tone = match id - ACT_SA_EMOJI_TONE_BASE {
                    1 => EmojiTone::Warm,
                    2 => EmojiTone::Ocean,
                    3 => EmojiTone::Emerald,
                    4 => EmojiTone::Rose,
                    _ => EmojiTone::Vibrant,
                };
            }
            id if (ACT_SA_EMOJI_PICK_BASE..ACT_SA_EMOJI_PICK_BASE + 40).contains(&id) => {
                let idx = (id - ACT_SA_EMOJI_PICK_BASE) as usize;
                if idx < EMOJI_CATALOG.len() {
                    sa.emoji_selected = Some(idx);
                    sa.emoji_recent.retain(|&r| r != idx);
                    sa.emoji_recent.insert(0, idx);
                    sa.emoji_recent.truncate(6);
                }
            }
            _ => return false,
        }
        true
    }

    /// Handles continuous drag interactions for `FlowEditor` and `SignaturePad`.
    pub(crate) fn handle_spatial_authoring_drag(
        &mut self,
        action_id: ActionId,
        rx: f32,
        ry: f32,
    ) -> bool {
        let sa = &mut self.preview.spatial_authoring;
        match action_id {
            ACT_SA_FLOW_DRAG => {
                let z = sa.flow_zoom.clamp(0.6, 1.5);
                let cx = (rx * 680.0) / z;
                let cy = (ry * 340.0) / z;
                let idx = sa.flow_selected.unwrap_or(0);
                if let Some(node) = sa.flow_nodes.get_mut(idx) {
                    node.x = (cx - 83.0).clamp(8.0, 500.0);
                    node.y = (cy - 38.0).clamp(8.0, 250.0);
                }
                true
            }
            ACT_SA_SIG_DRAG => {
                let pt = (rx.clamp(0.01, 0.99), ry.clamp(0.02, 0.98));
                if !sa.sig_drawing {
                    sa.sig_drawing = true;
                    sa.sig_strokes.push(SignatureStroke {
                        points: vec![pt],
                        color_idx: sa.sig_color,
                        width: sa.sig_width,
                    });
                } else if let Some(last) = sa.sig_strokes.last_mut() {
                    let push = last.points.last().is_none_or(|&(px, py)| {
                        (px - pt.0).hypot(py - pt.1) > 0.008
                    });
                    if push && last.points.len() < 240 {
                        last.points.push(pt);
                    }
                }
                true
            }
            _ => false,
        }
    }

    /// Ends freehand stroke capture for `SignaturePad`.
    pub(crate) fn handle_spatial_authoring_drag_end(&mut self, action_id: ActionId) -> bool {
        if action_id == ACT_SA_SIG_DRAG {
            self.preview.spatial_authoring.sig_drawing = false;
            return true;
        }
        false
    }

    /// Handles text input for the focused spatial/authoring widget slot.
    pub(crate) fn handle_spatial_authoring_text(&mut self, slot: u8, text_str: &str) {
        let sa = &mut self.preview.spatial_authoring;
        match slot {
            SLOT_SPREADSHEET => {
                if let Some(cell) = sa.sheet_rows.get_mut(sa.sheet_row).and_then(|r| r.get_mut(sa.sheet_col)) {
                    cell.push_str(text_str);
                }
            }
            SLOT_RICH_TEXT => {
                if text_str == "/" {
                    sa.rich_slash_open = true;
                }
                if let Some(blk) = sa.rich_blocks.get_mut(sa.rich_active) {
                    blk.text.push_str(text_str);
                }
            }
            SLOT_PASSWORD => sa.pw_value.push_str(text_str),
            SLOT_PHONE => {
                for ch in text_str.chars().filter(char::is_ascii_digit) {
                    if sa.phone_digits.len() < 13 {
                        sa.phone_digits.push(ch);
                    }
                }
            }
            SLOT_CURRENCY => {
                for ch in text_str.chars() {
                    if (ch.is_ascii_digit() || (ch == '.' && !sa.curr_amount.contains('.')))
                        && sa.curr_amount.len() < 14
                    {
                        sa.curr_amount.push(ch);
                    }
                }
            }
            SLOT_MENTION => sa.mention_value.push_str(text_str),
            SLOT_EMOJI_SEARCH => sa.emoji_query.push_str(text_str),
            _ => {}
        }
    }

    /// Handles Backspace for the focused spatial/authoring widget slot.
    pub(crate) fn handle_spatial_authoring_backspace(&mut self, slot: u8) {
        let sa = &mut self.preview.spatial_authoring;
        match slot {
            SLOT_SPREADSHEET => {
                if let Some(cell) = sa.sheet_rows.get_mut(sa.sheet_row).and_then(|r| r.get_mut(sa.sheet_col)) {
                    cell.pop();
                }
            }
            SLOT_RICH_TEXT => {
                if let Some(blk) = sa.rich_blocks.get_mut(sa.rich_active) {
                    blk.text.pop();
                }
            }
            SLOT_PASSWORD => { sa.pw_value.pop(); }
            SLOT_PHONE => { sa.phone_digits.pop(); }
            SLOT_CURRENCY => { sa.curr_amount.pop(); }
            SLOT_MENTION => { sa.mention_value.pop(); }
            SLOT_EMOJI_SEARCH => { sa.emoji_query.pop(); }
            _ => {}
        }
    }

    /// Handles Enter key for Spreadsheet (moves to next row) & RichTextEditor (creates next block).
    pub(crate) fn handle_spatial_authoring_enter(&mut self, slot: u8) {
        let sa = &mut self.preview.spatial_authoring;
        if slot == SLOT_SPREADSHEET && sa.sheet_row + 1 < sa.sheet_rows.len() {
            sa.sheet_row += 1;
        } else if slot == SLOT_RICH_TEXT && sa.rich_blocks.len() < 12 {
            let insert_at = (sa.rich_active + 1).min(sa.rich_blocks.len());
            sa.rich_blocks.insert(insert_at, RichBlock::new(RichBlockKind::Paragraph, ""));
            sa.rich_active = insert_at;
        }
    }
}
