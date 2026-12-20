use super::*;
use eayui_core::{EayTheme, UiArena};

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

#[test]
fn rgba_hsv_roundtrip() {
    for hex in [0x3B82F6, 0x10B981, 0xF43F5E, 0x000000, 0xFFFFFF, 0x808080] {
        let c = Rgba::hex(hex);
        let back = HsvColor::from_rgba(c).to_rgba();
        assert!(
            close(c.r, back.r) && close(c.g, back.g) && close(c.b, back.b),
            "{hex:06X}"
        );
    }
    let red = HsvColor::from_rgba(Rgba::hex(0xFF0000));
    assert!(close(red.h, 0.0) && close(red.s, 1.0) && close(red.v, 1.0));
}

#[test]
fn formats_should_match_css() {
    let c = HsvColor::from_rgba(Rgba::hex(0x3B82F6));
    assert_eq!(c.format(ColorFormat::Hex), "#3B82F6");
    assert_eq!(c.format(ColorFormat::Rgb), "rgb(59, 130, 246)");
    assert_eq!(c.format(ColorFormat::Hsl), "hsl(217, 91%, 60%)");
    let half = HsvColor { a: 0.5, ..c };
    assert_eq!(half.format(ColorFormat::Hex), "#3B82F680");
    assert!(half.format(ColorFormat::Rgb).starts_with("rgba("));
}

#[test]
fn state_should_apply_drags_and_clicks() {
    let base = 9000;
    let swatches = [Rgba::hex(0x10B981)];
    let mut st = ColorFieldState::new(Rgba::hex(0x3B82F6));
    assert!(st.handle_drag(base, Action::from_id(base + COLOR_FIELD_SV), 1.0, 0.0));
    assert!(close(st.color.s, 1.0) && close(st.color.v, 1.0));
    assert!(st.handle_drag(base, Action::from_id(base + COLOR_FIELD_HUE), 1.0, 0.0));
    assert!(st.color.h < 360.0);
    assert!(st.handle_drag(base, Action::from_id(base + COLOR_FIELD_ALPHA), 0.25, 0.0));
    assert!(close(st.color.a, 0.25));
    assert!(st.handle_drag(base, Action::from_id(base + COLOR_FIELD_RED), 0.0, 0.0));
    assert!(close(st.color.to_rgba().r, 0.0));
    assert!(st.handle_click(base, Action::from_id(base + COLOR_FIELD_TOGGLE), &swatches));
    assert!(st.open);
    assert!(st.handle_click(base, Action::from_id(base + COLOR_FIELD_FORMAT), &swatches));
    assert_eq!(st.format, ColorFormat::Rgb);
    assert!(st.handle_click(base, Action::from_id(base + COLOR_FIELD_SWATCH), &swatches));
    assert_eq!(st.color.format(ColorFormat::Hex), "#10B981");
    assert!(!st.handle_click(
        base,
        Action::from_id(base + COLOR_FIELD_SWATCH + 5),
        &swatches
    ));
    assert!(!st.handle_drag(base, Action::from_id(base - 1), 0.5, 0.5));
}

#[test]
fn grey_channel_edit_should_keep_hue() {
    let c = HsvColor::new(210.0, 0.0, 0.5, 1.0);
    assert!(close(c.with_channel(0, 0.5).h, 210.0));
}

#[test]
fn every_variant_should_build_with_drag_targets() {
    let theme = EayTheme::dark();
    let resolved = resolve_color_field_style(&theme, ColorFieldStyle::default());
    assert_eq!(resolved.bg, theme.colors.surface);
    for variant in [
        ColorFieldVariant::Panel,
        ColorFieldVariant::Compact,
        ColorFieldVariant::Sliders,
        ColorFieldVariant::Popover,
    ] {
        let mut arena = UiArena::default();
        let _ = ColorField::new(HsvColor::from_rgba(Rgba::hex(0x3B82F6)), TestPick)
            .variant(variant)
            .open(true)
            .swatches([Rgba::hex(0x10B981)])
            .build(&mut arena, &theme);
        let drags = arena.nodes.iter().filter(|n| n.on_drag.is_some()).count();
        assert!(drags >= 2, "{variant:?} has {drags} drag targets");
    }
}

#[cfg(test)]
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct TestPick(usize);
#[cfg(test)]
impl eayui_core::Message for TestPick {}
