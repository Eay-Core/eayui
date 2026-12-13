use super::*;
use crate::BadgeTone;
use eayui_core::{EayTheme, Rgba};

#[test]
fn badge_style_should_use_elevated_for_neutral_and_allow_override() {
    let t = EayTheme::dark();
    let neutral = resolve_badge_style(
        &t,
        BadgeTone::Neutral,
        BadgeVariant::Solid,
        BadgeStyle::default(),
    );
    assert_eq!(neutral.bg, t.colors.elevated);
    assert_eq!(neutral.fg, t.colors.text_secondary);

    let custom = Rgba::hex(0x123456);
    let overridden = resolve_badge_style(
        &t,
        BadgeTone::Neutral,
        BadgeVariant::Solid,
        BadgeStyle {
            bg: Some(custom),
            ..Default::default()
        },
    );
    assert_eq!(overridden.bg, custom);

    let outline = resolve_badge_style(
        &t,
        BadgeTone::Accent,
        BadgeVariant::Outline,
        BadgeStyle::default(),
    );
    assert_eq!(outline.fg, t.colors.accent);
    assert_eq!(outline.border, t.colors.accent);
    assert!(outline.bg.a < 0.01);
}

#[test]
fn card_and_stat_tile_should_use_theme_surface_and_space_lg() {
    let t = EayTheme::light();
    let card_s = resolve_card_style(&t, CardStyle::default());
    assert_eq!(card_s.bg, t.colors.surface);
    assert_eq!(card_s.padding, CardSize::Default.default_spacing());
    assert_eq!(card_s.gap, CardSize::Default.default_spacing());

    let tile_s = resolve_stat_tile_style(&t, StatTileStyle::default());
    assert_eq!(tile_s.bg, t.colors.surface);
    assert_eq!(tile_s.padding, t.space.lg);
}

#[test]
fn alert_banner_should_tint_from_tone_and_allow_accent_override() {
    let t = EayTheme::dark();
    let s = resolve_alert_banner_style(&t, BadgeTone::Warning, AlertBannerStyle::default());
    assert_eq!(s.accent, t.colors.warning);
    assert_eq!(s.padding, t.space.md);
}

#[test]
fn progress_bar_should_fill_with_accent_and_allow_overrides() {
    let t = EayTheme::dark();
    let s = resolve_progress_bar_style(&t, ProgressBarStyle::default());
    assert_eq!(s.fill_bg, t.colors.accent);
    assert_eq!(s.track_bg, t.colors.elevated);
}
