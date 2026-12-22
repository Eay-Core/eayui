use super::*;
use crate::element::Action;
use crate::element::{Rect, div};

#[test]
fn tab_should_cycle_clickable_actions_and_enter_returns_focus() {
    let mut arena = UiArena::default();
    let _a = div().on_click(Action::from_id(10)).build(&mut arena);
    let _b = div().on_click(Action::from_id(20)).build(&mut arena);
    let _c = div().on_click(Action::from_id(30)).build(&mut arena);
    let _skip = div().build(&mut arena);

    arena.focus_next();
    assert_eq!(arena.focused_action(), Some(10));
    assert!(arena.is_keyboard_focus_visible());
    arena.focus_next();
    assert_eq!(arena.focused_action(), Some(20));
    arena.focus_next();
    assert_eq!(arena.focused_action(), Some(30));
    arena.focus_next();
    assert_eq!(arena.focused_action(), Some(10));

    arena.focus_prev();
    assert_eq!(arena.focused_action(), Some(30));

    arena.apply_keyboard_focus_ring(Rgba::hex(0xFFFFFF));
    let focused = arena
        .focus_order
        .iter()
        .copied()
        .find(|&id| arena.nodes[id].on_click == Some(30))
        .expect("focused node");
    assert!(arena.nodes[focused].style.outline.is_some());
}

#[test]
fn tab_order_follows_document_dfs_and_skips_tab_stop_false() {
    let mut arena = UiArena::default();
    // Allocate in reverse visual order to ensure DFS tree order wins over allocation order.
    let second = div().on_click(Action::from_id(20)).build(&mut arena);
    let scrim = div()
        .on_click(Action::from_id(99))
        .tab_stop(false)
        .build(&mut arena);
    let first = div().on_click(Action::from_id(10)).build(&mut arena);
    let root = div().children([first, scrim, second]).build(&mut arena);
    arena.root_node = Some(root);

    arena.focus_next();
    assert_eq!(arena.focused_action(), Some(10));
    arena.focus_next();
    assert_eq!(arena.focused_action(), Some(20));
    arena.focus_next();
    assert_eq!(arena.focused_action(), Some(10));
}

#[test]
fn pointer_focus_should_suppress_keyboard_focus_ring() {
    let mut arena = UiArena::default();
    let btn = div().on_click(Action::from_id(10)).build(&mut arena);

    arena.set_pointer_focus_action(Some(10));
    assert_eq!(arena.focused_action(), Some(10));
    assert!(!arena.is_keyboard_focus_visible());

    arena.apply_keyboard_focus_ring(Rgba::hex(0xFFFFFF));
    assert!(arena.nodes[btn].style.outline.is_none());
}

#[test]
fn focus_trap_should_limit_tab_cycle_and_restore_previous_focus_on_close() {
    let mut arena = UiArena::default();
    // Frame 1: trigger button is keyboard-focused.
    let trigger = div().on_click(Action::from_id(1)).build(&mut arena);
    let root1 = div().child(trigger).build(&mut arena);
    arena.root_node = Some(root1);
    arena.focus_next();
    assert_eq!(arena.focused_action(), Some(1));
    assert!(arena.is_keyboard_focus_visible());

    // Frame 2: modal opens with a focus trap.
    arena.clear();
    let trigger2 = div().on_click(Action::from_id(1)).build(&mut arena);
    let inner_a = div().on_click(Action::from_id(10)).build(&mut arena);
    let inner_b = div().on_click(Action::from_id(20)).build(&mut arena);
    let trap = div().children([inner_a, inner_b]).build(&mut arena);
    let root2 = div().children([trigger2, trap]).build(&mut arena);
    arena.root_node = Some(root2);
    arena.set_focus_trap(trap);
    arena.apply_keyboard_focus_ring(Rgba::hex(0xFFFFFF));

    // Keyboard-opened trap auto-enters first trapped control.
    assert_eq!(arena.focused_action(), Some(10));
    assert!(arena.is_keyboard_focus_visible());
    arena.focus_next();
    assert_eq!(arena.focused_action(), Some(20));
    arena.focus_next();
    assert_eq!(arena.focused_action(), Some(10));

    // Frame 3: modal closes -> focus restores to trigger (action 1) with focus ring visible!
    arena.clear();
    let trigger3 = div().on_click(Action::from_id(1)).build(&mut arena);
    let root3 = div().child(trigger3).build(&mut arena);
    arena.root_node = Some(root3);
    arena.apply_keyboard_focus_ring(Rgba::hex(0xFFFFFF));

    assert_eq!(arena.focused_action(), Some(1));
    assert!(arena.is_keyboard_focus_visible());
}

