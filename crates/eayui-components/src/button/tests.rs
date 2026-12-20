use super::*;
use eayui_core::Rgba;

#[test]
fn primary_variant_should_use_accent_and_on_accent() {
    let theme = EayTheme::default();
    let resolved = resolve_button_style(
        &theme,
        ButtonVariant::Primary,
        ControlSize::Md,
        ControlState::default(),
        ButtonStyle::default(),
    );
    assert_eq!(resolved.bg, Some(theme.colors.accent));
    assert_eq!(resolved.fg, theme.colors.on_accent);
}

#[test]
fn size_sm_should_map_to_sm_xs_space_and_small_type() {
    let theme = EayTheme::default();
    let resolved = resolve_button_style(
        &theme,
        ButtonVariant::Secondary,
        ControlSize::Sm,
        ControlState::default(),
        ButtonStyle::default(),
    );
    assert_eq!(
        (
            resolved.pad_x,
            resolved.pad_y,
            resolved.font_size,
            resolved.min_h
        ),
        (12.0, 5.0, theme.type_scale.small, 30.0)
    );
}

#[test]
fn size_lg_should_map_to_lg_md_space_and_label_type() {
    let theme = EayTheme::default();
    let resolved = resolve_button_style(
        &theme,
        ButtonVariant::Secondary,
        ControlSize::Lg,
        ControlState::default(),
        ButtonStyle::default(),
    );
    assert_eq!(
        (
            resolved.pad_x,
            resolved.pad_y,
            resolved.font_size,
            resolved.min_h
        ),
        (20.0, 9.0, theme.type_scale.label, 42.0)
    );
}

#[test]
fn icon_sizes_should_produce_fixed_square_dimensions() {
    let theme = EayTheme::default();
    assert_eq!(
        resolve_button_style(
            &theme,
            ButtonVariant::Outline,
            ButtonSize::IconXs,
            ControlState::default(),
            ButtonStyle::default(),
        )
        .fixed_square,
        Some(26.0)
    );
    assert_eq!(
        resolve_button_style(
            &theme,
            ButtonVariant::Outline,
            ButtonSize::IconLg,
            ControlState::default(),
            ButtonStyle::default(),
        )
        .fixed_square,
        Some(42.0)
    );
}

#[test]
fn focused_button_should_apply_2px_focus_ring_border() {
    let theme = EayTheme::default();
    let resolved = resolve_button_style(
        &theme,
        ButtonVariant::Primary,
        ControlSize::Md,
        ControlState {
            focused: true,
            disabled: false,
        },
        ButtonStyle::default(),
    );
    assert_eq!(resolved.border, Some(theme.colors.focus_ring));
    assert_eq!(resolved.border_width, super::FOCUS_RING_W);
}

#[test]
fn disabled_button_should_mute_foreground_and_clear_hover() {
    let theme = EayTheme::default();
    let resolved = resolve_button_style(
        &theme,
        ButtonVariant::Primary,
        ControlSize::Md,
        ControlState {
            focused: true,
            disabled: true,
        },
        ButtonStyle::default(),
    );
    assert_eq!(resolved.fg, theme.colors.text_muted);
    assert_eq!(resolved.hover_bg, None);
}

#[test]
fn override_radius_should_win_over_variant_default() {
    let theme = EayTheme::default();
    let resolved = resolve_button_style(
        &theme,
        ButtonVariant::Primary,
        ControlSize::Md,
        ControlState::default(),
        ButtonStyle {
            radius: Some(0.0),
            ..Default::default()
        },
    );
    assert_eq!(resolved.radius, 0.0);
}

#[test]
fn override_bg_and_fg_should_win_over_disabled_state() {
    let theme = EayTheme::default();
    let custom_bg = Rgba::hex(0x336699);
    let custom_fg = Rgba::hex(0xE6E6E6);
    let resolved = resolve_button_style(
        &theme,
        ButtonVariant::Primary,
        ControlSize::Md,
        ControlState {
            focused: false,
            disabled: true,
        },
        ButtonStyle {
            bg: Some(custom_bg),
            fg: Some(custom_fg),
            ..Default::default()
        },
    );
    assert_eq!(resolved.bg, Some(custom_bg));
    assert_eq!(resolved.fg, custom_fg);
}

#[test]
fn disabled_button_should_not_register_on_click() {
    let mut arena = UiArena::default();
    let theme = EayTheme::default();
    let id = Button::new("Disabled")
        .disabled(true)
        .on_click(Action::from_id(42))
        .build(&mut arena, &theme);
    assert_eq!(arena.nodes[id].on_click, None);
}

#[test]
fn full_width_button_should_set_width_percent() {
    let mut arena = UiArena::default();
    let theme = EayTheme::default();
    let id = Button::new("Stretch")
        .full_width(true)
        .build(&mut arena, &theme);
    assert!(arena.nodes[id].style.width_full);
}

#[test]
fn button_link_should_apply_button_variants_and_click() {
    let mut arena = UiArena::default();
    let theme = EayTheme::default();
    let id = button_link(
        &mut arena,
        &theme,
        "Login",
        ButtonVariant::Outline,
        ButtonSize::Default,
        Action::from_id(99),
    );
    assert_eq!(arena.nodes[id].on_click, Some(99));
}

#[test]
fn legacy_button_wrapper_should_register_on_click() {
    let mut arena = UiArena::default();
    let theme = EayTheme::default();
    let id = button(
        &mut arena,
        &theme,
        "Go",
        ButtonVariant::Secondary,
        Action::from_id(7),
    );
    assert_eq!(arena.nodes[id].on_click, Some(7));
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum Msg {
    Save,
}
impl eayui_core::Message for Msg {}

#[test]
fn button_should_carry_a_message_only_when_it_can_be_clicked() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    let id = Button::new("Save")
        .on_click(Msg::Save)
        .build(&mut arena, &theme);
    let action = arena.nodes[id].on_click.expect("clickable");
    assert_eq!(action, eayui_core::message_id(&Msg::Save));
    assert_eq!(arena.message_for::<Msg>(action), Some(Msg::Save));

    arena.clear();
    let id = Button::new("Save")
        .disabled(true)
        .on_click(Msg::Save)
        .build(&mut arena, &theme);
    assert_eq!(arena.nodes[id].on_click, None);
}
