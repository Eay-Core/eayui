use super::*;
use crate::{Button, MODAL_Z_INDEX};
use eayui_core::Action;
use eayui_core::{EayTheme, UiArena, text};

#[test]
fn alert_dialog_should_mount_scrim_and_centered_dialog() {
    let mut arena = UiArena::default();
    let t = EayTheme::dark();
    let id = AlertDialog::new(
        "Delete?",
        "Cannot be undone.",
        Action::from_id(1),
        Action::from_id(2),
    )
    .build(&mut arena, &t);
    assert_eq!(arena.nodes[id].style.z_index, MODAL_Z_INDEX);
    assert_eq!(arena.nodes[id].children.len(), 2);
}

#[test]
fn popover_should_hide_panel_when_closed_and_show_with_z_index_when_open() {
    let mut arena = UiArena::default();
    let t = EayTheme::dark();
    let trig = Button::new("Open").build(&mut arena, &t);
    let body = text(&mut arena, "Content", t.colors.text, t.type_scale.small);
    let closed = Popover::new(trig, body).open(false).build(&mut arena, &t);
    assert_eq!(arena.nodes[closed].children, vec![trig]);
    let open = Popover::new(trig, body).open(true).build(&mut arena, &t);
    assert_eq!(arena.nodes[open].children.len(), 2);
    let panel = arena.nodes[open].children[1];
    assert_eq!(arena.nodes[panel].style.z_index, POPOVER_Z_INDEX + 1);
}

#[test]
fn context_menu_should_support_rich_entries_submenus_sides_and_rtl() {
    let mut arena = UiArena::default();
    let t = EayTheme::dark();
    let surface = Button::new("Right click").build(&mut arena, &t);

    assert_eq!(
        ContextMenuSide::InlineEnd.resolve(ContextMenuDirection::Ltr),
        ContextMenuSide::Right
    );
    assert_eq!(
        ContextMenuSide::InlineEnd.resolve(ContextMenuDirection::Rtl),
        ContextMenuSide::Left
    );

    let closed = ContextMenu::rich(
        surface,
        [ContextMenuEntry::item("Back", Action::from_id(1))],
    )
    .open(false)
    .build(&mut arena, &t);
    assert_eq!(arena.nodes[closed].children, vec![surface]);

    let rich = ContextMenu::rich(
        surface,
        [
            ContextMenuEntry::label("Edit"),
            ContextMenuEntry::item("Back", Action::from_id(1)).shortcut("⌘["),
            ContextMenuEntry::separator(),
            ContextMenuEntry::checkbox("Show Bookmarks", true, Action::from_id(2)),
            ContextMenuEntry::radio("Pedro Duarte", true, Action::from_id(3)),
            ContextMenuEntry::sub(
                "More Tools",
                true,
                Action::from_id(4),
                [ContextMenuEntry::item("Save Page...", Action::from_id(5))],
            ),
            ContextMenuEntry::destructive("Delete", Action::from_id(6)),
        ],
    )
    .open(true)
    .side(ContextMenuSide::InlineEnd)
    .direction(ContextMenuDirection::Rtl)
    .on_dismiss(Action::from_id(9))
    .build(&mut arena, &t);
    assert!(arena.nodes[rich].children.len() >= 2);
}

#[test]
fn nav_links_auto_mode_wires_one_action_per_link() {
    let mut arena = UiArena::default();
    let t = EayTheme::dark();
    let links = ["Product", "Pricing", "Docs"].map(NavLink::new);
    let row = NavLinks::new(7, links)
        .indicator(NavIndicator::Pill)
        .build(&mut arena, &t);
    // No layout yet, so no indicator: just the three clickable links.
    let kids = &arena.nodes[row].children;
    assert_eq!(kids.len(), 3);
    let actions: Vec<_> = kids.iter().map(|&k| arena.nodes[k].on_click).collect();
    assert!(actions.iter().all(Option::is_some));
    assert_ne!(actions[0], actions[1]);
}

#[test]
fn navigation_menu_hovered_is_closed_without_pointer() {
    let mut arena = UiArena::default();
    assert_eq!(NavigationMenu::hovered(&mut arena, 3, 4), None);
}
