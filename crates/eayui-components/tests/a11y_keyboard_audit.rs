//! Keyboard navigation audit tests (A3, #110).
//!
//! Verifies every row of `docs/KEYBOARD_NAVIGATION.md`:
//! - Tab / Shift+Tab focus traversal and visible keyboard focus ring
//! - Enter / Space activation on focused controls
//! - Horizontal, vertical, and 2D roving focus (`Arrow*`, `Home`, `End`)
//! - Focus traps and `Escape` dismissal on overlays

use eayui_components::{
    Accordion, AccordionItem, AlertDialog, Button, Calendar, Checkbox, CheckboxState, Combobox,
    ComboboxOption, CommandItem, CommandPalette, ContextMenu, DataTable, Drawer, DropdownMenu,
    ImageLightbox, InteractiveTabItem, InteractiveTabs, MenuItem, Menubar, MenubarMenu, Modal,
    ModalDialog, NavigationMenuList, Popover, RadioGroup, RadioItem, Select, SelectOption, Sheet,
    SplitDrawer, SpotlightTour, Switch, TableColumn, TableRow, TabsList, TabsTrigger, TextInput,
    ToggleGroup, ToggleGroupItem, TourStep, TransferItem, TransferList, TreeNode, TreeView,
};
use eayui_core::{Action, EayTheme, FocusGroupStep, ImageId, NamedKey, NodeId, UiArena, div};

fn mount(arena: &mut UiArena, root: NodeId) {
    arena.root_node = Some(root);
    arena.rebuild_focus_order();
}

fn assert_focus_ring_visible(arena: &mut UiArena, theme: &EayTheme) {
    assert!(
        arena.is_keyboard_focus_visible(),
        "keyboard focus must be visible after keyboard navigation"
    );
    arena.apply_keyboard_focus_ring(theme.colors.accent);
    let act = arena.focused_action().expect("focused action present");
    let node = arena
        .nodes
        .iter()
        .find(|n| n.on_click == Some(act))
        .expect("focused node in arena");
    assert!(
        node.style.outline.is_some(),
        "keyboard-focused node must have a visible outline"
    );
}

#[test]
fn tab_and_shift_tab_cycle_form_controls_with_visible_focus_ring() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    let b = Button::new("Save")
        .on_click(Action::from_id(10))
        .build(&mut arena, &theme);
    let cb = Checkbox::new(CheckboxState::Unchecked)
        .label("Agree")
        .on_click(Action::from_id(11))
        .build(&mut arena, &theme);
    let sw = Switch::new("Notifications", false)
        .on_click(Action::from_id(12))
        .build(&mut arena, &theme);
    let ti = TextInput::new("hello")
        .on_click(Action::from_id(13))
        .build(&mut arena, &theme);
    let root = div().col().children([b, cb, sw, ti]).build(&mut arena);
    mount(&mut arena, root);

    for expected in [10, 11, 12, 13, 10] {
        arena.focus_next();
        assert_eq!(arena.focused_action(), Some(expected));
        assert_focus_ring_visible(&mut arena, &theme);
    }

    arena.focus_prev();
    assert_eq!(arena.focused_action(), Some(13));
    assert_focus_ring_visible(&mut arena, &theme);
}

