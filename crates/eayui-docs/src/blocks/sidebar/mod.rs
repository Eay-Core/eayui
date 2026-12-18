//! `Sidebar` category blocks, organized by subgroup:
//! - [`variants`]         — `Custom Width`, `Floating Variant`, `Inset Variant`, `Offcanvas`, `Right Side`
//! - [`icon_rails`]       — `Compact Icon Rail`, `Dual Column`, `Peek and Pin Icon`, `Tooltip Menu`
//! - [`folds_trees`]      — `Collapsible Groups`, `Nested File Tree`, `Grouped Menu`, `Searchable Tree`
//! - [`headers_sections`] — `Workspace Switcher`, `Search Header`, `Section Badges`, `Header & Promo Footer`

pub(crate) mod folds_trees;
pub(crate) mod headers_sections;
pub(crate) mod icon_rails;
pub(crate) mod variants;

use crate::DocsApp;
use crate::blocks::catalog::BlockEntry;
use crate::code_syntax::CodeSyntax;
use eayui_core::{ActionId, NodeId, UiArena};

pub(crate) use folds_trees::FoldsTreesState;
pub(crate) use headers_sections::HeadersSectionsState;
pub(crate) use icon_rails::IconRailsState;
pub(crate) use variants::SidebarVariantsState;

/// Appends all `Sidebar` category entries in canonical subgroup display order.
pub(crate) fn collect_entries(out: &mut Vec<BlockEntry>) {
    out.extend_from_slice(variants::ENTRIES);
    out.extend_from_slice(icon_rails::ENTRIES);
    out.extend_from_slice(folds_trees::ENTRIES);
    out.extend_from_slice(headers_sections::ENTRIES);
}

/// Returns the Rust code snippet for any block owned by the `Sidebar` category.
#[must_use]
pub(crate) fn snippet(index: usize, syntax: CodeSyntax) -> Option<&'static str> {
    variants::snippet(index, syntax)
        .or_else(|| icon_rails::snippet(index, syntax))
        .or_else(|| folds_trees::snippet(index, syntax))
        .or_else(|| headers_sections::snippet(index, syntax))
}

impl DocsApp {
    /// Dispatches rendering for `Sidebar` category blocks (`None` if `index` belongs elsewhere).
    pub(crate) fn render_sidebar_block(
        &self,
        arena: &mut UiArena,
        index: usize,
        max_w: f32,
        order: usize,
    ) -> Option<NodeId> {
        match index {
            1 => Some(self.render_block_sidebar_07(arena, max_w, order)),
            22 => Some(self.render_block_sidebar_custom_width(arena, max_w, order)),
            23 => Some(self.render_block_sidebar_floating(arena, max_w, order)),
            24 => Some(self.render_block_sidebar_inset(arena, max_w, order)),
            25 => Some(self.render_block_sidebar_offcanvas(arena, max_w, order)),
            26 => Some(self.render_block_sidebar_right(arena, max_w, order)),
            27 => Some(self.render_block_sidebar_dual_column(arena, max_w, order)),
            28 => Some(self.render_block_sidebar_peek_pin(arena, max_w, order)),
            29 => Some(self.render_block_sidebar_tooltip_menu(arena, max_w, order)),
            63 => Some(self.render_block_sidebar_collapsible_groups(arena, max_w, order)),
            64 => Some(self.render_block_sidebar_nested_tree(arena, max_w, order)),
            65 => Some(self.render_block_sidebar_grouped_menu(arena, max_w, order)),
            66 => Some(self.render_block_sidebar_searchable_tree(arena, max_w, order)),
            67 => Some(self.render_block_sidebar_workspace_switcher(arena, max_w, order)),
            68 => Some(self.render_block_sidebar_search_header(arena, max_w, order)),
            69 => Some(self.render_block_sidebar_section_badges(arena, max_w, order)),
            70 => Some(self.render_block_sidebar_sticky_cta(arena, max_w, order)),
            _ => None,
        }
    }

    /// Dispatches interactive actions originating from `Sidebar` category blocks.
    pub(crate) fn handle_sidebar_actions(&mut self, action_id: ActionId) -> bool {
        self.handle_sidebar_variants_action(action_id)
            || self.handle_icon_rails_action(action_id)
            || self.handle_folds_trees_action(action_id)
            || self.handle_headers_sections_action(action_id)
    }
}
