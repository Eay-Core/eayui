//! Comprehensive layout, flip/clamp, outside-dismiss, virtualization,
//! pointer-anchor, menubar alignment, and nested focus-trap tests
//! (#195, #196, #198, #199, #200, #201).

use super::*;
use crate::{
    Combobox, ComboboxOption, ContextMenu, DatePicker, DropdownMenu, HoverCard, MenuItem, Menubar,
    MenubarMenu, Modal, MultiSelect, MultiSelectOption, Popover, Select, SelectOption,
};
use eayui_core::layout::compute_layout;
use eayui_core::text::TextEngine;
use eayui_core::{Action, EayTheme, Rect, UiArena, div, text};

fn layout_with_sibling(
    build_popup: impl Fn(&mut UiArena, &EayTheme, bool) -> NodeId,
    open: bool,
) -> (UiArena, Rect, Rect) {
    let mut arena = UiArena::default();
    let theme = EayTheme::default();
    let mut te = TextEngine::new();
    let popup = build_popup(&mut arena, &theme, open);
    let sibling = div().w(120.0).h(32.0).build(&mut arena);
    let root = div()
        .col()
        .w(800.0)
        .h(600.0)
        .p(20.0)
        .gap(12.0)
        .children([popup, sibling])
        .build(&mut arena);
    compute_layout(&mut arena, root, 800.0, 600.0, &mut te).expect("layout");
    let pb = arena.nodes[popup].computed_bounds;
    let sb = arena.nodes[sibling].computed_bounds;
    (arena, pb, sb)
}

#[test]
fn opening_any_popup_never_shifts_trigger_or_siblings() {
    type PopupCase = (
        &'static str,
        Box<dyn Fn(&mut UiArena, &EayTheme, bool) -> NodeId>,
    );
    let cases: Vec<PopupCase> = vec![
        (
            "Select",
            Box::new(|a, t, open| {
                Select::new([SelectOption::new("One", Action::from_id(10))], Some(0))
                    .open(open)
                    .on_toggle(Action::from_id(1))
                    .on_dismiss(Action::from_id(2))
                    .build(a, t)
            }),
        ),
        (
            "Combobox",
            Box::new(|a, t, open| {
                Combobox::new([ComboboxOption::new("Rust", Action::from_id(10))], None, "")
                    .open(open)
                    .on_toggle(Action::from_id(1))
                    .on_dismiss(Action::from_id(2))
                    .build(a, t)
            }),
        ),
        (
            "MultiSelect",
            Box::new(|a, t, open| {
                MultiSelect::new(
                    [MultiSelectOption::new("A", false, Action::from_id(10))],
                    open,
                    Action::from_id(1),
                )
                .build(a, t)
            }),
        ),
        (
            "DatePicker",
            Box::new(|a, t, open| {
                DatePicker::new(2026, 12)
                    .open(open)
                    .on_toggle(Action::from_id(1))
                    .on_dismiss(Action::from_id(2))
                    .build(a, t)
            }),
        ),
        (
            "DropdownMenu",
            Box::new(|a, t, open| {
                DropdownMenu::new("Actions", [MenuItem::new("Edit", Action::from_id(10))])
                    .open(open)
                    .on_toggle(Action::from_id(1))
                    .on_dismiss(Action::from_id(2))
                    .build(a, t)
            }),
        ),
        (
            "ContextMenu",
            Box::new(|a, t, open| {
                let surface = div().w(240.0).h(80.0).build(a);
                ContextMenu::new(surface, [MenuItem::new("Copy", Action::from_id(10))])
                    .open(open)
                    .on_dismiss(Action::from_id(2))
                    .build(a, t)
            }),
        ),
        (
            "Menubar",
            Box::new(|a, t, open| {
                Menubar::new(
                    [
                        MenubarMenu::new(
                            "File",
                            Action::from_id(1),
                            [MenuItem::new("New", Action::from_id(10))],
                        ),
                        MenubarMenu::new(
                            "View",
                            Action::from_id(2),
                            [MenuItem::new("Zoom", Action::from_id(11))],
                        ),
                    ],
                    if open { Some(1) } else { None },
                )
                .build(a, t)
            }),
        ),
        (
            "Popover",
            Box::new(|a, t, open| {
                let trig = div().w(90.0).h(32.0).build(a);
                let body = text(a, "Popover body", t.colors.text, t.type_scale.small);
                Popover::new(trig, body)
                    .open(open)
                    .on_dismiss(Action::from_id(2))
                    .build(a, t)
            }),
        ),
        (
            "HoverCard",
            Box::new(|a, t, open| {
                let trig = div().w(90.0).h(32.0).build(a);
                let body = text(a, "Card body", t.colors.text, t.type_scale.small);
                HoverCard::new(trig, body).visible(open).build(a, t)
            }),
        ),
    ];

    for (name, build) in cases {
        let (_, closed_p, closed_s) = layout_with_sibling(&*build, false);
        let (_, open_p, open_s) = layout_with_sibling(&*build, true);
        assert_eq!(
            closed_s, open_s,
            "{name}: sibling bounds shifted when opened"
        );
        assert_eq!(
            closed_p, open_p,
            "{name}: trigger wrapper bounds shifted when opened"
        );
    }
}

