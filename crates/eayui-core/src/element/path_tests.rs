use std::f32::consts::{FRAC_PI_2, PI};

use crate::element::{
    Canvas, FillRule, LineCap, LineJoin, PathBuilder, StrokeStyle, UiArena, VectorPath,
};
use crate::layout::compute_layout;
use crate::renderer::{DrawCmd, FrameDrawList, collect_instances};
use crate::snapshot::draw_list_fingerprint;
use crate::text::TextEngine;
use crate::theme::Rgba;

fn red() -> Rgba {
    Rgba::rgba8(240, 48, 48, 255)
}

fn blue() -> Rgba {
    Rgba::rgba8(56, 130, 246, 255)
}

fn render_canvas(arena: &mut UiArena, root: crate::element::NodeId) -> FrameDrawList {
    let mut text = TextEngine::new();
    compute_layout(arena, root, 400.0, 400.0, &mut text).unwrap();
    let mut list = FrameDrawList::default();
    collect_instances(arena, root, arena.scale_factor, &mut text, &mut list);
    list
}

#[test]
fn fill_and_stroke_lines_quads_cubics_and_arcs_produce_visible_pixels() {
    let mut arena = UiArena::default();
    let filled = VectorPath::build(|p| {
        p.move_to(10.0, 60.0)
            .line_to(40.0, 20.0)
            .quad_to(70.0, 5.0, 100.0, 30.0)
            .cubic_to(125.0, 50.0, 120.0, 90.0, 80.0, 100.0)
            .arc(50.0, 80.0, 20.0, 0.0, FRAC_PI_2)
            .close();
    });
    let mut arc_pb = PathBuilder::new();
    arc_pb
        .move_to(20.0, 110.0)
        .arc_to(40.0, 20.0, 0.25, false, true, 120.0, 110.0);
    let stroked = arc_pb.finish();

    let root = Canvas::new(160.0, 140.0)
        .paint(|p| {
            p.fill_path(&filled, blue());
            p.stroke_path(
                &stroked,
                &StrokeStyle::new(3.0)
                    .cap(LineCap::Round)
                    .join(LineJoin::Round)
                    .dash(&[8.0, 4.0], 0.0),
                red(),
            );
        })
        .build(&mut arena);

    let list = render_canvas(&mut arena, root);
    assert_eq!(list.images.len(), 1);
    let data = arena.images.get(list.images[0].image_id).unwrap();
    let opaque_pixels = data
        .pixels
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|px| px[3] == 255)
        .count();
    assert!(
        opaque_pixels > 500,
        "expected substantial filled/stroked area, got {opaque_pixels}"
    );
}

#[test]
fn evenodd_fill_rule_punches_a_transparent_hole() {
    let donut_squares = VectorPath::build(|p| {
        p.rect(10.0, 10.0, 80.0, 80.0);
        p.rect(30.0, 30.0, 40.0, 40.0);
    });

    let center_alpha = |rule: FillRule| -> u8 {
        let mut arena = UiArena::default();
        let root = Canvas::new(100.0, 100.0)
            .paint(|p| p.fill_path_with(&donut_squares, red(), rule))
            .build(&mut arena);
        let list = render_canvas(&mut arena, root);
        let item = &list.images[0];
        let data = arena.images.get(item.image_id).unwrap();
        let cx = ((50.0 - item.instance.rect[0]).round() as u32).min(data.width - 1);
        let cy = ((50.0 - item.instance.rect[1]).round() as u32).min(data.height - 1);
        data.pixels[((cy * data.width + cx) * 4 + 3) as usize]
    };

    assert_eq!(center_alpha(FillRule::NonZero), 255);
    assert_eq!(center_alpha(FillRule::EvenOdd), 0);
}

