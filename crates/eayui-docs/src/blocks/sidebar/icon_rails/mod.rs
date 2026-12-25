//! `Sidebar -> Icon rails` subgroup (4 interactive blocks):
//! - [`compact_icon_rail`] — `sidebar-07` (`Compact Icon Rail`, index `1`)
//! - [`dual_column`]       — `sidebar-dual-column` (`Dual Column`, index `27`)
//! - [`peek_and_pin`]      — `sidebar-peek-pin` (`Peek and Pin Icon`, index `28`)
//! - [`tooltip_menu`]      — `sidebar-tooltip-menu` (`Tooltip Menu`, index `29`)

pub(crate) mod compact_icon_rail;
pub(crate) mod dual_column;
pub(crate) mod peek_and_pin;
pub(crate) mod tooltip_menu;

use crate::blocks::catalog::{BlockCategory, BlockEntry, STD_FAQ_RESPONSIVE, STD_FAQ_THEME};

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
