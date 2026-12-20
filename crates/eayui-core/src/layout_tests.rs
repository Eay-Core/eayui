use super::*;
use crate::element::Action;
use crate::element::div;

#[test]
fn compute_layout_should_return_ok_for_empty_arena() {
    let mut arena = UiArena::default();
    let mut engine = TextEngine::new();
    let res = compute_layout(&mut arena, 0, 800.0, 600.0, &mut engine);
    assert!(res.is_ok());
}

#[test]
fn compute_layout_should_return_error_for_invalid_root() {
    let mut arena = UiArena::default();
    let mut engine = TextEngine::new();
    let _node = div().w(100.0).h(50.0).build(&mut arena);
    let res = compute_layout(&mut arena, 99, 800.0, 600.0, &mut engine);
    assert!(matches!(res, Err(EayError::InvalidRootNode(99))));
}

#[test]
fn compute_layout_should_position_row_children_with_gap_and_padding() {
    let mut arena = UiArena::default();
    let mut engine = TextEngine::new();
    let child_a = div().w(100.0).h(40.0).build(&mut arena);
    let child_b = div().w(120.0).h(40.0).build(&mut arena);
    let root = div()
        .row()
        .p(10.0)
        .gap(8.0)
        .children([child_a, child_b])
        .build(&mut arena);

    compute_layout(&mut arena, root, 400.0, 200.0, &mut engine).expect("layout should succeed");

    let bounds_a = arena.nodes[child_a].computed_bounds;
    let bounds_b = arena.nodes[child_b].computed_bounds;

    assert_eq!(bounds_a.x, 10.0);
    assert_eq!(bounds_a.y, 10.0);
    assert_eq!(bounds_a.width, 100.0);
    assert_eq!(bounds_b.x, 118.0);
    assert_eq!(bounds_b.y, 10.0);
    assert_eq!(bounds_b.width, 120.0);
}

#[test]
fn compute_layout_should_apply_scroll_offset_and_clip_rect_to_children() {
    let mut arena = UiArena::default();
    let mut text_engine = TextEngine::new();
    arena.set_scroll_offset(7, 25.0);

    let child_a = div().w(100.0).h(60.0).build(&mut arena);
    let child_b = div().w(100.0).h(60.0).build(&mut arena);
    let scroller = div()
        .col()
        .w(120.0)
        .h(80.0)
        .scroll_y(7)
        .children([child_a, child_b])
        .build(&mut arena);

    compute_layout(&mut arena, scroller, 400.0, 300.0, &mut text_engine).expect("layout succeeds");

    assert_eq!(arena.nodes[scroller].max_scroll_y, 40.0);
    assert_eq!(arena.nodes[child_a].computed_bounds.y, -25.0);
    assert_eq!(arena.nodes[child_b].computed_bounds.y, 35.0);
    assert_eq!(
        arena.nodes[child_a].clip_rect,
        Some(arena.nodes[scroller].computed_bounds)
    );
}

#[test]
fn compute_layout_should_wrap_multiline_text_inside_constrained_container() {
    use crate::element::text;
    use crate::theme::EayTheme;

    let mut arena = UiArena::default();
    let mut text_engine = TextEngine::new();
    let theme = EayTheme::default();
    let txt = text(
        &mut arena,
        "All AI Agent ActionPlans require explicit confirmation prior to disk mutation.",
        theme.colors.text,
        theme.type_scale.body,
    );
    let container = div().col().w(180.0).p(12.0).child(txt).build(&mut arena);

    compute_layout(&mut arena, container, 800.0, 600.0, &mut text_engine).expect("layout succeeds");

    let txt_bounds = arena.nodes[txt].computed_bounds;
    let container_bounds = arena.nodes[container].computed_bounds;
    let (_, single_line_h) = text_engine.measure_single_line("A", 13.0);

    assert!(
        txt_bounds.width <= 156.5,
        "expected txt_bounds.width <= 156.5, got {txt_bounds:?}, container={container_bounds:?}"
    );
    assert!(txt_bounds.height > single_line_h);
    assert!(container_bounds.height >= txt_bounds.height + 24.0);
}

#[test]
fn overlay_z_index_should_paint_last_and_win_hit_test() {
    let mut arena = UiArena::default();
    let mut text_engine = TextEngine::new();

    let overlay_btn = div()
        .absolute()
        .inset(Some(0.0), None, None, Some(0.0))
        .w(200.0)
        .h(200.0)
        .z_index(10)
        .on_click(Action::from_id(99))
        .build(&mut arena);
    let base_btn = div()
        .w(200.0)
        .h(200.0)
        .on_click(Action::from_id(1))
        .build(&mut arena);
    let root = div()
        .w(400.0)
        .h(400.0)
        .children([overlay_btn, base_btn])
        .build(&mut arena);

    compute_layout(&mut arena, root, 400.0, 400.0, &mut text_engine).expect("layout succeeds");

    let overlay_pos = arena
        .paint_order
        .iter()
        .position(|&id| id == overlay_btn)
        .expect("overlay in paint order");
    let base_pos = arena
        .paint_order
        .iter()
        .position(|&id| id == base_btn)
        .expect("base in paint order");
    assert!(overlay_pos > base_pos);
    assert_eq!(arena.hit_test(50.0, 50.0), Some(99));
}
