use super::*;
use eayui_core::Action;
use eayui_core::{EayTheme, UiArena, text};

#[test]
fn select_should_resolve_placeholder_and_open_menu_with_z_index() {
    let t = EayTheme::dark();
    let opts = [
        SelectOption::new("Metal", Action::from_id(1)),
        SelectOption::new("Vulkan", Action::from_id(2)),
    ];
    assert_eq!(
        resolve_select_label(&opts, None, "Choose"),
        ("Choose", true)
    );
    assert_eq!(
        resolve_select_label(&opts, Some(1), "Choose"),
        ("Vulkan", false)
    );

    let mut arena = UiArena::default();
    let root = Select::new(opts, Some(0))
        .open(true)
        .on_toggle(Action::from_id(10))
        .on_dismiss(Action::from_id(11))
        .build(&mut arena, &t);
    // Children: [trigger, scrim, menu]
    assert_eq!(arena.nodes[root].children.len(), 3);
    let scrim = arena.nodes[root].children[1];
    let menu = arena.nodes[root].children[2];
    assert_eq!(arena.nodes[scrim].on_click, Some(11));
    assert_eq!(arena.nodes[scrim].style.z_index, SELECT_Z_INDEX);
    assert_eq!(arena.nodes[menu].style.z_index, SELECT_Z_INDEX + 1);
}

#[test]
fn breadcrumb_should_interleave_separators_and_attach_link_actions() {
    let mut arena = UiArena::default();
    let t = EayTheme::dark();
    let id = Breadcrumb::new([
        BreadcrumbItem::link("Docs", Action::from_id(1)),
        BreadcrumbItem::link("Components", Action::from_id(2)),
        BreadcrumbItem::current("Button"),
    ])
    .separator(">")
    .build(&mut arena, &t);
    // 3 items + 2 separators = 5 children
    assert_eq!(arena.nodes[id].children.len(), 5);
    assert_eq!(arena.nodes[arena.nodes[id].children[0]].on_click, Some(1));
    assert_eq!(arena.nodes[arena.nodes[id].children[4]].on_click, None);
}

#[test]
fn accordion_should_only_mount_body_when_expanded() {
    let mut arena = UiArena::default();
    let t = EayTheme::dark();
    let b1 = text(
        &mut arena,
        "Body 1",
        t.colors.text_muted,
        t.type_scale.small,
    );
    let b2 = text(
        &mut arena,
        "Body 2",
        t.colors.text_muted,
        t.type_scale.small,
    );
    let acc = Accordion::new([
        AccordionItem::new("Open", true, Action::from_id(50)).body(b1),
        AccordionItem::new("Closed", false, Action::from_id(51)).body(b2),
    ])
    .build(&mut arena, &t);

    assert_eq!(accordion_chevron(true), "v");
    assert_eq!(accordion_chevron(false), ">");
    let open_sec = arena.nodes[acc].children[0];
    let closed_sec = arena.nodes[acc].children[1];
    // Open: [header, body_wrap, divider]; Closed: [header, divider]
    assert_eq!(arena.nodes[open_sec].children.len(), 3);
    assert_eq!(arena.nodes[closed_sec].children.len(), 2);
}
