//! Tests for uncontrolled text fields.

use super::*;

#[test]
fn auto_field_focuses_types_and_blurs() {
    let mut arena = UiArena::default();
    let key = arena.auto_field_key(7);
    assert_ne!(key, arena.auto_field_key(7), "repeat seeds get new keys");
    assert_eq!(arena.auto_field(key, "ab", None), ("ab".into(), false));
    assert!(!arena.auto_field_insert("x"), "nothing focused yet");
    assert!(arena.auto_field_click(Some(auto_field_action(key))));
    assert!(arena.auto_field_insert("c\nd"));
    assert!(arena.auto_field_key_named(NamedKey::Backspace, false, false, false));
    assert!(arena.auto_field_key_named(NamedKey::Space, false, false, false));
    assert_eq!(
        arena.auto_field(key, "ignored", None),
        ("abc ".into(), true)
    );
    assert!(!arena.auto_field_click(Some(42)));
    assert_eq!(arena.focused_auto_field(), None);
}

#[test]
fn multiline_enter_inserts_newline() {
    let mut arena = UiArena::default();
    arena.auto_field(1, "", Some(|_| true));
    arena.auto_field_click(Some(auto_field_action(1)));
    assert!(arena.auto_field_key_named(NamedKey::Enter, false, false, false));
    assert_eq!(arena.auto_field(1, "", Some(|_| true)).0, "\n");
}

#[test]
fn filter_drops_rejected_chars() {
    let mut arena = UiArena::default();
    let digits: fn(char) -> bool = |c| c.is_ascii_digit();
    arena.auto_field(1, "", Some(digits));
    arena.auto_field_click(Some(auto_field_action(1)));
    arena.auto_field_insert("4a1 5");
    assert!(arena.auto_field_key_named(NamedKey::Space, false, false, false));
    assert_eq!(arena.auto_field(1, "", Some(digits)).0, "415");
}

#[test]
fn pointer_select_then_type_replaces_and_copy_cut_work() {
    let mut arena = UiArena::default();
    arena.auto_field(1, "hello world", None);
    arena.auto_field_press(1, 0, false);
    arena.auto_field_drag(1, 5);
    assert_eq!(arena.auto_field_copy(false).as_deref(), Some("hello"));
    arena.auto_field_insert("hi");
    assert_eq!(arena.auto_field(1, "", None).0, "hi world");
    // Double-click selects the word; Shift+Left shrinks it; cut removes it.
    arena.now = std::time::Duration::from_secs(10);
    arena.auto_field_press(1, 4, false);
    arena.auto_field_press(1, 4, false);
    assert_eq!(arena.auto_field_copy(false).as_deref(), Some("world"));
    arena.auto_field_key_named(NamedKey::ArrowLeft, true, false, false);
    assert_eq!(arena.auto_field_copy(true).as_deref(), Some("worl"));
    assert_eq!(arena.auto_field(1, "", None).0, "hi d");
    assert!(arena.auto_field_select_all());
    assert_eq!(arena.auto_field_copy(false).as_deref(), Some("hi d"));
}

#[test]
fn undo_groups_typing_runs_and_redo_restores() {
    let mut arena = UiArena::default();
    arena.auto_field(1, "", None);
    arena.auto_field_click(Some(auto_field_action(1)));
    for c in ["h", "i"] {
        arena.auto_field_insert(c);
    }
    arena.auto_field_key_named(NamedKey::Space, false, false, false);
    for c in ["y", "o"] {
        arena.auto_field_insert(c);
    }
    arena.auto_field_key_named(NamedKey::Backspace, false, false, false);
    let text = |a: &mut UiArena| a.auto_field(1, "", None).0;
    assert_eq!(text(&mut arena), "hi y");
    assert!(arena.auto_field_undo(false));
    assert_eq!(text(&mut arena), "hi yo", "backspace run undone");
    arena.auto_field_undo(false);
    assert_eq!(text(&mut arena), "hi ", "typed word undone as one step");
    arena.auto_field_undo(false);
    arena.auto_field_undo(false);
    assert_eq!(text(&mut arena), "");
    arena.auto_field_undo(true);
    assert_eq!(text(&mut arena), "hi");
    arena.auto_field_insert("!");
    assert!(
        arena.auto_field_undo(true),
        "consumed even with nothing to redo"
    );
    assert_eq!(text(&mut arena), "hi!");
}

