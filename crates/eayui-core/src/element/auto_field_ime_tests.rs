//! Tests for IME composition in uncontrolled text fields.

use super::*;
use crate::element::auto_field_action;

/// Arena with one focused field holding `text`.
fn focused(text: &str) -> UiArena {
    let mut arena = UiArena::default();
    arena.auto_field(1, text, None);
    assert!(arena.auto_field_click(Some(auto_field_action(1))));
    arena
}

#[test]
fn composition_is_drawn_underlined_and_never_reaches_the_field() {
    let mut arena = focused("ab");
    assert!(arena.auto_field_select_all());
    assert!(arena.auto_field_set_preedit("か", None));
    assert!(arena.auto_field_composing());

    let view = arena.auto_field_preedit_view(1).expect("composing");
    assert_eq!(view.text, "か");
    assert_eq!(view.caret, 1);
    assert_eq!(view.underline, (0, 1));
    assert_eq!(arena.auto_field(1, "ignored", None).0, "ab");
}

#[test]
fn composition_replaces_selection_and_commit_applies_once() {
    let mut arena = focused("hello");
    assert!(arena.auto_field_select_all());
    assert!(arena.auto_field_set_preedit("に", None));
    assert!(
        arena.auto_field_set_preedit("にほ", None),
        "updates keep the range"
    );
    assert!(arena.auto_field_commit_preedit("日本"));

    assert!(!arena.auto_field_composing());
    assert_eq!(arena.auto_field(1, "ignored", None).0, "日本");
}

#[test]
fn commit_without_composition_inserts_at_selection() {
    let mut arena = focused("ab");
    assert!(arena.auto_field_commit_preedit("z"));
    assert_eq!(arena.auto_field(1, "ignored", None).0, "abz");
}

#[test]
fn cancel_leaves_field_unchanged() {
    let mut arena = focused("ab");
    assert!(arena.auto_field_select_all());
    assert!(arena.auto_field_set_preedit("か", None));
    assert!(arena.auto_field_cancel_preedit());

    assert!(!arena.auto_field_composing());
    assert!(arena.auto_field_preedit_view(1).is_none());
    assert_eq!(arena.auto_field(1, "ignored", None).0, "ab");
}

#[test]
fn empty_preedit_ends_composition_without_changes() {
    let mut arena = focused("ab");
    assert!(arena.auto_field_select_all());
    assert!(arena.auto_field_set_preedit("か", None));
    assert!(arena.auto_field_set_preedit("", None));

    assert!(!arena.auto_field_composing());
    assert_eq!(arena.auto_field(1, "ignored", None).0, "ab");
}

#[test]
fn losing_focus_drops_the_composition() {
    let mut arena = focused("ab");
    assert!(arena.auto_field_select_all());
    assert!(arena.auto_field_set_preedit("か", None));
    arena.auto_field_focus = None;
    arena.auto_field_drop_stale_preedit();

    arena.auto_field_focus = Some(1);
    assert!(
        !arena.auto_field_composing(),
        "stale composition must not return"
    );
    assert_eq!(arena.auto_field(1, "ignored", None).0, "ab");
}

#[test]
fn stale_composition_is_kept_in_its_own_field_on_phones() {
    let mut arena = focused("ab");
    arena.auto_field(2, "cd", None);
    assert!(arena.auto_field_set_preedit("か", None));
    assert!(!arena.auto_field_commit_stale_preedit(), "still focused");

    arena.auto_field_focus = Some(2);
    assert!(arena.auto_field_commit_stale_preedit());
    assert!(arena.auto_field(1, "ignored", None).0.contains('か'));
    assert_eq!(arena.auto_field(2, "ignored", None).0, "cd");
}

#[test]
fn ime_cursor_inside_composition_moves_the_drawn_caret() {
    let mut arena = focused("ab");
    assert!(arena.auto_field_select_all());
    // "かき" with the IME caret after the first character (byte 3 of 6).
    assert!(arena.auto_field_set_preedit("かき", Some((3, 3))));
    let view = arena.auto_field_preedit_view(1).expect("composing");
    assert_eq!(view.caret, 1);
    assert_eq!(view.underline, (0, 2));
}

#[test]
fn set_preedit_without_focus_is_rejected() {
    let mut arena = UiArena::default();
    arena.auto_field(1, "ab", None);
    assert!(!arena.auto_field_set_preedit("か", None));
    assert!(!arena.auto_field_composing());
}
