//! Central `/blocks` catalog registry aggregating entries from every category module
//! across alphabetical categories (every category shipping >= 2 interactive blocks).

use crate::DocsApp;
use eayui_core::{NodeId, UiArena};
use std::sync::LazyLock;

/// Alphabetical category groups displayed in the `/blocks` explorer sidebar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum BlockCategory {
    About,
    Ai,
    Articles,
    Authentication,
    Banner,
    Billing,
    Calendar,
    Chat,
    CommandMenu,
    Contact,
    Cta,
    Dashboard,
    DeviceMockups,
    DevTools,
    Dialogs,
    Discussion,
    EmptyState,
    ErrorPages,
    Faq,
    Features,
    Files,
    Footer,
    Forms,
    Gallery,
    Hero,
    Kanban,
    LiquidGlass,
    MobileViews,
    Navbar,
    Notifications,
    Onboarding,
    Pricing,
    Profile,
    ReleaseNotes,
    Settings,
    Sidebar,
    Stats,
    Store,
    Tables,
    Testimonials,
    Timeline,
    Workspace,
}

impl BlockCategory {
    /// All block categories in strict alphabetical sidebar display order.
    pub(crate) const ALL: [Self; 42] = [
        Self::About,
        Self::Ai,
        Self::Articles,
        Self::Authentication,
        Self::Banner,
        Self::Billing,
        Self::Calendar,
        Self::Chat,
        Self::CommandMenu,
        Self::Contact,
        Self::Cta,
        Self::Dashboard,
        Self::DeviceMockups,
        Self::DevTools,
        Self::Dialogs,
        Self::Discussion,
        Self::EmptyState,
        Self::ErrorPages,
        Self::Faq,
        Self::Features,
        Self::Files,
        Self::Footer,
        Self::Forms,
        Self::Gallery,
        Self::Hero,
        Self::Kanban,
        Self::LiquidGlass,
        Self::MobileViews,
        Self::Navbar,
        Self::Notifications,
        Self::Onboarding,
        Self::Pricing,
        Self::Profile,
        Self::ReleaseNotes,
        Self::Settings,
        Self::Sidebar,
        Self::Stats,
        Self::Store,
        Self::Tables,
        Self::Testimonials,
        Self::Timeline,
        Self::Workspace,
    ];

    /// Human-readable category heading shown in sidebar and breadcrumbs.
    #[must_use]
    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::About => "About",
            Self::Ai => "AI",
            Self::Articles => "Articles",
            Self::Authentication => "Authentication",
            Self::Banner => "Banner",
            Self::Billing => "Billing",
            Self::Calendar => "Calendar",
            Self::Chat => "Chat",
            Self::CommandMenu => "Command Menu",
            Self::Contact => "Contact",
            Self::Cta => "CTA",
            Self::Dashboard => "Dashboard",
            Self::DeviceMockups => "Device Mockups",
            Self::DevTools => "DevTools",
            Self::Dialogs => "Dialogs",
            Self::Discussion => "Discussion",
            Self::EmptyState => "Empty State",
            Self::ErrorPages => "Error Pages",
            Self::Faq => "FAQ",
            Self::Features => "Features",
            Self::Files => "Files",
            Self::Footer => "Footer",
            Self::Forms => "Forms",
            Self::Gallery => "Gallery",
            Self::Hero => "Hero",
            Self::Kanban => "Kanban",
            Self::LiquidGlass => "Liquid Glass",
            Self::MobileViews => "Mobile & Views",
            Self::Navbar => "Navbar",
            Self::Notifications => "Notifications",
            Self::Onboarding => "Onboarding",
            Self::Pricing => "Pricing",
            Self::Profile => "Profile",
            Self::ReleaseNotes => "Release Notes",
            Self::Settings => "Settings",
            Self::Sidebar => "Sidebar",
            Self::Stats => "Stats",
            Self::Store => "Store",
            Self::Tables => "Tables",
            Self::Testimonials => "Testimonials",
            Self::Timeline => "Timeline",
            Self::Workspace => "Workspace",
        }
    }

    /// Zero-based index into `BlocksState::cats_open`.
    #[must_use]
    pub(crate) const fn index(self) -> usize {
        self as usize
    }
}

/// Complete documentation & discovery entry for one showcase block.
#[derive(Debug, Clone, Copy)]
pub(crate) struct BlockEntry {
    /// Stable block index (`0..MAX_BLOCK_SLOTS`), matching `show_code`, `viewport_mode`, and snippets.
    pub index: usize,
    /// URL-friendly slug (e.g. `"dashboard-01"`, `"sidebar-custom-width"`).
    pub slug: &'static str,
    /// Short sidebar label (e.g. `"Custom Width"`).
    pub short_name: &'static str,
    /// Full display heading on the block detail page.
    pub title: &'static str,
    /// Sidebar & breadcrumb category.
    pub category: BlockCategory,
    /// Optional nested subgroup heading inside the category tree (e.g. `Some("Variants")`).
    pub subgroup: Option<&'static str>,
    /// Concise 1-line summary beneath the detail page title.
    pub summary: &'static str,
    /// Editorial architecture overview rendered in the `Overview` section.
    pub overview: &'static str,
    /// Component slugs used by this block (clickable links to component docs).
    pub widgets: &'static [&'static str],
    /// Block-specific FAQ Q&A entries rendered as a collapsible accordion.
    pub faqs: &'static [(&'static str, &'static str)],
}

