//! Central `/blocks` catalog registry aggregating entries from every category module
//! across alphabetical categories (every category shipping >= 2 interactive blocks).

use super::navbar::key;
use crate::DocsApp;
use eayui_core::{NodeId, UiArena};
use std::sync::LazyLock;

/// Alphabetical category groups displayed in the `/blocks` explorer sidebar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum BlockCategory {
    About,
    Account,
    Ai,
    Articles,
    Authentication,
    Awards,
    Banner,
    Billing,
    Calendar,
    Careers,
    Carousel,
    Chat,
    Checkout,
    CommandMenu,
    Comparison,
    Contact,
    Crud,
    Cta,
    Dashboard,
    DeviceMockups,
    DevTools,
    Dialogs,
    Discussion,
    EmptyState,
    ErrorPages,
    Events,
    Faq,
    Features,
    Files,
    Footer,
    Forms,
    Gallery,
    Hero,
    Integration,
    Invoices,
    Kanban,
    LiquidGlass,
    Logos,
    Map,
    MobileViews,
    Monitoring,
    Music,
    Navbar,
    Newsletter,
    Notifications,
    Onboarding,
    Pricing,
    Process,
    ProductCards,
    Profile,
    Referral,
    ReleaseNotes,
    Reviews,
    Search,
    Settings,
    Sidebar,
    Skeleton,
    Stats,
    Stepper,
    Store,
    Success,
    Tables,
    Team,
    Testimonials,
    Timeline,
    TodoList,
    Video,
    Web3,
    Workspace,
}

impl BlockCategory {
    /// All block categories in strict alphabetical sidebar display order.
    pub(crate) const ALL: [Self; 69] = [
        Self::About,
        Self::Account,
        Self::Ai,
        Self::Articles,
        Self::Authentication,
        Self::Awards,
        Self::Banner,
        Self::Billing,
        Self::Calendar,
        Self::Careers,
        Self::Carousel,
        Self::Chat,
        Self::Checkout,
        Self::CommandMenu,
        Self::Comparison,
        Self::Contact,
        Self::Crud,
        Self::Cta,
        Self::Dashboard,
        Self::DeviceMockups,
        Self::DevTools,
        Self::Dialogs,
        Self::Discussion,
        Self::EmptyState,
        Self::ErrorPages,
        Self::Events,
        Self::Faq,
        Self::Features,
        Self::Files,
        Self::Footer,
        Self::Forms,
        Self::Gallery,
        Self::Hero,
        Self::Integration,
        Self::Invoices,
        Self::Kanban,
        Self::LiquidGlass,
        Self::Logos,
        Self::Map,
        Self::MobileViews,
        Self::Monitoring,
        Self::Music,
        Self::Navbar,
        Self::Newsletter,
        Self::Notifications,
        Self::Onboarding,
        Self::Pricing,
        Self::Process,
        Self::ProductCards,
        Self::Profile,
        Self::Referral,
        Self::ReleaseNotes,
        Self::Reviews,
        Self::Search,
        Self::Settings,
        Self::Sidebar,
        Self::Skeleton,
        Self::Stats,
        Self::Stepper,
        Self::Store,
        Self::Success,
        Self::Tables,
        Self::Team,
        Self::Testimonials,
        Self::Timeline,
        Self::TodoList,
        Self::Video,
        Self::Web3,
        Self::Workspace,
    ];

