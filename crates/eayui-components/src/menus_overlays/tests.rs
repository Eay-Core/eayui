use super::*;
use crate::{Button, MODAL_Z_INDEX};
use eayui_core::{EayTheme, UiArena, text};

#[test]
fn alert_dialog_should_mount_scrim_and_centered_dialog() {
    let mut arena = UiArena::default();
    let t = EayTheme::dark();
    let id = AlertDialog::new("Delete?", "Cannot be undone.", 1, 2).build(&mut arena, &t);
    assert_eq!(arena.nodes[id].style.z_index, MODAL_Z_INDEX);
    assert_eq!(arena.nodes[id].children.len(), 2);
}

#[test]
fn popover_should_hide_panel_when_closed_and_show_with_z_index_when_open() {
    let mut arena = UiArena::default();
    let t = EayTheme::dark();
    let trig = Button::new("Open").build(&mut arena, &t);
    let body = text(&mut arena, "Content", t.colors.text, t.type_scale.small);
    assert_eq!(
        Popover::new(trig, body).open(false).build(&mut arena, &t),
        trig
    );
    let open = Popover::new(trig, body).open(true).build(&mut arena, &t);
    assert_eq!(arena.nodes[open].children.len(), 2);
    let panel = arena.nodes[open].children[1];
    assert_eq!(arena.nodes[panel].style.z_index, POPOVER_Z_INDEX + 1);
}
