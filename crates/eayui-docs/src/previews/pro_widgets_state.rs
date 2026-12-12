//! Action IDs (`7400..7499`), interactive demo state, and handlers for the 5 Pro components.

use crate::{DocsApp, FocusedField};
use eayui_components::{KanbanPriority, MarkdownEditorMode};
use eayui_core::ActionId;

/// SegmentedControl active option (`7400..7404`).
pub const ACT_PRO_SEG_BASE: ActionId = 7400;
/// SegmentedControl toggle full-width mode.
pub const ACT_PRO_SEG_FULL_W: ActionId = 7405;
/// SegmentedControl size cycle (`Sm | Md | Lg`, `7406..7409`).
pub const ACT_PRO_SEG_SIZE_BASE: ActionId = 7406;

/// DockPanel pane toggles (`7410 = Left`, `7411 = Right`, `7412 = Bottom`).
pub const ACT_PRO_DOCK_LEFT: ActionId = 7410;
/// Toggle right inspector dock pane.
pub const ACT_PRO_DOCK_RIGHT: ActionId = 7411;
/// Toggle bottom console dock pane.
pub const ACT_PRO_DOCK_BOTTOM: ActionId = 7412;
/// Select active file in DockPanel explorer (`7413..7416`).
pub const ACT_PRO_DOCK_FILE_BASE: ActionId = 7413;

/// MarkdownEditor focus source pane.
pub const ACT_PRO_MD_FOCUS: ActionId = 7420;
/// MarkdownEditor mode buttons (`Write | Split | Preview`, `7421..7424`).
pub const ACT_PRO_MD_MODE_BASE: ActionId = 7421;
/// MarkdownEditor toolbar snippet inserts (`H2 | Bold | Code | List | Quote`, `7424..7429`).
pub const ACT_PRO_MD_INSERT_BASE: ActionId = 7424;
/// MarkdownEditor reset sample content.
pub const ACT_PRO_MD_RESET: ActionId = 7429;

/// DateRangePicker month prev/next & clear (`7430..7433`).
pub const ACT_PRO_DR_PREV: ActionId = 7430;
/// DateRangePicker next month.
pub const ACT_PRO_DR_NEXT: ActionId = 7431;
/// DateRangePicker clear range.
pub const ACT_PRO_DR_CLEAR: ActionId = 7432;
/// DateRangePicker quick presets (`7433..7436`).
pub const ACT_PRO_DR_PRESET_BASE: ActionId = 7433;
/// DateRangePicker calendar day cells (`7440..7471`).
pub const ACT_PRO_DR_DAY_BASE: ActionId = 7440;

/// KanbanBoard move card left (`7472..7482`).
pub const ACT_PRO_KB_LEFT_BASE: ActionId = 7472;
/// KanbanBoard move card right (`7482..7492`).
pub const ACT_PRO_KB_RIGHT_BASE: ActionId = 7482;
/// KanbanBoard add card to backlog.
pub const ACT_PRO_KB_ADD: ActionId = 7492;
/// KanbanBoard toggle compact density.
pub const ACT_PRO_KB_COMPACT: ActionId = 7493;

const DEFAULT_MD_DOC: &str = "# eayui Pro Markdown\n\nWrite pure Rust GPU prose with **live Typeset rendering**.\n\n- Instant SDF typography\n- Split Write & Preview panes\n- Zero DOM or WebView overhead\n\n> Built with `eayui-components` + `Typeset`.";

/// Interactive card entry inside the `KanbanBoard` component preview.
#[derive(Debug, Clone)]
pub struct ProKanbanItem {
    /// Card headline.
    pub title: &'static str,
    /// Tag badge text.
    pub tag: &'static str,
    /// Assignee label.
    pub assignee: &'static str,
    /// Priority badge level.
    pub priority: KanbanPriority,
    /// Column index (`0 = Backlog`, `1 = In Progress`, `2 = Done`).
    pub col: usize,
    /// Completion ratio `[0.0, 1.0]`.
    pub progress: f32,
}

/// Persistent interactive preview state for the 5 Pro components.
#[derive(Debug, Clone)]
pub struct ProWidgetsDemoState {
    /// Active segment index in `SegmentedControl`.
    pub seg_active: usize,
    /// Whether `SegmentedControl` stretches full width.
    pub seg_full_width: bool,
    /// `SegmentedControl` size index (`0=Sm, 1=Md, 2=Lg`).
    pub seg_size: usize,

