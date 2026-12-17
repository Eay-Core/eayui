use std::collections::HashSet;

use eayui_core::{EayTheme, Gradient, Rgba, UiArena};

use super::{Icon, IconCategory, IconKind, IconStyle};

#[test]
fn icon_should_allocate_geometric_primitives_inside_square_bounds() {
    let mut arena = UiArena::default();
    let t = EayTheme::dark();
    let id = Icon::new(IconKind::Plus).size(16.0).build(&mut arena, &t);
    assert!(
        !arena.nodes[id].children.is_empty(),
        "plus icon should emit rounded SDF line segments"
    );
}

#[test]
fn all_icon_kinds_should_render_non_empty_geometry_in_all_three_styles() {
    let t = EayTheme::dark();
    for style in [IconStyle::Outline, IconStyle::Fill, IconStyle::Duotone] {
        for &kind in IconKind::ALL {
            let mut arena = UiArena::default();
            let id = Icon::new(kind)
                .style(style)
                .size(20.0)
                .build(&mut arena, &t);
            assert!(
                !arena.nodes[id].children.is_empty(),
                "icon {kind:?} style {style:?} should emit SDF primitives"
            );
        }
    }
}

#[test]
fn duotone_icon_emits_fill_layer_underneath_outline_strokes() {
    let mut arena = UiArena::default();
    let t = EayTheme::dark();
    let outline = Icon::new(IconKind::Heart).size(24.0).build(&mut arena, &t);
    let duotone = Icon::duotone(IconKind::Heart)
        .color(Rgba::hex(0x6366F1))
        .secondary_color(Rgba::hex(0x06B6D4))
        .secondary_opacity(0.28)
        .size(24.0)
        .build(&mut arena, &t);
    assert!(
        arena.nodes[duotone].children.len() > arena.nodes[outline].children.len(),
        "duotone Heart should emit translucent fill primitives beneath outline strokes"
    );
}

#[test]
fn gradient_icon_attaches_projected_gpu_gradients_to_primitives() {
    let mut arena = UiArena::default();
    let t = EayTheme::dark();
    let id = Icon::duotone(IconKind::Sparkles)
        .gradient(Gradient::linear(
            135.0,
            Rgba::hex(0xF97316),
            Rgba::hex(0xF43F5E),
        ))
        .size(28.0)
        .build(&mut arena, &t);
    let has_grad = arena.nodes[id]
        .children
        .iter()
        .any(|&cid| arena.nodes[cid].style.gradient.is_some());
    assert!(
        has_grad,
        "gradient icon should attach projected GPU gradients to its SDF primitives"
    );
}

#[test]
fn icon_kind_all_has_unique_slugs_and_full_category_coverage() {
    assert!(IconKind::ALL.len() >= 360);
    let mut slugs = HashSet::new();
    let mut cats = HashSet::new();
    for &kind in IconKind::ALL {
        let slug = kind.slug();
        assert!(!slug.is_empty());
        assert!(slugs.insert(slug), "duplicate icon slug: {slug}");
        cats.insert(kind.category());
    }
    for &cat in IconCategory::ALL {
        assert!(cats.contains(&cat), "category {cat:?} has no icons");
    }
}
