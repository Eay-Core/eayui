//! What a transparent window hands to the desktop compositor (#271): premultiplied colours, so
//! edges get no light or dark fringe.

use eayui_core::headless::HeadlessRenderer;
use eayui_core::text::TextEngine;
use eayui_core::{Rgba, UiArena, div, text};

#[test]
fn shapes_and_text_over_nothing_are_premultiplied() {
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
    for px in pixels.chunks_exact(4) {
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
