use eayui_core::Action;
use std::cmp::Ordering;

use super::*;
use eayui_core::{EayTheme, UiArena};

#[test]
fn data_table_should_resolve_column_widths_and_render_empty_state() {
    let cols = [
        TableColumn::new("Name").width(120.0),
        TableColumn::new("Role"),
        TableColumn::new("Latency").align(ColumnAlign::Right),
    ];
    let widths = resolve_column_widths(&cols, 520.0);
    assert_eq!(widths, vec![120.0, 200.0, 200.0]);

    let mut arena = UiArena::default();
    let t = EayTheme::dark();
    let empty = DataTable::new(cols, Vec::<TableRow<'_>>::new())
        .empty_message("Nothing here")
        .build(&mut arena, &t);
    assert_eq!(arena.nodes[empty].children.len(), 2);
}

#[test]
fn compare_cell_values_should_sort_numbers_and_currency_naturally() {
    assert_eq!(compare_cell_values("$95.00", "$1,250.00"), Ordering::Less);
    assert_eq!(compare_cell_values("12.5 ms", "4.2 ms"), Ordering::Greater);
    assert_eq!(compare_cell_values("alpha", "Beta"), Ordering::Less);
}

#[test]
fn sort_and_paginate_should_order_and_clamp_pages() {
    let mut rows = vec![
        TableRow::new(["INV-003", "$450.00"]),
        TableRow::new(["INV-001", "$120.00"]),
        TableRow::new(["INV-002", "$990.00"]),
    ];
    sort_table_rows(&mut rows, 1, SortDirection::Desc);
    assert_eq!(rows[0].cells[0].as_sort_key(), "INV-002");
    assert_eq!(rows[2].cells[0].as_sort_key(), "INV-001");

    assert_eq!(paginate_slice(7, 1, 3), (0, 3, 3));
    assert_eq!(paginate_slice(7, 3, 3), (6, 7, 3));
    assert_eq!(paginate_slice(7, 99, 3), (6, 7, 3));
    assert_eq!(paginate_slice(0, 1, 5), (0, 0, 1));
}

#[test]
fn data_table_with_selection_and_pagination_should_render_footer() {
    let cols = [
        TableColumn::new("ID").sortable(Action::from_id(1)),
        TableColumn::new("Amount")
            .align(ColumnAlign::Right)
            .sortable(Action::from_id(2)),
    ];
    let rows = [
        TableRow::new(["A", "$100"])
            .selected(true)
            .on_click(Action::from_id(10)),
        TableRow::new(["B", "$200"]).on_click(Action::from_id(11)),
        TableRow::new(["C", "$50"]).on_click(Action::from_id(12)),
    ];
    let mut arena = UiArena::default();
    let t = EayTheme::dark();
    let root = DataTable::new(cols, rows)
        .sort(1, SortDirection::Asc)
        .selectable(false, Action::from_id(9))
        .pagination(1, 2, Action::from_id(20), Action::from_id(21))
        .build(&mut arena, &t);
    // Outer wrapper has [table_box, footer]
    assert_eq!(arena.nodes[root].children.len(), 2);
}
