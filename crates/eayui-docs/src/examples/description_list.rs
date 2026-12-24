use crate::DocsApp;
use crate::anchors::{
    ANCHOR_DESCRIPTION_BESIDE, ANCHOR_DESCRIPTION_LAYOUT, ANCHOR_DESCRIPTION_SPAN,
};
use eayui_components::{DescriptionItem, DescriptionList, ui};
use eayui_core::{NodeId, UiArena};

impl DocsApp {
    pub(super) fn examples_description_list(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;

        // 1. Layout
        let layout_demo = ui!(arena, t =>
            DescriptionList(
                [
                    DescriptionItem::new("Order", "#1042"),
                    DescriptionItem::new("Placed", "Dec 21, 2026"),
                    DescriptionItem::new("Customer", "Ada Lovelace"),
                    DescriptionItem::new("Email", "ada@example.com"),
                ],
                columns: 2,
            )
        );
        let sec_layout = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_DESCRIPTION_LAYOUT,
                child: self.example_frame(
                    arena,
                    "Two columns",
                    "Labels sit above values. The grid drops to one column on compact windows.",
                    layout_demo,
                ),
            )
        );

        // 2. Spans and placeholder
        let span_demo = ui!(arena, t =>
            DescriptionList(
                [
                    DescriptionItem::new("Order", "#1042"),
                    DescriptionItem::missing("Phone"),
                    DescriptionItem::new("Address", "1 Main St, Springfield").span(2),
                    DescriptionItem::new("Notes", "Leave at the front desk"),
                ],
                columns: 2,
                placeholder: "Not provided",
            )
        );
        let sec_span = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_DESCRIPTION_SPAN,
                child: self.example_frame(
                    arena,
                    "Spans & placeholder",
                    "An item can span several columns. Items without a value show the placeholder.",
                    span_demo,
                ),
            )
        );

        // 3. Beside and bordered
        let beside_demo = ui!(arena, t =>
            DescriptionList(
                [
                    DescriptionItem::new("Plan", "Team, annual"),
                    DescriptionItem::new("Seats", "12"),
                    DescriptionItem::new("Renews", "Jan 14, 2027"),
                    DescriptionItem::new("Billing", "Card ending 4242"),
                ],
                columns: 1,
                labels_beside: true,
                bordered: true,
                compact: true,
            )
        );
        let sec_beside = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_DESCRIPTION_BESIDE,
                child: self.example_frame(
                    arena,
                    "Beside & bordered",
                    "Fixed-width labels beside values, an outline, row separators, and the compact size.",
                    beside_demo,
                ),
            )
        );

        vec![sec_layout, sec_span, sec_beside]
    }
}