#[test]
fn focus_nav_horizontal_activates_on_arrow_and_home_end() {
    let mut arena = UiArena::default();
    let t0 = div().on_click(Action::from_id(100)).build(&mut arena);
    let t1 = div().on_click(Action::from_id(101)).build(&mut arena);
    let t2 = div().on_click(Action::from_id(102)).build(&mut arena);
    let tablist = div()
        .focus_nav(FocusNav::Horizontal)
        .focus_nav_activate(true)
        .children([t0, t1, t2])
        .build(&mut arena);
    let root = div().child(tablist).build(&mut arena);
    arena.root_node = Some(root);

    arena.focus_next();
    assert_eq!(arena.focused_action(), Some(100));

    // Vertical arrow is ignored by a Horizontal group.
    assert_eq!(
        arena.focus_group_key(NamedKey::ArrowDown),
        FocusGroupStep::Unhandled
    );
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
    assert_eq!(
        arena.focus_group_key(NamedKey::ArrowLeft),
        FocusGroupStep::MovedAndActivate(102)
    );
}

#[test]
fn focus_nav_vertical_enters_trapped_menu_on_arrow_down() {
    let mut arena = UiArena::default();
    let m0 = div().on_click(Action::from_id(200)).build(&mut arena);
    let m1 = div().on_click(Action::from_id(201)).build(&mut arena);
    let panel = div()
        .focus_nav(FocusNav::Vertical)
        .children([m0, m1])
        .build(&mut arena);
    let root = div().child(panel).build(&mut arena);
    arena.root_node = Some(root);
    arena.set_focus_trap(panel);

    // No focus yet (e.g. menu opened by pointer click); ArrowDown enters first item.
    assert_eq!(
        arena.focus_group_key(NamedKey::ArrowDown),
        FocusGroupStep::Moved(200)
    );
    assert_eq!(
        arena.focus_group_key(NamedKey::ArrowDown),
        FocusGroupStep::Moved(201)
    );
    assert_eq!(
        arena.focus_group_key(NamedKey::ArrowDown),
        FocusGroupStep::Moved(200)
    );
}

#[test]
fn tab_syncs_auto_field_focus_seamlessly() {
    let mut arena = UiArena::default();
    let key = arena.auto_field_key(42);
    let _ = arena.auto_field(key, "hello", None);
    let btn1 = div().on_click(Action::from_id(1)).build(&mut arena);
    let field = div()
        .on_click(Action::from_id(auto_field_action(key)))
        .build(&mut arena);
    let btn2 = div().on_click(Action::from_id(2)).build(&mut arena);
    let root = div().children([btn1, field, btn2]).build(&mut arena);
    arena.root_node = Some(root);

    arena.focus_next();
    assert_eq!(arena.focused_action(), Some(1));
    assert_eq!(arena.focused_auto_field(), None);

    // Tab into the auto field focuses it for immediate typing.
    arena.focus_next();
    assert_eq!(arena.focused_action(), Some(auto_field_action(key)));
    assert_eq!(arena.focused_auto_field(), Some(key));

    // Tabbing out of the auto field advances to btn2 (not back to btn1!).
    assert!(!arena.auto_field_key_named(NamedKey::Tab, false, false, false));
    arena.focus_next();
    assert_eq!(arena.focused_action(), Some(2));
    assert_eq!(arena.focused_auto_field(), None);
}

#[test]
fn reveal_focused_node_scrolls_ancestor_viewport() {
    let mut arena = UiArena::default();
    let item = div().on_click(Action::from_id(77)).build(&mut arena);
    let scroller = div().scroll_y(9001).child(item).build(&mut arena);
    arena.root_node = Some(scroller);
    arena.nodes[scroller].computed_bounds = Rect {
        x: 0.0,
        y: 0.0,
        width: 300.0,
        height: 200.0,
    };
    arena.nodes[scroller].max_scroll_y = 400.0;
    arena.nodes[item].computed_bounds = Rect {
        x: 10.0,
        y: 260.0,
        width: 120.0,
        height: 32.0,
    };

    arena.focus_next();
    assert_eq!(arena.focused_action(), Some(77));
    assert!(arena.scroll_offset(9001) >= 100.0);
}

