//! `DataTable` text wider than its column (#280).

use eayui_components::{DataTable, TableColumn, TableRow};
use eayui_core::element::NodeKind;
use eayui_core::layout::compute_layout;
use eayui_core::text::TextEngine;
use eayui_core::{AccessRole, EayTheme, NodeId, UiArena};

const LONG: &str = "quarterly-report-with-a-very-long-file-name-2026-final-v2.xlsx";

/// Lays out a table with one narrow column holding [`LONG`] and a short name.
fn frame(arena: &mut UiArena, fixed: bool, wrap: bool) {
    let theme = EayTheme::dark();
    arena.clear();
    (arena.viewport_width, arena.viewport_height) = (800.0, 600.0);
    let rows = [LONG, "a.txt"].map(|name| TableRow::new([name]));
    let mut table = DataTable::new([TableColumn::new("Name").width(160.0).wrap(wrap)], rows);
    if fixed {
        table = table.fixed_height(300.0, 0x2800);
    }
    let root = table.build(arena, &theme);
    compute_layout(arena, root, 800.0, 600.0, &mut TextEngine::new()).expect("layout");
}

fn text_node(arena: &UiArena, wanted: &str) -> NodeId {
    arena
        .nodes
        .iter()
        .position(|n| matches!(&n.kind, NodeKind::Text { content, .. } if content == wanted))
        .expect("cell text")
}

fn height(arena: &UiArena, wanted: &str) -> f32 {
    arena.nodes[text_node(arena, wanted)].computed_bounds.height
}

fn tooltip(arena: &UiArena) -> Option<NodeId> {
    arena.nodes.iter().position(|n| {
        n.accessible
            .as_ref()
            .is_some_and(|a| a.role == AccessRole::Tooltip && a.label == LONG)
    })
}

#[test]
fn long_text_stays_on_one_line_in_rows_of_fixed_height() {
    let mut arena = UiArena::default();
    frame(&mut arena, true, true);
    let long = &arena.nodes[text_node(&arena, LONG)];
    assert_eq!(height(&arena, LONG), height(&arena, "a.txt"));
    assert_eq!(long.style.text_layout.max_lines, Some(1));
    assert!(long.computed_bounds.width <= 160.0);
    let row = arena
        .nodes
        .iter()
        .filter_map(|n| n.accessible.as_ref())
        .find(|a| a.role == AccessRole::Row)
        .expect("row");
    assert!(row.label.contains(LONG), "screen readers get the full text");
}

#[test]
fn columns_choose_whether_other_rows_wrap() {
    let mut arena = UiArena::default();
    frame(&mut arena, false, true);
    assert!(height(&arena, LONG) > height(&arena, "a.txt") * 1.5);
    frame(&mut arena, false, false);
    assert_eq!(height(&arena, LONG), height(&arena, "a.txt"));
}

#[test]
fn resting_on_cut_text_shows_all_of_it() {
    let mut arena = UiArena::default();
    frame(&mut arena, true, true);
    let mut hover = |name: &str| {
        let b = arena.nodes[text_node(&arena, name)].computed_bounds;
        arena.pointer.pos = Some((b.x + 2.0, b.y + 2.0));
        frame(&mut arena, true, true);
        assert_eq!(tooltip(&arena), None, "not before the delay");
        arena.elapsed_secs += 1.0;
        frame(&mut arena, true, true);
        tooltip(&arena).map(|id| {
            let tip = &arena.nodes[id];
            assert!(tip.clip_rect.is_none(), "the table must not clip it");
            tip.computed_bounds
        })
    };
    assert_eq!(hover("a.txt"), None, "short text needs no tooltip");
    let bounds = hover(LONG).expect("tooltip");
    assert!(bounds.width > 160.0 && bounds.height > 0.0);
}
