//! IME composition (preedit) for the focused text field. While an input method is
//! composing, the in-progress text is shown at the caret, underlined, and replaces
//! the selection it started from. It only becomes field text when the IME commits
//! it; a cancelled or abandoned composition leaves the field unchanged.

use super::UiArena;

/// In-progress composition for one field. The field's own text is not changed until
/// [`UiArena::auto_field_commit_preedit`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Preedit {
    /// Field the composition belongs to.
    key: u64,
    /// Composing text as the IME reports it.
    text: String,
    /// Caret inside `text`, in chars, when the IME reports one.
    cursor: Option<usize>,
    /// Chars of the field text the composition replaces (the selection when it started).
    range: (usize, usize),
}

/// Field text with the composition spliced in, as it is drawn.
pub(crate) struct PreeditView {
    /// Display text: the field text with the composition replacing its range.
    pub(crate) text: String,
    /// Caret index in `text`.
    pub(crate) caret: usize,
    /// Char range of the composing text in `text`, underlined when drawn.
    pub(crate) underline: (usize, usize),
}

impl UiArena {
    /// `true` while an IME composition is in progress in the focused text field.
    #[must_use]
    pub fn auto_field_composing(&self) -> bool {
        self.auto_field_preedit
            .as_ref()
            .is_some_and(|p| Some(p.key) == self.auto_field_focus)
    }

    /// Drops a composition whose field no longer has focus.
    pub(crate) fn auto_field_drop_stale_preedit(&mut self) {
        if self
            .auto_field_preedit
            .as_ref()
            .is_some_and(|p| Some(p.key) != self.auto_field_focus)
        {
            self.auto_field_preedit = None;
        }
    }

    /// Keeps the text of a composition whose field no longer has focus, as native iOS fields do.
    /// Returns `true` if there was one.
    #[cfg(any(target_os = "ios", test))]
    pub(crate) fn auto_field_commit_stale_preedit(&mut self) -> bool {
        let focus = self.auto_field_focus;
        let Some(p) = self.auto_field_preedit.take_if(|p| Some(p.key) != focus) else {
            return false;
        };
        self.auto_field_replace(p.key, p.range.0, p.range.1, &p.text);
        true
    }

    /// Shows the IME's composing `text` in the focused field. `cursor` is the byte range
    /// the IME reports inside `text`. Empty `text` ends the composition without changing
    /// the field. Returns `false` when no text field is focused.
    pub fn auto_field_set_preedit(&mut self, text: &str, cursor: Option<(usize, usize)>) -> bool {
        self.auto_field_drop_stale_preedit();
        let Some(key) = self.auto_field_focus else {
            return false;
        };
        if self.auto_fields.get(&key).is_some_and(|f| f.read_only) {
            return false;
        }
        if text.is_empty() {
            self.auto_field_preedit = None;
            return true;
        }
        let range = match &self.auto_field_preedit {
            Some(p) => p.range,
            None => {
                let Some((_, caret, anchor)) = self.auto_field_state(key) else {
                    return false;
                };
                (caret.min(anchor), caret.max(anchor))
            }
        };
        let cursor = cursor
            .and_then(|(byte, _)| text.get(..byte))
            .map(|head| head.chars().count());
        self.auto_field_preedit = Some(Preedit {
            key,
            text: text.to_owned(),
            cursor,
            range,
        });
        true
    }

    /// Commits `text` over the composing range (or inserts it at the selection when no
    /// composition is active), ending the composition. Empty `text` only ends it.
    /// Returns `false` when no text field is focused.
    pub fn auto_field_commit_preedit(&mut self, text: &str) -> bool {
        self.auto_field_drop_stale_preedit();
        let pending = self.auto_field_preedit.take();
        let Some(key) = self.auto_field_focus else {
            return false;
        };
        match pending {
            Some(p) if p.key == key => {
                if text.is_empty() {
                    return true;
                }
                self.auto_field_replace(key, p.range.0, p.range.1, text)
            }
            _ => self.auto_field_insert(text),
        }
    }

    /// Ends the composition without changing the field (IME cancelled or disabled).
    /// Returns `true` when a composition was active.
    pub fn auto_field_cancel_preedit(&mut self) -> bool {
        self.auto_field_preedit.take().is_some()
    }

    /// Field text of auto field `key` with its composition spliced in, while `key` is composing.
    pub(crate) fn auto_field_preedit_view(&self, key: u64) -> Option<PreeditView> {
        let p = self.auto_field_preedit.as_ref().filter(|p| p.key == key)?;
        let (text, _, _) = self.auto_field_state(key)?;
        let total = text.chars().count();
        let (start, end) = (p.range.0.min(total), p.range.1.min(total));
        let byte_at = |char_index: usize| {
            text.char_indices()
                .nth(char_index)
                .map_or(text.len(), |(b, _)| b)
        };
        let (from, to) = (byte_at(start), byte_at(end));
        let mut display = String::with_capacity(text.len() + p.text.len());
        display.push_str(&text[..from]);
        display.push_str(&p.text);
        display.push_str(&text[to..]);
        let composed = p.text.chars().count();
        Some(PreeditView {
            text: display,
            caret: start + p.cursor.unwrap_or(composed),
            underline: (start, start + composed),
        })
    }

    /// Caret index of auto field `key` as drawn, counting an active composition.
    pub(crate) fn auto_field_display_caret(&self, key: u64) -> Option<usize> {
        self.auto_field_preedit_view(key)
            .map(|v| v.caret)
            .or_else(|| self.auto_field_caret(key))
    }
}

#[cfg(test)]
#[path = "auto_field_ime_tests.rs"]
mod tests;
