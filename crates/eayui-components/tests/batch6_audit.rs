//! Regression tests for Batch 6 component audit issues (#206, #207, #208, #209).

use eayui_components::{
    Badge, Button, ChipItem, Chips, DataTable, Status, StatusKind, TableColumn, TableRow, Tooltip,
    TooltipPlacement, TooltipProvider, data_table_column_width, set_data_table_column_width,
};
use eayui_core::layout::compute_layout;
use eayui_core::text::TextEngine;
use eayui_core::{Action, Align, EayTheme, NodeId, ScrollId, UiArena, div};
use std::time::Duration;

fn find_scroll_x_node(arena: &UiArena, root: NodeId) -> Option<NodeId> {
    let mut stack = vec![root];
    while let Some(id) = stack.pop() {
        let node = &arena.nodes[id];
        if node.style.scroll_x_id.is_some() {
            return Some(id);
        }
        stack.extend_from_slice(&node.children);
    }
    None
}

#[test]
fn issue_206_wide_data_table_scrolls_horizontally_and_supports_pinned_columns() {
    let mut arena = UiArena::default();
    let mut text = TextEngine::new();
    let theme = EayTheme::dark();

    let cols: Vec<_> = (0..7)
        .map(|i| TableColumn::new(format!("Col {i}")).width(140.0))
        .collect();
    let rows = vec![TableRow::new(["a", "b", "c", "d", "e", "f", "g"])];
    let sid: ScrollId = 777;
    let table = DataTable::new(cols.clone(), rows.clone())
        .id(10)
        .scroll_x(sid)
        .build(&mut arena, &theme);
    let root = div().col().w(360.0).h(240.0).child(table).build(&mut arena);
    compute_layout(&mut arena, root, 360.0, 240.0, &mut text).unwrap();

    let scroll_node = find_scroll_x_node(&arena, table).expect("table has scroll_x container");
    assert!(
        arena.nodes[scroll_node].max_scroll_x > 550.0,
        "7 x 140px columns in 360px window should overflow horizontally, got {}",
        arena.nodes[scroll_node].max_scroll_x
    );

    // Pinned first and last columns keep only the middle pane scrollable.
    arena.clear();
    let pinned = DataTable::new(cols, rows)
        .id(11)
        .scroll_x(778)
        .pin_first_column(true)
        .pin_last_column(true)
        .build(&mut arena, &theme);
    let root = div()
        .col()
        .w(360.0)
        .h(240.0)
        .child(pinned)
        .build(&mut arena);
    compute_layout(&mut arena, root, 360.0, 240.0, &mut text).unwrap();

    let mid_scroll =
        find_scroll_x_node(&arena, pinned).expect("pinned table has scrollable middle");
    assert!(
        arena.nodes[mid_scroll].max_scroll_x > 400.0,
        "middle 5 x 140px columns should scroll inside remaining viewport, got {}",
        arena.nodes[mid_scroll].max_scroll_x
    );
}

#[test]
fn issue_207_two_identical_tables_isolate_column_widths_and_allow_persistence() {
    let mut arena = UiArena::default();
    let theme = EayTheme::dark();

    // Persisted widths are isolated by table id and readable/writable by apps.
    set_data_table_column_width(&mut arena, 1001, 0, "Name", 260.0);
    set_data_table_column_width(&mut arena, 1002, 0, "Name", 120.0);
    assert_eq!(
        data_table_column_width(&arena, 1001, 0, "Name"),
        Some(260.0)
    );
    assert_eq!(
        data_table_column_width(&arena, 1002, 0, "Name"),
        Some(120.0)
    );

    // Even without explicit .id(), two identical tables get distinct resize action IDs.
    let cols = || {
        vec![
            TableColumn::new("Name").resizable(true).width(160.0),
            TableColumn::new("Role").width(120.0),
        ]
    };
    let rows = || vec![TableRow::new(["Ada", "Admin"]).id(42)];

    let t1 = DataTable::new(cols(), rows()).build(&mut arena, &theme);
    let t2 = DataTable::new(cols(), rows()).build(&mut arena, &theme);

    let collect_drag_actions = |arena: &UiArena, root: NodeId| -> Vec<u64> {
        let mut out = Vec::new();
        let mut stack = vec![root];
        while let Some(id) = stack.pop() {
            if let Some(a) = arena.nodes[id].on_drag {
                out.push(a);
            }
            stack.extend_from_slice(&arena.nodes[id].children);
        }
        out
    };
    let a1 = collect_drag_actions(&arena, t1);
    let a2 = collect_drag_actions(&arena, t2);
    assert!(!a1.is_empty() && !a2.is_empty());
    assert_ne!(
        a1, a2,
        "two identical tables without explicit ids must not share column resize action ids"
    );
}

