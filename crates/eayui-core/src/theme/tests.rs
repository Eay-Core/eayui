use super::*;

#[test]
fn hex_should_decode_channels() {
    assert_eq!(
        Rgba::hex(0xFF8000).to_array(),
        [1.0, 128.0 / 255.0, 0.0, 1.0]
    );
}

#[test]
fn hex_should_produce_opaque_colour() {
    assert_eq!(Rgba::hex(0x000000).a, 1.0);
}

#[test]
fn hex_should_ignore_bits_above_24() {
    assert_eq!(Rgba::hex(0xAB_FFFFFF), Rgba::hex(0xFFFFFF));
}

#[test]
fn with_alpha_should_only_change_alpha() {
    let c = Rgba::hex(0x123456).with_alpha(0.5);
    assert_eq!(
        c,
        Rgba {
            a: 0.5,
            ..Rgba::hex(0x123456)
        }
    );
}

#[test]
fn dark_preset_should_satisfy_wcag_aa_contrast_and_monochrome_accent() {
    let t = EayTheme::dark();
    let c = &t.colors;
    // Normal text on canvas & surface >= 4.5:1 (WCAG AA)
    assert!(
        contrast::contrast_ratio(c.text, c.canvas) >= 4.5,
        "text on canvas: {}",
        contrast::contrast_ratio(c.text, c.canvas)
    );
    assert!(
        contrast::contrast_ratio(c.text, c.surface) >= 4.5,
        "text on surface: {}",
        contrast::contrast_ratio(c.text, c.surface)
    );
    assert!(
        contrast::contrast_ratio(c.text_secondary, c.canvas) >= 4.5,
        "text_secondary on canvas: {}",
        contrast::contrast_ratio(c.text_secondary, c.canvas)
    );
    assert!(
        contrast::contrast_ratio(c.text_muted, c.canvas) >= 4.5,
        "text_muted on canvas: {}",
        contrast::contrast_ratio(c.text_muted, c.canvas)
    );
    // on_accent on accent >= 4.5:1 (WCAG AA)
    assert!(
        contrast::contrast_ratio(c.on_accent, c.accent) >= 4.5,
        "on_accent on accent: {}",
        contrast::contrast_ratio(c.on_accent, c.accent)
    );
    // Focus ring on surface >= 3.0:1 (WCAG UI components)
    assert!(
        contrast::contrast_ratio(c.focus_ring, c.surface) >= 3.0,
        "focus_ring on surface: {}",
        contrast::contrast_ratio(c.focus_ring, c.surface)
    );
    // Semantic status hues on surface >= 3.0:1
    assert!(contrast::contrast_ratio(c.success, c.surface) >= 3.0);
    assert!(contrast::contrast_ratio(c.warning, c.surface) >= 3.0);
    assert!(contrast::contrast_ratio(c.danger, c.surface) >= 3.0);
    // Monochrome accent: equal RGB channels (no electric cyan).
    assert!((c.accent.r - c.accent.g).abs() < 1e-6);
    assert!((c.accent.g - c.accent.b).abs() < 1e-6);
}

#[test]
fn light_preset_should_satisfy_wcag_aa_contrast_and_monochrome_accent() {
    let t = EayTheme::light();
    let c = &t.colors;
    // Normal text on canvas & surface >= 4.5:1 (WCAG AA)
    assert!(
        contrast::contrast_ratio(c.text, c.canvas) >= 4.5,
        "text on canvas: {}",
        contrast::contrast_ratio(c.text, c.canvas)
    );
    assert!(
        contrast::contrast_ratio(c.text, c.surface) >= 4.5,
        "text on surface: {}",
        contrast::contrast_ratio(c.text, c.surface)
    );
    assert!(
        contrast::contrast_ratio(c.text_secondary, c.surface) >= 4.5,
        "text_secondary on surface: {}",
        contrast::contrast_ratio(c.text_secondary, c.surface)
    );
    assert!(
        contrast::contrast_ratio(c.text_muted, c.surface) >= 4.5,
        "text_muted on surface: {}",
        contrast::contrast_ratio(c.text_muted, c.surface)
    );
    // on_accent on accent >= 4.5:1 (WCAG AA)
    assert!(
        contrast::contrast_ratio(c.on_accent, c.accent) >= 4.5,
        "on_accent on accent: {}",
        contrast::contrast_ratio(c.on_accent, c.accent)
    );
    // Focus ring on surface >= 3.0:1 (WCAG UI components)
    assert!(
        contrast::contrast_ratio(c.focus_ring, c.surface) >= 3.0,
        "focus_ring on surface: {}",
        contrast::contrast_ratio(c.focus_ring, c.surface)
    );
    // Semantic status hues on surface >= 3.0:1
    assert!(contrast::contrast_ratio(c.success, c.surface) >= 3.0);
    assert!(contrast::contrast_ratio(c.warning, c.surface) >= 3.0);
    assert!(contrast::contrast_ratio(c.danger, c.surface) >= 3.0);
    // Monochrome accent: equal RGB channels.
    assert!((c.accent.r - c.accent.g).abs() < 1e-6);
    assert!((c.accent.g - c.accent.b).abs() < 1e-6);
}

