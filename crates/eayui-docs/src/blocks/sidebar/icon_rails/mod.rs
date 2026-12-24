//! `Sidebar -> Icon rails` subgroup (4 interactive blocks):
//! - [`compact_icon_rail`] — `sidebar-07` (`Compact Icon Rail`, index `1`)
//! - [`dual_column`]       — `sidebar-dual-column` (`Dual Column`, index `27`)
//! - [`peek_and_pin`]      — `sidebar-peek-pin` (`Peek and Pin Icon`, index `28`)
//! - [`tooltip_menu`]      — `sidebar-tooltip-menu` (`Tooltip Menu`, index `29`)
//!
//! Dedicated ActionId band: `30_100..30_199`.

pub(crate) mod compact_icon_rail;
pub(crate) mod dual_column;
pub(crate) mod peek_and_pin;
pub(crate) mod tooltip_menu;

use crate::DocsApp;
use crate::blocks::catalog::{BlockCategory, BlockEntry, STD_FAQ_RESPONSIVE, STD_FAQ_THEME};
use eayui_core::ActionId;

/// `sidebar-dual-column` (`index: 27`): primary domain (`0..5`), secondary item (`0..5`), toggle.
pub const ACT_IR_DC_DOMAIN_BASE: ActionId = 30_100; // +0..5
pub const ACT_IR_DC_ITEM_BASE: ActionId = 30_108; // +0..5
pub const ACT_IR_DC_TOGGLE_SEC: ActionId = 30_115;

/// `sidebar-peek-pin` (`index: 28`): state mode (`0=Collapsed, 1=Peek, 2=Pinned`), pin toggle, item (`0..6`).
pub const ACT_IR_PP_MODE_BASE: ActionId = 30_120; // +0..3
pub const ACT_IR_PP_TOGGLE_PIN: ActionId = 30_125;
pub const ACT_IR_PP_TOGGLE_PEEK: ActionId = 30_126;
pub const ACT_IR_PP_ITEM_BASE: ActionId = 30_128; // +0..6

/// `sidebar-tooltip-menu` (`index: 29`): icon select (`0..6`), flyout child (`0..3`), style (`0=Tooltip, 1=Flyout`), close.
pub const ACT_IR_TM_ICON_BASE: ActionId = 30_140; // +0..6
pub const ACT_IR_TM_CHILD_BASE: ActionId = 30_148; // +0..3
pub const ACT_IR_TM_STYLE_BASE: ActionId = 30_154; // +0..2
pub const ACT_IR_TM_DISMISS: ActionId = 30_158;

/// Interactive state for the `Sidebar -> Icon rails` blocks (`27..=29`).
#[derive(Debug, Clone)]
pub(crate) struct IconRailsState {
    /// Dual Column: primary icon domain (`0..5`), active secondary link (`0..5`), secondary open.
    pub dc_domain: usize,
    pub dc_item: usize,
    pub dc_secondary_open: bool,
    /// Peek & Pin: `0=Collapsed`, `1=Peeking (Overlay)`, `2=Pinned (Push)`, active item (`0..6`).
    pub pp_mode: usize,
    pub pp_item: usize,
    /// Tooltip Menu: focused icon (`0..6`), active child route (`0..3`), `true=Flyout / false=Tooltip`, popover visible.
    pub tm_icon: usize,
    pub tm_child: usize,
    pub tm_flyout: bool,
    pub tm_open: bool,
}

impl Default for IconRailsState {
    fn default() -> Self {
        Self {
            dc_domain: 0,
            dc_item: 0,
            dc_secondary_open: true,
            pp_mode: 1,
            pp_item: 0,
            tm_icon: 2,
            tm_child: 0,
            tm_flyout: true,
            tm_open: true,
        }
    }
}

