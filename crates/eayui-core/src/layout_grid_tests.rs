//! CSS Grid layout unit tests (S3, #113): tracks, gaps, spans, and explicit placement.

use super::compute_layout;
use crate::element::{GridPlacement, GridTrack, UiArena, div};
use crate::text::TextEngine;

fn layout(arena: &mut UiArena, root: usize, w: f32, h: f32) {
    let mut text = TextEngine::new();
    compute_layout(arena, root, w, h, &mut text).expect("grid layout");
}

#[test]
fn grid_fixed_fr_and_auto_tracks_with_gaps() {
    let mut arena = UiArena::default();
    let c0 = div().h(40.0).build(&mut arena);
    let c1 = div().h(40.0).build(&mut arena);
    let c2 = div().w(80.0).h(40.0).build(&mut arena);
    let root = div()
        .grid_columns([GridTrack::px(100.0), GridTrack::fr(1.0), GridTrack::auto()])
        .column_gap(10.0)
        .row_gap(20.0)
        .children([c0, c1, c2])
        .build(&mut arena);

    // Viewport 400px: 100px + 10px gap + 200px (1fr) + 10px gap + 80px (auto) = 400px.
    layout(&mut arena, root, 400.0, 200.0);

    let b0 = arena.nodes[c0].computed_bounds;
    let b1 = arena.nodes[c1].computed_bounds;
    let b2 = arena.nodes[c2].computed_bounds;
    assert!((b0.x - 0.0).abs() < 0.5 && (b0.width - 100.0).abs() < 0.5);
    assert!((b1.x - 110.0).abs() < 0.5 && (b1.width - 200.0).abs() < 0.5);
    assert!((b2.x - 320.0).abs() < 0.5 && (b2.width - 80.0).abs() < 0.5);
}

#[test]
fn grid_col_span_and_row_span() {
    let mut arena = UiArena::default();
    let hero = div().col_span(2).row_span(2).build(&mut arena);
    let side_top = div().build(&mut arena);
    let side_bot = div().build(&mut arena);
    let root = div()
        .grid_cols(3)
        .grid_rows([GridTrack::px(100.0), GridTrack::px(100.0)])
        .gap(10.0)
        .children([hero, side_top, side_bot])
        .build(&mut arena);

    // Viewport 320px: 3 cols of 100px + 2 gaps of 10px.
    layout(&mut arena, root, 320.0, 210.0);

    let bh = arena.nodes[hero].computed_bounds;
    let bt = arena.nodes[side_top].computed_bounds;
    let bb = arena.nodes[side_bot].computed_bounds;
    assert!((bh.width - 210.0).abs() < 0.5);
    assert!((bh.height - 210.0).abs() < 0.5);
    assert!((bt.x - 220.0).abs() < 0.5 && (bt.y - 0.0).abs() < 0.5);
    assert!((bb.x - 220.0).abs() < 0.5 && (bb.y - 110.0).abs() < 0.5);
}

#[test]
fn grid_explicit_line_placement() {
    let mut arena = UiArena::default();
    // Place explicitly at column 2..span 2, row 2.
    let placed = div()
        .grid_column(GridPlacement::line_span(2, 2))
        .grid_row(GridPlacement::line(2))
        .build(&mut arena);
    let root = div()
        .grid_cols(3)
        .grid_rows([GridTrack::px(50.0), GridTrack::px(60.0)])
        .gap(10.0)
        .child(placed)
        .build(&mut arena);

    layout(&mut arena, root, 320.0, 120.0);

    let bp = arena.nodes[placed].computed_bounds;
    assert!((bp.x - 110.0).abs() < 0.5);
    assert!((bp.width - 210.0).abs() < 0.5);
    assert!((bp.y - 60.0).abs() < 0.5);
    assert!((bp.height - 60.0).abs() < 0.5);
}
