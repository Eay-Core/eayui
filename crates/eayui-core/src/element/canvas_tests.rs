//! Canvas paint-node tests (S4, #114): shape emission, local geometry, clipping, and draw output.

use crate::element::{Canvas, GpuShape, UiArena};
use crate::layout::compute_layout;
use crate::renderer::{FrameDrawList, collect_instances};
use crate::snapshot::draw_list_fingerprint;
use crate::text::TextEngine;
use crate::theme::Rgba;

const RED: Rgba = Rgba::rgba8(220, 40, 40, 255);
const BLUE: Rgba = Rgba::rgba8(40, 90, 220, 255);

fn layout_and_draw(arena: &mut UiArena, root: usize) -> FrameDrawList {
    let mut text = TextEngine::new();
    compute_layout(arena, root, 400.0, 300.0, &mut text).expect("canvas layout");
    let mut draw = FrameDrawList::default();
    collect_instances(arena, root, 1.0, &mut text, &mut draw);
    draw
}

#[test]
fn canvas_should_emit_one_shape_node_per_operation_in_order() {
    let mut arena = UiArena::default();
    let canvas = Canvas::new(200.0, 120.0)
        .paint(|p| {
            p.arc((60.0, 60.0), 40.0, 0.0, 0.0, 1.0, RED);
            p.line((0.0, 0.0), (100.0, 50.0), 2.0, RED);
            p.triangle((10.0, 10.0), (30.0, 10.0), (20.0, 30.0), BLUE);
            p.fill_rounded_rect([120.0, 10.0, 60.0, 40.0], 8.0, BLUE);
            p.stroke_rounded_rect([120.0, 60.0, 60.0, 40.0], 8.0, 2.0, RED);
        })
        .build(&mut arena);

    let kids = arena.nodes[canvas].children.clone();
    assert_eq!(kids.len(), 5);
    assert!(matches!(
        arena.nodes[kids[0]].style.gpu_shape,
        Some(GpuShape::Arc { .. })
    ));
    assert!(matches!(
        arena.nodes[kids[1]].style.gpu_shape,
        Some(GpuShape::Line { .. })
    ));
    assert!(matches!(
        arena.nodes[kids[2]].style.gpu_shape,
        Some(GpuShape::Triangle { .. })
    ));
    assert!(arena.nodes[kids[3]].style.gpu_shape.is_none());
    assert!(matches!(
        arena.nodes[kids[4]].style.gpu_shape,
        Some(GpuShape::RoundedStroke { stroke }) if (stroke - 2.0).abs() < f32::EPSILON
    ));
}

#[test]
fn canvas_should_clip_and_keep_its_requested_size() {
    let mut arena = UiArena::default();
    let canvas = Canvas::new(200.0, 120.0)
        .paint(|p| p.line((0.0, 0.0), (10.0, 10.0), 1.0, RED))
        .build(&mut arena);
    assert!(arena.nodes[canvas].style.clip);
    assert_eq!(arena.nodes[canvas].style.width, Some(200.0));
    assert_eq!(arena.nodes[canvas].style.height, Some(120.0));
}

#[test]
fn arc_box_should_be_centred_on_the_requested_centre() {
    let mut arena = UiArena::default();
    let canvas = Canvas::new(200.0, 200.0)
        .paint(|p| p.arc((100.0, 80.0), 50.0, 0.0, 0.0, 1.0, RED))
        .build(&mut arena);
    let draw_before = layout_and_draw(&mut arena, canvas);
    assert!(!draw_before.rects.is_empty());

    let arc = arena.nodes[canvas].children[0];
    let b = arena.nodes[arc].computed_bounds;
    // Box is padded by 1px so the shader's `min(half) - 1` outer radius equals 50.
    assert!((b.width - 102.0).abs() < 0.5);
    assert!((b.x + b.width * 0.5 - 100.0).abs() < 0.5);
    assert!((b.y + b.height * 0.5 - 80.0).abs() < 0.5);
}

#[test]
fn line_endpoints_should_map_back_to_canvas_local_coordinates() {
    let mut arena = UiArena::default();
    let from = (10.0, 20.0);
    let to = (50.0, 60.0);
    let canvas = Canvas::new(200.0, 120.0)
        .paint(|p| p.line(from, to, 4.0, RED))
        .build(&mut arena);
    layout_and_draw(&mut arena, canvas);

    let line = arena.nodes[canvas].children[0];
    let b = arena.nodes[line].computed_bounds;
    let Some(GpuShape::Line { p0, p1, .. }) = arena.nodes[line].style.gpu_shape else {
        panic!("expected a line shape");
    };
    let back = |n: [f32; 2]| (b.x + n[0] * b.width, b.y + n[1] * b.height);
    let (x0, y0) = back(p0);
    let (x1, y1) = back(p1);
    assert!((x0 - from.0).abs() < 0.01 && (y0 - from.1).abs() < 0.01);
    assert!((x1 - to.0).abs() < 0.01 && (y1 - to.1).abs() < 0.01);
}

#[test]
fn paint_called_twice_should_append_in_call_order() {
    let mut arena = UiArena::default();
    let canvas = Canvas::new(100.0, 100.0)
        .paint(|p| p.line((0.0, 0.0), (10.0, 10.0), 1.0, RED))
        .paint(|p| p.triangle((0.0, 0.0), (5.0, 0.0), (0.0, 5.0), BLUE))
        .build(&mut arena);
    let kids = arena.nodes[canvas].children.clone();
    assert_eq!(kids.len(), 2);
    assert!(matches!(
        arena.nodes[kids[0]].style.gpu_shape,
        Some(GpuShape::Line { .. })
    ));
    assert!(matches!(
        arena.nodes[kids[1]].style.gpu_shape,
        Some(GpuShape::Triangle { .. })
    ));
}

fn fingerprint_for(color: Rgba, radius: f32) -> u64 {
    let mut arena = UiArena::default();
    let canvas = Canvas::new(120.0, 80.0)
        .paint(|p| {
            p.arc((60.0, 40.0), radius, 0.0, 0.0, 3.0, color);
            p.stroke_rounded_rect([4.0, 4.0, 112.0, 72.0], 8.0, 2.0, color);
        })
        .build(&mut arena);
    let draw = layout_and_draw(&mut arena, canvas);
    draw_list_fingerprint(&draw)
}

#[test]
fn draw_list_fingerprint_should_be_stable_and_change_with_the_canvas() {
    assert_eq!(fingerprint_for(RED, 30.0), fingerprint_for(RED, 30.0));
    assert_ne!(fingerprint_for(RED, 30.0), fingerprint_for(BLUE, 30.0));
    assert_ne!(fingerprint_for(RED, 30.0), fingerprint_for(RED, 34.0));
}

#[test]
fn each_filled_primitive_should_emit_one_rect_instance() {
    let mut arena = UiArena::default();
    let canvas = Canvas::new(200.0, 120.0)
        .paint(|p| {
            p.fill_rounded_rect([0.0, 0.0, 40.0, 40.0], 4.0, RED);
            p.fill_rounded_rect([50.0, 0.0, 40.0, 40.0], 4.0, BLUE);
            p.triangle((0.0, 60.0), (30.0, 60.0), (15.0, 100.0), RED);
        })
        .build(&mut arena);
    let draw = layout_and_draw(&mut arena, canvas);
    assert_eq!(draw.rects.len(), 3);
}
