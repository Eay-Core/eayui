//! `Sidebar -> Headers and sections` subgroup (4 interactive blocks):
//! - `sidebar-workspace-switcher` (`Workspace Switcher`,     index `67`)
//! - `sidebar-search-header`      (`Search Header`,          index `68`)
//! - `sidebar-section-badges`     (`Section Badges`,         index `69`)
//! - `sidebar-sticky-cta`         (`Header & Promo Footer`,  index `70`)

mod views_a;
mod views_b;

use crate::blocks::catalog::{BlockCategory, BlockEntry, STD_FAQ_RESPONSIVE, STD_FAQ_THEME};

/// Catalog entries for `Sidebar -> Headers and sections` (`67..=70`).
pub(crate) const ENTRIES: &[BlockEntry] = &[
    BlockEntry {
        index: 67,
        slug: "sidebar-workspace-switcher",
        short_name: "Workspace Switcher",
        title: "Workspace Switcher Header Sidebar",
        category: BlockCategory::Sidebar,
        subgroup: "Headers and sections",
        summary: "Multi-tenant organization header dropdown that switches workspace projects, plan badge, and environment live.",
        overview: "Anchors an organization selector card at the top of the sidebar with a floating z-indexed dropdown popover, dynamically swapping projects and active environment status across tenants.",
        widgets: &["sidebar", "dropdown-menu", "badge", "avatar"],
        faqs: &[STD_FAQ_THEME, STD_FAQ_RESPONSIVE],
    },
    BlockEntry {
        index: 68,
        slug: "sidebar-search-header",
        short_name: "Search Header",
        title: "Quick-Search & Scope Header Sidebar",
        category: BlockCategory::Sidebar,
        subgroup: "Headers and sections",
        summary: "Command-ready sidebar header combining a ⌘K search pill, All / Recent / Starred scope tabs, and live filtered links.",
        overview: "Keeps navigation discoverable in large workspaces by pairing an inline search bar header with single-click scope pills directly above the route list.",
        widgets: &["sidebar", "text-input", "tabs", "badge"],
        faqs: &[STD_FAQ_THEME, STD_FAQ_RESPONSIVE],
    },
    BlockEntry {
        index: 69,
        slug: "sidebar-section-badges",
        short_name: "Section Badges",
        title: "Live Counter & Section Badges Sidebar",
        category: BlockCategory::Sidebar,
        subgroup: "Headers and sections",
        summary: "Sectioned notification sidebar with live unread counters that clear on visit plus Mark All Read and Restore controls.",
        overview: "Models inbox and operations sidebars where each section aggregates live unread badges. Clicking any row clears its unread count immediately while updating the workspace header.",
        widgets: &["sidebar", "badge", "button", "icon"],
        faqs: &[STD_FAQ_THEME, STD_FAQ_RESPONSIVE],
    },
    BlockEntry {
        index: 70,
        slug: "sidebar-sticky-cta",
        short_name: "Header & Promo Footer",
        title: "Branded Header & Pinned Upgrade Card",
        category: BlockCategory::Sidebar,
        subgroup: "Headers and sections",
        summary: "Full-height SaaS sidebar pairing a compact brand header, grouped links, and a dismissible bottom quota & upgrade card.",
        overview: "Uses Flexbox space distribution (`justify_between`) to pin a rich usage meter and upgrade CTA card cleanly at the bottom of the rail without clipping the navigation list above.",
        widgets: &["sidebar", "progress-bar", "button", "badge"],
        faqs: &[STD_FAQ_THEME, STD_FAQ_RESPONSIVE],
    },
];
