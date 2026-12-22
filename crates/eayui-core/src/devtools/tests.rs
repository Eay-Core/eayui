use super::*;
use crate::element::{Accessible, EdgeInsets, div, text};
use crate::layout::compute_layout;
use crate::renderer::{FrameDrawList, collect_instances};
use crate::text::TextEngine;
use crate::theme::Rgba;

const WHITE: Rgba = Rgba::rgba8(255, 255, 255, 255);

fn rect(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}

/// root > card (padding 10, margin 20/5) > label, plus one node that is never mounted.
fn nested(arena: &mut UiArena, engine: &mut TextEngine) -> (NodeId, NodeId, NodeId) {
    let label = text(arena, "é".repeat(200), WHITE, 14.0);
    let card = div()
        .w(100.0)
        .h(60.0)
        .p(10.0)
        .bg(WHITE)
        .margin(EdgeInsets {
            top: 5.0,
            right: 0.0,
            bottom: 0.0,
            left: 20.0,
        })
        .accessible(Accessible::new(AccessRole::Group, "Card"))
        .debug_label("Card")
        .child(label)
        .build(arena);
    let _orphan = div().build(arena);
    let root = div().col().items_start().child(card).build(arena);
    compute_layout(arena, root, 400.0, 300.0, engine).expect("layout");
    (root, card, label)
}

#[test]
fn an_empty_arena_gives_an_empty_snapshot() {
    let snap = InspectSnapshot::capture(&UiArena::default());
    assert!(snap.nodes.is_empty() && snap.root.is_none() && snap.paint_order.is_empty());
}

#[test]
fn a_nested_tree_keeps_its_hierarchy_and_box_model() {
    let mut arena = UiArena::default();
    let (root, card, label) = nested(&mut arena, &mut TextEngine::new());
    let snap = InspectSnapshot::capture(&arena);

    assert_eq!((snap.root, snap.nodes.len()), (Some(root), 4));
    assert_eq!(snap.nodes[root].parent, None);
    assert_eq!(snap.nodes[card].parent, Some(root));
    assert_eq!(snap.nodes[label].parent, Some(card));
    assert_eq!(snap.nodes[root].children, [card]);
    assert_eq!(
        snap.paint_order,
        [root, card, label],
        "unmounted nodes are not painted"
    );

    let node = &snap.nodes[card];
    assert_eq!(node.border_box, rect(20.0, 5.0, 100.0, 60.0));
    assert_eq!(node.margin_box(), rect(0.0, 0.0, 120.0, 65.0));
    assert_eq!(node.content_box(), rect(30.0, 15.0, 80.0, 40.0));
    assert_eq!(node.access, Some((AccessRole::Group, "Card".into())));
    assert_eq!(
        snap.nodes[label].text.as_ref().map(|t| t.chars().count()),
        Some(80)
    );
}

#[test]
fn debug_label_records_the_name_and_the_calling_line() {
    let mut arena = UiArena::default();
    let line = line!() + 1;
    let node = div().debug_label("Sidebar").build(&mut arena);
    let tag = arena.nodes[node].debug.expect("tag");
    assert_eq!((tag.name, tag.line), ("Sidebar", line));
    assert!(tag.file.ends_with("tests.rs"), "{}", tag.file);
    let plain = div().build(&mut arena);
    assert_eq!(arena.nodes[plain].debug, None);
}

#[test]
fn a_recorded_frame_stores_counts_and_timings_without_touching_layout() {
    let (mut arena, mut engine) = (UiArena::default(), TextEngine::new());
    let mut list = FrameDrawList::default();
    let mut recorder = FrameRecorder::default();
    for frame in 0..2 {
        list.clear();
        arena.clear();
        engine.prepare_frame();
        recorder.begin(1.0 / 60.0);
        recorder.view_done();
        let (root, card, _) = nested(&mut arena, &mut engine);
        recorder.layout_done(false);
        collect_instances(&arena, root, 1.0, &mut engine, &mut list);
        recorder.emit_done(&mut arena, &list, &engine);
        recorder.submitted(&mut arena);

        let stats = arena.inspect_snapshot().expect("snapshot").stats;
        assert_eq!((stats.nodes, stats.rects), (4, list.rects.len()));
        assert!(stats.glyphs > 0 && stats.commands > 0 && stats.scissor_batches > 0);
        let sum = stats.view_ms + stats.layout_ms + stats.emit_ms + stats.gpu_submit_ms;
        assert!((stats.total_ms - sum).abs() < 1e-3);
        // The second frame draws the same label, so it comes from the cache.
        assert_eq!(
            (stats.shape_hits, stats.shape_misses),
            if frame == 0 { (0, 1) } else { (1, 0) }
        );
        assert_eq!(
            arena.nodes[card].computed_bounds,
            rect(20.0, 5.0, 100.0, 60.0)
        );
    }
}

#[test]
fn the_frame_rate_ignores_pauses() {
    let mut recorder = FrameRecorder::default();
    let mut arena = UiArena::default();
    let mut fps_after = |gap: f32| {
        recorder.begin(gap);
        recorder.submitted(&mut arena);
        recorder.emit_done(&mut arena, &FrameDrawList::default(), &TextEngine::new());
        arena.inspect_snapshot().expect("snapshot").stats.fps
    };
    assert_eq!(fps_after(f32::NAN), 0.0, "the first web frame has no gap");
    fps_after(0.02);
    assert!((fps_after(0.02) - 50.0).abs() < 0.1);
    assert_eq!(fps_after(5.0), 0.0);
    assert!((fps_after(0.01) - 100.0).abs() < 0.1);
}
