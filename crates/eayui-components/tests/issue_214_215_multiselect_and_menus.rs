//! Integration tests for #214 (`MultiSelect` parity with `Select`) and #215 (`DropdownMenu`
//! and `Menubar` sharing `MenuEntry` / `ContextMenuEntry`, custom trigger, alignment,
//! typeahead, and Right/Left submenu keyboard bindings).

use eayui_components::{
    ContextMenuAlign, ContextMenuEntry, ControlSize, DropdownMenu, IconKind, MenuEntry, MenuItem,
    Menubar, MenubarMenu, MultiSelect, MultiSelectOption, SelectStyle,
};
use eayui_core::element::KeyBinding;
use eayui_core::element::NodeKind;
use eayui_core::{AccessRole, Action, EayTheme, Message, NamedKey, UiArena, div, text};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Msg {
    Toggle,
    Dismiss,
    Opt(usize),
    SelectAll,
    Clear,
    SubToggle,
    SubItem,
    MenuA,
    MenuB,
}
impl Message for Msg {}

fn texts(arena: &UiArena) -> Vec<String> {
    arena
        .nodes
        .iter()
        .filter_map(|n| match &n.kind {
            NodeKind::Text { content, .. } => Some(content.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn multiselect_matches_select_chrome_collapses_chips_and_enforces_max_and_backspace() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();

    // Default placeholder is neutral ("Select options...").
    let _ = MultiSelect::new(Vec::<MultiSelectOption>::new(), false, Msg::Toggle)
        .build(&mut arena, &theme);
    assert!(texts(&arena).iter().any(|t| t == "Select options..."));

    // Label, hint, error, size, style, max_visible_chips, max_selected, select-all, clear, Backspace.
    arena.clear();
    let opts = [
        MultiSelectOption::new("Alpha", true, Msg::Opt(0)),
        MultiSelectOption::new("Beta", true, Msg::Opt(1)),
        MultiSelectOption::new("Gamma", true, Msg::Opt(2)),
        MultiSelectOption::new("Delta", false, Msg::Opt(3)),
    ];
    let root = MultiSelect::new(opts, true, Msg::Toggle)
        .label("Tags")
        .error("At most 3 tags")
        .size(ControlSize::Lg)
        .style(SelectStyle::default())
        .searchable(true)
        .max_selected(Some(3))
        .max_visible_chips(2)
        .on_select_all(Msg::SelectAll)
        .on_clear(Msg::Clear)
        .on_dismiss(Msg::Dismiss)
        .build(&mut arena, &theme);
    arena.root_node = Some(root);

    let all = texts(&arena);
    assert!(all.iter().any(|t| t == "Tags"));
    assert!(all.iter().any(|t| t == "At most 3 tags"));
    assert!(all.iter().any(|t| t == "+1"), "3rd chip collapses to +1");
    assert!(all.iter().any(|t| t == "Select all"));
    assert!(all.iter().any(|t| t == "Clear"));

    // Delta is unselected at max_selected = 3 -> disabled.
    let delta = arena
        .nodes
        .iter()
        .filter_map(|n| n.accessible.as_ref())
        .find(|a| a.role == AccessRole::ListBoxOption && a.label == "Delta")
        .expect("Delta option present");
    assert!(delta.disabled);

    // Focusing trigger and pressing Backspace targets the last selected chip (Gamma = Opt(2)).
    arena.set_keyboard_focus_action(Some(Action::from(Msg::Toggle).id()));
    assert_eq!(
        arena.focus_key_binding(NamedKey::Backspace),
        Some(KeyBinding::Dispatch(Action::from(Msg::Opt(2)).id()))
    );
}

#[test]
fn dropdown_menu_shares_menu_entry_supports_custom_trigger_alignment_typeahead_and_submenus() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();

    // 1. Existing MenuItem code still compiles.
    let _ = DropdownMenu::new(
        "Legacy",
        [MenuItem::new("Copy", Msg::MenuA).shortcut("Cmd+C")],
    )
    .open(true)
    .on_toggle(Msg::Toggle)
    .build(&mut arena, &theme);
    assert!(texts(&arena).iter().any(|t| t == "Copy"));

    // 2. Shared MenuEntry with icon, checkbox, separator, submenu, custom trigger, End alignment.
    arena.clear();
    let custom = div()
        .row()
        .child(text(&mut arena, "Custom Trigger", theme.colors.text, 13.0))
        .build(&mut arena);
    let entries = [
        MenuEntry::item_with_icon("Archive", IconKind::Archive, Msg::MenuA),
        MenuEntry::separator(),
        MenuEntry::checkbox("Pinned", true, Msg::MenuB),
        ContextMenuEntry::sub(
            "More",
            false,
            Msg::SubToggle,
            [MenuEntry::item("Export", Msg::SubItem)],
        ),
    ];
    let root = DropdownMenu::with_trigger(custom, "Actions", entries)
        .open(true)
        .align(ContextMenuAlign::End)
        .on_toggle(Msg::Toggle)
        .on_dismiss(Msg::Dismiss)
        .build(&mut arena, &theme);
    arena.root_node = Some(root);

    // Typeahead: pressing 'p' jumps keyboard focus to "Pinned" (Msg::MenuB).
    assert_eq!(
        arena.focus_group_typeahead('p'),
        Some(Action::from(Msg::MenuB).id())
    );

    // Right arrow on closed submenu trigger dispatches SubToggle to open it.
    arena.set_keyboard_focus_action(Some(Action::from(Msg::SubToggle).id()));
    assert_eq!(
        arena.focus_key_binding(NamedKey::ArrowRight),
        Some(KeyBinding::Dispatch(Action::from(Msg::SubToggle).id()))
    );

    // When submenu is open, Left arrow on a child item dispatches SubToggle to close it.
    arena.clear();
    let entries_open = [ContextMenuEntry::sub(
        "More",
        true,
        Msg::SubToggle,
        [MenuEntry::item("Export", Msg::SubItem)],
    )];
    let _ = DropdownMenu::new("Actions", entries_open)
        .open(true)
        .on_toggle(Msg::Toggle)
        .build(&mut arena, &theme);
    arena.set_keyboard_focus_action(Some(Action::from(Msg::SubItem).id()));
    assert_eq!(
        arena.focus_key_binding(NamedKey::ArrowLeft),
        Some(KeyBinding::Dispatch(Action::from(Msg::SubToggle).id()))
    );

    // 3. Menubar also accepts MenuEntry (checkboxes, separators, submenus) and legacy MenuItem.
    arena.clear();
    let _ = Menubar::new(
        [MenubarMenu::new(
            "File",
            Msg::Toggle,
            [
                MenuEntry::item("New", Msg::MenuA),
                MenuEntry::separator(),
                MenuEntry::checkbox("Auto Save", true, Msg::MenuB),
            ],
        )],
        Some(0),
    )
    .build(&mut arena, &theme);
    assert!(texts(&arena).iter().any(|t| t == "Auto Save"));
}