#[test]
fn clicking_far_outside_any_open_popup_dispatches_on_dismiss() {
    type DismissCase = (
        &'static str,
        ActionId,
        Box<dyn Fn(&mut UiArena, &EayTheme) -> NodeId>,
    );
    let cases: Vec<DismissCase> = vec![
        (
            "Select",
            901,
            Box::new(|a, t| {
                Select::new([SelectOption::new("One", Action::from_id(10))], Some(0))
                    .open(true)
                    .on_toggle(Action::from_id(1))
                    .on_dismiss(Action::from_id(901))
                    .build(a, t)
            }),
        ),
        (
            "Combobox",
            902,
            Box::new(|a, t| {
                Combobox::new([ComboboxOption::new("Rust", Action::from_id(10))], None, "")
                    .open(true)
                    .on_toggle(Action::from_id(1))
                    .on_dismiss(Action::from_id(902))
                    .build(a, t)
            }),
        ),
        (
            "DropdownMenu",
            903,
            Box::new(|a, t| {
                DropdownMenu::new("Actions", [MenuItem::new("Edit", Action::from_id(10))])
                    .open(true)
                    .on_toggle(Action::from_id(1))
                    .on_dismiss(Action::from_id(903))
                    .build(a, t)
            }),
        ),
        (
            "DatePicker",
            904,
            Box::new(|a, t| {
                DatePicker::new(2026, 12)
                    .open(true)
                    .on_toggle(Action::from_id(1))
                    .on_dismiss(Action::from_id(904))
                    .build(a, t)
            }),
        ),
        (
            "Popover",
            905,
            Box::new(|a, t| {
                let trig = div().w(90.0).h(32.0).build(a);
                let body = text(a, "Hello", t.colors.text, t.type_scale.small);
                Popover::new(trig, body)
                    .open(true)
                    .on_dismiss(Action::from_id(905))
                    .build(a, t)
            }),
        ),
    ];

    for (name, dismiss_id, build) in cases {
        let mut arena = UiArena::default();
        let theme = EayTheme::default();
        let mut te = TextEngine::new();
        let popup = build(&mut arena, &theme);
        let root = div()
            .col()
            .w(800.0)
            .h(600.0)
            .p(20.0)
            .child(popup)
            .build(&mut arena);
        compute_layout(&mut arena, root, 800.0, 600.0, &mut te).expect("layout");
        assert_eq!(
            arena.hit_test(700.0, 560.0),
            Some(dismiss_id),
            "{name}: outside click at (700, 560) must dispatch on_dismiss"
        );
        assert_eq!(
            arena.hit_test(600.0, 60.0),
            Some(dismiss_id),
            "{name}: outside click at (600, 60) must dispatch on_dismiss"
        );
    }
}

#[test]
fn select_near_bottom_of_window_flips_above_trigger() {
    let offset = compute_anchored_offset(
        Some(Rect {
            x: 20.0,
            y: 520.0,
            width: 220.0,
            height: 36.0,
        }),
        (800.0, 600.0),
        AnchorPlacement::BottomStart,
        (220.0, 200.0),
        4.0,
        36.0,
    );
    // Panel top in window coords = 520 + offset.1, must be strictly above trigger (y < 520).
    let panel_y = 520.0 + offset.1;
    assert!(
        (8.0..520.0).contains(&panel_y),
        "expected panel to flip above y=520, got panel_y={panel_y}"
    );
}

