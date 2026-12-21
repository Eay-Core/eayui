//! Measures per-frame cost of rendering 300 mixed arbitrary vector paths
//! (lines, quadratic curves, cubic curves, circular and elliptical arcs)
//! through [`eayui_core::Canvas`], comparing cold rasterisation against cached hits.

use std::f32::consts::PI;
use std::hint::black_box;
use std::time::{Duration, Instant};

use eayui_core::layout::compute_layout;
use eayui_core::text::TextEngine;
use eayui_core::{Canvas, FillRule, LineCap, LineJoin, Rgba, StrokeStyle, UiArena, VectorPath};

const PATH_COUNT: usize = 300;
const CANVAS_W: f32 = 800.0;
const CANVAS_H: f32 = 600.0;

fn make_paths(phase: f32) -> Vec<VectorPath> {
    (0..PATH_COUNT)
        .map(|i| {
            let col = (i % 20) as f32;
            let row = (i / 20) as f32;
            let x = 16.0 + col * 38.0;
            let y = 16.0 + row * 38.0;
            let wob = (phase + i as f32 * 0.17).sin() * 4.0;
            VectorPath::build(|p| match i % 4 {
                0 => {
                    p.move_to(x, y + 24.0)
                        .line_to(x + 14.0, y + wob)
                        .line_to(x + 28.0, y + 24.0)
                        .close();
                }
                1 => {
                    p.move_to(x, y + 20.0)
                        .quad_to(x + 14.0, y - 6.0 + wob, x + 28.0, y + 20.0);
                }
                2 => {
                    p.move_to(x, y + 14.0).cubic_to(
                        x + 8.0,
                        y - 4.0 + wob,
                        x + 20.0,
                        y + 32.0 - wob,
                        x + 28.0,
                        y + 14.0,
                    );
                }
                _ => {
                    p.move_to(x + 4.0, y + 14.0)
                        .arc(x + 14.0, y + 14.0, 11.0, 0.0, PI * 1.35)
                        .arc_to(12.0, 8.0, 0.2, false, true, x + 4.0, y + 14.0);
                }
            })
        })
        .collect()
}

fn bench_frame(name: &str, scale: f32, warm: bool, iters: usize) {
    let mut arena = UiArena::default();
    arena.scale_factor = scale;
    let mut text = TextEngine::new();
    let static_paths = make_paths(0.0);
    let fill_col = Rgba::rgba8(59, 130, 246, 200);
    let stroke_col = Rgba::rgba8(244, 63, 94, 255);
    let stroke = StrokeStyle::new(2.0)
        .cap(LineCap::Round)
        .join(LineJoin::Round);

    // Prime once for warm runs so the measurement captures steady-state cache hits.
    if warm {
        let root = Canvas::new(CANVAS_W, CANVAS_H)
            .paint(|p| {
                for (i, path) in static_paths.iter().enumerate() {
                    if i % 2 == 0 {
                        p.fill_path_with(path, fill_col, FillRule::NonZero);
                    } else {
                        p.stroke_path(path, &stroke, stroke_col);
                    }
                }
            })
            .build(&mut arena);
        compute_layout(&mut arena, root, CANVAS_W, CANVAS_H, &mut text).unwrap();
    }

    let mut samples: Vec<Duration> = Vec::with_capacity(iters);
    for step in 0..iters {
        let paths = if warm {
            &static_paths
        } else {
            // Mutate geometry each frame to force cold rasterisation.
            &make_paths(step as f32 * 0.25 + 1.0)
        };
        arena.clear();
        let start = Instant::now();
        let root = Canvas::new(CANVAS_W, CANVAS_H)
            .paint(|p| {
                for (i, path) in paths.iter().enumerate() {
                    if i % 2 == 0 {
                        p.fill_path_with(path, fill_col, FillRule::NonZero);
                    } else {
                        p.stroke_path(path, &stroke, stroke_col);
                    }
                }
            })
            .build(&mut arena);
        compute_layout(&mut arena, root, CANVAS_W, CANVAS_H, &mut text).unwrap();
        black_box(root);
        samples.push(start.elapsed());
    }

    samples.sort_unstable();
    let median = samples[samples.len() / 2];
    let mean = samples.iter().sum::<Duration>() / samples.len() as u32;
    println!(
        "{name:<36}  median={:>7.3} ms  mean={:>7.3} ms  ({PATH_COUNT} paths, scale={scale:.1}x)",
        median.as_secs_f64() * 1000.0,
        mean.as_secs_f64() * 1000.0,
    );
}

fn main() {
    println!(
        "eayui-core vector_paths benchmark ({PATH_COUNT} mixed paths/frame on {CANVAS_W}x{CANVAS_H})"
    );
    bench_frame("cold rasterise (new paths/frame)", 1.0, false, 15);
    bench_frame("cold rasterise (new paths/frame)", 2.0, false, 10);
    bench_frame("warm cache hit (steady frame)", 1.0, true, 100);
    bench_frame("warm cache hit (steady frame)", 2.0, true, 100);
}
