//! Virtual list scrolling benchmark for `eayui-components`.
//!
//! Measures per-frame rebuild + layout + draw-list emission while scrolling
//! through a 100,000-row [`eayui_components::VirtualList`].
//!
//! Run directly with:
//! `cargo bench -p eayui-components --bench virtual_list`
//! Pass `--json` for machine-readable JSON-lines output (used by `cargo xtask bench`).

use std::env;
use std::hint::black_box;
use std::time::{Duration, Instant};

use eayui_components::VirtualList;
use eayui_core::layout::compute_layout;
use eayui_core::renderer::{FrameDrawList, collect_instances};
use eayui_core::text::TextEngine;
use eayui_core::{EayTheme, ScrollId, UiArena, div, text};

const TOTAL_ITEMS: usize = 100_000;
const ROW_HEIGHT: f32 = 36.0;
const VIEWPORT_W: f32 = 960.0;
const VIEWPORT_H: f32 = 600.0;

fn main() {
    let json_mode = env::args().any(|a| a == "--json");

    let theme = EayTheme::default();
    let mut arena = UiArena::default();
    let mut text_engine = TextEngine::new();
    let mut draw_list = FrameDrawList::default();
    let scroll_id: ScrollId = 1;

    // Prime caches with one initial frame.
    let init_root = VirtualList::new(TOTAL_ITEMS, ROW_HEIGHT, VIEWPORT_H, scroll_id, |a, t, i| {
        let label = text(a, format!("Item #{i}"), t.colors.text, 13.0);
        div().row().h(ROW_HEIGHT).px(12.0).child(label).build(a)
    })
    .build(&mut arena, &theme);
    compute_layout(
        &mut arena,
        init_root,
        VIEWPORT_W,
        VIEWPORT_H,
        &mut text_engine,
    )
    .unwrap();
    collect_instances(&arena, init_root, 1.0, &mut text_engine, &mut draw_list);

    let iters = 60usize;
    let mut samples = Vec::with_capacity(iters);

    for step in 0..iters {
        let offset = (step as f32) * 72.0;
        arena.clear();
        arena.set_scroll_offset(scroll_id, offset);
        draw_list.clear();

        let start = Instant::now();
        let root = VirtualList::new(TOTAL_ITEMS, ROW_HEIGHT, VIEWPORT_H, scroll_id, |a, t, i| {
            let label = text(a, format!("Item #{i}"), t.colors.text, 13.0);
            div().row().h(ROW_HEIGHT).px(12.0).child(label).build(a)
        })
        .build(&mut arena, &theme);
        compute_layout(&mut arena, root, VIEWPORT_W, VIEWPORT_H, &mut text_engine).unwrap();
        collect_instances(&arena, root, 1.0, &mut text_engine, &mut draw_list);
        black_box(draw_list.rects.len());
        samples.push(start.elapsed());
    }

    samples.sort_unstable();
    let median_ms = samples[samples.len() / 2].as_secs_f64() * 1000.0;
    let mean_ms =
        (samples.iter().sum::<Duration>() / (samples.len() as u32)).as_secs_f64() * 1000.0;

    if json_mode {
        println!(
            r#"{{"name":"virtual_list_scroll","median_ms":{median_ms:.4},"mean_ms":{mean_ms:.4},"samples":{iters}}}"#
        );
    } else {
        println!("eayui-components virtual_list benchmark ({TOTAL_ITEMS} rows)");
        println!(
            "  {:<22} median={median_ms:>8.3} ms  mean={mean_ms:>8.3} ms  (n={iters})",
            "virtual_list_scroll"
        );
    }
}