#[test]
fn issue_208_badge_chips_and_status_keep_content_width_in_column_and_row() {
    let mut arena = UiArena::default();
    let mut text = TextEngine::new();
    let theme = EayTheme::dark();

    let badge = Badge::new("Beta").build(&mut arena, &theme);
    let badge_stretched = Badge::new("Full").stretch(true).build(&mut arena, &theme);
    let chips = Chips::new([ChipItem::new("Rust", true)]).build(&mut arena, &theme);
    let chips_stretched = Chips::new([ChipItem::new("Wide", false)])
        .align_self(Align::Stretch)
        .build(&mut arena, &theme);
    let status = Status::new("Online", StatusKind::Online)
        .pulse(false)
        .build(&mut arena, &theme);
    let status_stretched = Status::new("Wide", StatusKind::Offline)
        .pulse(false)
        .stretch(true)
        .build(&mut arena, &theme);

    let col = div()
        .col()
        .w(300.0)
        .children([
            badge,
            badge_stretched,
            chips,
            chips_stretched,
            status,
            status_stretched,
        ])
        .build(&mut arena);

    let row_badge = Badge::new("Tag").build(&mut arena, &theme);
    let row_status = Status::new("OK", StatusKind::Online)
        .pulse(false)
        .build(&mut arena, &theme);
    let row = div()
        .row()
        .w(300.0)
        .children([row_badge, row_status])
        .build(&mut arena);

    let root = div().col().w(300.0).children([col, row]).build(&mut arena);
    compute_layout(&mut arena, root, 300.0, 400.0, &mut text).unwrap();

    assert!(arena.nodes[badge].computed_bounds.width < 150.0);
    assert!((arena.nodes[badge_stretched].computed_bounds.width - 300.0).abs() < 1.0);
    assert!(arena.nodes[chips].computed_bounds.width < 150.0);
    assert!((arena.nodes[chips_stretched].computed_bounds.width - 300.0).abs() < 1.0);
    assert!(arena.nodes[status].computed_bounds.width < 150.0);
    assert!((arena.nodes[status_stretched].computed_bounds.width - 300.0).abs() < 1.0);
    assert!(arena.nodes[row_badge].computed_bounds.width < 150.0);
    assert!(arena.nodes[row_status].computed_bounds.width < 150.0);
}

