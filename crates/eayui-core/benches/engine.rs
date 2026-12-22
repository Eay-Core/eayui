//! Engine performance benchmarks for `eayui-core`.
//!
//! Covers:
//! - View build, layout, and draw-list emission at ~1k, ~10k, and ~100k nodes
//! - Text shaping with cold and warm caches
//!
//! Run directly with:
//! `cargo bench -p eayui-core --bench engine`
//! Pass `--json` for machine-readable JSON-lines output (used by `cargo xtask bench`).

use std::env;
use std::hint::black_box;
use std::time::{Duration, Instant};

use eayui_core::layout::{compute_layout, reemit_retained_layout};
use eayui_core::renderer::{FrameDrawList, collect_instances};
use eayui_core::text::TextEngine;
use eayui_core::{NodeId, Rgba, UiArena, div, text};

const VIEWPORT_W: f32 = 1280.0;
const VIEWPORT_H: f32 = 800.0;

struct BenchResult {
    name: &'static str,
    median_ms: f64,
    mean_ms: f64,
    samples: usize,
}

fn summarize(name: &'static str, mut samples: Vec<Duration>) -> BenchResult {
    samples.sort_unstable();
    let median = samples[samples.len() / 2];
    let total: Duration = samples.iter().sum();
    let mean = total / (samples.len() as u32);
    BenchResult {
        name,
        median_ms: median.as_secs_f64() * 1000.0,
        mean_ms: mean.as_secs_f64() * 1000.0,
        samples: samples.len(),
    }
}

/// Builds a realistic UI tree with `1 + rows * 4` nodes (root + rows of badge/label/value).
fn build_tree(arena: &mut UiArena, rows: usize) -> NodeId {
    build_tree_h(arena, rows, 32.0)
}

/// Same tree as [`build_tree`] with a configurable row height; changing it every frame
/// changes every row's style, which is the fully-churning worst case for retained layout.
fn build_tree_h(arena: &mut UiArena, rows: usize, row_h: f32) -> NodeId {
    let bg_row = Rgba::rgba8(24, 24, 27, 255);
    let bg_badge = Rgba::rgba8(39, 39, 42, 255);
    let fg = Rgba::rgba8(244, 244, 245, 255);
    let muted = Rgba::rgba8(161, 161, 170, 255);

    let mut row_ids = Vec::with_capacity(rows);
    for i in 0..rows {
        let badge = div().w(24.0).h(20.0).bg(bg_badge).rounded(4.0).build(arena);
        let title = text(arena, "Row item", fg, 13.0);
        let meta = text(
            arena,
            if i % 2 == 0 { "Active" } else { "Idle" },
            muted,
            12.0,
        );
        let row = div()
            .row()
            .h(row_h)
            .gap(8.0)
            .p(4.0)
            .bg(bg_row)
            .rounded(6.0)
            .children([badge, title, meta])
            .build(arena);
        row_ids.push(row);
    }

    div()
        .col()
        .w(VIEWPORT_W)
        .h(VIEWPORT_H)
        .gap(4.0)
        .children(row_ids)
        .build(arena)
}

fn bench_tree_stages(rows: usize, suffix: &'static str, iters: usize) -> Vec<BenchResult> {
    let (build_name, layout_name, draw_name) = match suffix {
        "1k" => ("view_build_1k", "layout_1k", "draw_list_1k"),
        "10k" => ("view_build_10k", "layout_10k", "draw_list_10k"),
        _ => ("view_build_100k", "layout_100k", "draw_list_100k"),
    };

    let mut arena = UiArena::default();
    let mut text_engine = TextEngine::new();
    let mut draw_list = FrameDrawList::default();

    // Prime text shaping cache once so layout/draw-list measure tree work rather than first-glyph raster.
    let warmup_root = build_tree(&mut arena, rows.min(16));
    compute_layout(
        &mut arena,
        warmup_root,
        VIEWPORT_W,
        VIEWPORT_H,
        &mut text_engine,
    )
    .unwrap();
    collect_instances(&arena, warmup_root, 1.0, &mut text_engine, &mut draw_list);

    let mut build_samples = Vec::with_capacity(iters);
    let mut layout_samples = Vec::with_capacity(iters);
    let mut draw_samples = Vec::with_capacity(iters);

    for _ in 0..iters {
        arena.clear();
        draw_list.clear();

        let t0 = Instant::now();
        let root = build_tree(&mut arena, rows);
        black_box(root);
        build_samples.push(t0.elapsed());

        let t1 = Instant::now();
        compute_layout(&mut arena, root, VIEWPORT_W, VIEWPORT_H, &mut text_engine).unwrap();
        layout_samples.push(t1.elapsed());

        let t2 = Instant::now();
        collect_instances(&arena, root, 1.0, &mut text_engine, &mut draw_list);
        black_box(draw_list.rects.len());
        draw_samples.push(t2.elapsed());
    }

    vec![
        summarize(build_name, build_samples),
        summarize(layout_name, layout_samples),
        summarize(draw_name, draw_samples),
    ]
}

