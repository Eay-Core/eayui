//! Headless GPU integration tests for multi-window shared glyph atlas (#171)
//! and dynamic atlas growth / oversized glyph scaling (#182).

#![cfg(not(target_arch = "wasm32"))]

use eayui_core::headless::{HeadlessRenderer, compare_rgba};
use eayui_core::text::TextEngine;
use eayui_core::{Rgba, UiArena, div, text};

const BG: Rgba = Rgba {
    r: 0.08,
    g: 0.09,
    b: 0.12,
    a: 1.0,
};
const FG: Rgba = Rgba {
    r: 1.0,
    g: 1.0,
    b: 1.0,
    a: 1.0,
};

fn count_bright_pixels(rgba: &[u8]) -> usize {
    rgba.as_chunks::<4>()
        .0
        .iter()
        .filter(|px| px[0] > 120 || px[1] > 120 || px[2] > 120)
        .count()
}

fn render_label(
    renderer: &mut HeadlessRenderer,
    engine: &mut TextEngine,
    content: &str,
    size: f32,
) -> Vec<u8> {
    let mut arena = UiArena::default();
    let label = text(&mut arena, content, FG, size);
    let root = div()
        .w(320.0)
        .h(120.0)
        .p(12.0)
        .child(label)
        .build(&mut arena);
    renderer
        .render_scene(&mut arena, engine, root, BG)
        .expect("headless render should succeed")
}

#[test]
fn second_window_renders_identical_text_on_first_frame_and_after_clear() {
    let Ok(mut win_a) = HeadlessRenderer::new(320, 120, 1.0) else {
        eprintln!("skipped: no GPU or software adapter available");
        return;
    };
    let mut win_b = HeadlessRenderer::new(320, 120, 1.0).expect("second renderer");
    let mut engine = TextEngine::new();

    // Window A renders first; Window B renders the exact same string on its first frame (#171).
    let pixels_a = render_label(&mut win_a, &mut engine, "Hello Shared Atlas", 20.0);
    let pixels_b = render_label(&mut win_b, &mut engine, "Hello Shared Atlas", 20.0);

    assert!(
        count_bright_pixels(&pixels_a) > 80,
        "window A should render visible glyphs"
    );
    assert!(
        count_bright_pixels(&pixels_b) > 80,
        "window B must render visible glyphs on its first frame"
    );
    let diff = compare_rgba(&pixels_a, &pixels_b, 320, 120, 2, 0.001);
    assert!(
        diff.passed,
        "window A and B should match: {} differing pixels",
        diff.differing_pixels
    );

    // Reverse direction: a new glyph drawn first in Window B must appear in Window A.
    let rev_b = render_label(&mut win_b, &mut engine, "Zebra 9876", 20.0);
    let rev_a = render_label(&mut win_a, &mut engine, "Zebra 9876", 20.0);
    assert!(compare_rgba(&rev_b, &rev_a, 320, 120, 2, 0.001).passed);

    // After an atlas clear, both windows re-upload cleanly without stale glyphs.
    engine.atlas.clear();
    let post_a = render_label(&mut win_a, &mut engine, "Fresh Epoch", 20.0);
    let post_b = render_label(&mut win_b, &mut engine, "Fresh Epoch", 20.0);
    assert!(count_bright_pixels(&post_a) > 60);
    assert!(compare_rgba(&post_a, &post_b, 320, 120, 2, 0.001).passed);
}

#[test]
fn atlas_growth_and_oversized_glyph_render_on_gpu() {
    let Ok(mut renderer) = HeadlessRenderer::new(320, 240, 2.0) else {
        eprintln!("skipped: no GPU or software adapter available");
        return;
    };
    let mut engine = TextEngine::new();
    // Force growth past 2048×2048 with many large glyphs, then render on GPU (#182).
    let ascii: String = (33u8..=126u8).map(char::from).collect();
    let mut scratch = Vec::new();
    for size in [40.0, 56.0, 72.0, 88.0, 104.0, 120.0, 136.0] {
        engine.shape_line_into(&ascii, 0.0, 0.0, size, 2.0, [1.0; 4], &mut scratch);
    }
    assert!(engine.atlas.size > eayui_core::text::ATLAS_INITIAL_SIZE);

    let grown = render_label(&mut renderer, &mut engine, "Grown Atlas OK", 22.0);
    assert!(
        count_bright_pixels(&grown) > 100,
        "text should render cleanly after GPU texture resize"
    );

    // Oversized glyph ('W' at 1100 px @ 2x) must render visible pixels via scaled path (#182).
    let mut big_renderer = HeadlessRenderer::new(1200, 1200, 2.0).expect("big headless renderer");
    let mut arena = UiArena::default();
    let giant = text(&mut arena, "W", FG, 1100.0);
    let root = div().w(600.0).h(600.0).child(giant).build(&mut arena);
    let pixels = big_renderer
        .render_scene(&mut arena, &mut engine, root, BG)
        .expect("oversized glyph render");
    assert!(
        count_bright_pixels(&pixels) > 10_000,
        "oversized 'W' should paint visible pixels on GPU"
    );
}