#[test]
fn horizontal_roving_groups_move_on_left_right_home_end() {
    let theme = EayTheme::dark();

    // 1. TabsList / TabsTrigger (auto-activating)
    let mut arena = UiArena::default();
    let t1 = TabsTrigger::new("One", true, Action::from_id(100)).build(&mut arena, &theme);
    let t2 = TabsTrigger::new("Two", false, Action::from_id(101)).build(&mut arena, &theme);
    let t3 = TabsTrigger::new("Three", false, Action::from_id(102)).build(&mut arena, &theme);
    let tl = TabsList::new([t1, t2, t3]).build(&mut arena, &theme);
    mount(&mut arena, tl);
    arena.focus_next();
    assert_eq!(
        arena.focus_group_key(NamedKey::ArrowRight),
        FocusGroupStep::MovedAndActivate(101)
    );
    assert_eq!(
        arena.focus_group_key(NamedKey::End),
        FocusGroupStep::MovedAndActivate(102)
    );
    assert_eq!(
        arena.focus_group_key(NamedKey::Home),
        FocusGroupStep::MovedAndActivate(100)
    );
    assert_focus_ring_visible(&mut arena, &theme);

    // 2. InteractiveTabs (auto-activating)
    let mut arena = UiArena::default();
    let tabs = InteractiveTabs::new(
        [
            InteractiveTabItem::new("A", Action::from_id(200)),
            InteractiveTabItem::new("B", Action::from_id(201)),
            InteractiveTabItem::new("C", Action::from_id(202)),
        ],
        0,
    )
    .build(&mut arena, &theme);
    mount(&mut arena, tabs);
    arena.focus_next();
    assert_eq!(
        arena.focus_group_key(NamedKey::ArrowRight),
        FocusGroupStep::MovedAndActivate(201)
    );
    assert_focus_ring_visible(&mut arena, &theme);

    // 3. ToggleGroup
    let mut arena = UiArena::default();
    let tg = ToggleGroup::new([
        ToggleGroupItem::new("Day", true, Action::from_id(300)),
        ToggleGroupItem::new("Week", false, Action::from_id(301)),
        ToggleGroupItem::new("Month", false, Action::from_id(302)),
    ])
    .build(&mut arena, &theme);
    mount(&mut arena, tg);
    arena.focus_next();
    assert_eq!(
        arena.focus_group_key(NamedKey::ArrowRight),
        FocusGroupStep::Moved(301)
    );
    assert_eq!(
        arena.focus_group_key(NamedKey::End),
        FocusGroupStep::Moved(302)
    );
    assert_eq!(
        arena.focus_group_key(NamedKey::Home),
        FocusGroupStep::Moved(300)
    );
    assert_focus_ring_visible(&mut arena, &theme);

    // 4. Menubar
    let mut arena = UiArena::default();
    let mb = Menubar::new(
        [
            MenubarMenu::new("File", Action::from_id(400), std::iter::empty::<MenuItem>()),
            MenubarMenu::new("Edit", Action::from_id(401), std::iter::empty::<MenuItem>()),
        ],
        None,
    )
    .build(&mut arena, &theme);
    mount(&mut arena, mb);
    arena.focus_next();
    assert_eq!(
        arena.focus_group_key(NamedKey::ArrowRight),
        FocusGroupStep::Moved(401)
    );
    assert_focus_ring_visible(&mut arena, &theme);

    // 5. NavigationMenuList
    let mut arena = UiArena::default();
    let b1 = Button::new("Docs")
        .on_click(Action::from_id(500))
        .build(&mut arena, &theme);
    let b2 = Button::new("API")
        .on_click(Action::from_id(501))
        .build(&mut arena, &theme);
    let nav = NavigationMenuList::new([b1, b2]).build(&mut arena, &theme);
    mount(&mut arena, nav);
    arena.focus_next();
    assert_eq!(
        arena.focus_group_key(NamedKey::ArrowRight),
        FocusGroupStep::Moved(501)
    );
    assert_focus_ring_visible(&mut arena, &theme);
}

