//! Layout checks for the motion-first effects: things a node-count test cannot see.

use super::*;
use eayui_core::{
    EayTheme, FontWeight, NodeId, Rect, UiArena, div, layout::compute_layout, text::TextEngine,
};

fn centre(r: Rect) -> (f32, f32) {
    (r.x + r.width / 2.0, r.y + r.height / 2.0)
}

fn bounds(arena: &UiArena, node: NodeId) -> Rect {
    arena.nodes[node].computed_bounds
}

/// Lays `node` out in a roomy, non-stretching root.
fn lay_out(arena: &mut UiArena, engine: &mut TextEngine, node: NodeId, width: f32) {
    let root = div().col().items_start().p(40.0).child(node).build(arena);
    compute_layout(arena, root, width, 400.0, engine).expect("layout");
}

#[test]
fn rolling_number_should_centre_every_digit_inside_its_slot() {
    let theme = EayTheme::dark();
    let mut engine = TextEngine::new();
    for weight in [FontWeight::Regular, FontWeight::SemiBold, FontWeight::Bold] {
        for size in [13.0, 30.0, 56.0] {
            let mut arena = UiArena::default();
            let row = RollingNumber::new(1, 1_234_567_890.0)
                .size(size)
                .weight(weight)
                .build(&mut arena, &theme);
            lay_out(&mut arena, &mut engine, row, 2000.0);
            let slots: Vec<NodeId> = arena.nodes[row]
                .children
                .iter()
                .copied()
                .filter(|k| arena.nodes[*k].style.clip)
                .collect();
            assert_eq!(slots.len(), 10);
            for slot in slots {
                let face = arena.nodes[slot].children[0];
                let glyph = arena.nodes[face].children[0];
                let (s, g) = (bounds(&arena, slot), bounds(&arena, glyph));
                assert!(
                    g.width <= s.width && g.height <= s.height,
                    "{weight:?} {size}px digit {g:?} overflows slot {s:?}"
                );
                let ((sx, sy), (gx, gy)) = (centre(s), centre(g));
                assert!((sx - gx).abs() < 0.6 && (sy - gy).abs() < 0.6);
            }
        }
    }
}

#[test]
fn swap_should_keep_the_leaving_child_centred_over_the_new_one() {
    let mut arena = UiArena::default();
    let mut engine = TextEngine::new();
    let frame = |arena: &mut UiArena, engine: &mut TextEngine, active: bool| {
        arena.clear();
        // Different sizes: the box follows the active child, the other stays centred on it.
        let on = div().w(40.0).h(20.0).build(arena);
        let off = div().w(16.0).h(16.0).build(arena);
        let swap = Swap::new(1, active, on, off).build(arena);
        lay_out(arena, engine, swap, 600.0);
        (swap, on, off)
    };
    frame(&mut arena, &mut engine, false);
    frame(&mut arena, &mut engine, true);
    arena.step_animations(1.0 / 60.0);
    let (swap, on, off) = frame(&mut arena, &mut engine, true);
    let outer = bounds(&arena, swap);
    assert_eq!((outer.width, outer.height), (40.0, 20.0));
    assert_eq!(centre(bounds(&arena, on)), centre(outer));
    assert_eq!(centre(bounds(&arena, off)), centre(outer));
}

#[test]
fn confetti_should_burst_from_the_centre_of_its_child() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    let mut engine = TextEngine::new();
    let frame = |arena: &mut UiArena, engine: &mut TextEngine, burst: u64| {
        arena.clear();
        let child = div().w(120.0).h(36.0).build(arena);
        let node = Confetti::new(1, burst, child).build(arena, &theme);
        lay_out(arena, engine, node, 600.0);
        (node, child)
    };
    frame(&mut arena, &mut engine, 0);
    let (node, child) = frame(&mut arena, &mut engine, 1);
    // The wrapper is exactly as big as the child: the burst takes no layout space.
    assert_eq!(bounds(&arena, node), bounds(&arena, child));
    let layer = arena.nodes[node].children[1];
    let anchor = arena.nodes[layer].children[0];
    assert_eq!(
        centre(bounds(&arena, anchor)),
        centre(bounds(&arena, child))
    );
    // At the instant of the burst every piece sits on that centre.
    for piece in arena.nodes[anchor].children.clone() {
        let (px, py) = centre(bounds(&arena, piece));
        let (cx, cy) = centre(bounds(&arena, child));
        assert!((px - cx).abs() < 0.01 && (py - cy).abs() < 0.01);
    }
}

#[test]
fn text_reveal_should_wrap_between_words_never_inside_one() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    // Resting positions: mid-entrance offsets are part of the computed bounds.
    arena.reduced_motion = true;
    let mut engine = TextEngine::new();
    let row = TextReveal::new(1, "Interfaces that assemble themselves gracefully")
        .by(RevealUnit::Char)
        .size(24.0)
        .build(&mut arena, &theme);
    // Narrow enough to force several lines.
    let root = div().col().w(260.0).child(row).build(&mut arena);
    compute_layout(&mut arena, root, 260.0, 400.0, &mut engine).expect("layout");
    let words = arena.nodes[row].children.clone();
    let lines: std::collections::BTreeSet<i32> = words
        .iter()
        .map(|w| bounds(&arena, *w).y.round() as i32)
        .collect();
    assert!(lines.len() >= 2, "expected wrapping, got one line");
    for word in words {
        let w = bounds(&arena, word);
        assert!(w.x + w.width <= 260.5, "word overflows the column: {w:?}");
        let letters = arena.nodes[word].children.clone();
        // Letters sit side by side on the word's own line, in reading order.
        let mut x = w.x - 0.5;
        for letter in letters {
            let l = bounds(&arena, letter);
            assert!((l.y - w.y).abs() < 0.5 && l.x >= x);
            x = l.x;
        }
    }
}

#[test]
fn magnetic_and_loading_dots_should_take_only_their_natural_space() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    let mut engine = TextEngine::new();
    let child = div().w(100.0).h(40.0).build(&mut arena);
    let magnet = Magnetic::new(1, child).build(&mut arena);
    let dots = LoadingDots::new().build(&mut arena, &theme);
    let both = div()
        .col()
        .items_start()
        .children([magnet, dots])
        .build(&mut arena);
    lay_out(&mut arena, &mut engine, both, 600.0);
    assert_eq!(bounds(&arena, magnet), bounds(&arena, child));
    let d = bounds(&arena, dots);
    // Three 6 px dots with two gaps, in a row tall enough for the bounce.
    assert!((d.width - (3.0 * 6.0 + 2.0 * 6.0 * 0.66)).abs() < 0.1);
    assert!(d.height > 6.0 * 1.7);
}
