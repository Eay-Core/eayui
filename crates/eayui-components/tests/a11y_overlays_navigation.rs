//! Semantic accessibility assertions for Overlays & Feedback and Navigation (#108).

use eayui_components::{
    Accordion, AccordionItem, AlertDialog, Breadcrumb, BreadcrumbItem, DropdownMenu, MenuItem,
    Modal, NavLink, NavLinks, Select, SelectOption, TabsList, TabsTrigger, Toast,
};
use eayui_core::{AccessRole, Accessible, Action, EayTheme, NodeId, UiArena};

/// First accessible node with `role` in the subtree rooted at `root`, depth-first.
fn find_accessible(arena: &UiArena, root: NodeId, role: AccessRole) -> Option<&Accessible> {
    let mut stack = vec![root];
    while let Some(id) = stack.pop() {
        let node = &arena.nodes[id];
        if let Some(info) = &node.accessible
            && info.role == role
        {
            return Some(info);
        }
        stack.extend(node.children.iter().rev().copied());
    }
    None
}

#[test]
fn modal_is_announced_as_modal_dialog_with_its_title() {
    let mut arena = UiArena::default();
    let theme = EayTheme::dark();

    let modal = Modal::new("Delete project?", Action::from_id(1))
        .animated(false)
        .build(&mut arena, &theme);
    let info = find_accessible(&arena, modal, AccessRole::Dialog).expect("dialog");
    assert_eq!(info.label, "Delete project?");
    assert!(info.modal);
}

#[test]
fn alert_dialog_is_a_modal_alert_dialog() {
    let mut arena = UiArena::default();
    let theme = EayTheme::dark();

    let dialog = AlertDialog::new(
        "Discard changes?",
        "Unsaved edits will be lost.",
        Action::from_id(2),
        Action::from_id(3),
    )
    .build(&mut arena, &theme);
    let info = find_accessible(&arena, dialog, AccessRole::AlertDialog).expect("alert dialog");
    assert_eq!(info.label, "Discard changes?");
    assert!(info.modal);
}

#[test]
fn toast_is_announced_as_a_live_alert() {
    let mut arena = UiArena::default();
    let theme = EayTheme::dark();

    let toast = Toast::new("Saved", "Changes stored").build(&mut arena, &theme);
    let info = find_accessible(&arena, toast, AccessRole::Status).expect("toast status");
    assert_eq!(info.label, "Saved. Changes stored");
    assert!(info.live);
}

#[test]
fn dropdown_menu_exposes_items_with_disabled_state() {
    let mut arena = UiArena::default();
    let theme = EayTheme::dark();

    let menu = DropdownMenu::new(
        "Edit",
        [
            MenuItem::new("Copy", Action::from_id(10)),
            MenuItem {
                disabled: true,
                ..MenuItem::new("Paste", Action::from_id(11))
            },
        ],
    )
    .open(true)
    .build(&mut arena, &theme);

    let panel = find_accessible(&arena, menu, AccessRole::Menu).expect("menu panel");
    assert_eq!(panel.role, AccessRole::Menu);
    let copy = find_accessible(&arena, menu, AccessRole::MenuItem).expect("menu item");
    assert_eq!(copy.label, "Copy");
    assert!(!copy.disabled);
    let paste = arena
        .nodes
        .iter()
        .filter_map(|n| n.accessible.as_deref())
        .find(|info| info.role == AccessRole::MenuItem && info.label == "Paste")
        .expect("disabled menu item");
    assert!(paste.disabled);
}

#[test]
fn breadcrumb_is_a_navigation_landmark_with_current_last_crumb() {
    let mut arena = UiArena::default();
    let theme = EayTheme::dark();

    let crumbs = Breadcrumb::new([
        BreadcrumbItem::link("Home", Action::from_id(50)),
        BreadcrumbItem::current("Settings"),
    ])
    .build(&mut arena, &theme);
    let nav = find_accessible(&arena, crumbs, AccessRole::Navigation).expect("breadcrumb nav");
    assert_eq!(nav.label, "Breadcrumb");
    let links: Vec<&Accessible> = arena
        .nodes
        .iter()
        .filter_map(|n| n.accessible.as_deref())
        .filter(|info| info.role == AccessRole::Link)
        .collect();
    assert_eq!(links.len(), 2);
    let home = links
        .iter()
        .find(|i| i.label == "Home")
        .expect("home crumb");
    assert!(!home.current);
    let settings = links
        .iter()
        .find(|i| i.label == "Settings")
        .expect("current crumb");
    assert!(settings.current);
}

