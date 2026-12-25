//! `Sidebar -> Folds and trees` subgroup (4 interactive blocks):
//! - `sidebar-collapsible-groups` (`Collapsible Groups`, index `63`)
//! - `sidebar-nested-tree`        (`Nested File Tree`,   index `64`)
//! - `sidebar-grouped-menu`       (`Grouped Menu`,       index `65`)
//! - `sidebar-searchable-tree`    (`Searchable Tree`,    index `66`)

mod views_a;
mod views_b;

use crate::blocks::catalog::{BlockCategory, BlockEntry, STD_FAQ_RESPONSIVE, STD_FAQ_THEME};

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
