use super::*;
use crate::{Button, DRAWER_Z_INDEX, PALETTE_Z_INDEX, SELECT_Z_INDEX};
use eayui_core::Action;
use eayui_core::{EayTheme, UiArena, text};

#[test]
fn overlay_z_index_layers_should_be_strictly_ordered() {
    const { assert!(DRAWER_Z_INDEX < SELECT_Z_INDEX) };
    const { assert!(SELECT_Z_INDEX < PALETTE_Z_INDEX) };
    const { assert!(PALETTE_Z_INDEX < MODAL_Z_INDEX) };
    const { assert!(MODAL_Z_INDEX < TOOLTIP_Z_INDEX) };
}

#[test]
fn modal_should_set_scrim_dismiss_and_z_index() {
    let mut arena = UiArena::default();
    let t = EayTheme::dark();
    let body = text(
        &mut arena,
        "Confirm action?",
        t.colors.text_muted,
        t.type_scale.body,
    );
    let modal = Modal::new("Delete Workspace", Action::from_id(88))
        .description("This cannot be undone.")
        .child(body)
        .build(&mut arena, &t);

    assert!(arena.nodes[modal].style.position_absolute);
    assert_eq!(arena.nodes[modal].style.z_index, MODAL_Z_INDEX);
    let scrim = arena.nodes[modal].children[0];
    assert_eq!(arena.nodes[scrim].on_click, Some(88));
}

#[test]
fn toast_should_resolve_semantic_tones() {
    let t = EayTheme::dark();
    assert_eq!(
        resolve_toast_style(&t, ToastTone::Info, ToastStyle::default()).accent,
        t.colors.info
    );
    assert_eq!(
        resolve_toast_style(&t, ToastTone::Success, ToastStyle::default()).accent,
        t.colors.success
    );
    assert_eq!(
        resolve_toast_style(&t, ToastTone::Warning, ToastStyle::default()).accent,
        t.colors.warning
    );
    assert_eq!(
        resolve_toast_style(&t, ToastTone::Danger, ToastStyle::default()).accent,
        t.colors.danger
    );
}

#[test]
fn tooltip_should_return_trigger_directly_when_hidden_and_layer_when_visible() {
    let mut arena = UiArena::default();
    let t = EayTheme::dark();
    let trig = Button::new("Hover me").build(&mut arena, &t);

    let hidden = Tooltip::new("Shortcut: Cmd+K", trig)
        .visible(false)
        .build(&mut arena, &t);
    assert_eq!(hidden, trig);

    let shown = Tooltip::new("Shortcut: Cmd+K", trig)
        .visible(true)
        .placement(TooltipPlacement::Top)
        .build(&mut arena, &t);
    assert_ne!(shown, trig);
    let bubble = arena.nodes[shown].children[0];
    assert_eq!(arena.nodes[bubble].style.z_index, TOOLTIP_Z_INDEX);
}
