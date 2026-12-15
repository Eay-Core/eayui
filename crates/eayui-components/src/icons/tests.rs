use eayui_core::{EayTheme, UiArena};

use super::{Icon, IconKind, IconStyle};

#[test]
fn icon_should_allocate_geometric_primitives_inside_square_bounds() {
    let mut arena = UiArena::default();
    let t = EayTheme::dark();
    let id = Icon::new(IconKind::Plus).size(16.0).build(&mut arena, &t);
    assert!(
        !arena.nodes[id].children.is_empty(),
        "plus icon should emit bars"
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
                .size(18.0)
                .build(&mut arena, &t);
            assert!(
                !arena.nodes[id].children.is_empty(),
                "icon {kind:?} style {style:?} should emit SDF primitives"
            );
        }
    }
}

#[test]
fn icon_kind_all_matches_slug_coverage() {
    assert!(IconKind::ALL.len() >= 90);
    for &kind in IconKind::ALL {
        assert!(!kind.slug().is_empty());
    }
}
