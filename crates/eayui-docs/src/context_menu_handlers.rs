//! Action dispatch handlers for `/docs/components/context-menu` demos.

use crate::DocsApp;
use crate::previews::{
    ACT_CTX_ALIGN_BASE, ACT_CTX_CHECK_BASE, ACT_CTX_DEMO_CHECK_BOOKMARKS, ACT_CTX_DEMO_CHECK_URLS,
    ACT_CTX_DEMO_RADIO_BASE, ACT_CTX_DISMISS_BASE, ACT_CTX_ITEM_BASE, ACT_CTX_RADIO_BASE,
    ACT_CTX_SIDE_BASE, ACT_CTX_SUB_SIDE_BASE, ACT_CTX_SUB_TOGGLE_BASE, ACT_CTX_TOGGLE_BASE,
    CTX_SLOT_COUNT, CTX_SLOT_DESTRUCTIVE,
};
use eayui_components::{ContextMenuAlign, ContextMenuSide};
use eayui_core::ActionId;

const ITEM_LABELS: [&str; 24] = [
    "Back",
    "Forward",
    "Reload",
    "Save Page...",
    "Create Shortcut...",
    "Name Window...",
    "Developer Tools",
    "Copy",
    "Cut",
    "Paste",
    "Undo",
    "Redo",
    "Select All",
    "Profile",
    "Billing",
    "Settings",
    "Team",
    "Subscription",
    "Edit",
    "Duplicate",
    "Archive",
    "Delete",
    "Print",
    "تم اختيار عنصر (RTL)",
];

impl DocsApp {
    /// Closes every open ContextMenu demo instance (called on `Escape` or route switch).
    pub(crate) fn close_all_context_menus(&mut self) {
        self.preview.ctx_demo.open = [false; CTX_SLOT_COUNT];
    }

    /// Handles all `/docs/components/context-menu` actions (`4600..4799`).
    pub(crate) fn handle_context_menu_actions(&mut self, action_id: ActionId) -> bool {
        let count = CTX_SLOT_COUNT as ActionId;
        match action_id {
            id if (ACT_CTX_TOGGLE_BASE..ACT_CTX_TOGGLE_BASE + count).contains(&id) => {
                let slot = (id - ACT_CTX_TOGGLE_BASE) as usize;
                let next = !self.preview.ctx_demo.open[slot];
                self.preview.ctx_demo.open = [false; CTX_SLOT_COUNT];
                self.preview.ctx_demo.open[slot] = next;
                true
            }
            id if (ACT_CTX_DISMISS_BASE..ACT_CTX_DISMISS_BASE + count).contains(&id) => {
                let slot = (id - ACT_CTX_DISMISS_BASE) as usize;
                self.preview.ctx_demo.open[slot] = false;
                true
            }
            id if (ACT_CTX_SUB_TOGGLE_BASE..ACT_CTX_SUB_TOGGLE_BASE + count).contains(&id) => {
                let slot = (id - ACT_CTX_SUB_TOGGLE_BASE) as usize;
                self.preview.ctx_demo.sub_open[slot] = !self.preview.ctx_demo.sub_open[slot];
                true
            }
            id if (ACT_CTX_ITEM_BASE..ACT_CTX_ITEM_BASE + ITEM_LABELS.len() as ActionId)
                .contains(&id) =>
            {
                let idx = (id - ACT_CTX_ITEM_BASE) as usize;
                let label = ITEM_LABELS.get(idx).copied().unwrap_or("Action");
                self.preview.ctx_demo.last_action = format!("Triggered: {label}");
                if idx == 21 {
                    self.preview.ctx_demo.destructive_deleted = true;
                } else if idx == 18 || idx == 19 {
                    self.preview.ctx_demo.destructive_deleted = false;
                }
                self.preview.ctx_demo.open = [false; CTX_SLOT_COUNT];
                self.preview.ctx_demo.open[CTX_SLOT_DESTRUCTIVE] = false;
                true
            }
            ACT_CTX_DEMO_CHECK_BOOKMARKS => {
                self.preview.ctx_demo.demo_bookmarks = !self.preview.ctx_demo.demo_bookmarks;
                self.preview.ctx_demo.last_action = format!(
                    "Show Bookmarks: {}",
                    if self.preview.ctx_demo.demo_bookmarks {
                        "ON"
                    } else {
                        "OFF"
                    }
                );
                true
            }
            ACT_CTX_DEMO_CHECK_URLS => {
                self.preview.ctx_demo.demo_full_urls = !self.preview.ctx_demo.demo_full_urls;
                self.preview.ctx_demo.last_action = format!(
                    "Show Full URLs: {}",
                    if self.preview.ctx_demo.demo_full_urls {
                        "ON"
                    } else {
                        "OFF"
                    }
                );
                true
            }
            id if (ACT_CTX_DEMO_RADIO_BASE..ACT_CTX_DEMO_RADIO_BASE + 2).contains(&id) => {
                let idx = (id - ACT_CTX_DEMO_RADIO_BASE) as usize;
                self.preview.ctx_demo.demo_person = idx;
                let name = if idx == 0 {
                    "Pedro Duarte"
                } else {
                    "Colm Tuite"
                };
                self.preview.ctx_demo.last_action = format!("Selected person: {name}");
                true
            }
            id if (ACT_CTX_CHECK_BASE..ACT_CTX_CHECK_BASE + 3).contains(&id) => {
                let idx = (id - ACT_CTX_CHECK_BASE) as usize;
                self.preview.ctx_demo.checks[idx] = !self.preview.ctx_demo.checks[idx];
                true
            }
            id if (ACT_CTX_RADIO_BASE..ACT_CTX_RADIO_BASE + 3).contains(&id) => {
                let idx = (id - ACT_CTX_RADIO_BASE) as usize;
                self.preview.ctx_demo.radio_idx = idx;
                true
            }
            id if (ACT_CTX_SIDE_BASE..ACT_CTX_SIDE_BASE + 5).contains(&id) => {
                self.preview.ctx_demo.side = match id - ACT_CTX_SIDE_BASE {
                    0 => ContextMenuSide::Bottom,
                    1 => ContextMenuSide::Top,
                    2 => ContextMenuSide::Right,
                    3 => ContextMenuSide::Left,
                    _ => ContextMenuSide::InlineEnd,
                };
                true
            }
            id if (ACT_CTX_ALIGN_BASE..ACT_CTX_ALIGN_BASE + 3).contains(&id) => {
                self.preview.ctx_demo.align = match id - ACT_CTX_ALIGN_BASE {
                    1 => ContextMenuAlign::Center,
                    2 => ContextMenuAlign::End,
                    _ => ContextMenuAlign::Start,
                };
                true
            }
            id if (ACT_CTX_SUB_SIDE_BASE..ACT_CTX_SUB_SIDE_BASE + 4).contains(&id) => {
                self.preview.ctx_demo.sub_side = match id - ACT_CTX_SUB_SIDE_BASE {
                    1 => ContextMenuSide::Left,
                    2 => ContextMenuSide::Bottom,
                    3 => ContextMenuSide::Top,
                    _ => ContextMenuSide::Right,
                };
                true
            }
            _ => false,
        }
    }
}
