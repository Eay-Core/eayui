//! `Sidebar -> Headers and sections` subgroup (4 interactive blocks):
//! - `sidebar-workspace-switcher` (`Workspace Switcher`,     index `67`)
//! - `sidebar-search-header`      (`Search Header`,          index `68`)
//! - `sidebar-section-badges`     (`Section Badges`,         index `69`)
//! - `sidebar-sticky-cta`         (`Header & Promo Footer`,  index `70`)
//!
//! Dedicated ActionId band: `30_300..30_399`.

mod views_a;
mod views_b;

use crate::DocsApp;
use crate::blocks::catalog::{BlockCategory, BlockEntry, STD_FAQ_RESPONSIVE, STD_FAQ_THEME};
use crate::code_syntax::CodeSyntax;
use eayui_core::ActionId;

/// `sidebar-workspace-switcher` (#67): toggle menu, pick org (`0..3`), pick route (`0..4`).
pub const ACT_HS_WS_TOGGLE: ActionId = 30_300;
pub const ACT_HS_WS_ORG_BASE: ActionId = 30_302; // +0..3
pub const ACT_HS_WS_ITEM_BASE: ActionId = 30_306; // +0..4

/// `sidebar-search-header` (#68): scope tab (`0..3`), select item (`0..5`).
pub const ACT_HS_SH_SCOPE_BASE: ActionId = 30_320; // +0..3
pub const ACT_HS_SH_ITEM_BASE: ActionId = 30_324; // +0..5

/// `sidebar-section-badges` (#69): select & read item (`0..5`), mark all read, restore unread.
pub const ACT_HS_SB_ITEM_BASE: ActionId = 30_340; // +0..5
pub const ACT_HS_SB_MARK_ALL: ActionId = 30_348;
pub const ACT_HS_SB_RESTORE: ActionId = 30_349;

/// `sidebar-sticky-cta` (#70): select route (`0..5`), dismiss/restore promo card, upgrade click.
pub const ACT_HS_SC_ITEM_BASE: ActionId = 30_360; // +0..5
pub const ACT_HS_SC_DISMISS_CTA: ActionId = 30_368;
pub const ACT_HS_SC_UPGRADE: ActionId = 30_369;

/// Interactive state for all 4 `Sidebar -> Headers and sections` blocks (`67..=70`).
#[derive(Debug, Clone)]
pub(crate) struct HeadersSectionsState {
    pub ws_menu_open: bool,
    pub ws_org: usize,
    pub ws_item: usize,
    pub sh_scope: usize,
    pub sh_item: usize,
    pub sb_active: usize,
    pub sb_counts: [u8; 5],
    pub sc_item: usize,
    pub sc_promo_visible: bool,
    pub sc_upgraded: bool,
}

impl Default for HeadersSectionsState {
    fn default() -> Self {
        Self {
            ws_menu_open: false,
            ws_org: 0,
            ws_item: 0,
            sh_scope: 0,
            sh_item: 0,
            sb_active: 0,
            sb_counts: [12, 4, 3, 7, 2],
            sc_item: 0,
            sc_promo_visible: true,
            sc_upgraded: false,
        }
    }
}

/// Catalog entries for `Sidebar -> Headers and sections` (`67..=70`).
pub(crate) const ENTRIES: &[BlockEntry] = &[
    BlockEntry {
        index: 67,
        slug: "sidebar-workspace-switcher",
        short_name: "Workspace Switcher",
        title: "Workspace Switcher Header Sidebar",
        category: BlockCategory::Sidebar,
        subgroup: Some("Headers and sections"),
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
        subgroup: Some("Headers and sections"),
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
        subgroup: Some("Headers and sections"),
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
        subgroup: Some("Headers and sections"),
        summary: "Full-height SaaS sidebar pairing a compact brand header, grouped links, and a dismissible bottom quota & upgrade card.",
        overview: "Uses Flexbox space distribution (`justify_between`) to pin a rich usage meter and upgrade CTA card cleanly at the bottom of the rail without clipping the navigation list above.",
        widgets: &["sidebar", "progress-bar", "button", "badge"],
        faqs: &[STD_FAQ_THEME, STD_FAQ_RESPONSIVE],
    },
];

/// Returns the copyable `ui!` Macro or Builder snippet for `Headers and sections` (`67..=70`).
#[must_use]
pub(crate) fn snippet(index: usize, syntax: CodeSyntax) -> Option<&'static str> {
    let idx = index.checked_sub(67)?;
    if idx >= 4 {
        return None;
    }
    Some(match syntax {
        CodeSyntax::UiMacro => UI_SNIPPETS[idx],
        CodeSyntax::Builder => BUILDER_SNIPPETS[idx],
    })
}