#[test]
fn edges_are_anti_aliased_at_all_scale_factors() {
    let curve = VectorPath::build(|p| {
        p.move_to(10.0, 70.0)
            .cubic_to(35.0, 5.0, 75.0, 95.0, 110.0, 20.0);
    });
    let stroke = StrokeStyle::new(3.0).cap(LineCap::Round);
    let mut prev_width = 0u32;

    for scale in [1.0f32, 1.5, 2.0, 3.0] {
        let mut arena = UiArena {
            scale_factor: scale,
            ..UiArena::default()
        };
        let root = Canvas::new(120.0, 100.0)
            .paint(|p| p.stroke_path(&curve, &stroke, red()))
            .build(&mut arena);
        let list = render_canvas(&mut arena, root);
        assert_eq!(list.images.len(), 1);
        let data = arena.images.get(list.images[0].image_id).unwrap();
        assert!(
            data.width > prev_width,
            "physical width should grow with scale {scale}: {} <= {prev_width}",
            data.width
        );
        prev_width = data.width;

        let mut aa_pixels = 0usize;
        for px in data.pixels.as_chunks::<4>().0 {
            if px[3] > 0 && px[3] < 255 {
                aa_pixels += 1;
                // Straight-alpha demultiplication keeps red channel un-darkened.
                assert!(
                    px[0] >= 200,
                    "expected straight-alpha RGB at scale {scale}, got {px:?}"
                );
            }
        }
        assert!(
            aa_pixels > 20,
            "expected anti-aliased edge pixels at scale {scale}, got {aa_pixels}"
        );
    }
}

#[test]
fn paths_respect_clipping_opacity_and_z_order() {
    let mut arena = UiArena::default();
    let big_circle = VectorPath::build(|p| {
        p.circle(40.0, 40.0, 80.0);
    });
    let diag = VectorPath::build(|p| {
        p.move_to(5.0, 5.0).line_to(75.0, 75.0);
    });

    let root = Canvas::new(80.0, 80.0)
        .style(|d| d.opacity(0.4))
        .paint(|p| {
            p.fill_path(&big_circle, blue());
            p.line((0.0, 40.0), (80.0, 40.0), 2.0, red());
            p.stroke_path(&diag, &StrokeStyle::new(2.0), red());
        })
        .build(&mut arena);

    let list = render_canvas(&mut arena, root);
    // Clipped to canvas bounds (80x80) even though big_circle extends to [-40..120].
    assert_eq!(list.images.len(), 2);
    let first = &list.images[0];
    assert!(first.clip_rect.is_some());
    assert!(first.instance.rect[2] <= 80.01);
    assert!(first.instance.rect[3] <= 80.01);
    // Inherited opacity propagates to image tint alpha.
    assert!((first.instance.tint[3] - 0.4).abs() < 1e-3);

    // Exact z-order: path image 0 -> SDF line rect -> path image 1.
    let order: Vec<&str> = list
        .commands
        .iter()
        .map(|cmd| match cmd {
            DrawCmd::Image(0) => "path0",
            DrawCmd::Image(1) => "path1",
            DrawCmd::Rects(_) => "line",
            _ => "other",
        })
        .collect();
    assert_eq!(order, vec!["path0", "line", "path1"]);
}

#[test]
fn contiguous_paths_batch_and_cache_hits_reuse_texture() {
    let mut arena = UiArena::default();
    let p1 = VectorPath::build(|p| {
        p.circle(30.0, 30.0, 20.0);
    });
    let p2 = VectorPath::build(|p| {
        p.move_to(10.0, 50.0).arc(50.0, 50.0, 18.0, 0.0, PI).close();
    });

    let build_once = |arena: &mut UiArena| {
        let root = Canvas::new(100.0, 100.0)
            .paint(|p| {
                p.fill_path(&p1, blue());
                p.stroke_path(&p2, &StrokeStyle::new(2.0), red());
            })
            .build(arena);
        render_canvas(arena, root)
    };

    let list1 = build_once(&mut arena);
    assert_eq!(list1.images.len(), 1);
    assert_eq!(arena.path_cache.misses, 1);
    assert_eq!(arena.path_cache.hits, 0);
    assert_eq!(arena.path_cache.len(), 1);

    arena.clear();
    let list2 = build_once(&mut arena);
    assert_eq!(list2.images.len(), 1);
    assert_eq!(list1.images[0].image_id, list2.images[0].image_id);
    assert_eq!(arena.path_cache.misses, 1);
    assert_eq!(arena.path_cache.hits, 1);
}

#[test]
fn draw_list_fingerprint_changes_when_path_geometry_changes() {
    let fp_for = |end_y: f32| {
        let mut arena = UiArena::default();
        let curve = VectorPath::build(|p| {
            p.move_to(10.0, 10.0).quad_to(50.0, 90.0, 90.0, end_y);
        });
        let root = Canvas::new(100.0, 100.0)
            .paint(|p| p.stroke_path(&curve, &StrokeStyle::new(2.0), blue()))
            .build(&mut arena);
        let list = render_canvas(&mut arena, root);
        draw_list_fingerprint(&list)
    };

    assert_eq!(fp_for(20.0), fp_for(20.0));
    assert_ne!(fp_for(20.0), fp_for(70.0));
}
