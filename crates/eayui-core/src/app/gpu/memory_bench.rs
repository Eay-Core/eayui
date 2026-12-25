//! Frame times with both settings of `WindowConfig::low_memory` (#287).
//!
//! Not part of `cargo xtask bench`, because it needs a real GPU:
//! `cargo test --release -p eayui-core --lib memory_bench -- --ignored --nocapture`

use super::*;
use crate::element::{UiArena, div, text};
use crate::layout::compute_layout;
use crate::renderer::collect_instances;
use crate::text::TextEngine;
use crate::theme::Rgba;
use std::time::{Duration, Instant};

const WIDTH: u32 = 1920;
const HEIGHT: u32 = 1080;
const WARM_UP: usize = 10;
const FRAMES: usize = 60;
/// Whether each round saves memory. The order cancels a slow drift of the clock speed.
const ROUNDS: [bool; 4] = [false, true, true, false];

struct Scene {
    name: String,
    /// `None` when every frame has text in a size that was not drawn before.
    list: Option<FrameDrawList>,
}

fn emit(arena: &mut UiArena, engine: &mut TextEngine, rows: Vec<crate::NodeId>) -> FrameDrawList {
    let (w, h) = (WIDTH as f32, HEIGHT as f32);
    let root = div().col().w(w).h(h).children(rows).build(arena);
    arena.scale_factor = 1.0;
    arena.viewport_width = w;
    arena.viewport_height = h;
    compute_layout(arena, root, w, h, engine).expect("layout");
    let mut list = FrameDrawList::default();
    collect_instances(arena, root, 1.0, engine, &mut list);
    list
}

fn shapes(engine: &mut TextEngine, count: usize) -> Scene {
    let mut arena = UiArena::default();
    let columns = 250;
    let rows = count / columns;
    let (w, h) = (WIDTH as f32 / columns as f32, HEIGHT as f32 / rows as f32);
    let rows = (0..rows)
        .map(|row| {
            let cells: Vec<_> = (0..columns)
                .map(|column| {
                    let shade = ((row + column) % 200) as u8 + 40;
                    let color = Rgba::rgba8(shade, 90, 160, 255);
                    div().w(w).h(h).bg(color).rounded(1.0).build(&mut arena)
                })
                .collect();
            div().row().h(h).children(cells).build(&mut arena)
        })
        .collect();
    let list = emit(&mut arena, engine, rows);
    assert!(
        list.rects.len() >= count,
        "only {} shapes",
        list.rects.len()
    );
    Scene {
        name: format!("{} shapes", list.rects.len()),
        list: Some(list),
    }
}

fn lines(engine: &mut TextEngine, size: f32, count: usize) -> FrameDrawList {
    let mut arena = UiArena::default();
    let rows = (0..count)
        .map(|i| {
            let line = format!("{i} The quick brown fox jumps over the lazy dog 0123456789. ");
            let line = line.repeat((WIDTH as f32 / (size * 32.0)) as usize);
            text(&mut arena, line, Rgba::rgba8(240, 240, 240, 255), size)
        })
        .collect();
    emit(&mut arena, engine, rows)
}

fn much_text(engine: &mut TextEngine) -> Scene {
    let list = lines(engine, 8.0, 100);
    Scene {
        name: format!("{} characters", list.glyphs.len()),
        list: Some(list),
    }
}

fn context(adapter: &wgpu::Adapter, low_memory: bool) -> GpuContext {
    let options = crate::app::WindowConfig::new()
        .low_memory(low_memory)
        .gpu_options();
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        required_limits: supported_limits(adapter),
        memory_hints: options.memory_hints(),
        ..Default::default()
    }))
    .expect("device");
    let config = wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format: wgpu::TextureFormat::Bgra8Unorm,
        width: WIDTH,
        height: HEIGHT,
        present_mode: wgpu::PresentMode::Fifo,
        alpha_mode: wgpu::CompositeAlphaMode::Opaque,
        view_formats: vec![],
        desired_maximum_frame_latency: 2,
    };
    let flag = || Arc::new(AtomicBool::new(false));
    GpuContext::build_context(None, device, queue, config, 1.0, flag(), flag())
}