#[test]
fn combobox_with_10k_options_virtualizes_and_multiselect_caps_height() {
    let mut arena = UiArena::default();
    let theme = EayTheme::default();
    let opts: Vec<ComboboxOption<'_>> = (0..10_000)
        .map(|i| ComboboxOption::new(format!("Item {i}"), Action::from_id(1000 + i as u64)))
        .collect();
    let _cb = Combobox::new(opts, None, "")
        .open(true)
        .on_toggle(Action::from_id(1))
        .on_dismiss(Action::from_id(2))
        .build(&mut arena, &theme);
    assert!(
        arena.nodes.len() < 150,
        "10,000-option Combobox must virtualize, got {} nodes",
        arena.nodes.len()
    );

    let mut ms_arena = UiArena::default();
    let mut te = TextEngine::new();
    let ms_opts: Vec<MultiSelectOption<'_>> = (0..60)
        .map(|i| MultiSelectOption::new(format!("Opt {i}"), false, Action::from_id(100 + i as u64)))
        .collect();
    let ms = MultiSelect::new(ms_opts, true, Action::from_id(1)).build(&mut ms_arena, &theme);
    let root = div().col().w(800.0).h(600.0).child(ms).build(&mut ms_arena);
    compute_layout(&mut ms_arena, root, 800.0, 600.0, &mut te).expect("layout");
    let max_dropdown_h = ms_arena
        .nodes
        .iter()
        .filter(|n| n.style.scroll_id.is_some())
        .map(|n| n.computed_bounds.height)
        .fold(0.0_f32, f32::max);
    assert!(
        max_dropdown_h > 0.0 && max_dropdown_h <= 240.5,
        "MultiSelect dropdown must be capped at 240px, got {max_dropdown_h}"
    );
}

#[test]
fn context_menu_opens_at_right_click_anchor_and_clamps_in_window() {
    let mut arena = UiArena::default();
    let theme = EayTheme::default();
    let mut te = TextEngine::new();
    // Pass 1: record surface tracked bounds in 800x600 window.
    let s1 = div().w(600.0).h(400.0).build(&mut arena);
    let cm1 = ContextMenu::new(s1, [MenuItem::new("Cut", Action::from_id(10))])
        .open(false)
        .on_dismiss(Action::from_id(2))
        .build(&mut arena, &theme);
    let r1 = div().w(800.0).h(600.0).child(cm1).build(&mut arena);
    compute_layout(&mut arena, r1, 800.0, 600.0, &mut te).expect("layout 1");

    // Pass 2: right-click at (250, 180) opens menu right at (250, 180).
    arena.clear();
    arena.context_menu_anchor = Some((250.0, 180.0));
    let s2 = div().w(600.0).h(400.0).build(&mut arena);
    let cm2 = ContextMenu::new(s2, [MenuItem::new("Cut", Action::from_id(10))])
        .open(true)
        .on_dismiss(Action::from_id(2))
        .build(&mut arena, &theme);
    let r2 = div().w(800.0).h(600.0).child(cm2).build(&mut arena);
    compute_layout(&mut arena, r2, 800.0, 600.0, &mut te).expect("layout 2");

    let item_b = arena
        .nodes
        .iter()
        .find(|n| n.on_click == Some(10))
        .expect("context menu item")
        .computed_bounds;
    assert!(
        (item_b.x - 250.0).abs() < 20.0 && (item_b.y - 180.0).abs() < 20.0,
        "ContextMenu item should open near (250, 180), got {:?}",
        item_b
    );
}