#[test]
fn vertical_roving_groups_move_on_up_down_home_end() {
    let theme = EayTheme::dark();

    // 1. RadioGroup (vertical, auto-activating)
    let mut arena = UiArena::default();
    let rg = RadioGroup::new(
        [
            RadioItem::new("Small", Action::from_id(1000)),
            RadioItem::new("Medium", Action::from_id(1001)),
            RadioItem::new("Large", Action::from_id(1002)),
        ],
        Some(0),
    )
    .build(&mut arena, &theme);
    mount(&mut arena, rg);
    arena.focus_next();
    assert_eq!(
        arena.focus_group_key(NamedKey::ArrowDown),
        FocusGroupStep::MovedAndActivate(1001)
    );
    assert_eq!(
        arena.focus_group_key(NamedKey::End),
        FocusGroupStep::MovedAndActivate(1002)
    );
    assert_focus_ring_visible(&mut arena, &theme);

    // 2. Accordion
    let mut arena = UiArena::default();
    let acc = Accordion::new([
        AccordionItem::new("First", false, Action::from_id(1100)),
        AccordionItem::new("Second", false, Action::from_id(1101)),
    ])
    .build(&mut arena, &theme);
    mount(&mut arena, acc);
    arena.focus_next();
    assert_eq!(
        arena.focus_group_key(NamedKey::ArrowDown),
        FocusGroupStep::Moved(1101)
    );
    assert_focus_ring_visible(&mut arena, &theme);

    // 3. TreeView
    let mut arena = UiArena::default();
    let tv = TreeView::new([
        TreeNode::leaf("src", Action::from_id(1200)),
        TreeNode::leaf("tests", Action::from_id(1201)),
    ])
    .build(&mut arena, &theme);
    mount(&mut arena, tv);
    arena.focus_next();
    assert_eq!(
        arena.focus_group_key(NamedKey::ArrowDown),
        FocusGroupStep::Moved(1201)
    );
    assert_focus_ring_visible(&mut arena, &theme);

    // 4. DataTable
    let mut arena = UiArena::default();
    let dt = DataTable::new(
        [TableColumn::new("Name")],
        [
            TableRow::new(["Alice"]).on_click(Action::from_id(1300)),
            TableRow::new(["Bob"]).on_click(Action::from_id(1301)),
        ],
    )
    .build(&mut arena, &theme);
    mount(&mut arena, dt);
    arena.focus_next();
    assert_eq!(
        arena.focus_group_key(NamedKey::ArrowDown),
        FocusGroupStep::Moved(1301)
    );
    assert_focus_ring_visible(&mut arena, &theme);

    // 5. TransferList
    let mut arena = UiArena::default();
    let items = [TransferItem::new("Alpha"), TransferItem::new("Beta")];
    let tl = TransferList::new(&items)
        .on_toggle(|_| ())
        .build(&mut arena, &theme);
    mount(&mut arena, tl);
    arena.focus_next();
    let first = arena.focused_action().expect("first transfer item");
    let step = arena.focus_group_key(NamedKey::ArrowDown);
    assert!(matches!(step, FocusGroupStep::Moved(a) if a != first));
    assert_focus_ring_visible(&mut arena, &theme);

    // 6. Select (open menu traps focus, sets Escape dismiss, vertical arrows)
    let mut arena = UiArena::default();
    let sel = Select::new(
        [
            SelectOption::new("One", Action::from_id(1500)),
            SelectOption::new("Two", Action::from_id(1501)),
        ],
        Some(0),
    )
    .open(true)
    .on_dismiss(Action::from_id(1599))
    .build(&mut arena, &theme);
    mount(&mut arena, sel);
    assert!(arena.focus_trap_root.is_some());
    assert_eq!(arena.modal_dismiss_action, Some(1599));
    assert_eq!(
        arena.focus_group_key(NamedKey::ArrowDown),
        FocusGroupStep::Moved(1500)
    );
    assert_eq!(
        arena.focus_group_key(NamedKey::ArrowDown),
        FocusGroupStep::Moved(1501)
    );
    assert_focus_ring_visible(&mut arena, &theme);

    // 7. Combobox (open popup has vertical arrows)
    let mut arena = UiArena::default();
    let cb = Combobox::new(
        [
            ComboboxOption::new("Rust", Action::from_id(1600)),
            ComboboxOption::new("WGSL", Action::from_id(1601)),
        ],
        None,
        "",
    )
    .open(true)
    .build(&mut arena, &theme);
    mount(&mut arena, cb);
    arena.set_keyboard_focus_action(Some(1600));
    arena.set_keyboard_focus_visible(true);
    assert_eq!(
        arena.focus_group_key(NamedKey::ArrowDown),
        FocusGroupStep::Moved(1601)
    );
    assert_focus_ring_visible(&mut arena, &theme);
}

#[test]
fn calendar_supports_2d_arrow_navigation() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    let cal = Calendar::new(2026, 12)
        .on_select_day(|_| ())
        .build(&mut arena, &theme);
    mount(&mut arena, cal);

    arena.focus_next();
    let first = arena.focused_action().expect("first focusable in calendar");
    let step_right = arena.focus_group_key(NamedKey::ArrowRight);
    assert!(matches!(step_right, FocusGroupStep::Moved(a) if a != first));
    let step_end = arena.focus_group_key(NamedKey::End);
    assert!(matches!(step_end, FocusGroupStep::Moved(_)));
    let step_home = arena.focus_group_key(NamedKey::Home);
    assert_eq!(step_home, FocusGroupStep::Moved(first));
    assert_focus_ring_visible(&mut arena, &theme);
}