/// Reusable theme & Liquid Glass FAQ entry shared across category modules.
pub(crate) const STD_FAQ_THEME: (&str, &str) = (
    "How do I adapt this block to my app's colors and Liquid Glass?",
    "Every surface, border, and text role pulls from your active EayTheme tokens (theme.colors.*, theme.radius.*, theme.space.*). Switching NamedTheme recipes, toggling Light/Dark mode, or enabling Liquid Glass automatically restyles the entire block without modifying layout code.",
);

/// Reusable Native + WASM responsive FAQ entry shared across category modules.
pub(crate) const STD_FAQ_RESPONSIVE: (&str, &str) = (
    "Does this block work on both native desktop and WebAssembly?",
    "Yes. Every eayui block renders through the same wgpu + taffy + cosmic-text GPU pipeline with zero HTML/CSS or platform branches. Use the Desktop, Tablet, and Mobile toolbar icons above to inspect breakpoint reflow live.",
);

/// All interactive showcase blocks sorted by alphabetical category order,
/// preserving exact subgroup order inside each category.
pub(crate) static BLOCKS: LazyLock<Vec<BlockEntry>> = LazyLock::new(|| {
    let mut raw = Vec::with_capacity(96);
    raw.extend_from_slice(super::devtools::ENTRIES);
    raw.extend_from_slice(super::liquid_glass::ENTRIES);
    raw.extend_from_slice(super::dashboard::ENTRIES);
    super::sidebar::collect_entries(&mut raw);
    raw.extend_from_slice(super::auth::ENTRIES);
    raw.extend_from_slice(super::workspace::ENTRIES);
    raw.extend_from_slice(super::finance_ops::ENTRIES);
    raw.extend_from_slice(super::commerce::ENTRIES);
    raw.extend_from_slice(super::media_studio::ENTRIES);
    raw.extend_from_slice(super::mobile_views::ENTRIES);
    raw.extend_from_slice(super::device_mockups::ENTRIES);
    super::timeline::collect_entries(&mut raw);
    super::navbar::collect_entries(&mut raw);
    super::sections::collect_entries(&mut raw);
    super::showcase::collect_entries(&mut raw);
    super::everyday::collect_entries(&mut raw);
    // Stable sort by alphabetical category keeps subgroup & entry order intact per category.
    raw.sort_by_key(|e| e.category.index());
    raw
});

/// Looks up a [`BlockEntry`] by its stable `index`.
#[must_use]
pub(crate) fn find_block_by_index(index: usize) -> Option<&'static BlockEntry> {
    BLOCKS.iter().find(|b| b.index == index)
}

/// Looks up a [`BlockEntry`] by URL slug (e.g. `"dashboard-01"`, `"sidebar-custom-width"`).
#[must_use]
pub(crate) fn find_block_by_slug(slug: &str) -> Option<&'static BlockEntry> {
    BLOCKS
        .iter()
        .find(|b| b.slug.eq_ignore_ascii_case(slug.trim()))
}

/// Returns the position of `index` inside [`BLOCKS`] (for Prev/Next stepping).
#[must_use]
pub(crate) fn block_order_pos(index: usize) -> usize {
    BLOCKS.iter().position(|b| b.index == index).unwrap_or(0)
}

/// Returns `true` when `entry` matches the case-insensitive search `query`.
#[must_use]
pub(crate) fn block_matches_query(entry: &BlockEntry, query: &str) -> bool {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return true;
    }
    entry.title.to_ascii_lowercase().contains(&q)
        || entry.short_name.to_ascii_lowercase().contains(&q)
        || entry.slug.to_ascii_lowercase().contains(&q)
        || entry.category.label().to_ascii_lowercase().contains(&q)
        || entry
            .subgroup
            .is_some_and(|s| s.to_ascii_lowercase().contains(&q))
        || entry.summary.to_ascii_lowercase().contains(&q)
        || entry
            .widgets
            .iter()
            .any(|w| w.to_ascii_lowercase().contains(&q))
}

impl DocsApp {
    /// Renders the interactive showcase block identified by `index` by delegating to its category.
    pub(crate) fn render_block_by_index(
        &self,
        arena: &mut UiArena,
        index: usize,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        self.render_sidebar_block(arena, index, max_w, order)
            .or_else(|| self.render_showcase_block(arena, index, max_w, order))
            .or_else(|| self.render_devtools_block(arena, index, max_w, order))
            .or_else(|| self.render_liquid_glass_block(arena, index, max_w, order))
            .or_else(|| self.render_dashboard_block(arena, index, max_w, order))
            .or_else(|| self.render_auth_block(arena, index, max_w, order))
            .or_else(|| self.render_workspace_block(arena, index, max_w, order))
            .or_else(|| self.render_finance_ops_block(arena, index, max_w, order))
            .or_else(|| self.render_commerce_block(arena, index, max_w, order))
            .or_else(|| self.render_media_studio_block(arena, index, max_w, order))
            .or_else(|| self.render_mobile_views_block(arena, index, max_w, order))
            .or_else(|| self.render_device_mockups_block(arena, index, max_w, order))
            .or_else(|| self.render_timeline_block(arena, index, max_w, order))
            .or_else(|| self.render_navbar_block(arena, index, max_w, order))
            .or_else(|| self.render_sections_block(arena, index, max_w, order))
            .or_else(|| self.render_everyday_block(arena, index, max_w, order))
            .unwrap_or_else(|| self.render_block_review_01(arena, max_w, order))
    }
}
