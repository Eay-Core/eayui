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

#[test]
fn child_z_index_inside_overlay_stays_above_overlay_and_remains_clickable() {
    let mut arena = UiArena::default();
    let mut text_engine = TextEngine::new();

    let low_sibling = div()
        .absolute()
        .inset_all(0.0)
        .w(80.0)
        .h(80.0)
        .z_index(1)
        .on_click(Action::from_id(11))
        .build(&mut arena);
    let high_sibling = div()
        .absolute()
        .inset_all(0.0)
        .w(80.0)
        .h(80.0)
        .z_index(2)
        .on_click(Action::from_id(22))
        .build(&mut arena);
    let modal = div()
        .w(200.0)
        .h(200.0)
        .z_index(100)
        .blocks_pointer()
        .children([low_sibling, high_sibling])
        .build(&mut arena);
    let root = div().w(400.0).h(400.0).child(modal).build(&mut arena);

    compute_layout(&mut arena, root, 400.0, 400.0, &mut text_engine).expect("layout succeeds");

    let pos = |id| {
        arena
            .paint_order
            .iter()
            .position(|&n| n == id)
            .expect("node in paint_order")
    };
    assert!(pos(modal) < pos(low_sibling));
    assert!(pos(low_sibling) < pos(high_sibling));
    assert_eq!(arena.nodes[low_sibling].effective_z, 101);
    assert_eq!(arena.nodes[high_sibling].effective_z, 102);
    assert_eq!(arena.hit_test(20.0, 20.0), Some(22));
}

#[test]
fn nested_scale_and_rotation_compose_and_hit_test_through_inverse() {
    let mut arena = UiArena::default();
    let mut text_engine = TextEngine::new();

    // Exact audit case from #176: two 20px boxes in a 400px row with scale(0.5).
    let plain_child = div().w(20.0).h(20.0).build(&mut arena);
    let scaled_child = div().w(20.0).h(20.0).scale(1.02).build(&mut arena);
    let row = div()
        .row()
        .w(400.0)
        .h(100.0)
        .scale(0.5)
        .children([plain_child, scaled_child])
        .build(&mut arena);
    let root = div().w(400.0).h(100.0).child(row).build(&mut arena);

    compute_layout(&mut arena, root, 400.0, 100.0, &mut text_engine).expect("layout succeeds");

    let drawn_center_x = |id: usize| {
        let b = arena.nodes[id].computed_bounds;
        let (cx, _) = crate::element::transform::transform_point(
            arena.nodes[id].effective_transform,
            b.x + b.width * 0.5,
            b.y + b.height * 0.5,
        );
        cx
    };
    assert!((drawn_center_x(plain_child) - 105.0).abs() < 1e-3);
    assert!((drawn_center_x(scaled_child) - 115.0).abs() < 1e-3);

    // Hit-testing a 400x100 box scaled by 0.5 (drawn from x=100..300, y=25..75).
    let mut hit_arena = UiArena::default();
    let box_id = div()
        .w(400.0)
        .h(100.0)
        .scale(0.5)
        .on_click(Action::from_id(7))
        .build(&mut hit_arena);
    compute_layout(&mut hit_arena, box_id, 400.0, 100.0, &mut text_engine).expect("layout");
    assert_eq!(hit_arena.hit_test(5.0, 5.0), None);
    assert_eq!(hit_arena.hit_test(150.0, 50.0), Some(7));

    // Nested 90° + 90° = 180° rotation composes cleanly.
    let mut rot_arena = UiArena::default();
    let inner = div()
        .w(20.0)
        .h(20.0)
        .rotate(90.0)
        .on_click(Action::from_id(9))
        .build(&mut rot_arena);
    let outer = div()
        .w(100.0)
        .h(100.0)
        .rotate(90.0)
        .child(inner)
        .build(&mut rot_arena);
    compute_layout(&mut rot_arena, outer, 100.0, 100.0, &mut text_engine).expect("layout");
    let b = rot_arena.nodes[inner].computed_bounds;
    let (cx, cy) = crate::element::transform::transform_point(
        rot_arena.nodes[inner].effective_transform,
        b.x + b.width * 0.5,
        b.y + b.height * 0.5,
    );
    // Inner center (10, 10) rotated 90° around outer center (50, 50) lands at (90, 10).
    assert!((cx - 90.0).abs() < 1e-3 && (cy - 10.0).abs() < 1e-3);
    assert_eq!(rot_arena.hit_test(90.0, 10.0), Some(9));
    assert_eq!(rot_arena.hit_test(10.0, 10.0), None);
}

#[test]
fn a_clip_inside_a_scaled_box_cuts_where_the_box_is_painted() {
    let mut arena = UiArena::default();
    let child = div().w(80.0).h(80.0).build(&mut arena);
    let clip = div().w(80.0).h(40.0).rounded(10.0).clip().child(child);
    let clip = clip.build(&mut arena);
    let root = div().w(200.0).h(100.0).scale(0.5).child(clip);
    let root = root.build(&mut arena);
    compute_layout(&mut arena, root, 200.0, 100.0, &mut TextEngine::new()).expect("layout");

    let painted = Rect {
        x: 50.0,
        y: 25.0,
        width: 40.0,
        height: 20.0,
    };
    let radii = BorderRadius::only(5.0, 5.0, 5.0, 5.0);
    assert_eq!(arena.nodes[child].clip_rect, Some(painted));
    assert_eq!(arena.nodes[child].rounded_clip, Some((painted, radii)));
}

#[test]
fn a_rounded_clip_turns_with_its_node() {
    let mut arena = UiArena::default();
    let child = div().w(80.0).h(80.0).build(&mut arena);
    let spun = div().w(20.0).h(20.0).rotate(30.0).build(&mut arena);
    let root = div()
        .w(100.0)
        .h(100.0)
        .rounded(50.0)
        .clip()
        .rotate(45.0)
        .children([child, spun])
        .build(&mut arena);
    compute_layout(&mut arena, root, 200.0, 200.0, &mut TextEngine::new()).expect("layout");

    let (clip, _) = arena.nodes[child].rounded_clip.expect("clip");
    assert!(
        (clip.width - 100.0).abs() < 0.01,
        "the circle keeps its size"
    );
    let around = arena.nodes[child].clip_rect.expect("clip");
    assert!((around.width - 141.42).abs() < 0.01);
    assert_eq!(arena.nodes[child].clip_arrays().1, [-51.0; 4]);
    // Turned further than the clip, so the box around the clip has to do.
    let (rect, radii) = arena.nodes[spun].clip_arrays();
    assert!((rect[2] - 141.42).abs() < 0.01);
    assert_eq!(radii, [50.0; 4]);
}
