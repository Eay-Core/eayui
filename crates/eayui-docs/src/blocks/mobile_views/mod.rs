//! `Mobile & Views` category blocks: `media-feed-01`, `inbox-01`, `onboarding-01`, and `priority-01`.

pub(crate) mod feed_inbox_onboard;
pub(crate) mod priority;

use crate::DocsApp;
use crate::blocks::catalog::{BlockCategory, BlockEntry, STD_FAQ_RESPONSIVE, STD_FAQ_THEME};
use eayui_core::{NodeId, UiArena};

/// Catalog entries for all `Mobile & Views` showcase blocks.
pub(crate) const ENTRIES: &[BlockEntry] = &[
    BlockEntry {
        index: 9,
        slug: "media-feed-01",
        short_name: "Media Discovery Feed",
        title: "Media Discovery Feed",
        category: BlockCategory::MobileViews,
        subgroup: "Feeds",
        summary: "Collapsible SliverAppBar, category filter pills, MasonryGrid cards, and bookmark toggles.",
        overview: "Brings Flutter-inspired mobile scroll choreography to pure Rust. Scroll the feed to collapse the SliverAppBar hero, filter cards by topic, and toggle bookmarks with crisp micro-interactions.",
        widgets: &["sliver-app-bar", "masonry-grid", "badge", "button"],
        faqs: &[
            (
                "How does SliverAppBar react to scrolling?",
                "Bind SliverAppBar to the same ScrollId as your feed container; it reads arena.visual_scroll_offset(scroll_id) to interpolate header height smoothly.",
            ),
            STD_FAQ_THEME,
            STD_FAQ_RESPONSIVE,
        ],
    },
    BlockEntry {
        index: 10,
        slug: "inbox-01",
        short_name: "Smart Triage Inbox",
        title: "Smart Triage Inbox",
        category: BlockCategory::MobileViews,
        subgroup: "Inboxes",
        summary: "Mobile-first triage inbox with RefreshIndicator, swipe/quick Archive & Delete actions, and BottomNavBar.",
        overview: "Models a responsive email or notification client featuring pull-to-refresh feedback, per-row archive/delete actions with restore, unread counts, and a bottom tab bar.",
        widgets: &[
            "refresh-indicator",
            "bottom-nav-bar",
            "swipe-actions",
            "badge",
        ],
        faqs: &[
            (
                "Can I reuse BottomNavBar across mobile and tablet?",
                "Yes. Pair BottomNavBar on compact viewports (arena.is_compact()) with NavigationRail or Sidebar on desktop.",
            ),
            STD_FAQ_THEME,
            STD_FAQ_RESPONSIVE,
        ],
    },
    BlockEntry {
        index: 11,
        slug: "onboarding-01",
        short_name: "Onboarding Wizard",
        title: "Product Onboarding Wizard",
        category: BlockCategory::Onboarding,
        subgroup: "Step by step",
        summary: "Multi-step PageView carousel with interactive TagInput interest chips and expandable FloatingActionButton.",
        overview: "Guides new users through workspace setup across 3 stepped slides with dot indicators, removable/suggested topic tags via TagInput, and a quick-action FAB overlay.",
        widgets: &["page-view", "tag-input", "fab", "stepper"],
        faqs: &[
            (
                "How do suggested tags get added without duplicates?",
                "Use the add_unique_tag(&mut tags, tag, max) helper from eayui_components to enforce uniqueness and cap limits cleanly.",
            ),
            STD_FAQ_THEME,
            STD_FAQ_RESPONSIVE,
        ],
    },
    BlockEntry {
        index: 12,
        slug: "priority-01",
        short_name: "Priority Sprint Queue",
        title: "Priority Sprint Queue",
        category: BlockCategory::Kanban,
        subgroup: "Priority lists",
        summary: "Adaptive NavigationRail paired with ReorderableListView priority queue and collapsible ExpansionTiles.",
        overview: "Demonstrates adaptive desktop/mobile navigation alongside an interactive priority list where items reorder cleanly up/down and expand inline for implementation details.",
        widgets: &[
            "navigation-rail",
            "reorderable-list",
            "expansion-tile",
            "badge",
        ],
        faqs: &[
            (
                "How does NavigationRail expand into full labels?",
                "Toggle .extended(bool) on NavigationRail to smoothly transition between compact icon-only rail and labeled navigation.",
            ),
            STD_FAQ_THEME,
            STD_FAQ_RESPONSIVE,
        ],
    },
];

impl DocsApp {
    /// Dispatches rendering for `Mobile & Views` category blocks.
    pub(crate) fn render_mobile_views_block(
        &self,
        arena: &mut UiArena,
        index: usize,
        max_w: f32,
        order: usize,
    ) -> Option<NodeId> {
        match index {
            9 => Some(self.render_block_media_feed_01(arena, max_w, order)),
            10 => Some(self.render_block_inbox_01(arena, max_w, order)),
            11 => Some(self.render_block_onboarding_01(arena, max_w, order)),
            12 => Some(self.render_block_priority_01(arena, max_w, order)),
            _ => None,
        }
    }
}