#[test]
fn vertical_moves_by_wrapped_visual_line_and_keeps_goal_x() {
    use crate::text::CaretStop;
    // "abcdefghij" wrapped as "abcd" / "efgh" / "ij": 10px per char, 20px lines.
    let stops: Vec<CaretStop> = (0..=10)
        .map(|i: usize| {
            let (row, col) = if i < 4 {
                (0, i)
            } else if i < 8 {
                (1, i - 4)
            } else {
                (2, i - 8)
            };
            CaretStop {
                x: col as f32 * 10.0,
                top: row as f32 * 20.0,
                height: 20.0,
            }
        })
        .collect();
    let mut arena = UiArena::default();
    arena.auto_field(1, "abcdefghij", Some(|_| true));
    arena.auto_field_click(Some(auto_field_action(1)));
    arena.auto_field_press(1, 3, false); // line 0, x = 30
    let caret = |a: &UiArena| a.auto_fields[&1].buf.caret;
    assert!(arena.auto_field_vertical(&stops, true, false, false));
    assert_eq!(caret(&arena), 7, "one visual line down, same x");
    arena.auto_field_vertical(&stops, true, false, false);
    assert_eq!(caret(&arena), 10, "short last line: nearest x");
    arena.auto_field_vertical(&stops, false, false, false);
    assert_eq!(caret(&arena), 7, "goal x remembered across the short line");
    arena.auto_field_vertical(&stops, false, true, false);
    assert_eq!(caret(&arena), 3, "not jumping to the very top");
    assert_eq!(arena.auto_field_copy(false).as_deref(), Some("defg"));
    arena.auto_field_vertical(&stops, false, false, false);
    assert_eq!(caret(&arena), 0, "Up on the first line goes to start");
    arena.auto_field_vertical(&stops, true, false, true);
    assert_eq!(caret(&arena), 10, "Cmd+Down goes to the end");
    arena.auto_field_press(1, 5, false); // middle visual line
    assert!(arena.auto_field_home_end(&stops, false, false));
    assert_eq!(caret(&arena), 4, "Home: start of the visual line");
    arena.auto_field_home_end(&stops, true, true);
    assert_eq!(caret(&arena), 7, "End: last stop on the visual line");
    assert_eq!(arena.auto_field_copy(false).as_deref(), Some("efg"));
}

#[test]
fn controlled_field_reports_edits_and_follows_app_resets() {
    let mut arena = UiArena::default();
    let (text, _) = arena.text_field(9, "hi", None);
    assert_eq!(text, "hi");
    arena.auto_field_click(Some(auto_field_action(9)));
    arena.auto_field_insert("!");
    assert_eq!(
        arena.take_auto_field_changes(),
        vec![(9, "hi!".to_string())]
    );
    assert!(arena.take_auto_field_changes().is_empty());
    // App stores the edit and passes it back: no reset, caret stays.
    assert_eq!(arena.text_field(9, "hi!", None).0, "hi!");
    arena.auto_field_insert("?");
    arena.take_auto_field_changes();
    // App clears the field (e.g. after sending): the field follows.
    assert_eq!(arena.text_field(9, "", None).0, "");
    arena.auto_field_insert("x");
    assert_eq!(arena.take_auto_field_changes(), vec![(9, "x".to_string())]);
}

#[test]
fn enter_submits_or_inserts_newline_by_field_kind() {
    let mut arena = UiArena::default();
    // Single-line: Enter submits and keeps focus.
    arena.text_field(1, "a", None);
    arena.auto_field_click(Some(auto_field_action(1)));
    assert!(arena.auto_field_key_named(NamedKey::Enter, false, false, false));
    assert_eq!(arena.take_auto_field_submit(), Some((1, None)));
    assert_eq!(arena.focused_auto_field(), Some(1));
    // Chat prompt: Enter submits, Shift+Enter is a newline.
    arena.text_field(2, "a", Some(|_| true));
    arena.set_auto_field_submit(2, true, Some(77));
    arena.auto_field_click(Some(auto_field_action(2)));
    arena.auto_field_key_named(NamedKey::Enter, false, false, false);
    assert_eq!(arena.take_auto_field_submit(), Some((2, Some(77))));
    arena.auto_field_key_named(NamedKey::Enter, true, false, false);
    assert_eq!(arena.text_field(2, "a\n", Some(|_| true)).0, "a\n");
    assert_eq!(arena.take_auto_field_submit(), None);
}

