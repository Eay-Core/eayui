use crate::ControlSize;
use eayui_core::{EayTheme, UiArena};
use super::*;

#[test]
fn avatar_initials_should_handle_single_multi_and_empty_names() {
    assert_eq!(avatar_initials("Ada Lovelace"), "AL");
    assert_eq!(avatar_initials("Grace Brewster Hopper"), "GH");
    assert_eq!(avatar_initials("rust"), "RU");
    assert_eq!(avatar_initials("   "), "?");
}

#[test]
fn avatar_style_should_resolve_shape_and_status_dot() {
    let t = EayTheme::dark();
    let circle = resolve_avatar_style(
        &t,
        ControlSize::Md,
        AvatarShape::Circle,
        Some(AvatarStatus::Online),
        AvatarStyle::default(),
    );
    assert_eq!(circle.radius, t.radius.full);
    assert_eq!(circle.status_color, Some(t.colors.success));

    let square = resolve_avatar_style(
        &t,
        ControlSize::Lg,
        AvatarShape::RoundedSquare,
        Some(AvatarStatus::Busy),
        AvatarStyle::default(),
    );
    assert_eq!(square.radius, t.radius.md);
    assert_eq!(square.status_color, Some(t.colors.danger));
}

#[test]
fn skeleton_should_use_elevated_fill_and_shape_radii() {
    let t = EayTheme::dark();
    let circle = resolve_skeleton_style(&t, SkeletonShape::Circle, SkeletonStyle::default());
    assert_eq!(circle.bg, t.colors.elevated);
    assert_eq!(circle.radius, t.radius.full);

    let line = resolve_skeleton_style(&t, SkeletonShape::Line, SkeletonStyle::default());
    assert_eq!(line.radius, t.radius.sm);
}
