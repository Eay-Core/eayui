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
use crate::code_syntax::CodeSyntax;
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
        subgroup: Some("Folds and trees"),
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
        subgroup: Some("Folds and trees"),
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
        subgroup: Some("Folds and trees"),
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
        subgroup: Some("Folds and trees"),
        summary: "Hierarchical crate symbol tree with live domain filter pills (All / Shaders / Layout / State) and match count badge.",
        overview: "Demonstrates real-time branch pruning inside a sidebar tree: selecting a filter highlights matching parent modules and leaf symbols immediately while updating the live match badge.",
        widgets: &["sidebar", "tree-view", "badge", "button"],
        faqs: &[STD_FAQ_THEME, STD_FAQ_RESPONSIVE],
    },
];

/// Returns the copyable `ui!` Macro or Builder snippet for `Folds and trees` blocks (`63..=66`).
#[must_use]
pub(crate) fn snippet(index: usize, syntax: CodeSyntax) -> Option<&'static str> {
    let idx = index.checked_sub(63)?;
    if idx >= 4 {
        return None;
    }
    Some(match syntax {
        CodeSyntax::UiMacro => UI_SNIPPETS[idx],
        CodeSyntax::Builder => BUILDER_SNIPPETS[idx],
    })
}

const UI_SNIPPETS: [&str; 4] = [
    // 63: sidebar-collapsible-groups
    r#"use eayui_components::{Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon, IconKind, ui};
use eayui_core::{ActionId, EayTheme, NodeId, UiArena};

pub struct CollapsibleSidebarState {
    pub open_mask: u8,
    pub active_item: usize,
}

pub fn render_collapsible_groups(
    arena: &mut UiArena,
    theme: &EayTheme,
    state: &CollapsibleSidebarState,
) -> NodeId {
    ui!(arena, theme =>
        Row(
            w_full,
            bg: theme.colors.canvas,
            border: (1.0, theme.colors.border),
            rounded: theme.radius.lg,
            children: [
                Column(
                    w: 248.0,
                    p: 12.0,
                    gap: 8.0,
                    bg: theme.colors.surface,
                    children: [
                        Row(w_full, justify_between, items_center, children: [
                            Text("Navigation", weight: SemiBold),
                            Button(if state.open_mask == 0b111 { "Collapse" } else { "Expand" }, variant: ButtonVariant::Ghost, size: ControlSize::Sm),
                        ]),
                        // Render each accordion section from state.open_mask bits
                        Column(w_full, gap: 4.0, children: section_nodes),
                    ],
                ),
                Column(grow: 1.0, min_w: 0.0, p: 20.0, gap: 10.0, children: [active_route_header, detail_card]),
            ],
        )
    )
}"#,
    // 64: sidebar-nested-tree
    r#"use eayui_components::{Badge, BadgeTone, Icon, IconKind, ui};
use eayui_core::{EayTheme, NodeId, UiArena};

pub struct NestedTreeState {
    pub open_dirs_mask: u8,
    pub active_file: usize,
}

pub fn render_nested_file_tree(
    arena: &mut UiArena,
    theme: &EayTheme,
    state: &NestedTreeState,
) -> NodeId {
    ui!(arena, theme =>
        Row(
            w_full,
            bg: theme.colors.canvas,
            border: (1.0, theme.colors.border),
            rounded: theme.radius.lg,
            children: [
                Column(w: 256.0, p: 12.0, gap: 4.0, bg: theme.colors.surface, children: [
                    Row(w_full, justify_between, items_center, children: [
                        Text("EXPLORER", size: 10.5, weight: SemiBold, color: theme.colors.text_muted),
                        Badge("eayui", tone: BadgeTone::Neutral),
                    ]),
                    Column(w_full, gap: 2.0, children: indented_tree_rows),
                ]),
                Column(grow: 1.0, min_w: 0.0, p: 20.0, gap: 10.0, children: [breadcrumb_bar, file_summary_card]),
            ],
        )
    )
}"#,
    // 65: sidebar-grouped-menu
    r#"use eayui_components::{Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon, IconKind, ui};
use eayui_core::{EayTheme, NodeId, UiArena};

pub struct GroupedMenuState {
    pub active_item: usize,
    pub starred_mask: u8,
    pub compact: bool,
}

pub fn render_grouped_menu(
    arena: &mut UiArena,
    theme: &EayTheme,
    state: &GroupedMenuState,
) -> NodeId {
    let row_py = if state.compact { 5.0 } else { 8.5 };
    ui!(arena, theme =>
        Row(w_full, bg: theme.colors.canvas, border: (1.0, theme.colors.border), rounded: theme.radius.lg, children: [
            Column(w: 248.0, p: 12.0, gap: 8.0, bg: theme.colors.surface, children: [
                Row(w_full, justify_between, items_center, children: [
                    Text("Pinned & Groups", weight: SemiBold),
                    Button(if state.compact { "Compact" } else { "Cozy" }, variant: ButtonVariant::Outline, size: ControlSize::Sm),
                ]),
                favorites_section,
                grouped_sections_with_dividers,
            ]),
            workspace_detail_pane,
        ])
    )
}"#,
    // 66: sidebar-searchable-tree
    r#"use eayui_components::{Badge, BadgeTone, Icon, IconKind, ui};
use eayui_core::{EayTheme, NodeId, UiArena};

pub struct SearchableTreeState {
    pub filter_idx: usize,
    pub active_symbol: usize,
}

pub fn render_searchable_tree(
    arena: &mut UiArena,
    theme: &EayTheme,
    state: &SearchableTreeState,
) -> NodeId {
    ui!(arena, theme =>
        Row(w_full, bg: theme.colors.canvas, border: (1.0, theme.colors.border), rounded: theme.radius.lg, children: [
            Column(w: 264.0, p: 12.0, gap: 8.0, bg: theme.colors.surface, children: [
                Row(wrap, gap: 4.0, children: filter_domain_pills),
                Column(w_full, gap: 3.0, children: filtered_symbol_branches),
            ]),
            Column(grow: 1.0, min_w: 0.0, p: 20.0, gap: 10.0, children: [matched_symbol_badge, symbol_signature_card]),
        ])
    )
}"#,
];