#[test]
fn tabs_expose_tab_list_selected_tab_and_panel_state() {
    let mut arena = UiArena::default();
    let theme = EayTheme::dark();

    let billing = TabsTrigger::new("Billing", true, Action::from_id(60)).build(&mut arena, &theme);
    let profile = TabsTrigger::new("Profile", false, Action::from_id(61)).build(&mut arena, &theme);
    let list = TabsList::new([billing, profile]).build(&mut arena, &theme);

    let tab_list = find_accessible(&arena, list, AccessRole::TabList).expect("tab list");
    assert_eq!(tab_list.role, AccessRole::TabList);
    let tab = arena.accessible(billing).expect("selected tab");
    assert_eq!(tab.role, AccessRole::Tab);
    assert_eq!(tab.selected, Some(true));
    let other = arena.accessible(profile).expect("other tab");
    assert_eq!(other.selected, Some(false));
}

#[test]
fn accordion_headers_expose_expanded_state() {
    let mut arena = UiArena::default();
    let theme = EayTheme::dark();

    let accordion = Accordion::new([
        AccordionItem::new("Shipping", true, Action::from_id(70)),
        AccordionItem::new("Returns", false, Action::from_id(71)),
    ])
    .build(&mut arena, &theme);

    let open = find_accessible(&arena, accordion, AccessRole::Button).expect("accordion header");
    assert_eq!(open.label, "Shipping");
    assert_eq!(open.expanded, Some(true));
    let closed = arena
        .nodes
        .iter()
        .filter_map(|n| n.accessible.as_deref())
        .find(|info| info.label == "Returns")
        .expect("closed header");
    assert_eq!(closed.expanded, Some(false));
}

#[test]
fn nav_links_mark_the_active_link_as_current() {
    let mut arena = UiArena::default();
    let theme = EayTheme::dark();

    let links = NavLinks::new(
        900,
        [
            NavLink::new("Inbox").on_click(Action::from_id(80)),
            NavLink::new("Sent").on_click(Action::from_id(81)),
        ],
    )
    .active(Some(1))
    .build(&mut arena, &theme);

    let nav = find_accessible(&arena, links, AccessRole::Navigation).expect("nav landmark");
    assert_eq!(nav.label, "Navigation");
    let sent = arena
        .nodes
        .iter()
        .filter_map(|n| n.accessible.as_deref())
        .find(|info| info.label == "Sent")
        .expect("sent link");
    assert_eq!(sent.role, AccessRole::Link);
    assert!(sent.current);
    let inbox = arena
        .nodes
        .iter()
        .filter_map(|n| n.accessible.as_deref())
        .find(|info| info.label == "Inbox")
        .expect("inbox link");
    assert!(!inbox.current);
}

#[test]
fn select_exposes_its_options_only_while_open() {
    let theme = EayTheme::dark();
    let options = |open: bool| {
        let mut arena = UiArena::default();
        let mut gone = SelectOption::new("Gone", Action::from_id(3));
        gone.disabled = true;
        let live = SelectOption::new("Live", Action::from_id(2));
        let _ = Select::new([live, gone], Some(0))
            .open(open)
            .build(&mut arena, &theme);
        let found = arena.nodes.iter().filter_map(|n| n.accessible.clone());
        found
            .filter(|a| a.role == AccessRole::ListBoxOption)
            .map(|a| (a.label.to_string(), a.selected, a.disabled))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        options(true),
        [
            ("Live".to_string(), Some(true), false),
            ("Gone".to_string(), Some(false), true),
        ]
    );
    assert!(options(false).is_empty());
}
