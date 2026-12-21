//! Fingerprint-equivalence and opt-out tests for animation-only frames (#119).

use crate::element::{NodeId, Rgba, ScrollId, UiArena, div, text};
use crate::layout::{compute_layout, reemit_retained_layout};
use crate::renderer::{FrameDrawList, collect_instances};
use crate::snapshot::draw_list_fingerprint;
use crate::text::TextEngine;

fn build_animated_scene(arena: &mut UiArena, target_x: f32, target_opacity: f32) -> NodeId {
    let label = text(
        arena,
        "Animated card",
        Rgba::rgba8(244, 244, 245, 255),
        14.0,
    );
    let card = div()
        .w(200.0)
        .h(64.0)
        .p(12.0)
        .bg(Rgba::rgba8(39, 39, 42, 255))
        .rounded(8.0)
        .child(label)
        .build(arena);
    arena.bind_spring_translate_x(card, 101, target_x);
    arena.bind_spring_opacity(card, 102, target_opacity);
    div().col().w(400.0).h(200.0).child(card).build(arena)
}

#[test]
fn spring_animation_only_frame_matches_full_rebuild_fingerprint() {
    let mut retained_arena = UiArena::default();
    let mut full_arena = UiArena::default();
    let mut text_a = TextEngine::new();
    let mut text_b = TextEngine::new();
    let mut draw_a = FrameDrawList::default();
    let mut draw_b = FrameDrawList::default();

    // Frame 0: initialize springs at (0.0, 1.0) on both arenas.
    let root_a = build_animated_scene(&mut retained_arena, 0.0, 1.0);
    compute_layout(&mut retained_arena, root_a, 400.0, 200.0, &mut text_a).unwrap();

    let root_b = build_animated_scene(&mut full_arena, 0.0, 1.0);
    compute_layout(&mut full_arena, root_b, 400.0, 200.0, &mut text_b).unwrap();

    // Frame 1: change spring targets on both arenas (simulating a user action).
    retained_arena.clear();
    let root_a = build_animated_scene(&mut retained_arena, 120.0, 0.35);
    compute_layout(&mut retained_arena, root_a, 400.0, 200.0, &mut text_a).unwrap();
    assert!(retained_arena.can_skip_view(true, false));

    full_arena.clear();
    let root_b = build_animated_scene(&mut full_arena, 120.0, 0.35);
    compute_layout(&mut full_arena, root_b, 400.0, 200.0, &mut text_b).unwrap();

    // Frames 2..8: advance spring by 16ms each frame.
    // `retained_arena` skips view() and calls reemit_retained_layout();
    // `full_arena` does a full clear + view() + compute_layout().
    for step in 0..6 {
        let moving_a = retained_arena.step_animations(0.016);
        let moving_b = full_arena.step_animations(0.016);
        assert_eq!(moving_a, moving_b);
        assert!(moving_a, "spring should still be moving at step {step}");

        draw_a.clear();
        reemit_retained_layout(&mut retained_arena, root_a).unwrap();
        collect_instances(&retained_arena, root_a, 1.0, &mut text_a, &mut draw_a);

        draw_b.clear();
        full_arena.clear();
        let root_b = build_animated_scene(&mut full_arena, 120.0, 0.35);
        compute_layout(&mut full_arena, root_b, 400.0, 200.0, &mut text_b).unwrap();
        collect_instances(&full_arena, root_b, 1.0, &mut text_b, &mut draw_b);

        assert_eq!(
            draw_list_fingerprint(&draw_a),
            draw_list_fingerprint(&draw_b),
            "animation-only frame diverged from full rebuild at step {step}"
        );
    }
}

#[test]
fn scroll_damping_animation_only_frame_matches_full_rebuild_fingerprint() {
    let scroll_id: ScrollId = 7;
    let build_scroll = |arena: &mut UiArena| {
        let rows: Vec<NodeId> = (0..20)
            .map(|i| {
                let t = text(
                    arena,
                    format!("Row {i}"),
                    Rgba::rgba8(255, 255, 255, 255),
                    13.0,
                );
                div().h(32.0).child(t).build(arena)
            })
            .collect();
        div()
            .col()
            .w(300.0)
            .h(160.0)
            .scroll_y(scroll_id)
            .children(rows)
            .build(arena)
    };

    let mut retained_arena = UiArena::default();
    let mut full_arena = UiArena::default();
    let mut text_a = TextEngine::new();
    let mut text_b = TextEngine::new();
    let mut draw_a = FrameDrawList::default();
    let mut draw_b = FrameDrawList::default();

    let root_a = build_scroll(&mut retained_arena);
    compute_layout(&mut retained_arena, root_a, 300.0, 160.0, &mut text_a).unwrap();
    let root_b = build_scroll(&mut full_arena);
    compute_layout(&mut full_arena, root_b, 300.0, 160.0, &mut text_b).unwrap();

    // Target a scroll offset so visual_scroll_offsets smoothly damps toward it.
    retained_arena.visual_scroll_offsets.insert(scroll_id, 0.0);
    full_arena.visual_scroll_offsets.insert(scroll_id, 0.0);
    retained_arena.scroll_offsets.insert(scroll_id, 180.0);
    full_arena.scroll_offsets.insert(scroll_id, 180.0);

    for step in 0..5 {
        assert!(retained_arena.step_animations(0.016));
        assert!(full_arena.step_animations(0.016));

        draw_a.clear();
        reemit_retained_layout(&mut retained_arena, root_a).unwrap();
        collect_instances(&retained_arena, root_a, 1.0, &mut text_a, &mut draw_a);

        draw_b.clear();
        full_arena.clear();
        let root_b = build_scroll(&mut full_arena);
        compute_layout(&mut full_arena, root_b, 300.0, 160.0, &mut text_b).unwrap();
        collect_instances(&full_arena, root_b, 1.0, &mut text_b, &mut draw_b);

        assert_eq!(
            draw_list_fingerprint(&draw_a),
            draw_list_fingerprint(&draw_b),
            "scroll animation-only frame diverged at step {step}"
        );
    }
}

#[test]
fn opt_out_and_imperative_animations_prevent_skipping_view() {
    let mut arena = UiArena::default();
    let mut text_engine = TextEngine::new();
    let root = build_animated_scene(&mut arena, 0.0, 1.0);
    compute_layout(&mut arena, root, 400.0, 200.0, &mut text_engine).unwrap();

    assert!(arena.can_skip_view(true, false));
    assert!(!arena.can_skip_view(false, false));
    assert!(!arena.can_skip_view(true, true));

    // Calling an imperative animation marks the frame as needing a full view rebuild.
    let _ = arena.animate_spring(999, 50.0);
    assert!(!arena.can_skip_view(true, false));
}