/// Catalog entries for all 4 `Sidebar -> Icon rails` blocks (`1`, `27..=29`).
pub(crate) const ENTRIES: &[BlockEntry] = &[
    BlockEntry {
        index: 1,
        slug: "sidebar-07",
        short_name: "Compact Icon Rail",
        title: "Collapsible Icon-Rail Shell",
        category: BlockCategory::Sidebar,
        subgroup: "Icon rails",
        summary: "Workspace switcher sidebar that smoothly collapses into a compact icon rail with expandable sub-menus.",
        overview: "Demonstrates a production application shell with team switching, collapsible navigation groups, active selection rails, and one-click icon-rail compaction. All transitions animate through spring interpolation without layout jitter.",
        widgets: &["sidebar", "breadcrumb", "avatar", "dropdown-menu"],
        faqs: &[
            (
                "How does icon-rail collapse work on narrow viewports?",
                "Combine your collapsed boolean with arena.is_compact() (or AppShell::compact_drawer) so desktop users toggle the rail while phones automatically get a slide-over drawer.",
            ),
            STD_FAQ_THEME,
            STD_FAQ_RESPONSIVE,
        ],
    },
    BlockEntry {
        index: 27,
        slug: "sidebar-dual-column",
        short_name: "Dual Column",
        title: "Dual-Column Split Icon Rail",
        category: BlockCategory::Sidebar,
        subgroup: "Icon rails",
        summary: "Two-tier sidebar pairing a slim 56px domain icon rail with a collapsible 216px contextual sub-navigation column.",
        overview: "Popularized by Slack, VS Code, and modern multi-product workspaces: the slim far-left icon rail anchors top-level domains (Inbox, Projects, Docs, Analytics, Settings) while the adjacent secondary column updates its section header and links on demand — and collapses smoothly via spring physics when you want extra horizontal room.",
        widgets: &["sidebar", "badge", "avatar", "button"],
        faqs: &[
            (
                "How are the two columns kept synchronized?",
                "Store a primary domain index alongside a secondary route index in app state. Switching the primary icon rail resets or maps the secondary list instantly with zero flicker.",
            ),
            STD_FAQ_THEME,
            STD_FAQ_RESPONSIVE,
        ],
    },
    BlockEntry {
        index: 28,
        slug: "sidebar-peek-pin",
        short_name: "Peek and Pin Icon",
        title: "Peek & Pin Icon-Rail Sidebar",
        category: BlockCategory::Sidebar,
        subgroup: "Icon rails",
        summary: "58px icon rail that previews full labels in a zero-reflow z-indexed Peek overlay or locks inline with spring Push pinning.",
        overview: "Gives power users the best of both worlds: keep the sidebar compact at 58px for maximum canvas real estate, trigger Peek to reveal full labels on a floating z-indexed layer without shifting content beneath, or click Pin to smoothly reflow the workspace and lock the rail open.",
        widgets: &["sidebar", "badge", "button", "icon"],
        faqs: &[
            (
                "Why does Peek mode not shift the main canvas?",
                "Peek renders the expanded rail with .absolute().z_index(20).shadow_lg() above the base layer so text and cards underneath stay completely stationary until the user explicitly clicks Pin.",
            ),
            STD_FAQ_THEME,
            STD_FAQ_RESPONSIVE,
        ],
    },
    BlockEntry {
        index: 29,
        slug: "sidebar-tooltip-menu",
        short_name: "Tooltip Menu",
        title: "Icon Rail with Tooltip & Flyout Menu",
        category: BlockCategory::Sidebar,
        subgroup: "Icon rails",
        summary: "Always-compact 58px icon rail anchoring floating label tooltips with shortcut badges or nested flyout sub-menus.",
        overview: "When your sidebar stays permanently icon-only, anchored floating overlays keep navigation discoverable without sacrificing workspace width. Switch between compact Tooltip callouts (label + keyboard chord) and rich Flyout Menus exposing nested routes anchored directly beside the active icon.",
        widgets: &["sidebar", "tooltip", "popover", "badge"],
        faqs: &[
            (
                "How is the floating menu anchored beside the clicked icon?",
                "Compute the icon's deterministic vertical offset (pad + idx * row_stride) and mount an .absolute().inset(Some(y), None, None, Some(66.0)).z_index(20) card so it aligns flush with the selected icon.",
            ),
            STD_FAQ_THEME,
            STD_FAQ_RESPONSIVE,
        ],
    },
];

impl DocsApp {
    /// Handles interactive clicks originating from `Sidebar -> Icon rails` blocks (`27..=29`).
    pub(crate) fn handle_icon_rails_action(&mut self, action_id: ActionId) -> bool {
        let ir = &mut self.blocks.ir;
        match action_id {
            id if (ACT_IR_DC_DOMAIN_BASE..ACT_IR_DC_DOMAIN_BASE + 5).contains(&id) => {
                ir.dc_domain = (id - ACT_IR_DC_DOMAIN_BASE) as usize;
                ir.dc_item = 0;
                ir.dc_secondary_open = true;
                true
            }
            id if (ACT_IR_DC_ITEM_BASE..ACT_IR_DC_ITEM_BASE + 5).contains(&id) => {
                ir.dc_item = (id - ACT_IR_DC_ITEM_BASE) as usize;
                true
            }
            ACT_IR_DC_TOGGLE_SEC => {
                ir.dc_secondary_open = !ir.dc_secondary_open;
                true
            }
            id if (ACT_IR_PP_MODE_BASE..ACT_IR_PP_MODE_BASE + 3).contains(&id) => {
                ir.pp_mode = (id - ACT_IR_PP_MODE_BASE) as usize;
                true
            }
            ACT_IR_PP_TOGGLE_PIN => {
                ir.pp_mode = if ir.pp_mode == 2 { 0 } else { 2 };
                true
            }
            ACT_IR_PP_TOGGLE_PEEK => {
                ir.pp_mode = if ir.pp_mode == 1 { 0 } else { 1 };
                true
            }
            id if (ACT_IR_PP_ITEM_BASE..ACT_IR_PP_ITEM_BASE + 6).contains(&id) => {
                ir.pp_item = (id - ACT_IR_PP_ITEM_BASE) as usize;
                if ir.pp_mode == 1 {
                    ir.pp_mode = 0;
                }
                true
            }
            id if (ACT_IR_TM_ICON_BASE..ACT_IR_TM_ICON_BASE + 6).contains(&id) => {
                let next = (id - ACT_IR_TM_ICON_BASE) as usize;
                if ir.tm_icon == next && ir.tm_open {
                    ir.tm_open = false;
                } else {
                    ir.tm_icon = next;
                    ir.tm_child = 0;
                    ir.tm_open = true;
                }
                true
            }
            id if (ACT_IR_TM_CHILD_BASE..ACT_IR_TM_CHILD_BASE + 3).contains(&id) => {
                ir.tm_child = (id - ACT_IR_TM_CHILD_BASE) as usize;
                true
            }
            id if (ACT_IR_TM_STYLE_BASE..ACT_IR_TM_STYLE_BASE + 2).contains(&id) => {
                ir.tm_flyout = (id - ACT_IR_TM_STYLE_BASE) == 1;
                ir.tm_open = true;
                true
            }
            ACT_IR_TM_DISMISS => {
                ir.tm_open = false;
                true
            }
            _ => false,
        }
    }
}
