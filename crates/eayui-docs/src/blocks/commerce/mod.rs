//! `Commerce` category blocks: `pricing-01`, `booking-01`, and `footer-01`.

pub(crate) mod footer;
pub(crate) mod pricing_booking;

use crate::DocsApp;
use crate::blocks::catalog::{BlockCategory, BlockEntry, STD_FAQ_RESPONSIVE, STD_FAQ_THEME};
use eayui_core::{NodeId, UiArena};

/// Catalog entries for all `Commerce` showcase blocks.
pub(crate) const ENTRIES: &[BlockEntry] = &[
    BlockEntry {
        index: 6,
        slug: "pricing-01",
        short_name: "SaaS Pricing Matrix",
        title: "SaaS Pricing & Billing Matrix",
        category: BlockCategory::Pricing,
        subgroup: Some("Plans and tiers"),
        summary: "Monthly/Annual toggle with smooth spring-interpolated price counters, feature checklists, and plan selection.",
        overview: "Three-tier SaaS pricing layout where toggling Monthly vs. Annual smoothly animates every price readout with spring physics. Highlights the recommended tier with subtle accent framing and collapses cleanly across breakpoints.",
        widgets: &["switch", "card", "badge", "button"],
        faqs: &[
            (
                "How are the price numbers smoothly animated on billing toggle?",
                "Use arena.animate_spring(key, target_price) and format the interpolated f32 directly in your heading label for silky 120 FPS roll transitions.",
            ),
            STD_FAQ_THEME,
            STD_FAQ_RESPONSIVE,
        ],
    },
    BlockEntry {
        index: 7,
        slug: "booking-01",
        short_name: "Meeting Scheduler",
        title: "Calendar & Meeting Scheduler",
        category: BlockCategory::Calendar,
        subgroup: None,
        summary: "Interactive Calendar with booked-day indicators, selectable time slots, and live reservation confirmation.",
        overview: "A Cal.com-inspired booking card pairing eayui's pure-Rust Calendar (with month navigation and disabled/booked day markers) with an available time-slot picker and instant confirmation banner.",
        widgets: &["calendar", "button", "badge", "card"],
        faqs: &[
            (
                "Can I localize months or show booked dates?",
                "Calendar supports booked_days slices, custom week starts, range selection, and full Persian/Jalali or Gregorian date systems.",
            ),
            STD_FAQ_THEME,
            STD_FAQ_RESPONSIVE,
        ],
    },
    BlockEntry {
        index: 8,
        slug: "footer-01",
        short_name: "SaaS Footer",
        title: "Multi-Column SaaS Footer",
        category: BlockCategory::Footer,
        subgroup: Some("Sitemaps"),
        summary: "Responsive 4-column application footer that gracefully collapses across Desktop, Tablet, and Mobile viewports.",
        overview: "Uses LayoutGrid::responsive to align brand identity, product links, documentation resources, and legal meta cleanly across 4, 2, or 1 columns depending on viewport width.",
        widgets: &["layout-grid", "separator", "badge", "button"],
        faqs: &[
            (
                "How does LayoutGrid decide when to drop columns?",
                "Pass LayoutGrid::responsive(avail_w, min_col_w, max_cols, items) or .breakpoints(Responsive::new(...)) for exact mobile-first column control.",
            ),
            STD_FAQ_THEME,
            STD_FAQ_RESPONSIVE,
        ],
    },
];

impl DocsApp {
    /// Dispatches rendering for `Commerce` category blocks.
    pub(crate) fn render_commerce_block(
        &self,
        arena: &mut UiArena,
        index: usize,
        max_w: f32,
        order: usize,
    ) -> Option<NodeId> {
        match index {
            6 => Some(self.render_block_pricing_01(arena, max_w, order)),
            7 => Some(self.render_block_booking_01(arena, max_w, order)),
            8 => Some(self.render_block_footer_01(arena, max_w, order)),
            _ => None,
        }
    }
}
