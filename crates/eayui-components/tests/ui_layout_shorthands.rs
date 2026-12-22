//! `ui!` layout shorthands `Expanded`, `Center`, `Padding` and `Spacer` (#227) lower to plain
//! `div()` calls. These tests check the computed geometry they produce.

use eayui_components::ui;
use eayui_core::layout::compute_layout;
use eayui_core::text::TextEngine;
use eayui_core::{EayTheme, EdgeInsets, NodeId, UiArena};

/// Lays `root` out in a `width x height` viewport.
fn lay_out(arena: &mut UiArena, root: NodeId, width: f32, height: f32) {
    let mut text = TextEngine::new();
    compute_layout(arena, root, width, height, &mut text).unwrap();
}

/// `[x, y, width, height]` of a node.
fn bounds(arena: &UiArena, id: NodeId) -> [f32; 4] {
    let b = arena.nodes[id].computed_bounds;
    [b.x, b.y, b.width, b.height]
}

/// The `index`-th child of `id`.
fn child(arena: &UiArena, id: NodeId, index: usize) -> NodeId {
    arena.nodes[id].children[index]
}

#[test]
fn expanded_children_split_a_row_by_flex() {
    let theme = EayTheme::default();
    let mut arena = UiArena::default();
    let root = ui!(&mut arena, &theme =>
        Row(w: 300.0, h: 40.0, children: [
            Expanded(child: Container(h: 10.0)),
            Expanded(flex: 2.0, child: Container(h: 10.0)),
        ])
    );
    lay_out(&mut arena, root, 300.0, 40.0);

    let (first, second) = (child(&arena, root, 0), child(&arena, root, 1));
    assert_eq!(bounds(&arena, first)[2], 100.0, "flex 1 takes a third");
    assert_eq!(bounds(&arena, second)[2], 200.0, "flex 2 takes two thirds");
    assert_eq!(
        bounds(&arena, second)[0],
        100.0,
        "second starts after first"
    );

    // The child fills the whole `Expanded` box, not just its content.
    let filled = child(&arena, first, 0);
    let fill = child(&arena, filled, 0);
    assert_eq!(
        bounds(&arena, fill)[2],
        100.0,
        "child stretches across the box"
    );
}

#[test]
fn expanded_children_split_a_column_by_flex() {
    let theme = EayTheme::default();
    let mut arena = UiArena::default();
    let root = ui!(&mut arena, &theme =>
        Column(w: 100.0, h: 200.0, children: [
            Expanded(child: Container(w: 10.0)),
            Expanded(flex: 3.0, child: Container(w: 10.0)),
        ])
    );
    lay_out(&mut arena, root, 100.0, 200.0);

    let (top, bottom) = (child(&arena, root, 0), child(&arena, root, 1));
    assert_eq!(
        bounds(&arena, top)[3],
        50.0,
        "flex 1 takes a quarter of the height"
    );
    assert_eq!(
        bounds(&arena, bottom)[3],
        150.0,
        "flex 3 takes three quarters"
    );
    assert_eq!(
        bounds(&arena, bottom)[1],
        50.0,
        "bottom starts below the top"
    );
    assert_eq!(
        bounds(&arena, top)[2],
        100.0,
        "cross axis stretches to the column"
    );
}

#[test]
fn expanded_no_wrap_text_does_not_push_siblings_out() {
    let theme = EayTheme::default();
    let mut arena = UiArena::default();
    let root = ui!(&mut arena, &theme =>
        Row(w: 200.0, h: 30.0, children: [
            Expanded(child: Text("a very long label that cannot wrap in a narrow box", no_wrap)),
            Container(w: 40.0, h: 20.0),
        ])
    );
    lay_out(&mut arena, root, 200.0, 30.0);

    let (grow, sibling) = (child(&arena, root, 0), child(&arena, root, 1));
    assert_eq!(
        bounds(&arena, grow)[2],
        160.0,
        "the expanded box keeps the free space"
    );
    assert_eq!(
        bounds(&arena, sibling)[0],
        160.0,
        "the sibling stays on screen"
    );
    assert_eq!(bounds(&arena, sibling)[2], 40.0);
}

#[test]
fn center_centres_its_child_in_the_viewport() {
    let theme = EayTheme::default();
    let mut arena = UiArena::default();
    let root = ui!(&mut arena, &theme =>
        Center(child: Container(w: 40.0, h: 20.0))
    );
    lay_out(&mut arena, root, 300.0, 200.0);

    assert_eq!(bounds(&arena, root)[2], 300.0, "centre fills the width");
    assert_eq!(bounds(&arena, root)[3], 200.0, "centre fills the height");
    let inner = child(&arena, root, 0);
    assert_eq!(bounds(&arena, inner)[0], 130.0);
    assert_eq!(bounds(&arena, inner)[1], 90.0);
}

#[test]
fn padding_accepts_a_number_or_edge_insets() {
    let theme = EayTheme::default();
    let mut arena = UiArena::default();
    let uniform = ui!(&mut arena, &theme =>
        Padding(16.0, child: Container(w: 40.0, h: 20.0))
    );
    lay_out(&mut arena, uniform, 300.0, 200.0);
    let inner = child(&arena, uniform, 0);
    assert_eq!(bounds(&arena, inner)[0], 16.0);
    assert_eq!(bounds(&arena, inner)[1], 16.0);

    let mut arena = UiArena::default();
    let per_side = ui!(&mut arena, &theme =>
        Padding(EdgeInsets::only(4.0, 8.0, 12.0, 20.0), child: Container(w: 40.0, h: 20.0))
    );
    lay_out(&mut arena, per_side, 300.0, 200.0);
    let inner = child(&arena, per_side, 0);
    assert_eq!(bounds(&arena, inner)[0], 20.0, "left inset");
    assert_eq!(bounds(&arena, inner)[1], 4.0, "top inset");
}

#[test]
fn spacer_pushes_the_trailing_child_to_the_edge() {
    let theme = EayTheme::default();
    let mut arena = UiArena::default();
    let root = ui!(&mut arena, &theme =>
        Row(w: 300.0, h: 20.0, children: [
            Container(w: 40.0, h: 20.0),
            Spacer(),
            Container(w: 40.0, h: 20.0),
        ])
    );
    lay_out(&mut arena, root, 300.0, 20.0);

    let (spacer, trailing) = (child(&arena, root, 1), child(&arena, root, 2));
    assert_eq!(bounds(&arena, spacer)[2], 220.0);
    assert_eq!(bounds(&arena, trailing)[0], 260.0);
}

#[test]
fn spacer_flex_divides_the_free_space() {
    let theme = EayTheme::default();
    let mut arena = UiArena::default();
    let root = ui!(&mut arena, &theme =>
        Row(w: 300.0, h: 20.0, children: [
            Spacer(),
            Spacer(flex: 2.0),
        ])
    );
    lay_out(&mut arena, root, 300.0, 20.0);

    assert_eq!(bounds(&arena, child(&arena, root, 0))[2], 100.0);
    assert_eq!(bounds(&arena, child(&arena, root, 1))[2], 200.0);
}
