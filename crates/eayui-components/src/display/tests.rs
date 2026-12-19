use super::*;
use crate::BadgeTone;
use eayui_core::{EayTheme, Rgba, UiArena};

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

#[test]
fn indeterminate_progress_should_start_and_end_outside_the_track() {
    // Off the left edge at phase 0 and fully past the right edge at phase 1,
    // so the loop wraps while the segment is hidden by the track's clip.
    assert_eq!(indeterminate_offset(0.0, 200.0, 64.0), -64.0);
    assert_eq!(indeterminate_offset(1.0, 200.0, 64.0), 200.0);
    assert!((indeterminate_offset(0.5, 200.0, 64.0) - 68.0).abs() < 0.01);
}

#[test]
fn animated_progress_bar_should_ease_to_a_new_ratio() {
    let t = EayTheme::dark();
    let mut arena = UiArena::default();
    let fill_width = |arena: &mut UiArena, ratio: f32| {
        arena.clear();
        let bar = ProgressBar::new(200.0, ratio).animated(7).build(arena, &t);
        let fill = arena.nodes[bar].children[0];
        arena.nodes[fill].style.width
    };
    assert_eq!(fill_width(&mut arena, 0.25), Some(50.0));
    // A new ratio starts from the old fill and gets there over several frames.
    assert_eq!(fill_width(&mut arena, 0.75), Some(50.0));
    arena.step_animations(1.0 / 60.0);
    let mid = fill_width(&mut arena, 0.75).unwrap_or(0.0);
    assert!(mid > 50.0 && mid < 150.0, "mid-flight width {mid}");
    for _ in 0..120 {
        arena.step_animations(1.0 / 60.0);
    }
    assert_eq!(fill_width(&mut arena, 0.75), Some(150.0));
}
