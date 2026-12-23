//! The part of a text field that the Android keyboard sees and edits.
//!
//! An Android keyboard edits its own copy of the text and reports the result, not the keys.
//! [`KeyboardView`] is the copy it was given last, so that the difference is what the user typed.

use winit::keyboard::NamedKey;

/// Chars of context given to the keyboard on each side of the selection. The native side holds
/// 64 KB of text, so a long document cannot be handed over whole.
const CONTEXT: usize = 2000;
/// The copy is renewed when the caret gets this close to an edge that hides more text.
const MARGIN: usize = 200;

/// What the keyboard knows about the focused field. Positions are chars.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct KeyboardView {
    pub(super) text: String,
    /// Selection inside `text`, `start <= end`.
    pub(super) selection: (usize, usize),
    /// Where `text` starts in the field.
    pub(super) first: usize,
    /// Length of the whole field.
    total: usize,
}

/// An edit the keyboard made: replace field chars `start..end` with `text`, then press
/// `key`.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct KeyboardEdit {
    pub(super) start: usize,
    pub(super) end: usize,
    pub(super) text: String,
    pub(super) key: Option<NamedKey>,
}

impl KeyboardView {
    pub(super) fn of(field: &str, caret: usize, anchor: usize) -> Self {
        let (start, end) = (caret.min(anchor), caret.max(anchor));
        let first = start.saturating_sub(CONTEXT);
        // shortcut: a selection longer than the context is cut for the keyboard, so typing over
        // it leaves the rest; send whole selections once a field needs that on a phone.
        let len = (end - first).min(2 * CONTEXT) + CONTEXT;
        let mut view = Self {
            text: field.chars().skip(first).take(len).collect(),
            selection: (0, 0),
            first,
            total: field.chars().count(),
        };
        view.selection = view.local(start, end);
        view
    }

    fn local(&self, start: usize, end: usize) -> (usize, usize) {
        let len = self.text.chars().count();
        let local = |i: usize| i.saturating_sub(self.first).min(len);
        (local(start), local(end))
    }

    /// Whether the keyboard's copy still matches the field and reaches far enough around the caret.
    pub(super) fn is_current(&self, field: &str, caret: usize, anchor: usize) -> bool {
        let (start, end) = (caret.min(anchor), caret.max(anchor));
        let len = self.text.chars().count();
        let last = self.first + len;
        self.total == field.chars().count()
            && self.selection == self.local(start, end)
            && self
                .text
                .chars()
                .eq(field.chars().skip(self.first).take(len))
            && (self.first == 0 || start >= self.first + MARGIN)
            && (last == self.total || end + MARGIN <= last)
            && len <= 4 * CONTEXT
    }

    /// Takes over the text and selection the keyboard reports. Returns the edit that brings the
    /// field to the same text, or `None` if only the selection moved.
    pub(super) fn update(
        &mut self,
        text: String,
        selection: (usize, usize),
    ) -> Option<KeyboardEdit> {
        self.selection = selection;
        if self.text == text {
            return None;
        }
        let old: Vec<char> = self.text.chars().collect();
        let new: Vec<char> = text.chars().collect();
        let shared = old.len().min(new.len());
        let head = (0..shared).take_while(|&i| old[i] == new[i]).count();
        let tail = (0..shared - head)
            .take_while(|&i| old[old.len() - 1 - i] == new[new.len() - 1 - i])
            .count();
        let removed = old.len() - tail - head;
        let inserted = &new[head..new.len() - tail];
        // Enter and Tab arrive as text. Enter can come together with the word it completes; a
        // pasted line has spaces.
        let key = match inserted {
            ['\t'] => Some(NamedKey::Tab),
            [word @ .., '\n'] if !word.iter().any(|c| c.is_whitespace()) => Some(NamedKey::Enter),
            _ => None,
        };
        self.total = self.total + inserted.len() - removed;
        self.text = text;
        Some(KeyboardEdit {
            start: self.first + head,
            end: self.first + head + removed,
            text: inserted[..inserted.len() - usize::from(key.is_some())]
                .iter()
                .collect(),
            key,
        })
    }
}

/// Char position of `utf16` in `text`. Java counts UTF-16 units.
pub(super) fn char_index(text: &str, utf16: usize) -> usize {
    let mut units = 0;
    text.chars()
        .take_while(|c| {
            units += c.len_utf16();
            units <= utf16
        })
        .count()
}

