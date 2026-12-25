//! `Workspace` category blocks: `chat-01`, `settings-01`, `kanban-01`, and `dock-01`.

pub(crate) mod chat_kanban;
pub(crate) mod dock;
pub(crate) mod settings;

use crate::DocsApp;
use crate::blocks::catalog::{BlockCategory, BlockEntry, STD_FAQ_RESPONSIVE, STD_FAQ_THEME};
use eayui_core::{NodeId, UiArena};

/// Catalog entries for all `Workspace` showcase blocks.
pub(crate) const ENTRIES: &[BlockEntry] = &[
    BlockEntry {
        index: 3,
        slug: "chat-01",
        short_name: "AI Team Chat",
        title: "AI & Team Workspace Chat",
        category: BlockCategory::Chat,
        subgroup: "Teams and assistants",
        summary: "Multi-thread conversational workspace with quick-prompt chips, attachment badges, and live message composer.",
        overview: "Structured for AI copilots and team messaging apps. Features a thread switcher rail, timestamped message bubbles, clickable quick-prompt suggestions that append live replies, and an attachment-aware composer bar.",
        widgets: &["avatar", "badge", "attachment", "button"],
        faqs: &[
            (
                "How do I stream assistant tokens into the message list?",
                "Update your thread message String on each network/async tick and call request_redraw(); cosmic-text re-shapes only the active bubble at 120 FPS.",
            ),
            STD_FAQ_THEME,
            STD_FAQ_RESPONSIVE,
        ],
    },
    BlockEntry {
        index: 4,
        slug: "settings-01",
        short_name: "Workspace Settings",
        title: "Multi-Tab Workspace Settings",
        category: BlockCategory::Settings,
        subgroup: "Workspace",
        summary: "4-panel settings workbench switching live between Profile, GPU Renderer, Shortcuts, and Notifications.",
        overview: "A clean two-column preferences center combining vertical navigation tabs with switches, radio/segment selectors, accent swatches, and persistent save confirmation feedback. Reflows into a stacked mobile view on narrow screens.",
        widgets: &["tabs", "switch", "select", "separator"],
        faqs: &[
            (
                "How do I persist changed settings across sessions?",
                "On native desktop write TOML/JSON to your config dir; on WASM mirror values into localStorage via web_sys::window().local_storage().",
            ),
            STD_FAQ_THEME,
            STD_FAQ_RESPONSIVE,
        ],
    },
    BlockEntry {
        index: 5,
        slug: "kanban-01",
        short_name: "Sprint Kanban",
        title: "Interactive Sprint Kanban",
        category: BlockCategory::Kanban,
        subgroup: "Boards",
        summary: "3-column sprint board with FLIP-animated card movement across Backlog, In Progress, and Done plus task creation.",
        overview: "Powered by KanbanBoard with stable card identities so moving tasks left or right smoothly glides cards into their destination column via GPU FLIP layout animation. Includes priority tags, assignee avatars, progress bars, and quick task creation.",
        widgets: &["kanban-board", "progress", "badge", "avatar"],
        faqs: &[
            (
                "How do I enable smooth card glide animations between columns?",
                "Assign a stable .id(u64) to every KanbanCard; eayui tracks each card's previous rect and animates its position automatically when its column changes.",
            ),
            STD_FAQ_THEME,
            STD_FAQ_RESPONSIVE,
        ],
    },
    BlockEntry {
        index: 18,
        slug: "dock-01",
        short_name: "Dock Workspace",
        title: "Dock Workspace Layout",
        category: BlockCategory::Workspace,
        subgroup: "Docks",
        summary: "IDE-style collapsible DockPanel with tabbed Terminal/Problems/Output bottom pane and phone drawer fallback.",
        overview: "Composes left explorer, center canvas, right inspector, and tabbed bottom console using DockPanel. Below 768px, side panes automatically transition into slide-over drawers while the top bar condenses to crisp icons.",
        widgets: &["dock-panel", "tabs", "tree-view", "badge"],
        faqs: &[
            (
                "Can bottom dock panes host multiple tabs without manual state?",
                "Yes. DockPane::tabs(&[(label, body)]) tracks its active tab automatically, or pass .active_tab(idx, Msg::Tab) when you want full state control.",
            ),
            STD_FAQ_THEME,
            STD_FAQ_RESPONSIVE,
        ],
    },
];

impl DocsApp {
    /// Dispatches rendering for `Workspace` category blocks.
    pub(crate) fn render_workspace_block(
        &self,
        arena: &mut UiArena,
        index: usize,
        max_w: f32,
        order: usize,
    ) -> Option<NodeId> {
        match index {
            3 => Some(self.render_block_chat_01(arena, max_w, order)),
            4 => Some(self.render_block_settings_01(arena, max_w, order)),
            5 => Some(self.render_block_kanban_01(arena, max_w, order)),
            18 => Some(self.render_block_dock_01(arena, max_w, order)),
            _ => None,
        }
    }
}