const BUILDER_SNIPPETS: [&str; 4] = [
    r#"use eayui_core::{BorderSides, div};
let sidebar = div().col().w(248.0).p(12.0).gap(8.0).bg(c.surface)
    .border_sides(BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border))
    .children([header_bar, accordion_groups_col]).build(arena);
div().row().w_full().bg(c.canvas).border(1.0, c.border).rounded(t.radius.lg)
    .children([sidebar, active_detail_pane]).build(arena)"#,
    r#"use eayui_core::{BorderSides, div};
// Depth indentation: `pl(10.0 + depth as f32 * 14.0)` on each folder/file row.
let tree_col = div().col().w(256.0).p(12.0).gap(3.0).bg(c.surface)
    .border_sides(BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border))
    .children(tree_rows).build(arena);
div().row().w_full().bg(c.canvas).border(1.0, c.border).rounded(t.radius.lg)
    .children([tree_col, breadcrumb_and_inspector]).build(arena)"#,
    r#"use eayui_core::{BorderSides, div};
let sidebar = div().col().w(248.0).p(12.0).gap(8.0).bg(c.surface)
    .border_sides(BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border))
    .children([density_header, pinned_favorites_col, section_divider, all_groups_col])
    .build(arena);
div().row().w_full().bg(c.canvas).border(1.0, c.border).rounded(t.radius.lg)
    .children([sidebar, active_route_pane]).build(arena)"#,
    r#"use eayui_core::{BorderSides, div};
let sidebar = div().col().w(264.0).p(12.0).gap(8.0).bg(c.surface)
    .border_sides(BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border))
    .children([filter_bar_row, pruned_symbol_tree_col]).build(arena);
div().row().w_full().bg(c.canvas).border(1.0, c.border).rounded(t.radius.lg)
    .children([sidebar, symbol_inspector_pane]).build(arena)"#,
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