#[test]
fn wrap_button_formats_its_own_field_and_focuses_it() {
    let mut arena = UiArena::default();
    arena.text_field(5, "bold", None);
    arena.text_field(6, "other", None);
    let bold = arena.auto_field_wrap_action(5, "**", "**");
    arena.auto_field_click(Some(auto_field_action(6)));
    arena.auto_field_select_all(); // selection lives in field 6 only
    assert!(arena.auto_field_wrap_apply(bold));
    assert_eq!(arena.focused_auto_field(), Some(5));
    assert_eq!(
        arena.take_auto_field_changes(),
        vec![(5, "bold****".to_string())]
    );
    assert!(arena.auto_field_undo(false));
    assert_eq!(arena.text_field(5, "bold****", None).0, "bold");
    assert!(
        !arena.auto_field_wrap_apply(42),
        "other actions pass through"
    );
}

#[test]
fn focus_changes_are_reported_once_with_the_focus_action() {
    let mut arena = UiArena::default();
    arena.text_field(3, "", None);
    arena.set_auto_field_focus_action(3, Some(99));
    assert_eq!(arena.take_auto_field_focus_change(), None);
    arena.auto_field_click(Some(auto_field_action(3)));
    assert_eq!(
        arena.take_auto_field_focus_change(),
        Some((None, Some(3), Some(99)))
    );
    assert_eq!(arena.take_auto_field_focus_change(), None);
    // Single-line: Up / Down are left to the app.
    assert!(!arena.auto_field_key_named(NamedKey::ArrowDown, false, false, false));
    // Empty: Backspace is left to the app (e.g. remove the last tag).
    assert!(!arena.auto_field_key_named(NamedKey::Backspace, false, false, false));
    // App moved focus away: blurring is reported like a click elsewhere.
    arena.blur_auto_field(3);
    assert_eq!(
        arena.take_auto_field_focus_change(),
        Some((Some(3), None, None))
    );
}

#[test]
fn code_fields_indent_with_tab_and_keep_indent_on_enter() {
    let mut arena = UiArena::default();
    arena.text_field(5, "fn a() {", Some(|_| true));
    arena.set_auto_field_code(5, true);
    arena.auto_field_click(Some(auto_field_action(5)));
    arena.auto_field_key_named(NamedKey::Enter, false, false, false);
    assert!(arena.auto_field_key_named(NamedKey::Tab, false, false, false));
    arena.auto_field_insert("x");
    arena.auto_field_key_named(NamedKey::Enter, false, false, false);
    assert_eq!(arena.auto_fields[&5].buf.text, "fn a() {\n    x\n    ");
    arena.auto_field_key_named(NamedKey::Tab, true, false, false);
    assert_eq!(arena.auto_fields[&5].buf.text, "fn a() {\n    x\n");
    assert_eq!(
        arena.focused_auto_field(),
        Some(5),
        "Tab keeps focus in code fields"
    );
}

#[test]
fn code_tab_indents_every_selected_line() {
    let mut arena = UiArena::default();
    arena.text_field(6, "a\nb\nc", Some(|_| true));
    arena.set_auto_field_code(6, true);
    arena.auto_field_click(Some(auto_field_action(6)));
    arena.auto_field_press(6, 0, false);
    arena.auto_field_drag(6, 3); // "a\nb" selected, "c" untouched
    arena.auto_field_key_named(NamedKey::Tab, false, false, false);
    assert_eq!(arena.auto_fields[&6].buf.text, "    a\n    b\nc");
    arena.auto_field_key_named(NamedKey::Tab, true, false, false);
    assert_eq!(arena.auto_fields[&6].buf.text, "a\nb\nc");
}

