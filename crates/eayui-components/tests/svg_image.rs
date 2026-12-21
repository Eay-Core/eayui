use eayui_components::Image;
use eayui_core::layout::compute_layout;
use eayui_core::renderer::{FrameDrawList, collect_instances};
use eayui_core::text::TextEngine;
use eayui_core::{EayTheme, UiArena};

const SAMPLE_LOGO_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">
  <rect x="8" y="8" width="84" height="84" rx="20" fill="#2563EB"/>
  <circle cx="50" cy="50" r="24" fill="#F8FAFC"/>
  <polygon points="50,32 64,60 36,60" fill="#2563EB"/>
</svg>"##;

fn render(arena: &mut UiArena, root: eayui_core::NodeId) -> FrameDrawList {
    let mut text = TextEngine::new();
    compute_layout(arena, root, 400.0, 400.0, &mut text).unwrap();
    let mut list = FrameDrawList::default();
    collect_instances(arena, root, arena.scale_factor, &mut text, &mut list);
    list
}

#[test]
fn svg_loads_from_bytes_and_displays_through_image_component() {
    let theme = EayTheme::default();
    let mut arena = UiArena::default();
    let root = Image::svg(SAMPLE_LOGO_SVG)
        .size(96.0, 96.0)
        .build(&mut arena, &theme);

    let list = render(&mut arena, root);
    assert_eq!(list.images.len(), 1);
    let data = arena.images.get(list.images[0].image_id).unwrap();
    assert_eq!((data.width, data.height), (96, 96));
    let visible = data
        .pixels
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|p| p[3] > 0)
        .count();
    assert!(
        visible > 4000,
        "expected rendered SVG pixels, got {visible}"
    );
}

#[test]
fn svg_rasterises_at_scale_factor_and_rerasterises_on_size_change() {
    let theme = EayTheme::default();
    let mut arena = UiArena::default();

    arena.scale_factor = 1.0;
    let r1 = Image::svg(SAMPLE_LOGO_SVG)
        .size(64.0, 64.0)
        .build(&mut arena, &theme);
    let l1 = render(&mut arena, r1);
    let id_1x = l1.images[0].image_id;
    let d1 = arena.images.get(id_1x).unwrap().width;
    assert_eq!(d1, 64);

    // Increasing device scale factor to 2x re-rasterises at 2x resolution.
    arena.clear();
    arena.scale_factor = 2.0;
    let r2 = Image::svg(SAMPLE_LOGO_SVG)
        .size(64.0, 64.0)
        .build(&mut arena, &theme);
    let l2 = render(&mut arena, r2);
    let id_2x = l2.images[0].image_id;
    assert_ne!(id_1x, id_2x);
    assert_eq!(arena.images.get(id_2x).unwrap().width, 128);

    // Meaningful display size change also re-rasterises at the new size.
    arena.clear();
    arena.scale_factor = 1.0;
    let r3 = Image::svg(SAMPLE_LOGO_SVG)
        .size(160.0, 160.0)
        .build(&mut arena, &theme);
    let l3 = render(&mut arena, r3);
    let id_big = l3.images[0].image_id;
    assert_ne!(id_1x, id_big);
    assert_eq!(arena.images.get(id_big).unwrap().width, 160);
}

#[test]
fn svg_caches_rasterised_results_across_frames() {
    let theme = EayTheme::default();
    let mut arena = UiArena::default();

    let r1 = Image::svg(SAMPLE_LOGO_SVG)
        .size(80.0, 80.0)
        .build(&mut arena, &theme);
    let l1 = render(&mut arena, r1);
    let id1 = l1.images[0].image_id;
    let gen1 = arena.images.get(id1).unwrap().generation;

    arena.clear();
    let r2 = Image::svg(SAMPLE_LOGO_SVG)
        .size(80.0, 80.0)
        .build(&mut arena, &theme);
    let l2 = render(&mut arena, r2);
    let id2 = l2.images[0].image_id;
    let gen2 = arena.images.get(id2).unwrap().generation;

    assert_eq!(id1, id2);
    assert_eq!(
        gen1, gen2,
        "second frame should reuse cached texture without re-inserting"
    );
}

#[test]
fn invalid_svg_produces_image_error_state_without_panicking() {
    let theme = EayTheme::default();
    let mut arena = UiArena::default();
    let root = Image::svg(b"<svg><not valid xml")
        .size(120.0, 120.0)
        .build(&mut arena, &theme);

    let list = render(&mut arena, root);
    // Error card renders instead of an image quad, with zero panic.
    assert!(list.images.is_empty());
    assert!(!list.rects.is_empty());
}
