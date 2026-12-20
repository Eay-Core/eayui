use super::*;
use crate::IconKind;
use eayui_core::Action;
use eayui_core::{EayTheme, UiArena, text};

#[test]
fn interactive_tabs_should_clamp_active_index_and_render_active_panel() {
    assert_eq!(clamp_active_tab(0, 0), 0);
    assert_eq!(clamp_active_tab(5, 3), 2);
    assert_eq!(clamp_active_tab(1, 3), 1);

    let mut arena = UiArena::default();
    let t = EayTheme::dark();
    let p0 = text(&mut arena, "Panel 0", t.colors.text, 13.0);
    let p1 = text(&mut arena, "Panel 1", t.colors.text, 13.0);

    for variant in [
        TabVariant::Underline,
        TabVariant::Pill,
        TabVariant::Enclosed,
    ] {
        let node = InteractiveTabs::new(
            [
                InteractiveTabItem::new("Overview", Action::from_id(1))
                    .icon(IconKind::Grid)
                    .badge("2")
                    .panel(p0),
                InteractiveTabItem::new("Shaders", Action::from_id(2))
                    .on_close(Action::from_id(3))
                    .panel(p1),
                InteractiveTabItem::new("Disabled", Action::from_id(4)).disabled(true),
            ],
            1,
        )
        .variant(variant)
        .build(&mut arena, &t);
        assert_eq!(arena.nodes[node].children.len(), 2);
    }
}

#[test]
fn modal_dialog_should_respect_size_tone_and_scrim_dismissal() {
    let mut arena = UiArena::default();
    let t = EayTheme::dark();
    let body = text(&mut arena, "Dialog body", t.colors.text, 13.0);
    let hint = text(&mut arena, "Esc", t.colors.text_muted, 11.0);
    let ok = text(&mut arena, "Confirm", t.colors.on_accent, 13.0);

    let dismissible = ModalDialog::new("Confirm", Action::from_id(99))
        .size(DialogSize::Lg)
        .tone(DialogTone::Destructive)
        .icon(IconKind::AlertTriangle)
        .badge("Danger")
        .child(body)
        .footer_left(hint)
        .footer_actions([ok])
        .build(&mut arena, &t);
    assert_eq!(arena.nodes[dismissible].style.z_index, MODAL_DIALOG_Z_INDEX);
    assert_eq!(
        arena.nodes[arena.nodes[dismissible].children[0]].on_click,
        Some(99)
    );

    let blocking = ModalDialog::new("Locked", Action::from_id(100))
        .dismiss_on_scrim(false)
        .build(&mut arena, &t);
    assert_eq!(
        arena.nodes[arena.nodes[blocking].children[0]].on_click,
        None
    );
}
