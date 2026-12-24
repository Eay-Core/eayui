//! `Sidebar -> Folds and trees` subgroup (4 interactive blocks):
//! - `sidebar-collapsible-groups` (`Collapsible Groups`, index `63`)
//! - `sidebar-nested-tree`        (`Nested File Tree`,   index `64`)
//! - `sidebar-grouped-menu`       (`Grouped Menu`,       index `65`)
//! - `sidebar-searchable-tree`    (`Searchable Tree`,    index `66`)
//!
//! Dedicated ActionId band: `30_200..30_299`.

mod views_a;
mod views_b;

use crate::DocsApp;
use crate::blocks::catalog::{BlockCategory, BlockEntry, STD_FAQ_RESPONSIVE, STD_FAQ_THEME};
use eayui_core::ActionId;

/// `sidebar-collapsible-groups` (#63): toggle group (`0..3`), expand/collapse all, select item (`0..9`).
pub const ACT_FT_CG_GROUP_BASE: ActionId = 30_200; // +0..3
pub const ACT_FT_CG_TOGGLE_ALL: ActionId = 30_205;
pub const ACT_FT_CG_ITEM_BASE: ActionId = 30_208; // +0..9

/// `sidebar-nested-tree` (#64): toggle folder (`0..4`), select file (`0..7`).
pub const ACT_FT_NT_DIR_BASE: ActionId = 30_220; // +0..4
pub const ACT_FT_NT_FILE_BASE: ActionId = 30_226; // +0..7

/// `sidebar-grouped-menu` (#65): select item (`0..6`), pin/unpin star (`0..6`), density toggle.
pub const ACT_FT_GM_ITEM_BASE: ActionId = 30_240; // +0..6
pub const ACT_FT_GM_STAR_BASE: ActionId = 30_248; // +0..6
pub const ACT_FT_GM_COMPACT: ActionId = 30_256;

/// `sidebar-searchable-tree` (#66): filter preset (`0..4`), select symbol (`0..6`).
pub const ACT_FT_ST_FILTER_BASE: ActionId = 30_260; // +0..4
pub const ACT_FT_ST_ITEM_BASE: ActionId = 30_266; // +0..6

/// Interactive state for all 4 `Sidebar -> Folds and trees` blocks (`63..=66`).
#[derive(Debug, Clone)]
pub(crate) struct FoldsTreesState {
    pub cg_open_mask: u8,
    pub cg_active_item: usize,
    pub nt_dirs_mask: u8,
    pub nt_active_file: usize,
    pub gm_active_item: usize,
    pub gm_starred_mask: u8,
    pub gm_compact: bool,
    pub st_filter: usize,
    pub st_active_symbol: usize,
}

impl Default for FoldsTreesState {
    fn default() -> Self {
        Self {
            cg_open_mask: 0b0000_0011,
            cg_active_item: 0,
            nt_dirs_mask: 0b0000_1111,
            nt_active_file: 1,
            gm_active_item: 0,
            gm_starred_mask: 0b0000_0101,
            gm_compact: false,
            st_filter: 0,
            st_active_symbol: 0,
        }
    }
}

