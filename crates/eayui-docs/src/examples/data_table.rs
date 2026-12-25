use crate::DocsApp;
use crate::anchors::{
    ANCHOR_DT_FORMATTING, ANCHOR_DT_PAGINATION, ANCHOR_DT_REORDER, ANCHOR_DT_RTL, ANCHOR_DT_STICKY,
    ANCHOR_DT_VISIBILITY,
};
use crate::previews::{SCROLL_PREVIEW_TABLE_FIXED, SCROLL_PREVIEW_TABLE_STICKY};
use eayui_components::{
    ColumnAlign, DataTable, SortDirection, TableColumn, TableDirection, TableRow, ui,
};
use eayui_core::{NodeId, UiArena};

impl DocsApp {
    pub(super) fn examples_data_table(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        // 1. Sticky Header & Fixed-Height Scroll
        let scroll_rows = [
            ("INV-101", "Success", "ken99@example.com", "$316.00"),
            ("INV-102", "Success", "abe45@example.com", "$242.00"),
            ("INV-103", "Pending", "monserrat44@example.com", "$837.00"),
            ("INV-104", "Success", "silas22@example.com", "$874.00"),
            ("INV-105", "Failed", "carmella@example.com", "$721.00"),
            ("INV-106", "Success", "devon88@example.com", "$490.00"),
            ("INV-107", "Pending", "nina.r@example.com", "$185.00"),
            ("INV-108", "Success", "tariq@example.com", "$640.00"),
        ];

        let sticky_stack = ui!(arena, t =>
            Column(
                w_full,
                gap: t.space.md,
                children: [
                    Column(
                        w_full,
                        gap: 4.0,
                        children: [
                            Text(
                                "Sticky Header — scroll with mouse wheel; header stays pinned at top",
                                color: c.text_muted,
                                size: t.type_scale.caption,
                            ),
                            DataTable(
                                [
                                    TableColumn::new("Invoice").width(90.0),
                                    TableColumn::new("Status")
                                        .width(84.0)
                                        .align(ColumnAlign::Center),
                                    TableColumn::new("Customer"),
                                    TableColumn::new("Amount")
                                        .width(92.0)
                                        .align(ColumnAlign::Right),
                                ],
                                scroll_rows.iter().map(|&(a, b, d, e)| TableRow::new([a, b, d, e])),
                                compact: true,
                                sticky_header: (148.0, SCROLL_PREVIEW_TABLE_STICKY),
                            ),
                        ],
                    ),
                    Column(
                        w_full,
                        gap: 4.0,
                        children: [
                            Text(
                                "Fixed Height — header and rows scroll together inside a bounded 148px viewport",
                                color: c.text_muted,
                                size: t.type_scale.caption,
                            ),
                            DataTable(
                                [
                                    TableColumn::new("Invoice").width(90.0),
                                    TableColumn::new("Status")
                                        .width(84.0)
                                        .align(ColumnAlign::Center),
                                    TableColumn::new("Customer"),
                                    TableColumn::new("Amount")
                                        .width(92.0)
                                        .align(ColumnAlign::Right),
                                ],
                                scroll_rows.iter().map(|&(a, b, d, e)| TableRow::new([a, b, d, e])),
                                compact: true,
                                fixed_height: (148.0, SCROLL_PREVIEW_TABLE_FIXED),
                            ),
                        ],
                    ),
                ],
            )
        );

        let sec_sticky = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_DT_STICKY,
                child: self.example_frame(
                    arena,
                    "Sticky Header & Fixed-Height Scroll",
                    "Use .sticky_header(height, scroll_id) to pin column headers during vertical scroll, or .fixed_height(height, scroll_id) to scroll the entire grid.",
                    sticky_stack,
                ),
            )
        );

        // 2. Drag & Drop Row & Column Reordering (zero arrows, live GPU drag highlight)
        let reorder_meta = [
            ("ID", Some(88.0), ColumnAlign::Left),
            ("Status", Some(84.0), ColumnAlign::Center),
            ("Email", None, ColumnAlign::Left),
            ("Amount", Some(88.0), ColumnAlign::Right),
        ];
        let reorder_data = [
            ("m5gr84i9", "Success", "ken99@example.com", "$316.00"),
            ("3u1reuv4", "Success", "abe45@example.com", "$242.00"),
            ("derv1ws0", "Pending", "monserrat44@example.com", "$837.00"),
            ("5kma53ae", "Success", "silas22@example.com", "$874.00"),
            ("bhqecj4p", "Failed", "carmella@example.com", "$721.00"),
            ("9x4p2k7m", "Success", "devon88@example.com", "$490.00"),
        ];
        let reorder_cols = self.preview.table_col_order.iter().map(|&cid| {
            let (title, w, align) = reorder_meta[cid];
            let mut col = TableColumn::new(title).align(align);
            if let Some(px) = w {
                col = col.width(px);
            }
            col
        });
        let reorder_rows = self.preview.table_row_order[..6].iter().map(|&rid| {
            let (a, b, d, e) = reorder_data[rid % reorder_data.len()];
            let base = [a, b, d, e];
            TableRow::new([
                base[self.preview.table_col_order[0]],
                base[self.preview.table_col_order[1]],
                base[self.preview.table_col_order[2]],
                base[self.preview.table_col_order[3]],
            ])
        });
        let reorder_wrap = ui!(arena, t =>
            Container(
                w_full,
                child: DataTable(
                    reorder_cols,
                    reorder_rows,
                    row_drag: (
                        crate::Msg::Preview(crate::PreviewMsg::TableExRowDrag),
                        self.preview.table_drag_row_visual,
                    ),
                    col_drag: (
                        crate::Msg::Preview(crate::PreviewMsg::TableExColDrag),
                        self.preview.table_drag_col_visual,
                    ),
                    compact: true,
                ),
            )
        );
        let sec_reorder = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_DT_REORDER,
                child: self.example_frame(
                    arena,
                    "Drag & Drop Reordering",
                    "Press and drag vertically on the leading 6-dot GPU grip rail to reorder rows, or drag any column header horizontally to reorder columns — no arrow buttons needed.",
                    reorder_wrap,
                ),
            )
        );

        // 3. Rich Object Cells, Column Visibility & Inline Row Actions
        let build_member_obj = |arena: &mut UiArena, name: &str, handle: &str| {
            ui!(arena, t =>
                Row(
                    items_center,
                    gap: 8.0,
                    children: [
                        eayui_components::Avatar::new(name).size(eayui_components::ControlSize::Sm),
                        Column(
                            children: [
                                Text(name, color: c.text, size: t.type_scale.small, weight: Medium),
                                Text(handle, color: c.text_muted, size: 11.0),
                            ],
                        ),
                    ],
                )
            )
        };
        let build_inline_act = |arena: &mut UiArena, row_idx: u64| {
            eayui_components::Button::new("Inspect")
                .variant(eayui_components::ButtonVariant::Outline)
                .size(eayui_components::ControlSize::Sm)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::TableRowAction(
                    row_idx as usize,
                )))
                .build(arena, t)
        };
        let m0 = build_member_obj(arena, "Nadia Kusuma", "@nadia");
        let b0 = eayui_components::Badge::new("Paid")
            .tone(eayui_components::BadgeTone::Success)
            .build(arena, t);
        let a0 = build_inline_act(arena, 0);
        let m1 = build_member_obj(arena, "Raka Pratama", "@raka");
        let b1 = eayui_components::Badge::new("Pending")
            .tone(eayui_components::BadgeTone::Warning)
            .build(arena, t);
        let a1 = build_inline_act(arena, 1);
        let m2 = build_member_obj(arena, "Clara Lindqvist", "@clara");
        let b2 = eayui_components::Badge::new("Paid")
            .tone(eayui_components::BadgeTone::Success)
            .build(arena, t);
        let a2 = build_inline_act(arena, 2);
        let vis_wrap = ui!(arena, t =>
            Container(
                w_full,
                child: DataTable(
                    [
                        TableColumn::new("Member"),
                        TableColumn::new("Gateway").width(96.0).visible(false),
                        TableColumn::new("Status")
                            .width(96.0)
                            .align(ColumnAlign::Center),
                        TableColumn::new("Amount")
                            .width(96.0)
                            .align(ColumnAlign::Right),
                    ],
                    [
                        TableRow::new([
                            eayui_components::TableCell::node(m0, "Nadia Kusuma"),
                            eayui_components::TableCell::text("Stripe"),
                            eayui_components::TableCell::node(b0, "Paid"),
                            eayui_components::TableCell::text("$316.00"),
                        ])
                        .action_node(a0),
                        TableRow::new([
                            eayui_components::TableCell::node(m1, "Raka Pratama"),
                            eayui_components::TableCell::text("Stripe"),
                            eayui_components::TableCell::node(b1, "Pending"),
                            eayui_components::TableCell::text("$242.00"),
                        ])
                        .action_node(a1),
                        TableRow::new([
                            eayui_components::TableCell::node(m2, "Clara Lindqvist"),
                            eayui_components::TableCell::text("Adyen"),
                            eayui_components::TableCell::node(b2, "Paid"),
                            eayui_components::TableCell::text("$837.00"),
                        ])
                        .action_node(a2),
                    ],
                    action_col_width: 104.0,
                ),
            )
        );
        let sec_vis = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_DT_VISIBILITY,
                child: self.example_frame(
                    arena,
                    "Rich Object Cells, Column Visibility & Inline Actions",
                    "Pass TableCell::node(widget, sort_key) to render structured objects (avatars, badges, meters) while preserving sorting/filtering, hide columns with .visible(false), and attach clear inline buttons via .action_node(...).",
                    vis_wrap,
                ),
            )
        );

        let fmt_stack = ui!(arena, t =>
            Column(
                w_full,
                gap: t.space.md,
                children: [
                    // 4. Cell Formatting, Sorting & Empty State
                    DataTable(
                        [
                            TableColumn::new("Status").width(92.0),
                            TableColumn::new("Email"),
                            TableColumn::new("Amount (USD)")
                                .width(120.0)
                                .align(ColumnAlign::Right),
                        ],
                        [
                            TableRow::new(["Success", "silas22@example.com", "$874.00"]),
                            TableRow::new(["Pending", "monserrat44@example.com", "$837.00"]),
                            TableRow::new(["Failed", "carmella@example.com", "$721.00"]),
                        ],
                        sort: (2, SortDirection::Desc),
                        compact: true,
                    ),
                    DataTable(
                        [
                            TableColumn::new("Invoice").width(110.0),
                            TableColumn::new("Status"),
                            TableColumn::new("Amount")
                                .width(96.0)
                                .align(ColumnAlign::Right),
                        ],
                        Vec::<TableRow<'_>>::new(),
                        empty_message: "No results.",
                    ),
                ],
            )
        );

        let sec_fmt = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_DT_FORMATTING,
                child: self.example_frame(
                    arena,
                    "Cell Formatting, Numeric Sorting & Empty State",
                    "Right-aligned currency columns automatically sort numerically (handling $ and commas) and gracefully render an empty state when filtered to zero rows.",
                    fmt_stack,
                ),
            )
        );

        // 5. RTL Support (clean Latin labels — zero missing glyph boxes)
        let rtl_tbl = ui!(arena, t =>
            DataTable(
                [
                    TableColumn::new("Invoice").width(96.0),
                    TableColumn::new("Status")
                        .width(88.0)
                        .align(ColumnAlign::Center),
                    TableColumn::new("Email"),
                    TableColumn::new("Amount")
                        .width(96.0)
                        .align(ColumnAlign::Right),
                ],
                [
                    TableRow::new(["INV-001", "Paid", "ken99@example.com", "$316.00"])
                        .selected(true)
                        .row_action(crate::Msg::Preview(crate::PreviewMsg::TableRowAction(0))),
                    TableRow::new(["INV-002", "Pending", "abe45@example.com", "$242.00"])
                        .row_action(crate::Msg::Preview(crate::PreviewMsg::TableRowAction(1))),
                    TableRow::new(["INV-003", "Paid", "silas22@example.com", "$874.00"])
                        .row_action(crate::Msg::Preview(crate::PreviewMsg::TableRowAction(2))),
                ],
                selectable_indeterminate: (false, true, eayui_core::Action::from_id(0)),
                direction: TableDirection::Rtl,
                compact: true,
            )
        );

        let rtl_wrap = ui!(arena, t => Container(w_full, child: rtl_tbl));
        let sec_rtl = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_DT_RTL,
                child: self.example_frame(
                    arena,
                    "RTL Support",
                    "Setting .direction(TableDirection::Rtl) mirrors column order, moves selection checkboxes to the right edge, flips action triggers to the left, and inverts alignment.",
                    rtl_wrap,
                ),
            )
        );

        // Pagination: built-in footer and an external Ellipsis Pagination
        let pg = &self.preview.pagination;
        let footer = crate::previews::pagination_demo::footer_table(arena, t, pg);
        let external = crate::previews::pagination_demo::external_table(arena, t, pg);
        let sec_pages = ui!(arena, t =>
            Column(
                w_full,
                gap: t.space.md,
                anchor: ANCHOR_DT_PAGINATION,
                children: [
                    self.example_frame(
                        arena,
                        "Built-in Pagination & Rows per Page",
                        "`.pagination(page, page_size, prev, next)` slices 23 rows client-side and renders the footer; `.page_sizes(&[5, 10, 20], base)` adds the rows-per-page chips.",
                        footer,
                    ),
                    self.example_frame(
                        arena,
                        "External Pagination (Ellipsis)",
                        "Pass only the current slice of rows to the table and drive it with a standalone `Pagination` using `PaginationVariant::Ellipsis` — the pattern for server-side paging.",
                        external,
                    ),
                ],
            )
        );

        vec![
            sec_sticky,
            sec_pages,
            sec_reorder,
            sec_vis,
            sec_fmt,
            sec_rtl,
        ]
    }
}