#[test]
fn default_theme_should_equal_dark_preset() {
    assert_eq!(EayTheme::default(), EayTheme::dark());
}

#[test]
fn default_theme_should_keep_previous_canvas() {
    assert_eq!(EayTheme::default().colors.canvas, Rgba::hex(0x09090B));
}

#[test]
fn default_theme_on_accent_should_match_previous_primary_foreground() {
    // The old Primary button drew its label in `bg_canvas`.
    let t = EayTheme::default();
    assert_eq!(t.colors.on_accent, t.colors.canvas);
}

#[test]
fn default_space_scale_should_sit_on_4px_grid() {
    let s = SPACE_DEFAULT;
    let all = [s.xs, s.sm, s.md, s.lg, s.xl, s.xxl];
    assert!(all.iter().all(|v| v % 4.0 == 0.0), "{all:?}");
}

#[test]
fn default_space_scale_should_be_ascending() {
    let s = SPACE_DEFAULT;
    let all = [s.xs, s.sm, s.md, s.lg, s.xl, s.xxl];
    assert!(all.windows(2).all(|w| w[0] < w[1]), "{all:?}");
}

#[test]
fn default_type_scale_should_be_ascending() {
    let t = TYPE_DEFAULT;
    let all = [t.caption, t.small, t.body, t.label, t.heading, t.title];
    assert!(all.windows(2).all(|w| w[0] < w[1]), "{all:?}");
}

#[test]
fn parse_hex_should_expand_short_form() {
    assert_eq!(Rgba::parse_hex("#f80").unwrap(), Rgba::hex(0xFF8800));
}

#[test]
fn parse_hex_should_read_six_digits() {
    assert_eq!(Rgba::parse_hex("#06B6D4").unwrap(), Rgba::hex(0x06B6D4));
}

#[test]
fn parse_hex_should_read_alpha_from_eight_digits() {
    assert_eq!(Rgba::parse_hex("#FFFFFF00").unwrap().a, 0.0);
}

#[test]
fn parse_hex_should_accept_missing_hash() {
    assert_eq!(Rgba::parse_hex("0a0a0b").unwrap(), Rgba::hex(0x0A0A0B));
}

#[test]
fn parse_hex_should_reject_bad_length() {
    assert!(matches!(
        Rgba::parse_hex("#12345"),
        Err(EayError::InvalidColor { .. })
    ));
}

#[test]
fn parse_hex_should_reject_non_hex_digit() {
    assert!(matches!(
        Rgba::parse_hex("#12345G"),
        Err(EayError::InvalidColor { .. })
    ));
}

#[test]
fn parse_hex_should_reject_multibyte_input_without_panicking() {
    assert!(Rgba::parse_hex("#ééé").is_err());
}

#[test]
fn parse_hex_should_reject_empty_input() {
    assert!(Rgba::parse_hex("#").is_err());
}

#[test]
fn color_role_get_mut_should_write_the_named_field() {
    let mut c = EayTheme::default().colors;
    *c.get_mut(ColorRole::BorderStrong) = Rgba::hex(0x123456);
    assert_eq!(c.border_strong, Rgba::hex(0x123456));
}

#[test]
fn color_role_names_should_be_unique() {
    let mut names: Vec<_> = ColorRole::ALL.iter().map(|r| r.name()).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), ColorRole::ALL.len());
}
