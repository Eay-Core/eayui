//! Integration tests for #210: typing, paste/select/undo, keyboard stepping,
//! hold-to-repeat, custom separators, accessible labels, and uncontrolled TimePicker.

use eayui_components::{NumberInput, NumberSeparators, Stepper, TimePicker};
use eayui_core::element::NodeKind;
use eayui_core::{
    EayTheme, NamedKey, REPEAT_INITIAL_DELAY_SECS, REPEAT_INTERVAL_SECS, UiArena, auto_field_of,
};

fn find_text(arena: &UiArena, node: usize) -> Vec<String> {
    let mut out = Vec::new();
    if let NodeKind::Text { content, .. } = &arena.nodes[node].kind {
        out.push(content.clone());
    }
    for &c in &arena.nodes[node].children {
        out.extend(find_text(arena, c));
    }
    out
}

fn find_auto_field_action(arena: &UiArena, node: usize) -> Option<u64> {
    if let Some(a) = arena.nodes[node].on_click
        && auto_field_of(a).is_some()
    {
        return Some(a);
    }
    for &c in &arena.nodes[node].children {
        if let Some(a) = find_auto_field_action(arena, c) {
            return Some(a);
        }
    }
    None
}

fn find_a11y_label(arena: &UiArena, node: usize, target: &str) -> bool {
    if arena.nodes[node]
        .accessible
        .as_ref()
        .is_some_and(|a| a.label == target)
    {
        return true;
    }
    arena.nodes[node]
        .children
        .iter()
        .any(|&c| find_a11y_label(arena, c, target))
}

#[test]
fn number_input_supports_typing_undo_clamping_separators_and_label() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    let eu = NumberSeparators {
        decimal: ',',
        grouping: '.',
    };

    let build = |arena: &mut UiArena| {
        arena.clear();
        NumberInput::new(100.0)
            .range(0.0, 5_000.0)
            .step(0.5)
            .page_step(50.0)
            .decimals(2)
            .grouping(true)
            .separators(eu)
            .label("Budget")
            .build(arena, &theme)
    };

    let root = build(&mut arena);
    assert!(find_text(&arena, root).iter().any(|t| t == "100,00"));
    assert!(find_a11y_label(&arena, root, "Budget"));
    assert!(!find_a11y_label(&arena, root, "Number input"));

    // Focus, select all, type 2.500,50, undo, redo, and commit on Enter.
    let field_act = find_auto_field_action(&arena, root).expect("auto field action");
    assert!(arena.auto_field_click(Some(field_act)));
    assert!(arena.auto_field_select_all());
    assert!(arena.auto_field_insert("2.500,50"));
    let root = build(&mut arena);
    assert!(find_text(&arena, root).iter().any(|t| t == "2.500,50"));
    assert!(arena.auto_field_undo(false));
    let root = build(&mut arena);
    assert!(find_text(&arena, root).iter().any(|t| t == "100,00"));
    assert!(arena.auto_field_undo(true));
    assert!(arena.auto_field_key_named(NamedKey::Enter, false, false, false));

    let root = build(&mut arena);
    assert!(
        find_text(&arena, root).iter().any(|t| t == "2.500,50"),
        "Enter should commit 2.500,50, got {:?}",
        find_text(&arena, root)
    );

    // Type an out-of-range value and commit on blur -> clamped to 5.000,00.
    assert!(arena.auto_field_select_all());
    assert!(arena.auto_field_insert("99999"));
    assert!(!arena.auto_field_click(None)); // blur
    let root = build(&mut arena);
    assert!(
        find_text(&arena, root).iter().any(|t| t == "5.000,00"),
        "Blur should clamp to max 5.000,00, got {:?}",
        find_text(&arena, root)
    );

    // Spin binding supports Up/Down and PageUp/PageDown, and hold-to-repeat fires on increment.
    let binding = arena.spin_binding(field_act).expect("spin binding");
    assert!(binding.page_decrement.is_some());
    assert!(binding.page_increment.is_some());
    assert!(arena.auto_state_action(binding.page_decrement.unwrap()));
    let root = build(&mut arena);
    assert!(
        find_text(&arena, root).iter().any(|t| t == "4.950,00"),
        "PageDown should step by page_step (50), got {:?}",
        find_text(&arena, root)
    );

    // Hold-to-repeat on decrement button.
    arena.active_action = Some(binding.decrement);
    assert_eq!(arena.step_repeat(REPEAT_INITIAL_DELAY_SECS * 0.5), None);
    assert_eq!(
        arena.step_repeat(REPEAT_INITIAL_DELAY_SECS),
        Some(binding.decrement)
    );
    assert!(arena.repeat_fired_for(binding.decrement));
    assert_eq!(
        arena.step_repeat(REPEAT_INTERVAL_SECS),
        Some(binding.decrement)
    );
    arena.clear_repeat_hold();
    assert!(!arena.repeat_fired_for(binding.decrement));
}

#[test]
fn stepper_accepts_typed_values_and_clamps() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();

    let build = |arena: &mut UiArena| {
        arena.clear();
        Stepper::new(5, 0, 100)
            .label("Workers")
            .build(arena, &theme)
    };

    let root = build(&mut arena);
    assert!(find_text(&arena, root).iter().any(|t| t == "5"));
    let field_act = find_auto_field_action(&arena, root).expect("stepper auto field");
    assert!(arena.auto_field_click(Some(field_act)));
    assert!(arena.auto_field_select_all());
    assert!(arena.auto_field_insert("42"));
    assert!(arena.auto_field_key_named(NamedKey::Enter, false, false, false));

    let root = build(&mut arena);
    assert!(
        find_text(&arena, root).iter().any(|t| t == "42"),
        "Expected 42 after typing, got {:?}",
        find_text(&arena, root)
    );

    // Clamp to max on blur.
    assert!(arena.auto_field_select_all());
    assert!(arena.auto_field_insert("999"));
    let _ = arena.auto_field_click(None);
    let root = build(&mut arena);
    assert!(find_text(&arena, root).iter().any(|t| t == "100"));
}

#[test]
fn time_picker_works_uncontrolled_with_minute_step_and_typing() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();

    let build = |arena: &mut UiArena| {
        arena.clear();
        TimePicker::new(9, 0)
            .minute_step(15)
            .label("Meeting time")
            .build(arena, &theme)
    };

    let root = build(&mut arena);
    assert!(find_text(&arena, root).iter().any(|t| t == "09:00"));
    assert!(find_a11y_label(&arena, root, "Meeting time"));

    // Minute increment uses minute_step (15).
    let field_act = find_auto_field_action(&arena, root).expect("time picker auto field");
    let binding = arena.spin_binding(field_act).expect("time spin binding");
    assert!(arena.auto_state_action(binding.increment));
    let root = build(&mut arena);
    assert!(
        find_text(&arena, root).iter().any(|t| t == "09:15"),
        "Expected 09:15 after minute step, got {:?}",
        find_text(&arena, root)
    );

    // Typing "14:22" snaps to nearest 15-minute step -> "14:15".
    assert!(arena.auto_field_click(Some(field_act)));
    assert!(arena.auto_field_select_all());
    assert!(arena.auto_field_insert("14:22"));
    assert!(arena.auto_field_key_named(NamedKey::Enter, false, false, false));
    let root = build(&mut arena);
    assert!(
        find_text(&arena, root).iter().any(|t| t == "14:15"),
        "Expected 14:15 after typing 14:22 with step 15, got {:?}",
        find_text(&arena, root)
    );
}