    /// Human-readable category heading shown in sidebar and breadcrumbs.
    #[must_use]
    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::About => "About",
            Self::Account => "Account",
            Self::Ai => "AI",
            Self::Articles => "Articles",
            Self::Authentication => "Authentication",
            Self::Awards => "Awards",
            Self::Banner => "Banner",
            Self::Billing => "Billing",
            Self::Calendar => "Calendar",
            Self::Careers => "Careers",
            Self::Carousel => "Carousel",
            Self::Chat => "Chat",
            Self::Checkout => "Checkout",
            Self::CommandMenu => "Command Menu",
            Self::Comparison => "Comparison",
            Self::Contact => "Contact",
            Self::Crud => "CRUD",
            Self::Cta => "CTA",
            Self::Dashboard => "Dashboard",
            Self::DeviceMockups => "Device Mockups",
            Self::DevTools => "DevTools",
            Self::Dialogs => "Dialogs",
            Self::Discussion => "Discussion",
            Self::EmptyState => "Empty State",
            Self::ErrorPages => "Error Pages",
            Self::Events => "Events",
            Self::Faq => "FAQ",
            Self::Features => "Features",
            Self::Files => "Files",
            Self::Footer => "Footer",
            Self::Forms => "Forms",
            Self::Gallery => "Gallery",
            Self::Hero => "Hero",
            Self::Integration => "Integration",
            Self::Invoices => "Invoices",
            Self::Kanban => "Kanban",
            Self::LiquidGlass => "Liquid Glass",
            Self::Logos => "Logos",
            Self::Map => "Map",
            Self::MobileViews => "Mobile & Views",
            Self::Monitoring => "Monitoring",
            Self::Music => "Music",
            Self::Navbar => "Navbar",
            Self::Newsletter => "Newsletter",
            Self::Notifications => "Notifications",
            Self::Onboarding => "Onboarding",
            Self::Pricing => "Pricing",
            Self::Process => "Process",
            Self::ProductCards => "Product Cards",
            Self::Profile => "Profile",
            Self::Referral => "Referral",
            Self::ReleaseNotes => "Release Notes",
            Self::Reviews => "Reviews",
            Self::Search => "Search",
            Self::Settings => "Settings",
            Self::Sidebar => "Sidebar",
            Self::Skeleton => "Skeleton",
            Self::Stats => "Stats",
            Self::Stepper => "Stepper",
            Self::Store => "Store",
            Self::Success => "Success",
            Self::Tables => "Tables",
            Self::Team => "Team",
            Self::Testimonials => "Testimonials",
            Self::Timeline => "Timeline",
            Self::TodoList => "Todo List",
            Self::Video => "Video",
            Self::Web3 => "Web3",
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
    /// Stable block index (`0..MAX_BLOCK_SLOTS`), matching `show_code` and `viewport_mode`.
    pub index: usize,
    /// URL-friendly slug (e.g. `"dashboard-01"`, `"sidebar-custom-width"`).
    pub slug: &'static str,
    /// Short sidebar label (e.g. `"Custom Width"`).
    pub short_name: &'static str,
    /// Full display heading on the block detail page.
    pub title: &'static str,
    /// Sidebar & breadcrumb category.
    pub category: BlockCategory,
    /// Sub-category inside the category (e.g. `"Variants"`).
    pub subgroup: &'static str,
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

/// All interactive showcase blocks by alphabetical category, then by subgroup. Subgroups, and
/// the blocks in them, keep the order they are listed in.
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
    super::timeline::collect_entries(&mut raw);
    super::navbar::collect_entries(&mut raw);
    super::sections::collect_entries(&mut raw);
    super::showcase::collect_entries(&mut raw);
    super::everyday::collect_entries(&mut raw);
    let mut groups: Vec<(BlockCategory, &str)> = Vec::new();
    for e in &raw {
        if !groups.contains(&(e.category, e.subgroup)) {
            groups.push((e.category, e.subgroup));
        }
    }
    raw.sort_by_cached_key(|e| {
        let group = groups.iter().position(|g| *g == (e.category, e.subgroup));
        (e.category.index(), group)
    });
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
        || entry.subgroup.to_ascii_lowercase().contains(&q)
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
        if self.blocks.reset.get() == Some(index) {
            self.blocks.reset.set(None);
            arena.forget_auto_state(key(index, 0)..key(index + 1, 0));
            if (100..=169).contains(&index) {
                // The timelines have keys of their own.
                arena.forget_auto_state(0x711E_0100..0x711E_2000);
            }
        }
        if index == 19 {
            // The glass desktop has no storage; its sliders start where this site left them.
            super::Tune::read(arena);
        }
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
            .or_else(|| self.render_timeline_block(arena, index, max_w, order))
            .or_else(|| self.render_navbar_block(arena, index, max_w, order))
            .or_else(|| self.render_sections_block(arena, index, max_w, order))
            .or_else(|| self.render_everyday_block(arena, index, max_w, order))
            .unwrap_or_else(|| self.render_block_review_01(arena, max_w, order))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_of_a_subgroup_sit_together() {
        let runs = BLOCKS.chunk_by(|a, b| (a.category, a.subgroup) == (b.category, b.subgroup));
        let mut seen = Vec::new();
        for run in runs {
            let group = (run[0].category, run[0].subgroup);
            assert!(
                !group.1.is_empty() && !seen.contains(&group),
                "{}",
                run[0].slug
            );
            seen.push(group);
        }
    }
}