const UI_SNIPPETS: [&str; 4] = [
    // 67: sidebar-workspace-switcher
    r#"use eayui_components::{Badge, BadgeTone, Icon, IconKind, ui};
use eayui_core::{EayTheme, NodeId, UiArena};

pub struct WorkspaceSwitcherState {
    pub menu_open: bool,
    pub org_idx: usize,
    pub route_idx: usize,
}

pub fn render_workspace_switcher(
    arena: &mut UiArena,
    theme: &EayTheme,
    state: &WorkspaceSwitcherState,
) -> NodeId {
    ui!(arena, theme =>
        Row(w_full, bg: theme.colors.canvas, border: (1.0, theme.colors.border), rounded: theme.radius.lg, children: [
            Column(w: 252.0, p: 12.0, gap: 10.0, bg: theme.colors.surface, children: [
                workspace_header_trigger,
                if state.menu_open { org_dropdown_card },
                Column(w_full, gap: 3.0, children: workspace_routes),
            ]),
            Column(grow: 1.0, min_w: 0.0, p: 20.0, gap: 10.0, children: [org_banner, active_route_card]),
        ])
    )
}"#,
    // 68: sidebar-search-header
    r#"use eayui_components::{Badge, BadgeTone, Icon, IconKind, ui};
use eayui_core::{EayTheme, NodeId, UiArena};

pub struct SearchHeaderState {
    pub scope: usize,
    pub active_item: usize,
}

pub fn render_search_header_sidebar(
    arena: &mut UiArena,
    theme: &EayTheme,
    state: &SearchHeaderState,
) -> NodeId {
    ui!(arena, theme =>
        Row(w_full, bg: theme.colors.canvas, border: (1.0, theme.colors.border), rounded: theme.radius.lg, children: [
            Column(w: 256.0, p: 12.0, gap: 8.0, bg: theme.colors.surface, children: [
                search_pill_header,
                Row(w_full, gap: 4.0, children: scope_tabs),
                Column(w_full, gap: 3.0, children: scoped_nav_rows),
            ]),
            active_route_workspace,
        ])
    )
}"#,
    // 69: sidebar-section-badges
    r#"use eayui_components::{Badge, BadgeTone, Button, ButtonVariant, ControlSize, ui};
use eayui_core::{EayTheme, NodeId, UiArena};

pub struct SectionBadgesState {
    pub active: usize,
    pub unread: [u8; 5],
}

pub fn render_section_badges_sidebar(
    arena: &mut UiArena,
    theme: &EayTheme,
    state: &SectionBadgesState,
) -> NodeId {
    ui!(arena, theme =>
        Row(w_full, bg: theme.colors.canvas, border: (1.0, theme.colors.border), rounded: theme.radius.lg, children: [
            Column(w: 252.0, p: 12.0, gap: 6.0, bg: theme.colors.surface, children: [
                Row(w_full, justify_between, items_center, children: [
                    Text("Channels", weight: SemiBold),
                    Badge(format!("{} unread", state.unread.iter().sum::<u8>()), tone: BadgeTone::Accent),
                ]),
                Column(w_full, gap: 3.0, children: badged_section_rows),
            ]),
            Column(grow: 1.0, min_w: 0.0, p: 20.0, gap: 12.0, children: [inbox_header, mark_all_read_btn]),
        ])
    )
}"#,
    // 70: sidebar-sticky-cta
    r#"use eayui_components::{Badge, BadgeTone, Button, ButtonVariant, ControlSize, ui};
use eayui_core::{EayTheme, NodeId, UiArena};

pub struct StickyCtaSidebarState {
    pub active_route: usize,
    pub promo_visible: bool,
    pub upgraded: bool,
}

pub fn render_sticky_cta_sidebar(
    arena: &mut UiArena,
    theme: &EayTheme,
    state: &StickyCtaSidebarState,
) -> NodeId {
    ui!(arena, theme =>
        Row(w_full, min_h: 360.0, bg: theme.colors.canvas, border: (1.0, theme.colors.border), rounded: theme.radius.lg, children: [
            Column(w: 252.0, p: 12.0, justify_between, bg: theme.colors.surface, children: [
                Column(w_full, gap: 8.0, children: [brand_header, nav_section_links]),
                if state.promo_visible { pinned_upgrade_card },
            ]),
            workspace_main_pane,
        ])
    )
}"#,
];

