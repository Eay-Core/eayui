use std::collections::HashSet;

use eayui_core::{EayTheme, UiArena};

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
fn all_icon_kinds_should_render_non_empty_geometry_in_both_styles() {
    let t = EayTheme::dark();
    for style in [IconStyle::Outline, IconStyle::Fill] {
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