/// Times of `render_into_view` alone, and of whole frames with two of them in flight.
fn draw(
    gpu: &mut GpuContext,
    engine: &mut TextEngine,
    scene: &Scene,
) -> (Vec<Duration>, Vec<Duration>) {
    let views = [(); 3].map(|()| {
        gpu.device
            .create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d {
                    width: WIDTH,
                    height: HEIGHT,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Bgra8Unorm,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            })
            .create_view(&wgpu::TextureViewDescriptor::default())
    });
    let images = ImageRegistry::default();
    let mut in_flight = std::collections::VecDeque::new();
    let (mut cpu, mut whole) = (Vec::new(), Vec::new());
    for frame in 0..WARM_UP + FRAMES {
        let grown = scene
            .list
            .is_none()
            .then(|| lines(engine, 12.0 + frame as f32 * 0.5, 4));
        let list = grown.as_ref().or(scene.list.as_ref()).expect("a list");
        let start = Instant::now();
        gpu.render_into_view(
            &views[frame % views.len()],
            WIDTH,
            HEIGHT,
            wgpu::Color::BLACK,
            list,
            &engine.atlas,
            &engine.colour_atlas,
            &images,
        );
        let drawn = start.elapsed();
        in_flight.push_back(gpu.queue.submit(None));
        if in_flight.len() > 2 {
            gpu.device
                .poll(wgpu::PollType::Wait {
                    submission_index: in_flight.pop_front(),
                    timeout: None,
                })
                .expect("poll");
        }
        if frame >= WARM_UP {
            cpu.push(drawn);
            whole.push(start.elapsed());
        }
    }
    gpu.device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll");
    (cpu, whole)
}

fn percentile(samples: &mut [Duration], percent: usize) -> f64 {
    samples.sort_unstable();
    samples[(samples.len() - 1) * percent / 100].as_secs_f64() * 1000.0
}

#[test]
#[ignore = "a benchmark that needs a real GPU"]
fn frame_times_of_both_memory_settings() {
    let mut engine = TextEngine::new();
    let mut scenes: Vec<Scene> = [5_000, 15_000, 30_000, 50_000, 100_000]
        .map(|count| shapes(&mut engine, count))
        .into();
    scenes.push(much_text(&mut engine));
    scenes.push(Scene {
        name: "growing glyph atlas".into(),
        list: None,
    });

    let instance = wgpu::Instance::default();
    for backend in [wgpu::Backends::DX12, wgpu::Backends::VULKAN] {
        for adapter in pollster::block_on(instance.enumerate_adapters(backend)) {
            let info = adapter.get_info();
            if info.device_type == wgpu::DeviceType::Cpu {
                continue;
            }
            println!(
                "\n{} ({:?}, {:?})",
                info.name, info.backend, info.device_type
            );
            println!("ms: draw call median / p95, frame median / p95 / max");
            let mut results = vec![[(); 2].map(|()| (Vec::new(), Vec::new())); scenes.len()];
            for low_memory in ROUNDS {
                let mut gpu = context(&adapter, low_memory);
                for (scene, result) in scenes.iter().zip(&mut results) {
                    let (cpu, whole) = if scene.list.is_some() {
                        draw(&mut gpu, &mut engine, scene)
                    } else {
                        // An atlas of its own, so that it starts small in every round.
                        gpu = context(&adapter, low_memory);
                        draw(&mut gpu, &mut TextEngine::new(), scene)
                    };
                    let result = &mut result[usize::from(low_memory)];
                    result.0.extend(cpu);
                    result.1.extend(whole);
                }
            }
            for (scene, result) in scenes.iter().zip(&mut results) {
                for (name, (cpu, whole)) in ["default", "low_memory"].iter().zip(result) {
                    println!(
                        "{:<22} {name:<10} {:6.2} / {:6.2}   {:6.2} / {:6.2} / {:6.2}",
                        scene.name,
                        percentile(cpu, 50),
                        percentile(cpu, 95),
                        percentile(whole, 50),
                        percentile(whole, 95),
                        percentile(whole, 100),
                    );
                }
            }
        }
    }
}
