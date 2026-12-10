//! Interactive state and action IDs for `/docs/components/context-menu`.

use eayui_components::{ContextMenuAlign, ContextMenuSide};
use eayui_core::ActionId;

/// Number of live ContextMenu instances across hero preview and examples.
pub const CTX_SLOT_COUNT: usize = 11;

/// Hero demo context menu slot (with submenu, checkboxes, and radio group).
pub const CTX_SLOT_DEMO: usize = 0;
/// Basic example slot.
pub const CTX_SLOT_BASIC: usize = 1;
/// Submenu example slot.
pub const CTX_SLOT_SUBMENU: usize = 2;
/// Shortcuts example slot.
pub const CTX_SLOT_SHORTCUTS: usize = 3;
/// Groups example slot.
pub const CTX_SLOT_GROUPS: usize = 4;
/// Icons example slot.
pub const CTX_SLOT_ICONS: usize = 5;
/// Checkboxes example slot.
pub const CTX_SLOT_CHECKBOXES: usize = 6;
/// Radio example slot.
pub const CTX_SLOT_RADIO: usize = 7;
/// Destructive example slot.
pub const CTX_SLOT_DESTRUCTIVE: usize = 8;
/// Sides example slot.
pub const CTX_SLOT_SIDES: usize = 9;
/// RTL example slot.
pub const CTX_SLOT_RTL: usize = 10;

/// Base action ID to toggle a context menu slot open/closed (`4600..4611`).
pub const ACT_CTX_TOGGLE_BASE: ActionId = 4600;
/// Base action ID to dismiss a context menu slot (`4620..4631`).
pub const ACT_CTX_DISMISS_BASE: ActionId = 4620;
/// Base action ID to toggle the nested submenu of a slot (`4640..4651`).
pub const ACT_CTX_SUB_TOGGLE_BASE: ActionId = 4640;
/// Base action ID for leaf menu item selections (`4660..4695`).
pub const ACT_CTX_ITEM_BASE: ActionId = 4660;

/// Hero demo checkbox toggles.
pub const ACT_CTX_DEMO_CHECK_BOOKMARKS: ActionId = 4700;
/// Hero demo second checkbox toggle.
pub const ACT_CTX_DEMO_CHECK_URLS: ActionId = 4701;
/// Hero demo radio options (`4705..4707`).
pub const ACT_CTX_DEMO_RADIO_BASE: ActionId = 4705;

/// Checkboxes example toggles (`4710..4713`).
pub const ACT_CTX_CHECK_BASE: ActionId = 4710;
/// Radio example options (`4720..4723`).
pub const ACT_CTX_RADIO_BASE: ActionId = 4720;

/// Sides example: main menu side selector (`4730..4735`).
pub const ACT_CTX_SIDE_BASE: ActionId = 4730;
/// Sides example: cross-axis alignment selector (`4740..4743`).
pub const ACT_CTX_ALIGN_BASE: ActionId = 4740;
/// Sides example: submenu side selector (`4750..4754`).
pub const ACT_CTX_SUB_SIDE_BASE: ActionId = 4750;

/// Interactive state for all `/docs/components/context-menu` demos.
#[derive(Debug, Clone)]
pub struct ContextMenuDemoState {
    /// Open state for each of the 11 live ContextMenu instances.
    pub open: [bool; CTX_SLOT_COUNT],
    /// Nested submenu open state for each slot.
    pub sub_open: [bool; CTX_SLOT_COUNT],
    /// Hero demo checkbox: Show Bookmarks.
    pub demo_bookmarks: bool,
    /// Hero demo checkbox: Show Full URLs.
    pub demo_full_urls: bool,
    /// Hero demo radio person (`0 = Pedro Duarte`, `1 = Colm Tuite`).
    pub demo_person: usize,
    /// Checkboxes example states (`Bookmarks Bar`, `Full URLs`, `Developer Tools`).
    pub checks: [bool; 3],
    /// Radio example selection (`0 = Pedro Duarte`, `1 = Colm Tuite`, `2 = Elena Vance`).
    pub radio_idx: usize,
    /// Sides example: menu side.
    pub side: ContextMenuSide,
    /// Sides example: menu cross-axis alignment.
    pub align: ContextMenuAlign,
    /// Sides example: nested submenu side.
    pub sub_side: ContextMenuSide,
    /// Last triggered action readout displayed in interactive demos.
    pub last_action: String,
    /// Whether the Destructive example's target item was deleted.
    pub destructive_deleted: bool,
}

impl Default for ContextMenuDemoState {
    fn default() -> Self {
        let mut sub_open = [false; CTX_SLOT_COUNT];
        sub_open[CTX_SLOT_SUBMENU] = true;
        sub_open[CTX_SLOT_SIDES] = true;
        Self {
            open: [false; CTX_SLOT_COUNT],
            sub_open,
            demo_bookmarks: true,
            demo_full_urls: false,
            demo_person: 0,
            checks: [true, false, true],
            radio_idx: 0,
            side: ContextMenuSide::Right,
            align: ContextMenuAlign::Start,
            sub_side: ContextMenuSide::Right,
            last_action: "Right-click or click any trigger surface to open".to_owned(),
            destructive_deleted: false,
        }
    }
}