#[test]
fn nested_focus_traps_restore_trigger_and_dismiss_innermost_first() {
    let mut arena = UiArena::default();

    // Frame 1: Modal open with trigger (1) focused.
    let trigger = div().on_click(Action::from_id(1)).build(&mut arena);
    let save_btn = div().on_click(Action::from_id(2)).build(&mut arena);
    let modal = div().children([trigger, save_btn]).build(&mut arena);
    arena.root_node = Some(modal);
    arena.set_focus_trap(modal);
    arena.set_modal_dismiss(Action::from_id(900));
    arena.set_keyboard_focus_action(Some(1));
    arena.set_keyboard_focus_visible(true);
    arena.apply_keyboard_focus_ring(crate::Rgba::hex(0xFF_FF_FF));
    assert_eq!(arena.focused_action(), Some(1));
    assert_eq!(arena.modal_dismiss_action, Some(900));

    // Frame 2: Select popup opens inside Modal (built bottom-up: popup registers before modal).
    arena.clear();
    let trigger = div().on_click(Action::from_id(1)).build(&mut arena);
    let opt = div().on_click(Action::from_id(100)).build(&mut arena);
    let popup = div().child(opt).build(&mut arena);
    arena.set_focus_trap(popup);
    arena.set_modal_dismiss(Action::from_id(901));
    let save_btn = div().on_click(Action::from_id(2)).build(&mut arena);
    let modal = div().children([trigger, popup, save_btn]).build(&mut arena);
    arena.root_node = Some(modal);
    arena.set_focus_trap(modal);
    arena.set_modal_dismiss(Action::from_id(900));
    arena.apply_keyboard_focus_ring(crate::Rgba::hex(0xFF_FF_FF));
    assert_eq!(arena.focus_trap_root, Some(popup));
    assert_eq!(arena.modal_dismiss_action, Some(901));
    assert_eq!(arena.focused_action(), Some(100));

    // Frame 3: Popup closes; focus returns to trigger (1) inside Modal, Esc reverts to 900.
    arena.clear();
    let trigger = div().on_click(Action::from_id(1)).build(&mut arena);
    let save_btn = div().on_click(Action::from_id(2)).build(&mut arena);
    let modal = div().children([trigger, save_btn]).build(&mut arena);
    arena.root_node = Some(modal);
    arena.set_focus_trap(modal);
    arena.set_modal_dismiss(Action::from_id(900));
    arena.apply_keyboard_focus_ring(crate::Rgba::hex(0xFF_FF_FF));
    assert_eq!(arena.focus_trap_root, Some(modal));
    assert_eq!(arena.modal_dismiss_action, Some(900));
    assert_eq!(arena.focused_action(), Some(1));

    // Frame 4: Open popup again, then close it while trigger (1) is gone -> falls back to save_btn (2).
    arena.clear();
    let trigger = div().on_click(Action::from_id(1)).build(&mut arena);
    let opt = div().on_click(Action::from_id(100)).build(&mut arena);
    let popup = div().child(opt).build(&mut arena);
    arena.set_focus_trap(popup);
    arena.set_modal_dismiss(Action::from_id(901));
    let save_btn = div().on_click(Action::from_id(2)).build(&mut arena);
    let modal = div().children([trigger, popup, save_btn]).build(&mut arena);
    arena.root_node = Some(modal);
    arena.set_focus_trap(modal);
    arena.set_modal_dismiss(Action::from_id(900));
    arena.apply_keyboard_focus_ring(crate::Rgba::hex(0xFF_FF_FF));

    arena.clear();
    let save_btn = div().on_click(Action::from_id(2)).build(&mut arena);
    let modal = div().child(save_btn).build(&mut arena);
    arena.root_node = Some(modal);
    arena.set_focus_trap(modal);
    arena.set_modal_dismiss(Action::from_id(900));
    arena.apply_keyboard_focus_ring(crate::Rgba::hex(0xFF_FF_FF));
    assert_eq!(arena.focused_action(), Some(2));
}
