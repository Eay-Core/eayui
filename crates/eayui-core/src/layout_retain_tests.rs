//! Retained layout must match a fresh full layout frame for frame.

use crate::element::{NodeId, Rect, UiArena, div, rich_text, text, text_layout, text_no_wrap};
use crate::layout::compute_layout;
use crate::text::{TextAlign, TextEngine, TextSpan};
use crate::theme::{FONT_DEFAULT, FontTokens, Rgba};

#[derive(Clone, Copy)]
struct Frame {
    rows: usize,
    label: &'static str,
    row_h: f32,
    /// When set, every row's title is a bare text node instead of a row container.
    flat_titles: bool,
    vw: f32,
    vh: f32,
    line_height: f32,
}

const BASE: Frame = Frame {
    rows: 5,
    label: "a",
    row_h: 24.0,
    flat_titles: false,
    vw: 800.0,
    vh: 600.0,
    line_height: FONT_DEFAULT.line_height,
};

fn build(arena: &mut UiArena, f: Frame) -> NodeId {
    let color = Rgba::rgba8(255, 255, 255, 255);
    let mut rows = Vec::new();
    for i in 0..f.rows {
        let title = text(arena, format!("{} row {i}", f.label), color, 13.0);
        let row = if f.flat_titles {
            title
        } else {
            div().row().h(f.row_h).gap(6.0).child(title).build(arena)
        };
        rows.push(row);
    }
    div().col().w(400.0).gap(2.0).children(rows).build(arena)
}

fn bounds(arena: &UiArena) -> Vec<Rect> {
    arena.nodes.iter().map(|n| n.computed_bounds).collect()
}

fn apply_tokens(engine: &mut TextEngine, f: Frame) {
    engine.apply_font_tokens(&FontTokens {
        line_height: f.line_height,
        ..FONT_DEFAULT
    });
}

fn fresh_bounds(f: Frame) -> Vec<Rect> {
    let mut arena = UiArena::default();
    let mut engine = TextEngine::new();
    apply_tokens(&mut engine, f);
    let root = build(&mut arena, f);
    compute_layout(&mut arena, root, f.vw, f.vh, &mut engine).expect("fresh layout");
    bounds(&arena)
}

/// Runs `frames` through one retained arena and checks each against a fresh layout.
fn assert_frames_match_fresh(frames: &[Frame]) {
    let mut arena = UiArena::default();
    let mut engine = TextEngine::new();
    for (step, &f) in frames.iter().enumerate() {
        apply_tokens(&mut engine, f);
        arena.clear();
        let root = build(&mut arena, f);
        compute_layout(&mut arena, root, f.vw, f.vh, &mut engine).expect("retained layout");
        assert_eq!(
            bounds(&arena),
            fresh_bounds(f),
            "retained layout diverged from a fresh layout at frame {step}"
        );
    }
}

#[test]
fn static_tree_reuses_layout_and_matches_fresh() {
    assert_frames_match_fresh(&[BASE, BASE, BASE]);
}

#[test]
fn text_content_change_is_remeasured() {
    let longer = Frame {
        label: "a much longer label",
        ..BASE
    };
    assert_frames_match_fresh(&[BASE, longer, BASE]);
}

#[test]
fn style_change_relayouts_the_subtree() {
    let taller = Frame {
        row_h: 40.0,
        ..BASE
    };
    assert_frames_match_fresh(&[BASE, taller]);
}

#[test]
fn adding_and_removing_nodes_matches_fresh() {
    let more = Frame { rows: 9, ..BASE };
    let fewer = Frame { rows: 2, ..BASE };
    assert_frames_match_fresh(&[BASE, more, fewer, BASE]);
}

#[test]
fn switching_text_leaves_to_containers_matches_fresh() {
    let flat = Frame {
        flat_titles: true,
        ..BASE
    };
    assert_frames_match_fresh(&[BASE, flat, BASE]);
}

#[test]
fn viewport_resize_matches_fresh() {
    let small = Frame {
        vw: 320.0,
        vh: 240.0,
        ..BASE
    };
    assert_frames_match_fresh(&[BASE, small, BASE]);
}

#[test]
fn font_token_change_remeasures_every_text_leaf() {
    let tall_lines = Frame {
        line_height: 1.6,
        ..BASE
    };
    assert_frames_match_fresh(&[BASE, tall_lines, BASE]);
}

#[test]
fn mixed_sequence_matches_fresh() {
    let frames = [
        BASE,
        Frame {
            rows: 12,
            row_h: 30.0,
            ..BASE
        },
        Frame {
            label: "changed",
            flat_titles: true,
            ..BASE
        },
        Frame {
            rows: 3,
            vw: 500.0,
            ..BASE
        },
        Frame {
            line_height: 1.3,
            rows: 8,
            ..BASE
        },
        BASE,
    ];
    assert_frames_match_fresh(&frames);
}

#[test]
fn text_style_change_is_remeasured() {
    const LONG: &str = "a sentence that needs several lines in a narrow column";
    let color = Rgba::rgba8(255, 255, 255, 255);
    let builds: [fn(&mut UiArena, Rgba) -> NodeId; 5] = [
        |a, c| text(a, LONG, c, 13.0),
        |a, c| {
            let node = text(a, LONG, c, 13.0);
            text_layout(a, node, TextAlign::Start, Some(1))
        },
        |a, c| {
            let node = text(a, LONG, c, 13.0);
            text_no_wrap(a, node)
        },
        |a, c| rich_text(a, [TextSpan::new(LONG).size(13.0)], c, 13.0),
        |a, c| rich_text(a, [TextSpan::new(LONG).size(26.0)], c, 13.0),
    ];
    let mut kept = UiArena::default();
    let mut engine = TextEngine::new();
    for build_text in builds {
        let mut fresh = UiArena::default();
        for arena in [&mut kept, &mut fresh] {
            arena.clear();
            let node = build_text(arena, color);
            let root = div().col().w(120.0).child(node).build(arena);
            compute_layout(arena, root, 800.0, 600.0, &mut engine).expect("layout");
        }
        assert_eq!(bounds(&kept), bounds(&fresh));
    }
}
