//! Keyboard and assistive-technology behaviour of sliders, knobs, steppers, combo
//! boxes and text fields (#191, #185). Each test builds the real component into an
//! arena and checks the state the runner would read.

use eayui_components::{
    Combobox, ComboboxOption, RangeSlider, RotaryKnob, Slider, Stepper, TextInput,
};
use eayui_core::{AccessRole, EayTheme, UiArena, auto_field_of};

/// Auto-state key packed into a stepper's step action (bits 16..48).
fn dec_key(action: u64) -> u64 {
    (action >> 16) & 0xFFFF_FFFF
}

fn arena() -> (UiArena, EayTheme) {
    (UiArena::default(), EayTheme::dark())
}

/// Focus action of the first node whose click or drag action satisfies `pred`.
fn find_action(arena: &UiArena, pred: impl Fn(u64) -> bool) -> Option<u64> {
    arena
        .nodes
        .iter()
        .filter_map(|n| n.on_click.or(n.on_drag))
        .find(|&a| pred(a))
}

#[test]
fn slider_registers_keyboard_adjustment_with_step_and_rtl() {
    let (mut arena, theme) = arena();
    Slider::new(50.0, 0.0, 100.0)
        .step(5.0)
        .rtl(true)
        .build(&mut arena, &theme);
    let action = find_action(&arena, |a| arena.adjust_spec(a).is_some()).expect("slider bound");
    let spec = arena.adjust_spec(action).unwrap();
    assert!((spec.ratio - 0.5).abs() < 1e-5);
    assert!(
        (spec.step - 0.05).abs() < 1e-5,
        "5 of 100 is a 0.05 ratio step"
    );
    assert!(spec.rtl);
}

#[test]
fn app_owned_slider_is_adjustable_too() {
    let (mut arena, theme) = arena();
    Slider::new(20.0, 0.0, 200.0)
        .on_change(eayui_core::Action::from_id(77))
        .build(&mut arena, &theme);
    let spec = arena.adjust_spec(77).expect("app-owned slider bound");
    assert!((spec.ratio - 0.1).abs() < 1e-5);
}

#[test]
fn range_slider_thumbs_are_separate_adjustable_controls() {
    let (mut arena, theme) = arena();
    RangeSlider::new(20.0, 80.0, 0.0, 100.0).build(&mut arena, &theme);
    let thumbs: Vec<_> = arena
        .nodes
        .iter()
        .filter(|n| {
            n.accessible.as_ref().is_some_and(|a| {
                a.role == AccessRole::Slider && (a.label == "Minimum" || a.label == "Maximum")
            })
        })
        .collect();
    assert_eq!(thumbs.len(), 2, "each thumb is its own slider node");
    for t in &thumbs {
        let act = t.on_drag.expect("thumb is focusable and draggable");
        assert!(arena.adjust_spec(act).is_some());
    }
    let lo = arena.adjust_spec(thumbs[0].on_drag.unwrap()).unwrap();
    let hi = arena.adjust_spec(thumbs[1].on_drag.unwrap()).unwrap();
    assert!((lo.ratio - 0.2).abs() < 1e-5 && (hi.ratio - 0.8).abs() < 1e-5);
}

#[test]
fn rotary_knob_without_actions_keeps_its_value_in_the_arena() {
    let (mut arena, theme) = arena();
    RotaryKnob::new(25.0).build(&mut arena, &theme);
    let action = find_action(&arena, |a| arena.adjust_spec(a).is_some()).expect("knob bound");
    assert!((arena.adjust_spec(action).unwrap().ratio - 0.25).abs() < 1e-5);
    // A keyboard step writes the ratio the same way a drag does.
    arena.auto_state_drag(action, 0.5);
    arena.clear();
    RotaryKnob::new(25.0).build(&mut arena, &theme);
    assert!((arena.adjust_spec(action).unwrap().ratio - 0.5).abs() < 1e-5);
}

#[test]
fn stepper_exposes_increment_and_decrement_actions() {
    let (mut arena, theme) = arena();
    Stepper::new(3, 0, 10).build(&mut arena, &theme);
    let inc = arena
        .nodes
        .iter()
        .find(|n| {
            n.accessible
                .as_ref()
                .is_some_and(|a| a.label == "Increment")
        })
        .and_then(|n| n.on_click)
        .expect("increment button");
    let (dec, inc2) = arena.spin_actions(inc).expect("spin button bound");
    assert_eq!(inc2, inc);
    let key = dec_key(dec);
    let before = arena.auto_int(key, 3, 0, 10);
    arena.auto_state_action(inc);
    assert_eq!(arena.auto_int(key, 3, 0, 10), before + 1);
}

#[test]
fn open_combobox_closes_on_escape_without_app_key_code() {
    let (mut arena, theme) = arena();
    Combobox::new(
        [ComboboxOption::new("Rust", eayui_core::Action::from_id(1))],
        None,
        "",
    )
    .open(true)
    .on_toggle(eayui_core::Action::from_id(9))
    .build(&mut arena, &theme);
    assert_eq!(arena.modal_dismiss_action, Some(9));

    let (mut arena, theme) = self::arena();
    Combobox::new(
        [ComboboxOption::new("Rust", eayui_core::Action::from_id(1))],
        None,
        "",
    )
    .open(false)
    .on_toggle(eayui_core::Action::from_id(9))
    .build(&mut arena, &theme);
    assert_eq!(
        arena.modal_dismiss_action, None,
        "closed popup claims no Escape"
    );
}

#[test]
fn text_field_is_published_with_its_auto_field_action() {
    let (mut arena, theme) = arena();
    TextInput::new("hello").build(&mut arena, &theme);
    let field = arena
        .nodes
        .iter()
        .find(|n| {
            n.accessible
                .as_ref()
                .is_some_and(|a| a.role == AccessRole::TextInput)
        })
        .expect("text input published");
    let action = field.on_click.expect("field carries its focus action");
    let key = auto_field_of(action).expect("auto field action");
    // Focus request path: focusing the field makes it receive typing.
    assert!(arena.auto_field_click(Some(action)));
    assert_eq!(arena.focused_auto_field(), Some(key));
    assert!(arena.auto_field_insert("!"));
}