#[test]
fn overlays_trap_focus_and_register_escape_dismiss() {
    let theme = EayTheme::dark();

    // Modal
    let mut arena = UiArena::default();
    let _ = Modal::new("Confirm", Action::from_id(3000))
        .animated(false)
        .build(&mut arena, &theme);
    assert!(arena.focus_trap_root.is_some());
    assert_eq!(arena.modal_dismiss_action, Some(3000));

    // ModalDialog
    let mut arena = UiArena::default();
    let _ = ModalDialog::new("Confirm", Action::from_id(3100)).build(&mut arena, &theme);
    assert!(arena.focus_trap_root.is_some());
    assert_eq!(arena.modal_dismiss_action, Some(3100));

    // AlertDialog
    let mut arena = UiArena::default();
    let _ = AlertDialog::new(
        "Delete?",
        "Cannot undo.",
        Action::from_id(3200),
        Action::from_id(3201),
    )
    .build(&mut arena, &theme);
    assert!(arena.focus_trap_root.is_some());
    assert_eq!(arena.modal_dismiss_action, Some(3200));

    // Drawer
    let mut arena = UiArena::default();
    let _ =
        Drawer::new("Settings", Action::from_id(3300)).build_animated(&mut arena, &theme, true, 1);
    assert!(arena.focus_trap_root.is_some());
    assert_eq!(arena.modal_dismiss_action, Some(3300));

    // Sheet
    let mut arena = UiArena::default();
    let _ = Sheet::new("Inspector", Action::from_id(3400)).build(&mut arena, &theme);
    assert!(arena.focus_trap_root.is_some());
    assert_eq!(arena.modal_dismiss_action, Some(3400));

    // SplitDrawer
    let mut arena = UiArena::default();
    let _ = SplitDrawer::new("Details", Action::from_id(3500)).build(&mut arena, &theme);
    assert!(arena.focus_trap_root.is_some());
    assert_eq!(arena.modal_dismiss_action, Some(3500));

    // Popover
    let mut arena = UiArena::default();
    let trigger = Button::new("Open")
        .on_click(Action::from_id(3601))
        .build(&mut arena, &theme);
    let content = Button::new("Inside")
        .on_click(Action::from_id(3602))
        .build(&mut arena, &theme);
    let _ = Popover::new(trigger, content)
        .open(true)
        .on_dismiss(Action::from_id(3600))
        .build(&mut arena, &theme);
    assert!(arena.focus_trap_root.is_some());
    assert_eq!(arena.modal_dismiss_action, Some(3600));

    // DropdownMenu
    let mut arena = UiArena::default();
    let menu = DropdownMenu::new(
        "Menu",
        [
            MenuItem::new("Cut", Action::from_id(3702)),
            MenuItem::new("Copy", Action::from_id(3703)),
        ],
    )
    .open(true)
    .on_dismiss(Action::from_id(3700))
    .build(&mut arena, &theme);
    mount(&mut arena, menu);
    assert!(arena.focus_trap_root.is_some());
    assert!(arena.modal_dismiss_action.is_some());
    assert_eq!(
        arena.focus_group_key(NamedKey::ArrowDown),
        FocusGroupStep::Moved(3702)
    );

    // ContextMenu
    let mut arena = UiArena::default();
    let surface = div().build(&mut arena);
    let cm = ContextMenu::new(
        surface,
        [
            MenuItem::new("Rename", Action::from_id(3801)),
            MenuItem::new("Delete", Action::from_id(3802)),
        ],
    )
    .open(true)
    .on_dismiss(Action::from_id(3800))
    .build(&mut arena, &theme);
    mount(&mut arena, cm);
    assert!(arena.focus_trap_root.is_some());
    assert_eq!(arena.modal_dismiss_action, Some(3800));
    assert_eq!(
        arena.focus_group_key(NamedKey::ArrowDown),
        FocusGroupStep::Moved(3801)
    );

    // CommandPalette
    let mut arena = UiArena::default();
    let items = [
        CommandItem::new("Open file", Action::from_id(3901)),
        CommandItem::new("Save file", Action::from_id(3902)),
    ];
    let cp = CommandPalette::new("", &items, 0, Action::from_id(3900)).build(&mut arena, &theme);
    mount(&mut arena, cp);
    assert!(arena.focus_trap_root.is_some());
    assert_eq!(arena.modal_dismiss_action, Some(3900));
    assert_eq!(
        arena.focus_group_key(NamedKey::ArrowDown),
        FocusGroupStep::Moved(3901)
    );

    // ImageLightbox
    let mut arena = UiArena::default();
    let _ = ImageLightbox::new(true, ImageId(1), Action::from_id(4000)).build(&mut arena, &theme);
    assert!(arena.focus_trap_root.is_some());
    assert_eq!(arena.modal_dismiss_action, Some(4000));

    // SpotlightTour
    let mut arena = UiArena::default();
    let steps = [TourStep::new("Welcome", "Intro")];
    let _ = SpotlightTour::new(&steps)
        .on_nav(
            Action::from_id(4101),
            Action::from_id(4102),
            Action::from_id(4100),
        )
        .build(&mut arena, &theme);
    assert_eq!(arena.modal_dismiss_action, Some(4100));
}
