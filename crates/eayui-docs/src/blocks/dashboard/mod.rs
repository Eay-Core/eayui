//! `Dashboard` category blocks (`dashboard-01`).

pub(crate) mod executive;

use crate::DocsApp;
use crate::blocks::catalog::{BlockCategory, BlockEntry, STD_FAQ_RESPONSIVE, STD_FAQ_THEME};
use eayui_core::{NodeId, UiArena};

/// Catalog entries for all `Dashboard` showcase blocks.
pub(crate) const ENTRIES: &[BlockEntry] = &[BlockEntry {
    index: 0,
    slug: "dashboard-01",
    short_name: "Executive Dashboard",
    title: "SaaS Executive Dashboard",
    category: BlockCategory::Dashboard,
    subgroup: "Business overview",
    summary: "Collapsible AppShell sidebar, KPI metric tiles, interactive Area Chart with time ranges, and filterable DataTable.",
    overview: "A flagship SaaS command center modeled on modern analytics dashboards. Pairs a collapsible workspace sidebar with 4 KPI cards, a multi-series GPU Area Chart supporting 3m/30d/7d range switches and live hover tooltips, and a status-filterable DataTable. On Tablet and Mobile viewports the sidebar collapses cleanly so metrics and charts stay full-width.",
    widgets: &["app-shell", "chart", "data-table", "card"],
    faqs: &[
        (
            "How do I toggle hover tooltips on the Area Chart?",
            "Charts read arena.chart_tooltips_enabled or per-chart .tooltip_indicator(...) settings. Hover any data point for smooth SDF crosshairs and formatted value callouts.",
        ),
        STD_FAQ_THEME,
        STD_FAQ_RESPONSIVE,
    ],
}];

impl DocsApp {
    /// Dispatches rendering for `Dashboard` category blocks.
    pub(crate) fn render_dashboard_block(
        &self,
        arena: &mut UiArena,
        index: usize,
        max_w: f32,
        order: usize,
    ) -> Option<NodeId> {
        match index {
            0 => Some(self.render_block_dashboard_01(arena, max_w, order)),
            _ => None,
        }
    }
}
