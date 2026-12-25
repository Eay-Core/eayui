//! What a transparent window hands to the desktop compositor (#271): premultiplied colours, so
//! edges get no light or dark fringe.

use eayui_core::headless::HeadlessRenderer;
use eayui_core::text::TextEngine;
use eayui_core::{BorderSides, LiquidGlass, NodeId, Rgba, UiArena, div, text};
use std::sync::{Mutex, MutexGuard, PoisonError};

/// One test at a time: the software driver in CI crashed at times with several devices at once.
fn gpu() -> MutexGuard<'static, ()> {
    static GPU: Mutex<()> = Mutex::new(());
    GPU.lock().unwrap_or_else(PoisonError::into_inner)
}

#[test]
fn shapes_and_text_over_nothing_are_premultiplied() {
    let _gpu = gpu();
    let Ok(mut renderer) = HeadlessRenderer::new(200, 100, 1.0) else {
        eprintln!("skipped: no GPU or software adapter available");
        return;
    };
    let white = Rgba::rgba8(255, 255, 255, 255);
    let mut arena = UiArena::default();
    let label = text(&mut arena, "Edge", white, 20.0);
    let solid = div().w(60.0).h(60.0).rounded(30.0).bg(white);
    let solid = solid.build(&mut arena);
    let half = div()
        .w(60.0)
        .h(60.0)
        .rounded(30.0)
        .bg(white.with_alpha(0.5));
    let half = half.build(&mut arena);
    let root = div().row().w(200.0).h(100.0).children([solid, half, label]);
    let root = root.build(&mut arena);
    let nothing = Rgba::rgba8(0, 0, 0, 0);
    let pixels = renderer
        .render_scene(&mut arena, &mut TextEngine::new(), root, nothing)
        .expect("render");

    let mut edges = 0;
    for px in pixels.as_chunks::<4>().0 {
        let (value, alpha) = (px[0], px[3]);
        assert!(
            value.abs_diff(alpha) <= 1,
            "white must equal its alpha: {px:?}"
        );
        edges += usize::from(alpha > 0 && alpha < 255);
    }
    assert!(edges > 100, "expected half-transparent pixels, got {edges}");
    assert_eq!(
        &pixels[..4],
        &[0; 4],
        "the corner outside the circle is clear"
    );
}

/// A 200x100 canvas of `clear` with a white 60x100 block at the left and a surface at x 20..180,
/// y 20..80 over it. `None` without a GPU.
fn over_a_block(clear: Rgba, surface: impl Fn(&mut UiArena) -> NodeId) -> Option<Vec<u8>> {
    let Ok(mut renderer) = HeadlessRenderer::new(200, 100, 1.0) else {
        eprintln!("skipped: no GPU or software adapter available");
        return None;
    };
    let mut arena = UiArena::default();
    let white = Rgba::rgba8(255, 255, 255, 255);
    let block = div().w(60.0).h(100.0).bg(white).build(&mut arena);
    let surface = surface(&mut arena);
    let root = div().row().w(200.0).h(100.0).children([block, surface]);
    let root = root.build(&mut arena);
    let pixels = renderer.render_scene(&mut arena, &mut TextEngine::new(), root, clear);
    Some(pixels.expect("render"))
}

fn at(pixels: &[u8], x: usize, y: usize) -> [u8; 4] {
    let i = (y * 200 + x) * 4;
    pixels[i..i + 4].try_into().expect("four bytes")
}

fn frost(arena: &mut UiArena) -> NodeId {
    let frost = div().absolute().inset(Some(20.0), None, None, Some(20.0));
    let frost = frost.w(160.0).h(60.0).rounded(12.0).backdrop_blur(8.0);
    frost.build(arena)
}

fn glass(arena: &mut UiArena) -> NodeId {
    let glass = div().absolute().inset(Some(20.0), None, None, Some(20.0));
    let glass = glass.w(160.0).h(60.0).rounded(12.0);
    glass.liquid_glass(LiquidGlass::REGULAR).build(arena)
}

#[test]
fn frost_and_glass_let_the_desktop_through() {
    let _gpu = gpu();
    for (name, surface) in [("frost", frost as fn(&mut _) -> _), ("glass", glass)] {
        let Some(pixels) = over_a_block(Rgba::rgba8(0, 0, 0, 0), surface) else {
            return;
        };
        for px in pixels.as_chunks::<4>().0 {
            assert!(
                px[..3].iter().all(|v| *v <= px[3].saturating_add(1)),
                "{name}: a colour above its alpha: {px:?}"
            );
        }
        let (over_block, over_nothing) = (at(&pixels, 36, 50), at(&pixels, 130, 50));
        assert!(over_block[3] > 240, "{name} over the block: {over_block:?}");
        assert!(
            over_nothing[3] < 10,
            "{name} over nothing: {over_nothing:?}"
        );
        let edge = at(&pixels, 60, 50);
        println!("{name}: {over_block:?} {edge:?} {over_nothing:?}");
    }
    let Some(pixels) = over_a_block(Rgba::rgba8(0, 0, 0, 0), frost) else {
        return;
    };
    let edge = at(&pixels, 60, 50);
    assert!(
        (60..200).contains(&edge[3]) && edge[0].abs_diff(edge[3]) <= 2,
        "the block's edge blurs into nothing: {edge:?}"
    );
}

#[test]
fn a_nearly_opaque_canvas_draws_frost_and_glass_like_an_opaque_one() {
    let _gpu = gpu();
    // Alpha 254/255 takes the two-draw path, 255/255 the usual one.
    for surface in [frost as fn(&mut _) -> _, glass] {
        let canvas = |a| Rgba::rgba8(40, 80, 160, a);
        let (Some(two), Some(one)) = (
            over_a_block(canvas(254), surface),
            over_a_block(canvas(255), surface),
        ) else {
            return;
        };
        let worst = two.iter().zip(&one).map(|(a, b)| a.abs_diff(*b)).max();
        assert!(worst <= Some(4), "differs by {worst:?}");
    }
}

#[test]
fn a_side_without_a_border_draws_nothing() {
    let _gpu = gpu();
    let red = Rgba::rgba8(255, 0, 0, 255);
    let left_only = |arena: &mut UiArena| {
        let line = div().absolute().inset(Some(20.0), None, None, Some(80.0));
        let line = line.w(60.0).h(40.0);
        line.border_sides(BorderSides::only(0.0, 0.0, 0.0, 2.0, red))
            .build(arena)
    };
    let Some(pixels) = over_a_block(Rgba::rgba8(0, 0, 0, 255), left_only) else {
        return;
    };
    assert!(at(&pixels, 81, 40)[0] > 200, "the left border");
    for (x, y) in [(139, 40), (110, 20), (110, 59), (139, 59)] {
        assert_eq!(at(&pixels, x, y)[..3], [0; 3], "at {x}, {y}");
    }
}