fn sample_strings() -> Vec<String> {
    (0..50)
        .map(|i| {
            format!(
                "Benchmark paragraph #{i:02}: Pure Rust GPU-accelerated UI rendering with cosmic-text shaping and flexbox layout."
            )
        })
        .collect()
}

/// Layout only, with every row's height changing each frame (all styles dirty).
fn bench_layout_churn(rows: usize, name: &'static str, iters: usize) -> BenchResult {
    let mut arena = UiArena::default();
    let mut text_engine = TextEngine::new();
    let mut samples = Vec::with_capacity(iters);
    for step in 0..iters {
        arena.clear();
        let row_h = 32.0 + (step % 2) as f32;
        let root = build_tree_h(&mut arena, rows, row_h);
        let start = Instant::now();
        compute_layout(&mut arena, root, VIEWPORT_W, VIEWPORT_H, &mut text_engine).unwrap();
        black_box(root);
        samples.push(start.elapsed());
    }
    summarize(name, samples)
}

/// Animation-only frame on a 10k-node screen with one running spring: skips `view()`
/// and re-emits bounds + draw list from the retained tree (#119).
fn bench_anim_only_10k(iters: usize) -> BenchResult {
    let mut arena = UiArena::default();
    let mut text_engine = TextEngine::new();
    let mut draw_list = FrameDrawList::default();

    let root = build_tree(&mut arena, 2_500);
    let animated_row = arena.nodes[root].children[0];
    arena.bind_spring_translate_x(animated_row, 42, 0.0);
    compute_layout(&mut arena, root, VIEWPORT_W, VIEWPORT_H, &mut text_engine).unwrap();
    // Kick off the spring toward a new target.
    arena.bind_spring_translate_x(animated_row, 42, 120.0);

    let mut samples = Vec::with_capacity(iters);
    for _ in 0..iters {
        arena.step_animations(0.008);
        draw_list.clear();
        let start = Instant::now();
        reemit_retained_layout(&mut arena, root).unwrap();
        collect_instances(&arena, root, 1.0, &mut text_engine, &mut draw_list);
        black_box(draw_list.rects.len());
        samples.push(start.elapsed());
    }
    summarize("anim_only_10k", samples)
}

fn bench_text_shaping_cold(iters: usize) -> BenchResult {
    let strings = sample_strings();
    let mut samples = Vec::with_capacity(iters);
    let color = [1.0, 1.0, 1.0, 1.0];

    for _ in 0..iters {
        // Construct a fresh engine outside the timed region so we measure cold shaping,
        // not system font-database discovery.
        let mut engine = TextEngine::new();
        let mut glyphs = Vec::with_capacity(4096);

        let start = Instant::now();
        for (idx, s) in strings.iter().enumerate() {
            engine.shape_text_into(
                s,
                0.0,
                idx as f32 * 20.0,
                Some(480.0),
                14.0,
                1.0,
                color,
                &mut glyphs,
            );
        }
        black_box(glyphs.len());
        samples.push(start.elapsed());
    }

    summarize("text_shaping_cold", samples)
}

