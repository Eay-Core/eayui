//! `Finance & Ops` category blocks: `analytics-01`, `checkout-01`, and `data-ops-01`.

pub(crate) mod analytics;
pub(crate) mod checkout_ops;

use crate::DocsApp;
use crate::blocks::catalog::{BlockCategory, BlockEntry, STD_FAQ_RESPONSIVE, STD_FAQ_THEME};
use eayui_core::{NodeId, UiArena};

/// Catalog entries for all `Finance & Ops` showcase blocks.
pub(crate) const ENTRIES: &[BlockEntry] = &[
    BlockEntry {
        index: 20,
        slug: "analytics-01",
        short_name: "Revenue Query Console",
        title: "Revenue & Query Console",
        category: BlockCategory::Tables,
        subgroup: "Query consoles",
        summary: "Visual AND/OR QueryBuilder wired live to KPI Sparkline cards, SQL WHERE exporter, and reactive DataTable.",
        overview: "Built for BI dashboards, customer segmentation, and revenue operations. Add, toggle, or cycle comparison operators inside QueryBuilder to filter customer rows live, watch MRR/Seat/Active KPI Sparklines recompute instantly, and copy the generated SQL WHERE clause in one click.",
        widgets: &["query-builder", "sparkline", "data-table", "badge"],
        faqs: &[
            (
                "How does QueryBuilder generate SQL?",
                "Call format_query_sql(combinator, &rules) from eayui_components to turn your active rule list into a formatted SQL WHERE predicate ready for clipboard or backend dispatch.",
            ),
            STD_FAQ_THEME,
            STD_FAQ_RESPONSIVE,
        ],
    },
    BlockEntry {
        index: 16,
        slug: "checkout-01",
        short_name: "Checkout & Sign-Off",
        title: "Multi-Currency Checkout & Contract Sign-Off",
        category: BlockCategory::Billing,
        subgroup: "Checkout",
        summary: "Locale-aware CurrencyInput and PhoneInput synced with a live QrCode invoice and SignaturePad approval.",
        overview: "Brings together fintech inputs and digital sign-off in a single responsive flow. Switch currencies (`USD`, `EUR`, `GBP`, `JPY`), pick quick invoice amounts, scan the live SDF-rendered QrCode, and capture approval via SignaturePad.",
        widgets: &["currency-input", "phone-input", "qr-code", "signature-pad"],
        faqs: &[
            (
                "Is the QrCode rendered natively without external SVG/PNG assets?",
                "Yes. eayui's QrCode computes the Reed-Solomon matrix in pure Rust and draws crisp GPU rectangles directly into the UiArena.",
            ),
            STD_FAQ_THEME,
            STD_FAQ_RESPONSIVE,
        ],
    },
    BlockEntry {
        index: 17,
        slug: "data-ops-01",
        short_name: "Spreadsheet & Gantt",
        title: "Data Ops, Spreadsheet & Release Gantt",
        category: BlockCategory::Tables,
        subgroup: "Spreadsheets",
        summary: "Formula-evaluating Spreadsheet, auto-parsed CsvViewer, and interactive GanttBoard milestone timeline.",
        overview: "Switch seamlessly between an editable formula Spreadsheet, structured CsvViewer, and milestone GanttBoard inside one operations hub. Ideal for release management, supply-chain planners, and financial modeling tools.",
        widgets: &["spreadsheet", "csv-viewer", "gantt-board", "tabs"],
        faqs: &[
            (
                "Does Spreadsheet evaluate formulas automatically?",
                "Yes. Built-in SUM/AVG/arithmetic evaluators compute dependent cells and display formatted values alongside formula inspection.",
            ),
            STD_FAQ_THEME,
            STD_FAQ_RESPONSIVE,
        ],
    },
];

impl DocsApp {
    /// Dispatches rendering for `Finance & Ops` category blocks.
    pub(crate) fn render_finance_ops_block(
        &self,
        arena: &mut UiArena,
        index: usize,
        max_w: f32,
        order: usize,
    ) -> Option<NodeId> {
        match index {
            16 => Some(self.render_block_checkout_01(arena, max_w, order)),
            17 => Some(self.render_block_data_ops_01(arena, max_w, order)),
            20 => Some(self.render_block_analytics_01(arena, max_w, order)),
            _ => None,
        }
    }
}