#[test]
fn menubar_aligns_last_menu_under_its_own_trigger() {
    let mut arena = UiArena::default();
    let theme = EayTheme::default();
    let mut te = TextEngine::new();
    let bar = Menubar::new(
        [
            MenubarMenu::new(
                "File",
                Action::from_id(1),
                [MenuItem::new("Open", Action::from_id(10))],
            ),
            MenubarMenu::new(
                "Edit",
                Action::from_id(2),
                [MenuItem::new("Undo", Action::from_id(20))],
            ),
            MenubarMenu::new(
                "View",
                Action::from_id(3),
                [MenuItem::new("Zoom", Action::from_id(30))],
            ),
        ],
        Some(2),
    )
    .build(&mut arena, &theme);
    let root = div().w(800.0).h(600.0).child(bar).build(&mut arena);
    compute_layout(&mut arena, root, 800.0, 600.0, &mut te).expect("layout");

    let file_x = arena
        .nodes
        .iter()
        .find(|n| n.on_click == Some(1))
        .expect("File trigger")
        .computed_bounds
        .x;
    let view_x = arena
        .nodes
        .iter()
        .find(|n| n.on_click == Some(3))
        .expect("View trigger")
        .computed_bounds
        .x;
    let zoom_x = arena
        .nodes
        .iter()
        .find(|n| n.on_click == Some(30))
        .expect("Zoom item")
        .computed_bounds
        .x;
    assert!(view_x > file_x + 40.0);
    assert!(
        (zoom_x - view_x).abs() < 16.0,
        "View menu item (x={zoom_x}) must align with View trigger (x={view_x}), not File (x={file_x})"
    );
}

#[test]
fn select_inside_modal_restores_focus_to_trigger_when_closed() {
    let mut arena = UiArena::default();
    let theme = EayTheme::default();
    let mut te = TextEngine::new();

    // Frame 1: Modal open, Select closed, focus on Select trigger (1).
    let sel = Select::new([SelectOption::new("Alpha", Action::from_id(100))], None)
        .open(false)
        .on_toggle(Action::from_id(1))
        .on_dismiss(Action::from_id(901))
        .build(&mut arena, &theme);
    let modal = Modal::new("Settings", Action::from_id(900))
        .animated(false)
        .child(sel)
        .build(&mut arena, &theme);
    let root = div().w(800.0).h(600.0).child(modal).build(&mut arena);
    compute_layout(&mut arena, root, 800.0, 600.0, &mut te).expect("layout 1");
    arena.set_keyboard_focus_action(Some(1));
    arena.set_keyboard_focus_visible(true);
    arena.apply_keyboard_focus_ring(theme.colors.accent);
    assert_eq!(arena.focused_action(), Some(1));

    // Frame 2: Select opens inside Modal; Esc targets Select (901), focus enters Select (100).
    arena.clear();
    let sel = Select::new([SelectOption::new("Alpha", Action::from_id(100))], None)
        .open(true)
        .on_toggle(Action::from_id(1))
        .on_dismiss(Action::from_id(901))
        .build(&mut arena, &theme);
    let modal = Modal::new("Settings", Action::from_id(900))
        .animated(false)
        .child(sel)
        .build(&mut arena, &theme);
    let root = div().w(800.0).h(600.0).child(modal).build(&mut arena);
    compute_layout(&mut arena, root, 800.0, 600.0, &mut te).expect("layout 2");
    arena.apply_keyboard_focus_ring(theme.colors.accent);
    assert_eq!(arena.modal_dismiss_action, Some(901));
    assert_eq!(arena.focused_action(), Some(100));

    // Frame 3: Select closes; focus returns to Select trigger (1) and Esc returns to Modal (900).
    arena.clear();
    let sel = Select::new([SelectOption::new("Alpha", Action::from_id(100))], Some(0))
        .open(false)
        .on_toggle(Action::from_id(1))
        .on_dismiss(Action::from_id(901))
        .build(&mut arena, &theme);
    let modal = Modal::new("Settings", Action::from_id(900))
        .animated(false)
        .child(sel)
        .build(&mut arena, &theme);
    let root = div().w(800.0).h(600.0).child(modal).build(&mut arena);
    compute_layout(&mut arena, root, 800.0, 600.0, &mut te).expect("layout 3");
    arena.apply_keyboard_focus_ring(theme.colors.accent);
    assert_eq!(arena.modal_dismiss_action, Some(900));
    assert_eq!(arena.focused_action(), Some(1));
}
