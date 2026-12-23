use super::*;
use eayui_core::{layout::compute_layout, text::TextEngine};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Open(usize);
impl Message for Open {}

fn folders() -> [BarListItem<'static>; 3] {
    [
        BarListItem::new("Videos", 75.0).value("75 MB"),
        BarListItem::new(
            "A folder with a name that is far too long for the row",
            24.0,
        ),
        BarListItem::new("Empty", 0.0),
    ]
}

/// Lays out `list` 400 px wide and returns its row nodes.
fn rows(arena: &mut UiArena, list: BarList<'_>) -> Vec<NodeId> {
    let list = list.build(arena, &EayTheme::dark());
    let root = div().col().w(400.0).child(list).build(arena);
    compute_layout(arena, root, 800.0, 600.0, &mut TextEngine::new()).expect("layout");
    arena.nodes[list].children.to_vec()
}

fn fill_width(arena: &UiArena, row: NodeId, bar: usize) -> f32 {
    let bar = arena.nodes[row].children[bar];
    let fill = arena.nodes[bar].children[0];
    arena.nodes[fill].computed_bounds.width
}

#[test]
fn bars_compare_with_the_largest_row_or_with_the_total() {
    let mut arena = UiArena::default();
    let row = rows(&mut arena, BarList::new(folders()));
    for (&row, part) in row.iter().zip([1.0, 24.0 / 75.0, 0.0]) {
        let width = fill_width(&arena, row, 1);
        assert!((width - BAR_W * part).abs() <= 1.0, "{width} for {part}");
    }

    let mut arena = UiArena::default();
    let list = BarList::new(folders()).total(150.0);
    let row = rows(&mut arena, list.placement(BarPlacement::Behind));
    assert!(
        (fill_width(&arena, row[0], 0) - 200.0).abs() <= 1.0,
        "half the row"
    );
}

#[test]
fn screen_readers_get_the_label_value_and_percentage() {
    let mut arena = UiArena::default();
    let row = rows(
        &mut arena,
        BarList::new(folders()).percent(true).on_select(Open),
    );
    let info = arena.accessible(row[0]).expect("row");
    assert_eq!(
        (info.label.as_str(), info.role),
        ("Videos, 75 MB, 76%", AccessRole::ListItem)
    );
    let third = Action::from(Open(2)).id();
    assert_eq!(arena.nodes[row[2]].on_click.is_some(), third != 0);
}

#[test]
fn a_long_label_leaves_the_bar_in_the_row() {
    let mut arena = UiArena::default();
    let row = rows(&mut arena, BarList::new(folders()).percent(true));
    for id in row {
        let bounds = arena.nodes[id].computed_bounds;
        let last = *arena.nodes[id].children.last().expect("cells");
        let last = arena.nodes[last].computed_bounds;
        assert!(last.x + last.width <= bounds.x + bounds.width, "{last:?}");
        assert_eq!(bounds.height, 36.0);
    }
}

#[test]
fn a_narrow_row_keeps_part_of_the_label_and_all_numbers() {
    let mut arena = UiArena::default();
    let items = folders().map(|item| item.icon(IconKind::Folder).value("75 MB"));
    let list = BarList::new(items).percent(true).on_select(Open);
    let list = list.build(&mut arena, &EayTheme::dark());
    let root = div().col().w(260.0).child(list).build(&mut arena);
    compute_layout(&mut arena, root, 800.0, 600.0, &mut TextEngine::new()).expect("layout");
    for &row in &arena.nodes[list].children {
        let cells = &arena.nodes[row].children;
        let bounds = |i: usize| arena.nodes[cells[i]].computed_bounds;
        assert!(bounds(1).width >= LABEL_W, "label {:?}", bounds(1));
        assert!(bounds(2).width > 10.0, "bar {:?}", bounds(2));
        let last = bounds(cells.len() - 1);
        assert!(last.x + last.width <= 260.0, "{last:?}");
    }
}

