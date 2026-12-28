//! Headless GPU pixel regression test suite (#121, #335).
//!
//! Renders 31 scenes through `HeadlessRenderer` and compares them against committed
//! reference PNGs in `tests/pixel_refs/`.
//!
//! - Regenerate references: `cargo xtask pixel-refs` (sets `EAYUI_UPDATE_PIXEL_REFS=1`)
//! - On failure, writes actual & diff PNGs to `target/pixel-diffs/`.

#![cfg(not(target_arch = "wasm32"))]

mod pixel_extra;
mod pixel_scenes;

use eayui_core::element::UiArena;
use eayui_core::headless::{HeadlessRenderer, compare_rgba, load_png, save_png};
use eayui_core::text::TextEngine;
use eayui_core::theme::EayTheme;
use pixel_extra::extra_scenes;
use pixel_scenes::{SCENE_H, SCENE_W, all_scenes};
use std::path::PathBuf;

/// Per-channel tolerance (0..=255) to absorb minor GPU / software-adapter rounding.
const CHANNEL_TOL: u8 = 8;
/// Maximum fraction of pixels allowed to exceed `CHANNEL_TOL` (1.0%).
const MAX_DIFF_RATIO: f64 = 0.01;

fn refs_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/pixel_refs")
}

fn diffs_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .join("target/pixel-diffs")
}

#[test]
fn gpu_pixel_regression_scenes() {
    let update = std::env::var("EAYUI_UPDATE_PIXEL_REFS")
        .is_ok_and(|v| v == "1" || v.eq_ignore_ascii_case("true"));

    let mut renderer =
        HeadlessRenderer::new(SCENE_W, SCENE_H, 1.0).expect("headless GPU adapter available");
    let mut text_engine = TextEngine::new_bundled();
    let dark = EayTheme::dark();
    let light = EayTheme::light();

    let mut failures = Vec::new();
    for spec in all_scenes().into_iter().chain(extra_scenes()) {
        let theme = if spec.dark { &dark } else { &light };
        let mut arena = UiArena::default();
        let root = (spec.build)(&mut arena, theme);
        let actual = renderer
            .render_scene(&mut arena, &mut text_engine, root, theme.colors.canvas)
            .unwrap_or_else(|e| panic!("scene {} failed to render: {e}", spec.name));

        let ref_path = refs_dir().join(format!("{}.png", spec.name));
        if update {
            save_png(&ref_path, SCENE_W, SCENE_H, &actual)
                .unwrap_or_else(|e| panic!("failed to write {}: {e}", ref_path.display()));
            continue;
        }

        let (rw, rh, expected) = load_png(&ref_path).unwrap_or_else(|e| {
            panic!(
                "missing reference image {} ({e}) — run `cargo xtask pixel-refs`",
                ref_path.display()
            )
        });
        assert_eq!(
            (rw, rh),
            (SCENE_W, SCENE_H),
            "reference {} has wrong dimensions",
            spec.name
        );

        let diff = compare_rgba(
            &expected,
            &actual,
            SCENE_W,
            SCENE_H,
            CHANNEL_TOL,
            MAX_DIFF_RATIO,
        );
        if !diff.passed {
            let out = diffs_dir();
            let _ = save_png(
                &out.join(format!("{}.actual.png", spec.name)),
                SCENE_W,
                SCENE_H,
                &actual,
            );
            let _ = save_png(
                &out.join(format!("{}.diff.png", spec.name)),
                SCENE_W,
                SCENE_H,
                &diff.diff_rgba,
            );
            let pct = (diff.differing_pixels as f64 / diff.total_pixels as f64) * 100.0;
            failures.push(format!(
                "  - {}: {}/{} pixels ({pct:.2}%) exceeded tol {CHANNEL_TOL} (max delta {})",
                spec.name, diff.differing_pixels, diff.total_pixels, diff.max_channel_delta
            ));
        }
    }

    assert!(
        failures.is_empty(),
        "GPU pixel regression failed ({} scene(s)):\n{}\nActual and diff PNGs written to {}",
        failures.len(),
        failures.join("\n"),
        diffs_dir().display()
    );
}