const BUILDER_SNIPPETS: [&str; 4] = [
    r#"use eayui_core::{BorderSides, div};
// Mount dropdown with `.absolute().z_index(20).shadow_lg()` so underlying links never bleed through.
let sidebar = div().col().w(252.0).p(12.0).gap(10.0).bg(c.surface)
    .border_sides(BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border))
    .children([org_trigger_btn, route_list_col]).build(arena);
div().row().w_full().bg(c.canvas).border(1.0, c.border).rounded(t.radius.lg)
    .children([sidebar, tenant_detail_pane]).build(arena)"#,
    r#"use eayui_core::{BorderSides, div};
let sidebar = div().col().w(256.0).p(12.0).gap(8.0).bg(c.surface)
    .border_sides(BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border))
    .children([search_header_box, scope_pills_row, filtered_links_col]).build(arena);
div().row().w_full().bg(c.canvas).border(1.0, c.border).rounded(t.radius.lg)
    .children([sidebar, main_preview_pane]).build(arena)"#,
    r#"use eayui_core::{BorderSides, div};
let sidebar = div().col().w(252.0).p(12.0).gap(6.0).bg(c.surface)
    .border_sides(BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border))
    .children([header_with_total_badge, section_badge_rows]).build(arena);
div().row().w_full().bg(c.canvas).border(1.0, c.border).rounded(t.radius.lg)
    .children([sidebar, inbox_actions_pane]).build(arena)"#,
    r#"use eayui_core::{BorderSides, div};
let sidebar = div().col().w(252.0).p(12.0).justify_between().bg(c.surface)
    .border_sides(BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border))
    .children([top_brand_and_nav, bottom_promo_card]).build(arena);
div().row().w_full().min_h(360.0).bg(c.canvas).border(1.0, c.border).rounded(t.radius.lg)
    .children([sidebar, workspace_canvas]).build(arena)"#,
];

impl DocsApp {
    /// Handles interactive clicks originating from `Sidebar -> Headers and sections` (`67..=70`).
    pub(crate) fn handle_headers_sections_action(&mut self, action_id: ActionId) -> bool {
        let hs = &mut self.blocks.hs;
        match action_id {
            ACT_HS_WS_TOGGLE => {
                hs.ws_menu_open = !hs.ws_menu_open;
                true
            }
            id if (ACT_HS_WS_ORG_BASE..ACT_HS_WS_ORG_BASE + 3).contains(&id) => {
                hs.ws_org = (id - ACT_HS_WS_ORG_BASE) as usize;
                hs.ws_item = 0;
                hs.ws_menu_open = false;
                true
            }
            id if (ACT_HS_WS_ITEM_BASE..ACT_HS_WS_ITEM_BASE + 4).contains(&id) => {
                hs.ws_item = (id - ACT_HS_WS_ITEM_BASE) as usize;
                hs.ws_menu_open = false;
                true
            }
            id if (ACT_HS_SH_SCOPE_BASE..ACT_HS_SH_SCOPE_BASE + 3).contains(&id) => {
                hs.sh_scope = (id - ACT_HS_SH_SCOPE_BASE) as usize;
                true
            }
            id if (ACT_HS_SH_ITEM_BASE..ACT_HS_SH_ITEM_BASE + 5).contains(&id) => {
                hs.sh_item = (id - ACT_HS_SH_ITEM_BASE) as usize;
                true
            }
            id if (ACT_HS_SB_ITEM_BASE..ACT_HS_SB_ITEM_BASE + 5).contains(&id) => {
                let idx = (id - ACT_HS_SB_ITEM_BASE) as usize;
                hs.sb_active = idx;
                hs.sb_counts[idx] = 0;
                true
            }
            ACT_HS_SB_MARK_ALL => {
                hs.sb_counts = [0; 5];
                true
            }
            ACT_HS_SB_RESTORE => {
                hs.sb_counts = [12, 4, 3, 7, 2];
                true
            }
            id if (ACT_HS_SC_ITEM_BASE..ACT_HS_SC_ITEM_BASE + 5).contains(&id) => {
                hs.sc_item = (id - ACT_HS_SC_ITEM_BASE) as usize;
                true
            }
            ACT_HS_SC_DISMISS_CTA => {
                hs.sc_promo_visible = !hs.sc_promo_visible;
                true
            }
            ACT_HS_SC_UPGRADE => {
                hs.sc_upgraded = !hs.sc_upgraded;
                true
            }
            _ => false,
        }
    }
}