    /// DockPanel left explorer open state.
    pub dock_left_open: bool,
    /// DockPanel right inspector open state.
    pub dock_right_open: bool,
    /// DockPanel bottom console open state.
    pub dock_bottom_open: bool,
    /// Active file index inside DockPanel explorer.
    pub dock_active_file: usize,

    /// Live Markdown source text in `MarkdownEditor`.
    pub md_source: String,
    /// Active `MarkdownEditor` view mode.
    pub md_mode: MarkdownEditorMode,

    /// Active calendar year for `DateRangePicker`.
    pub dr_year: i32,
    /// Active calendar month (`1..=12`) for `DateRangePicker`.
    pub dr_month: u32,
    /// Start day of selected range.
    pub dr_start: Option<u32>,
    /// End day of selected range.
    pub dr_end: Option<u32>,

    /// Cards for `KanbanBoard` live preview.
    pub kb_cards: Vec<ProKanbanItem>,
    /// Compact density flag for `KanbanBoard`.
    pub kb_compact: bool,
    /// Counter for newly added sample cards.
    pub kb_seed: usize,
}

impl Default for ProWidgetsDemoState {
    fn default() -> Self {
        Self {
            seg_active: 0,
            seg_full_width: false,
            seg_size: 1,

            dock_left_open: true,
            dock_right_open: true,
            dock_bottom_open: true,
            dock_active_file: 0,

            md_source: DEFAULT_MD_DOC.to_string(),
            md_mode: MarkdownEditorMode::Split,

            dr_year: 2026,
            dr_month: 12,
            dr_start: Some(7),
            dr_end: Some(15),

            kb_cards: vec![
                ProKanbanItem {
                    title: "WASM clipboard & storage bridge",
                    tag: "WASM",
                    assignee: "Ada L.",
                    priority: KanbanPriority::High,
                    col: 0,
                    progress: 0.25,
                },
                ProKanbanItem {
                    title: "WCAG 2.1 contrast audit panel",
                    tag: "Themes",
                    assignee: "Grace H.",
                    priority: KanbanPriority::Medium,
                    col: 1,
                    progress: 0.70,
                },
                ProKanbanItem {
                    title: "10K VirtualList GPU benchmark",
                    tag: "Perf",
                    assignee: "Alan T.",
                    priority: KanbanPriority::Urgent,
                    col: 1,
                    progress: 0.85,
                },
                ProKanbanItem {
                    title: "Instanced SDF rounded rects",
                    tag: "Core",
                    assignee: "Margaret H.",
                    priority: KanbanPriority::Low,
                    col: 2,
                    progress: 1.0,
                },
            ],
            kb_compact: false,
            kb_seed: 0,
        }
    }
}

const EXTRA_PRO_CARDS: [(&str, &str, &str, KanbanPriority); 3] = [
    (
        "DockPanel keyboard shortcuts",
        "IDE",
        "Linus T.",
        KanbanPriority::Medium,
    ),
    (
        "Markdown code fence highlight",
        "Typeset",
        "Ken T.",
        KanbanPriority::High,
    ),
    (
        "DateRange dual-month view",
        "Forms",
        "Barbara L.",
        KanbanPriority::Low,
    ),
];