#[test]
fn masked_password_field_blocks_copy_cut_and_word_structure() {
    let mut arena = UiArena::default();
    arena.text_field(7, "alpha beta gamma", None);
    arena.set_auto_field_masked(7, true);
    arena.auto_field_click(Some(auto_field_action(7)));
    arena.auto_field_select_all();

    // Copy and cut return empty and leave the secret untouched (#179).
    assert_eq!(arena.auto_field_copy(false), Some(String::new()));
    assert_eq!(arena.auto_field_copy(true), Some(String::new()));
    assert_eq!(arena.auto_fields[&7].buf.text, "alpha beta gamma");

    // Word jump treats the whole password as one word (caret moves to 0, not "gamma").
    arena.auto_field_press(7, 16, false);
    arena.auto_field_key_named(NamedKey::ArrowLeft, false, true, false);
    assert_eq!(arena.auto_field_caret(7), Some(0));

    // Double-click selects the entire value rather than a single word.
    arena.auto_field_press(7, 8, false);
    arena.auto_field_press(7, 8, false);
    assert_eq!(
        arena.auto_fields[&7].buf.selected_text(),
        "alpha beta gamma"
    );

    // Pasting into a masked field still works.
    assert!(arena.auto_field_insert("new-secret"));
    assert_eq!(arena.auto_fields[&7].buf.text, "new-secret");

    // Unmasking (e.g. PasswordInput reveal toggle) allows copy again.
    arena.set_auto_field_masked(7, false);
    arena.auto_field_select_all();
    assert_eq!(arena.auto_field_copy(false), Some("new-secret".to_string()));
}

#[test]
fn line_endings_from_windows_and_lone_cr_are_normalised() {
    let mut arena = UiArena::default();
    // Initial \r\n is normalised without triggering a controlled reset loop (#184).
    let (v1, _) = arena.text_field(8, "ab\r\ncd\ref", Some(|_| true));
    assert_eq!(v1, "ab\ncd\nef");
    assert!(arena.take_auto_field_changes().is_empty());

    // Passing the same \r\n value on the next frame does not reset undo/caret.
    arena.auto_field_click(Some(auto_field_action(8)));
    arena.auto_field_press(8, 2, false);
    let (v2, _) = arena.text_field(8, "ab\r\ncd\ref", Some(|_| true));
    assert_eq!(v2, "ab\ncd\nef");
    assert_eq!(arena.auto_field_caret(8), Some(2));

    // Pasting \r\n and lone \r inserts only \n.
    assert!(arena.auto_field_insert("1\r\n2\r3"));
    assert_eq!(arena.auto_fields[&8].buf.text, "ab1\n2\n3\ncd\nef");
    assert!(!arena.auto_fields[&8].buf.text.contains('\r'));
}

#[test]
fn truncate_never_splits_a_grapheme_cluster() {
    let mut arena = UiArena::default();
    // "ab" + thumbs-up with a skin tone (2 chars): a limit of 3 falls inside the cluster.
    arena.auto_field(9, "ab\u{1F44D}\u{1F3FD}", None);
    arena.truncate_auto_field(9, 3);
    assert_eq!(arena.auto_fields[&9].buf.text, "ab");
    arena.auto_field(10, "e\u{301}fg", None);
    arena.truncate_auto_field(10, 1);
    assert_eq!(
        arena.auto_fields[&10].buf.text, "",
        "the accent stays with its letter"
    );
    arena.auto_field(11, "abcdef", None);
    arena.truncate_auto_field(11, 4);
    assert_eq!(arena.auto_fields[&11].buf.text, "abcd");
}

#[test]
fn assistive_focus_and_set_value_drive_the_same_field_paths() {
    let mut arena = UiArena::default();
    arena.auto_field(12, "abc", None);
    let action = auto_field_action(12);
    // Focus / Click request on the field: it receives typing and reports focus.
    assert!(arena.auto_field_click(Some(action)));
    arena.keyboard_focus_action = Some(action);
    assert_eq!(arena.focused_auto_field(), Some(12));
    let (_, focused, _) = arena
        .take_auto_field_focus_change()
        .expect("focus reported");
    assert_eq!(focused, Some(12));
    // SetValue request: the whole text is replaced and the change is reported.
    let len = arena.auto_field_state(12).unwrap().0.chars().count();
    assert!(arena.auto_field_replace(12, 0, len, "typed by screen reader"));
    assert_eq!(
        arena.take_auto_field_changes(),
        vec![(12, "typed by screen reader".to_string())]
    );
}

#[test]
fn adjustable_and_spin_registries_reset_every_frame() {
    use super::super::AdjustSpec;
    let mut arena = UiArena::default();
    arena.bind_adjust(
        40,
        AdjustSpec {
            ratio: 0.5,
            step: 0.1,
            page: 0.3,
            rtl: false,
        },
    );
    arena.bind_spin(41, 42, 43);
    assert!(arena.adjust_spec(40).is_some());
    assert_eq!(arena.spin_actions(41), Some((42, 43)));
    arena.clear();
    assert!(arena.adjust_spec(40).is_none() && arena.spin_actions(41).is_none());
}