#[test]
fn tab_stops_once_and_the_focused_row_shows_it() {
    let build = |arena: &mut UiArena| {
        let list = BarList::lazy(2_000_000, 1.0, |i| BarListItem::new(format!("{i}"), 1.0));
        let list = list.max_height(300.0, 77).on_select(Open);
        let list = list.build(arena, &EayTheme::dark());
        compute_layout(arena, list, 400.0, 300.0, &mut TextEngine::new()).expect("layout");
        let stops: Vec<_> = (0..arena.nodes.len())
            .filter(|&n| arena.nodes[n].on_click.is_some() && arena.nodes[n].style.tab_stop)
            .collect();
        assert_eq!(stops.len(), 1);
        stops[0]
    };
    let mut arena = UiArena::default();
    // Past the 20 bits that an indexed action has for its row.
    arena.set_scroll_offset(77, 1_500_000.0 * (36.0 + ROW_GAP) + 8.0);
    let stop = build(&mut arena);
    let first = arena.nodes[stop].on_click;
    let bounds = arena.nodes[stop].computed_bounds;
    assert!(bounds.y >= 0.0 && bounds.y < 60.0, "in view: {bounds:?}");
    assert_ne!(first, None);

    arena.rebuild_focus_order();
    arena.focus_next();
    assert_eq!(arena.focused_action(), first);
    arena.clear();
    let stop = build(&mut arena);
    assert_eq!(arena.nodes[stop].on_click, first);
    let ring = arena.nodes[stop].style.outline.expect("focus ring");
    assert!(ring.offset + ring.width <= 0.0, "inside the clipped row");
}

#[test]
fn a_long_list_makes_only_the_visible_rows() {
    let mut arena = UiArena::default();
    let made = std::cell::Cell::new(0);
    let list = BarList::lazy(500_000, 500_000.0, |i| {
        made.set(made.get() + 1);
        BarListItem::new(format!("Row {i}"), (500_000 - i) as f64)
    });
    list.max_height(300.0, 77)
        .build(&mut arena, &EayTheme::dark());
    assert!(made.get() < 30, "{} rows made", made.get());
}

#[test]
fn percentages_are_short_and_never_hide_a_small_part() {
    let en = Locale::en();
    let label = |part| percent_label(&en, part);
    assert_eq!(label(0.0), "0%");
    assert_eq!(label(0.0001), "<0.1%");
    assert_eq!(label(0.073), "7.3%");
    assert_eq!(label(0.42), "42%");
    assert_eq!(label(1.0), "100%");
    assert_eq!(share(5.0, 0.0), 0.0);
    assert_eq!(BarListItem::new("x", f64::NAN).size(), 0.0);
}

#[test]
fn tab_returns_to_the_last_used_row_past_a_control_with_the_same_message() {
    let build = |arena: &mut UiArena| {
        arena.clear();
        let theme = EayTheme::dark();
        let link = |arena: &mut UiArena, open| div().w(20.0).h(20.0).on_click(open).build(arena);
        let before = link(arena, Open(0));
        let list = BarList::new(folders()).on_select(Open).build(arena, &theme);
        let after = link(arena, Open(9));
        let page = div().col().w(400.0).children([before, list, after]);
        let page = page.build(arena);
        compute_layout(arena, page, 400.0, 600.0, &mut TextEngine::new()).expect("layout");
        arena.rebuild_focus_order();
        let row = |i: usize| arena.nodes[arena.nodes[list].children[i]].on_click;
        [row(0), row(1), arena.nodes[after].on_click]
    };
    let mut arena = UiArena::default();
    let [first, second, after] = build(&mut arena);
    arena.focus_next();
    arena.focus_next();
    assert_eq!(arena.focused_action(), first, "Open(0) is also the link");
    arena.set_pointer_focus_action(second);
    build(&mut arena);
    arena.focus_next();
    assert_eq!(arena.focused_action(), after, "one stop for the list");
    build(&mut arena);
    arena.focus_prev();
    assert_eq!(arena.focused_action(), second);
    assert_eq!(arena.message_for(second.unwrap()), Some(Open(1)));
}