/// UTF-16 position of char `index` in `text`.
pub(super) fn utf16_index(text: &str, index: usize) -> usize {
    text.chars().take(index).map(char::len_utf16).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edit(start: usize, end: usize, text: &str, key: Option<NamedKey>) -> Option<KeyboardEdit> {
        Some(KeyboardEdit {
            start,
            end,
            text: text.into(),
            key,
        })
    }

    #[test]
    fn typing_deleting_and_correcting_become_small_edits() {
        let mut view = KeyboardView::of("hello", 5, 5);
        assert_eq!(view.update("hellos".into(), (6, 6)), edit(5, 5, "s", None));
        assert_eq!(view.update("hello".into(), (5, 5)), edit(5, 6, "", None));
        assert_eq!(view.update("hello".into(), (1, 3)), None);
        assert_eq!(view.selection, (1, 3));
        assert_eq!(view.update("jello".into(), (5, 5)), edit(0, 1, "j", None));
        // A repeated letter must not be counted in both the shared head and the shared tail.
        assert_eq!(view.update("jelllo".into(), (4, 4)), edit(4, 4, "l", None));
        assert_eq!(view.update("jello".into(), (3, 3)), edit(4, 5, "", None));
    }

    #[test]
    fn enter_and_tab_become_keys_but_pasted_lines_stay_text() {
        let mut view = KeyboardView::of("teh", 3, 3);
        assert_eq!(
            view.update("the\n".into(), (4, 4)),
            edit(1, 3, "he", Some(NamedKey::Enter))
        );
        let mut view = KeyboardView::of("", 0, 0);
        assert_eq!(
            view.update("\n".into(), (1, 1)),
            edit(0, 0, "", Some(NamedKey::Enter))
        );
        let mut view = KeyboardView::of("", 0, 0);
        assert_eq!(
            view.update("\t".into(), (1, 1)),
            edit(0, 0, "", Some(NamedKey::Tab))
        );
        let mut view = KeyboardView::of("", 0, 0);
        assert_eq!(
            view.update("two words\n".into(), (10, 10)),
            edit(0, 0, "two words\n", None)
        );
    }

    #[test]
    fn long_fields_are_edited_through_a_window_around_the_caret() {
        let field: String = ('a'..='z').cycle().take(10_000).collect();
        let mut view = KeyboardView::of(&field, 5000, 5000);
        assert_eq!((view.first, view.selection), (3000, (2000, 2000)));
        assert!(view.is_current(&field, 5000, 5000));
        assert!(
            !view.is_current(&field, 3100, 3100),
            "too close to the edge"
        );
        assert!(!view.is_current(&field[1..], 5000, 5000), "app changed it");

        let mut typed = view.text.clone();
        typed.insert(2000, '!');
        let edit = view.update(typed, (2001, 2001)).expect("text changed");
        assert_eq!(
            (edit.start, edit.end, edit.text.as_str()),
            (5000, 5000, "!")
        );
        let mut after = field.clone();
        after.insert(5000, '!');
        assert!(view.is_current(&after, 5001, 5001));

        // Selecting everything stays within what the native side can hold.
        assert!(KeyboardView::of(&field, 0, 10_000).text.len() <= 3 * CONTEXT);
    }

    #[test]
    fn typed_text_reaches_the_field_and_refused_text_is_noticed() {
        let mut arena = crate::UiArena::default();
        let digits: fn(char) -> bool = |c| c.is_ascii_digit();
        arena.auto_field(1, "12", Some(digits));
        let mut view = KeyboardView::of("12", 2, 2);
        for (typed, field, current) in [("132", "132", true), ("132x", "132", false)] {
            let caret = typed.len();
            let edit = view.update(typed.into(), (caret, caret)).expect("typed");
            arena.auto_field_replace(1, edit.start, edit.end, &edit.text);
            arena.auto_field_select(1, view.first + caret, view.first + caret);
            let (text, caret, anchor) = arena.auto_field_state(1).expect("field");
            assert_eq!((text, caret, anchor), (field, 3, 3));
            assert_eq!(view.is_current(text, caret, anchor), current);
        }
    }

    #[test]
    fn positions_convert_between_chars_and_utf16() {
        let text = "a😀に";
        for (chars, units) in [(0, 0), (1, 1), (2, 3), (3, 4)] {
            assert_eq!(utf16_index(text, chars), units);
            assert_eq!(char_index(text, units), chars);
        }
        assert_eq!(char_index(text, 99), 3);
    }
}