impl DocsApp {
    /// Handles all actions (`7400..7499`) originating from the 5 Pro component previews.
    pub(crate) fn handle_pro_widgets_actions(&mut self, action_id: ActionId) -> bool {
        if action_id == ACT_PRO_MD_FOCUS {
            let next = self.focused_field != Some(FocusedField::MarkdownEditor);
            self.focused_field = next.then_some(FocusedField::MarkdownEditor);
            self.preview.md_editor_focused = next;
            return true;
        }
        let p = &mut self.preview.pro;
        match action_id {
            id if (ACT_PRO_SEG_BASE..ACT_PRO_SEG_BASE + 4).contains(&id) => {
                p.seg_active = (id - ACT_PRO_SEG_BASE) as usize;
            }
            ACT_PRO_SEG_FULL_W => p.seg_full_width = !p.seg_full_width,
            id if (ACT_PRO_SEG_SIZE_BASE..ACT_PRO_SEG_SIZE_BASE + 3).contains(&id) => {
                p.seg_size = (id - ACT_PRO_SEG_SIZE_BASE) as usize;
            }
            ACT_PRO_DOCK_LEFT => p.dock_left_open = !p.dock_left_open,
            ACT_PRO_DOCK_RIGHT => p.dock_right_open = !p.dock_right_open,
            ACT_PRO_DOCK_BOTTOM => p.dock_bottom_open = !p.dock_bottom_open,
            id if (ACT_PRO_DOCK_FILE_BASE..ACT_PRO_DOCK_FILE_BASE + 3).contains(&id) => {
                p.dock_active_file = (id - ACT_PRO_DOCK_FILE_BASE) as usize;
            }
            id if (ACT_PRO_MD_MODE_BASE..ACT_PRO_MD_MODE_BASE + 3).contains(&id) => {
                p.md_mode = match id - ACT_PRO_MD_MODE_BASE {
                    0 => MarkdownEditorMode::Write,
                    2 => MarkdownEditorMode::Preview,
                    _ => MarkdownEditorMode::Split,
                };
            }
            id if (ACT_PRO_MD_INSERT_BASE..ACT_PRO_MD_INSERT_BASE + 5).contains(&id) => {
                let snippet = match id - ACT_PRO_MD_INSERT_BASE {
                    0 => "\n## Section Heading",
                    1 => " **bold highlight**",
                    2 => " `eayui::div()`",
                    3 => "\n- New bullet point",
                    _ => "\n> Pure Rust GPU UI block quote",
                };
                p.md_source.push_str(snippet);
            }
            ACT_PRO_MD_RESET => {
                p.md_source = DEFAULT_MD_DOC.to_string();
            }
            ACT_PRO_DR_PREV => {
                if p.dr_month <= 1 {
                    p.dr_month = 12;
                    p.dr_year -= 1;
                } else {
                    p.dr_month -= 1;
                }
            }
            ACT_PRO_DR_NEXT => {
                if p.dr_month >= 12 {
                    p.dr_month = 1;
                    p.dr_year += 1;
                } else {
                    p.dr_month += 1;
                }
            }
            ACT_PRO_DR_CLEAR => {
                p.dr_start = None;
                p.dr_end = None;
            }
            id if (ACT_PRO_DR_PRESET_BASE..ACT_PRO_DR_PRESET_BASE + 3).contains(&id) => {
                let (s, e) = match id - ACT_PRO_DR_PRESET_BASE {
                    0 => (8, 14),
                    1 => (1, 14),
                    _ => (1, 28),
                };
                p.dr_start = Some(s);
                p.dr_end = Some(e);
            }
            id if (ACT_PRO_DR_DAY_BASE..ACT_PRO_DR_DAY_BASE + 31).contains(&id) => {
                let day = (id - ACT_PRO_DR_DAY_BASE + 1) as u32;
                match (p.dr_start, p.dr_end) {
                    (None, _) | (Some(_), Some(_)) => {
                        p.dr_start = Some(day);
                        p.dr_end = None;
                    }
                    (Some(s), None) => {
                        if day < s {
                            p.dr_start = Some(day);
                            p.dr_end = Some(s);
                        } else {
                            p.dr_end = Some(day);
                        }
                    }
                }
            }
            id if (ACT_PRO_KB_LEFT_BASE..ACT_PRO_KB_LEFT_BASE + 10).contains(&id) => {
                let idx = (id - ACT_PRO_KB_LEFT_BASE) as usize;
                if let Some(card) = p.kb_cards.get_mut(idx)
                    && card.col > 0
                {
                    card.col -= 1;
                    card.progress = if card.col == 0 { 0.25 } else { 0.65 };
                }
            }
            id if (ACT_PRO_KB_RIGHT_BASE..ACT_PRO_KB_RIGHT_BASE + 10).contains(&id) => {
                let idx = (id - ACT_PRO_KB_RIGHT_BASE) as usize;
                if let Some(card) = p.kb_cards.get_mut(idx)
                    && card.col < 2
                {
                    card.col += 1;
                    card.progress = if card.col == 2 { 1.0 } else { 0.65 };
                }
            }
            ACT_PRO_KB_ADD => {
                if p.kb_cards.len() < 9 {
                    let (title, tag, assignee, priority) =
                        EXTRA_PRO_CARDS[p.kb_seed % EXTRA_PRO_CARDS.len()];
                    p.kb_seed += 1;
                    p.kb_cards.push(ProKanbanItem {
                        title,
                        tag,
                        assignee,
                        priority,
                        col: 0,
                        progress: 0.15,
                    });
                }
            }
            ACT_PRO_KB_COMPACT => p.kb_compact = !p.kb_compact,
            _ => return false,
        }
        true
    }
}
