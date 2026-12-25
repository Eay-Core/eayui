//! Shapes that are turned or made smaller keep soft edges, and a rounded clip turns with its node.

use eayui_core::headless::HeadlessRenderer;
use eayui_core::text::TextEngine;
use eayui_core::{NodeId, Rgba, UiArena, div};

const WHITE: Rgba = Rgba::rgba8(255, 255, 255, 255);

/// The coverage of each pixel of a 200x200 canvas. `None` without a GPU.
fn coverage(build: impl Fn(&mut UiArena) -> NodeId) -> Option<Vec<f32>> {
    let Ok(mut renderer) = HeadlessRenderer::new(200, 200, 1.0) else {
        eprintln!("skipped: no GPU or software adapter available");
        return None;
    };
    let mut arena = UiArena::default();
    let shape = build(&mut arena);
    let root = div()
        .row()
        .w(200.0)
        .h(200.0)
        .items_center()
        .justify_center()
        .child(shape)
        .build(&mut arena);
    let black = Rgba::rgba8(0, 0, 0, 255);
    let pixels = renderer
        .render_scene(&mut arena, &mut TextEngine::new(), root, black)
        .expect("render");
    let pixels = pixels.as_chunks::<4>().0.iter();
    Some(pixels.map(|px| f32::from(px[0]) / 255.0).collect())
}

#[test]
fn turned_boxes_have_soft_edges_and_turned_clips_stay_round() {
    let tilted = |scale: f32| {
        move |arena: &mut UiArena| {
            let tilted = div().w(120.0).h(120.0).bg(WHITE).rotate(3.0).scale(scale);
            tilted.build(arena)
        }
    };
    for scale in [1.0_f32, 0.5] {
        let Some(px) = coverage(tilted(scale)) else {
            return;
        };
        let side = 120.0 * scale;
        let area: f32 = px.iter().sum();
        assert!((area - side * side).abs() < side * 0.2, "area {area}");
        // Down each column the upper edge passes through a pixel that is only partly white.
        let half = (side * 0.4) as usize;
        for x in 100 - half..100 + half {
            let soft = (0..100).any(|y| (0.02..0.98).contains(&px[y * 200 + x]));
            assert!(soft, "a hard edge in column {x} at scale {scale}");
        }
    }

    let porthole = |arena: &mut UiArena| {
        let view = div().w(120.0).h(120.0).bg(WHITE).build(arena);
        let round = div().w(120.0).h(120.0).rounded(60.0).clip().rotate(20.0);
        round.child(view).build(arena)
    };
    let area: f32 = coverage(porthole).unwrap().iter().sum();
    let circle = std::f32::consts::PI * 60.0 * 60.0;
    assert!((area - circle).abs() < 60.0, "{area} instead of {circle}");
}
