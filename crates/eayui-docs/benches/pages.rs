//! Whole frames of real docs pages without a GPU: view, layout and draw list, per stage.
//!
//! `cargo bench -p eayui-docs --bench pages`

use std::hint::black_box;
use std::time::Instant;

use eayui_core::layout::compute_layout;
use eayui_core::renderer::{FrameDrawList, collect_instances};
use eayui_core::text::TextEngine;
use eayui_core::{EayApp, UiArena};
use eayui_docs::{DocsApp, Route};

/// Frames right after the start, while the cards of a page still move.
const FRAMES: usize = 90;
const SIZE: (f32, f32) = (1440.0, 900.0);

/// Median and 95th percentile.
fn spread(v: &mut [f64]) -> (f64, f64) {
    v.sort_by(f64::total_cmp);
    (v[v.len() / 2], v[v.len() * 95 / 100])
}

fn page(name: &str, route: Route) {
    let mut app = DocsApp::new(route);
    let mut arena = UiArena::default();
    (arena.viewport_width, arena.viewport_height) = SIZE;
    arena.scale_factor = 2.0;
    let mut te = TextEngine::new();
    let mut list = FrameDrawList::default();
    let theme = *app.theme();
    let mut stages: [Vec<f64>; 4] = Default::default();
    for frame in 0..FRAMES {
        arena.step_animations(1.0 / 60.0);
        list.clear();
        te.prepare_frame();
        let t0 = Instant::now();
        arena.clear();
        app.on_frame(&mut arena, &theme);
        let root = app.view(&mut arena, &theme);
        let t1 = Instant::now();
        compute_layout(&mut arena, root, SIZE.0, SIZE.1, &mut te).unwrap();
        let t2 = Instant::now();
        collect_instances(&arena, root, 2.0, &mut te, &mut list);
        let t3 = Instant::now();
        black_box(list.rects.len());
        // The first frame shapes every text.
        if frame > 0 {
            for (s, d) in stages.iter_mut().zip([t1 - t0, t2 - t1, t3 - t2, t3 - t0]) {
                s.push(d.as_secs_f64() * 1000.0);
            }
        }
    }
    let [view, layout, draw, (total, slow)] = stages.map(|mut s| spread(&mut s));
    println!(
        "{name:<11} {:>6} nodes  view {:>6.3}  layout {:>6.3}  draw {:>6.3}  frame {total:>6.3}  p95 {slow:>6.3} ms",
        arena.nodes.len(),
        view.0,
        layout.0,
        draw.0,
    );
}

fn main() {
    let only = std::env::args().nth(1).filter(|a| !a.starts_with('-'));
    for (name, route) in [
        ("home", Route::Home),
        ("docs", Route::Docs),
        ("components", Route::ComponentsIndex),
        ("blocks", Route::Blocks),
        ("charts", Route::Charts),
        ("icons", Route::Icons),
        ("typeset", Route::Typeset),
        ("motion", Route::Motion),
        ("themes", Route::Themes),
        ("ai", Route::Ai),
        ("changelog", Route::Changelog),
    ] {
        if only.as_deref().is_none_or(|o| o == name) {
            page(name, route);
        }
    }
}