/// Catalog entries for `Sidebar -> Folds and trees` (`63..=66`).
pub(crate) const ENTRIES: &[BlockEntry] = &[
    BlockEntry {
        index: 63,
        slug: "sidebar-collapsible-groups",
        short_name: "Collapsible Groups",
        title: "Collapsible Accordion Groups Sidebar",
        category: BlockCategory::Sidebar,
        subgroup: "Folds and trees",
        summary: "Multi-section sidebar with independent collapsible group folds, live item counts, and Expand/Collapse All.",
        overview: "Organizes dense SaaS navigation into tidy foldable sections backed by a single bitmask. Users can collapse unused groups to focus on active workflows or expand all sections in one click.",
        widgets: &["sidebar", "accordion", "badge", "button"],
        faqs: &[STD_FAQ_THEME, STD_FAQ_RESPONSIVE],
    },
    BlockEntry {
        index: 64,
        slug: "sidebar-nested-tree",
        short_name: "Nested File Tree",
        title: "Multi-Level Nested File Tree Sidebar",
        category: BlockCategory::Sidebar,
        subgroup: "Folds and trees",
        summary: "IDE-style hierarchical folder tree with expandable directory nodes, indentation guides, and live file inspector.",
        overview: "Models nested project explorers cleanly using deterministic depth indentation and bitmask-tracked folder states, pairing the left tree with a live breadcrumb and file metadata pane.",
        widgets: &["sidebar", "tree-view", "breadcrumb", "badge"],
        faqs: &[STD_FAQ_THEME, STD_FAQ_RESPONSIVE],
    },
    BlockEntry {
        index: 65,
        slug: "sidebar-grouped-menu",
        short_name: "Grouped Menu",
        title: "Grouped Menu with Pinned Favorites",
        category: BlockCategory::Sidebar,
        subgroup: "Folds and trees",
        summary: "Sectioned navigation rail featuring a live Favorites shelf, one-click star pinning, and compact density toggle.",
        overview: "Lets power users promote frequently visited pages to a top Favorites group without leaving the sidebar, while switching smoothly between comfortable and compact row density.",
        widgets: &["sidebar", "separator", "badge", "icon"],
        faqs: &[STD_FAQ_THEME, STD_FAQ_RESPONSIVE],
    },
    BlockEntry {
        index: 66,
        slug: "sidebar-searchable-tree",
        short_name: "Searchable Tree",
        title: "Filterable Hierarchical Symbol Tree",
        category: BlockCategory::Sidebar,
        subgroup: "Folds and trees",
        summary: "Hierarchical crate symbol tree with live domain filter pills (All / Shaders / Layout / State) and match count badge.",
        overview: "Demonstrates real-time branch pruning inside a sidebar tree: selecting a filter highlights matching parent modules and leaf symbols immediately while updating the live match badge.",
        widgets: &["sidebar", "tree-view", "badge", "button"],
        faqs: &[STD_FAQ_THEME, STD_FAQ_RESPONSIVE],
    },
];

impl DocsApp {
    /// Handles interactive clicks originating from `Sidebar -> Folds and trees` (`63..=66`).
    pub(crate) fn handle_folds_trees_action(&mut self, action_id: ActionId) -> bool {
        let ft = &mut self.blocks.ft;
        match action_id {
            id if (ACT_FT_CG_GROUP_BASE..ACT_FT_CG_GROUP_BASE + 3).contains(&id) => {
                let bit = (id - ACT_FT_CG_GROUP_BASE) as u8;
                ft.cg_open_mask ^= 1u8 << bit;
                true
            }
            ACT_FT_CG_TOGGLE_ALL => {
                ft.cg_open_mask = if ft.cg_open_mask == 0b0000_0111 {
                    0
                } else {
                    0b0000_0111
                };
                true
            }
            id if (ACT_FT_CG_ITEM_BASE..ACT_FT_CG_ITEM_BASE + 9).contains(&id) => {
                ft.cg_active_item = (id - ACT_FT_CG_ITEM_BASE) as usize;
                true
            }
            id if (ACT_FT_NT_DIR_BASE..ACT_FT_NT_DIR_BASE + 4).contains(&id) => {
                let bit = (id - ACT_FT_NT_DIR_BASE) as u8;
                ft.nt_dirs_mask ^= 1u8 << bit;
                true
            }
            id if (ACT_FT_NT_FILE_BASE..ACT_FT_NT_FILE_BASE + 7).contains(&id) => {
                ft.nt_active_file = (id - ACT_FT_NT_FILE_BASE) as usize;
                true
            }
            id if (ACT_FT_GM_ITEM_BASE..ACT_FT_GM_ITEM_BASE + 6).contains(&id) => {
                ft.gm_active_item = (id - ACT_FT_GM_ITEM_BASE) as usize;
                true
            }
            id if (ACT_FT_GM_STAR_BASE..ACT_FT_GM_STAR_BASE + 6).contains(&id) => {
                let bit = (id - ACT_FT_GM_STAR_BASE) as u8;
                ft.gm_starred_mask ^= 1u8 << bit;
                true
            }
            ACT_FT_GM_COMPACT => {
                ft.gm_compact = !ft.gm_compact;
                true
            }
            id if (ACT_FT_ST_FILTER_BASE..ACT_FT_ST_FILTER_BASE + 4).contains(&id) => {
                ft.st_filter = (id - ACT_FT_ST_FILTER_BASE) as usize;
                true
            }
            id if (ACT_FT_ST_ITEM_BASE..ACT_FT_ST_ITEM_BASE + 6).contains(&id) => {
                ft.st_active_symbol = (id - ACT_FT_ST_ITEM_BASE) as usize;
                true
            }
            _ => false,
        }
    }
}