#[test]
fn issue_209_tooltip_delay_skip_delay_focus_escape_tab_order_and_wrap() {
    let mut arena = UiArena::default();
    let mut text = TextEngine::new();
    let theme = EayTheme::dark();
    let provider = TooltipProvider::new()
        .delay_duration(180)
        .skip_delay_duration(300);

    // 1. Hover before delay_duration stays closed; after delay_duration opens.
    let act1 = Action::from_id(5001);
    arena.now = Duration::from_secs_f32(1.0);
    arena.hovered_action = Some(act1.id());
    let trig1 = Button::new("A").on_click(act1).build(&mut arena, &theme);
    let tip1 = Tooltip::new("Save", trig1)
        .id(1)
        .hover_action(Action::from_id(6001))
        .provider(provider)
        .build(&mut arena, &theme);
    assert_eq!(arena.nodes[tip1].children.len(), 1, "closed before delay");

    // Advance past 180ms delay -> opens.
    arena.clear();
    arena.now = Duration::from_secs_f32(1.25);
    arena.hovered_action = Some(act1.id());
    let trig1 = Button::new("A").on_click(act1).build(&mut arena, &theme);
    let _ = Tooltip::new("Save", trig1)
        .id(1)
        .hover_action(Action::from_id(6001))
        .provider(provider)
        .build(&mut arena, &theme);
    arena.step_animations(0.05);
    arena.clear();
    arena.now = Duration::from_secs_f32(1.30);
    arena.hovered_action = Some(act1.id());
    let trig1 = Button::new("A").on_click(act1).build(&mut arena, &theme);
    let tip1 = Tooltip::new("Save", trig1)
        .id(1)
        .hover_action(Action::from_id(6001))
        .provider(provider)
        .build(&mut arena, &theme);
    assert_eq!(arena.nodes[tip1].children.len(), 2, "opens after delay");
    assert!(arena.has_open_tooltip);

    // 2. Closing tip1 and hovering tip2 within skip_delay_duration (300ms) opens immediately.
    arena.clear();
    arena.now = Duration::from_secs_f32(1.35);
    arena.hovered_action = None;
    let trig1 = Button::new("A").on_click(act1).build(&mut arena, &theme);
    let _ = Tooltip::new("Save", trig1)
        .id(1)
        .hover_action(Action::from_id(6001))
        .provider(provider)
        .build(&mut arena, &theme);

    let act2 = Action::from_id(5002);
    arena.clear();
    arena.now = Duration::from_secs_f32(1.40);
    arena.hovered_action = Some(act2.id());
    let trig2 = Button::new("B").on_click(act2).build(&mut arena, &theme);
    let tip2 = Tooltip::new("Delete", trig2)
        .id(2)
        .hover_action(Action::from_id(6002))
        .provider(provider)
        .build(&mut arena, &theme);
    assert!(
        arena.has_open_tooltip,
        "skip_delay marks second tooltip open immediately without waiting for delay_duration"
    );
    assert_eq!(
        arena.nodes[tip2].children.len(),
        2,
        "skip_delay renders second tooltip immediately"
    );

    // 3. Opens on keyboard focus, Escape dismisses without moving focus, sensor adds no extra Tab stop.
    arena.clear();
    arena.now = Duration::from_secs_f32(5.0);
    arena.hovered_action = None;
    arena.set_keyboard_focus_action(Some(act1.id()));
    let trig1 = Button::new("A").on_click(act1).build(&mut arena, &theme);
    let tip1 = Tooltip::new("Focused tip", trig1)
        .id(3)
        .hover_action(Action::from_id(6003))
        .provider(provider)
        .build(&mut arena, &theme);
    let root = div().row().child(tip1).build(&mut arena);
    compute_layout(&mut arena, root, 400.0, 200.0, &mut text).unwrap();
    assert_eq!(arena.nodes[tip1].children.len(), 2, "opens on focus");
    // Sensor wrapper must have tab_stop == Some(false) so Tab does not stop on it.
    assert!(!arena.nodes[tip1].style.tab_stop);

    // Press Escape -> dismisses tooltip while keeping focus on act1.
    arena.dismiss_tooltips();
    arena.clear();
    arena.now = Duration::from_secs_f32(5.5);
    arena.set_keyboard_focus_action(Some(act1.id()));
    let trig1 = Button::new("A").on_click(act1).build(&mut arena, &theme);
    let _ = Tooltip::new("Focused tip", trig1)
        .id(3)
        .hover_action(Action::from_id(6003))
        .provider(provider)
        .build(&mut arena, &theme);
    assert_eq!(arena.focused_action(), Some(act1.id()));
    assert!(!arena.has_open_tooltip);

    // 4. Long text wraps cleanly via real cosmic-text measurement.
    arena.clear();
    let short_trig = Button::new("S").build(&mut arena, &theme);
    let short_tip = Tooltip::new("Hi", short_trig)
        .visible(true)
        .placement(TooltipPlacement::Bottom)
        .build(&mut arena, &theme);
    let long_trig = Button::new("L").build(&mut arena, &theme);
    let long_tip = Tooltip::new(
        "This is a very long tooltip description that should wrap cleanly onto multiple lines instead of overflowing horizontally",
        long_trig,
    )
    .visible(true)
    .placement(TooltipPlacement::Bottom)
    .build(&mut arena, &theme);
    let root = div()
        .col()
        .w(400.0)
        .children([short_tip, long_tip])
        .build(&mut arena);
    compute_layout(&mut arena, root, 400.0, 300.0, &mut text).unwrap();
    let short_pill =
        arena.nodes[arena.nodes[arena.nodes[short_tip].children[0]].children[0]].children[1];
    let long_pill =
        arena.nodes[arena.nodes[arena.nodes[long_tip].children[0]].children[0]].children[1];
    assert!(arena.nodes[short_pill].computed_bounds.width < 80.0);
    assert!(arena.nodes[long_pill].computed_bounds.width <= 281.0);
    assert!(
        arena.nodes[long_pill].computed_bounds.height
            > arena.nodes[short_pill].computed_bounds.height
    );
}