fn bench_text_shaping_warm(iters: usize) -> BenchResult {
    let strings = sample_strings();
    let mut engine = TextEngine::new();
    let mut glyphs = Vec::with_capacity(4096);
    let color = [1.0, 1.0, 1.0, 1.0];

    // Prime the shaping and glyph atlas caches.
    for (idx, s) in strings.iter().enumerate() {
        engine.shape_text_into(
            s,
            0.0,
            idx as f32 * 20.0,
            Some(480.0),
            14.0,
            1.0,
            color,
            &mut glyphs,
        );
    }

    let mut samples = Vec::with_capacity(iters);
    for _ in 0..iters {
        glyphs.clear();
        let start = Instant::now();
        for (idx, s) in strings.iter().enumerate() {
            engine.shape_text_into(
                s,
                0.0,
                idx as f32 * 20.0,
                Some(480.0),
                14.0,
                1.0,
                color,
                &mut glyphs,
            );
        }
        black_box(glyphs.len());
        samples.push(start.elapsed());
    }

    summarize("text_shaping_warm", samples)
}

/// Caret lookup while typing in a 2,000-line field: one line changes per sample, so
/// the per-line caret cache reshapes only that line (#183).
fn bench_caret_typing_2k_lines(iters: usize) -> BenchResult {
    let mut te = TextEngine::new();
    let mut lines: Vec<String> = (0..2_000)
        .map(|i| format!("let value_{i} = compute(item_{i}, offset_{i});"))
        .collect();
    let mut samples = Vec::with_capacity(iters);
    for _ in 0..iters {
        lines[1_000].push('x');
        let content = lines.join("\n");
        let start = Instant::now();
        let stops = te.caret_stops(
            black_box(&content),
            13.0,
            eayui_core::FontWeight::Regular,
            eayui_core::FontFamily::Mono,
            None,
        );
        black_box(stops.len());
        samples.push(start.elapsed());
    }
    summarize("caret_typing_2k_lines", samples)
}

/// Draw-list emission for a 300 px scroll view with 2,000 rows: culling skips
/// off-screen rows and avoids shaping their text (#186).
fn bench_scroll_list_2k(iters: usize) -> BenchResult {
    let mut arena = UiArena::default();
    let mut text_engine = TextEngine::new();
    let mut draw_list = FrameDrawList::default();
    let bg_row = Rgba::rgba8(24, 24, 27, 255);
    let fg = Rgba::rgba8(244, 244, 245, 255);
    let mut rows = Vec::with_capacity(2_000);
    for i in 0..2_000 {
        let label = text(&mut arena, format!("Scroll row #{i:04}"), fg, 13.0);
        rows.push(
            div()
                .w(400.0)
                .h(30.0)
                .bg(bg_row)
                .child(label)
                .build(&mut arena),
        );
    }
    let root = div()
        .w(420.0)
        .h(300.0)
        .scroll_y(1)
        .children(rows)
        .build(&mut arena);
    compute_layout(&mut arena, root, 420.0, 300.0, &mut text_engine).unwrap();
    collect_instances(&arena, root, 1.0, &mut text_engine, &mut draw_list);

    let mut samples = Vec::with_capacity(iters);
    for _ in 0..iters {
        draw_list.clear();
        let start = Instant::now();
        collect_instances(&arena, root, 1.0, &mut text_engine, &mut draw_list);
        black_box((draw_list.rects.len(), draw_list.glyphs.len()));
        samples.push(start.elapsed());
    }
    summarize("scroll_list_2k_draw", samples)
}

fn main() {
    let json_mode = env::args().any(|a| a == "--json");

    let mut results = Vec::new();
    results.extend(bench_tree_stages(250, "1k", 25));
    results.extend(bench_tree_stages(2_500, "10k", 9));
    results.extend(bench_tree_stages(25_000, "100k", 3));
    results.push(bench_layout_churn(2_500, "layout_churn_10k", 9));
    results.push(bench_anim_only_10k(25));
    results.push(bench_scroll_list_2k(50));
    results.push(bench_text_shaping_cold(5));
    results.push(bench_text_shaping_warm(50));
    results.push(bench_caret_typing_2k_lines(20));

    if json_mode {
        for r in &results {
            println!(
                r#"{{"name":"{}","median_ms":{:.4},"mean_ms":{:.4},"samples":{}}}"#,
                r.name, r.median_ms, r.mean_ms, r.samples
            );
        }
    } else {
        println!("eayui-core engine benchmarks");
        for r in &results {
            println!(
                "  {:<22} median={:>8.3} ms  mean={:>8.3} ms  (n={})",
                r.name, r.median_ms, r.mean_ms, r.samples
            );
        }
    }
}
