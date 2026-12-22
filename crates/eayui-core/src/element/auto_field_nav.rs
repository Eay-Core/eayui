//! Pointer and caret navigation for auto text fields: click / press / drag,
//! visual-line Up / Down and Home / End, and plain key navigation.

use super::{EditBuffer, EditKind, LastPress, MULTI_CLICK_SECS, auto_field_action, auto_field_of};
use crate::element::{ActionId, UiArena};
use winit::keyboard::NamedKey;

impl UiArena {
    /// Routes a click: focuses the auto field `action` belongs to and returns `true`,
    /// or blurs any focused auto field and returns `false` (the app handles it).
    pub fn auto_field_click(&mut self, action: Option<ActionId>) -> bool {
        self.auto_field_focus = action.and_then(auto_field_of);
        if let Some(key) = self.auto_field_focus {
            self.set_pointer_focus_action(Some(auto_field_action(key)));
            true
        } else {
            false
        }
    }

    /// Pointer press at char `index` of field `key`: focuses it and places the caret
    /// (`extend` = Shift-click). Double-click selects a word, triple-click all.
    pub fn auto_field_press(&mut self, key: u64, index: usize, extend: bool) {
        self.auto_field_focus = Some(key);
        self.set_pointer_focus_action(Some(auto_field_action(key)));
        let index = self
            .auto_fields
            .get(&key)
            .map_or(0, |f| index.min(f.buf.len()));
        let now = self.elapsed_secs;
        let prev = self.auto_field_last_press;
        let count = if prev.count > 0
            && prev.key == key
            && prev.index.abs_diff(index) <= 1
            && now - prev.at <= MULTI_CLICK_SECS
        {
            prev.count % 3 + 1
        } else {
            1
        };
        self.auto_field_last_press = LastPress {
            key,
            index,
            at: now,
            count,
        };
        let Some(field) = self.auto_fields.get_mut(&key) else {
            return;
        };
        field.last = EditKind::Other;
        field.goal_x = None;
        match count {
            2 if field.masked => field.buf.select_all(),
            2 => field.buf.select_word(index),
            3 => field.buf.select_all(),
            _ => field.buf.move_to(index, extend),
        }
    }

    /// Pointer drag to char `index` while pressed: extends the selection.
    pub fn auto_field_drag(&mut self, key: u64, index: usize) {
        if self.auto_field_last_press.count > 1 {
            return; // keep the word / all selection of a double / triple click
        }
        if let Some(field) = self.auto_fields.get_mut(&key) {
            field.buf.move_to(index, true);
        }
    }

    /// Up / Down by *visual* line (wrapped text included) using the laid-out caret
    /// `stops` of the focused field; `line` (Cmd) jumps to the start / end. `false`
    /// when no auto field is focused or `stops` does not match its text.
    pub fn auto_field_vertical(
        &mut self,
        stops: &[crate::text::CaretStop],
        down: bool,
        extend: bool,
        line: bool,
    ) -> bool {
        let Some(field) = self.focused_field_mut() else {
            return false;
        };
        let len = field.buf.text.chars().count();
        // Single-line fields leave Up / Down to the app (e.g. combobox options).
        if stops.len() != len + 1 || !field.accepts('\n') {
            return false;
        }
        field.last = EditKind::Other;
        if line {
            field.goal_x = None;
            field.buf.move_to(if down { len } else { 0 }, extend);
            return true;
        }
        let cur = stops[field.buf.caret.min(len)];
        let x = *field.goal_x.get_or_insert(cur.x);
        let half = cur.height * 0.5;
        // Nearest visual line above / below the caret's line.
        let target_top = stops
            .iter()
            .map(|s| s.top)
            .filter(|&t| {
                if down {
                    t > cur.top + half
                } else {
                    t < cur.top - half
                }
            })
            .reduce(|a, b| if down == (b < a) { b } else { a });
        let target = match target_top {
            None => {
                if down {
                    len
                } else {
                    0
                }
            }
            Some(top) => (0..=len)
                .filter(|&i| (stops[i].top - top).abs() < half)
                .min_by(|&a, &b| (stops[a].x - x).abs().total_cmp(&(stops[b].x - x).abs()))
                .unwrap_or(0),
        };
        field.buf.move_to(target, extend);
        true
    }

    /// Home / End on the caret's visual (wrapped) line, from shaped caret `stops`.
    pub fn auto_field_home_end(
        &mut self,
        stops: &[crate::text::CaretStop],
        end: bool,
        extend: bool,
    ) -> bool {
        let Some(field) = self.focused_field_mut() else {
            return false;
        };
        let len = field.buf.text.chars().count();
        if stops.len() != len + 1 {
            return false;
        }
        let cur = stops[field.buf.caret.min(len)];
        let on_line = (0..=len).filter(|&i| (stops[i].top - cur.top).abs() < cur.height * 0.5);
        let target = if end { on_line.max() } else { on_line.min() };
        field.last = EditKind::Other;
        field.goal_x = None;
        field.buf.move_to(target.unwrap_or(field.buf.caret), extend);
        true
    }

    /// Programmatically replaces auto field `key`'s buffer text (e.g. after clamping
    /// a committed numeric input) and clears its undo/redo stack.
    pub fn set_auto_field_text(&mut self, key: u64, text: &str) {
        if let Some(field) = self.auto_fields.get_mut(&key) {
            if field.buf.text != text {
                field.buf = EditBuffer::new(text);
                field.undo.clear();
                field.redo.clear();
            }
            if field.synced.is_some() {
                field.synced = Some(text.to_owned());
            }
        }
    }

    /// Returns `true` once if Enter submitted auto field `key` since the last check.
    pub fn take_auto_field_submitted(&mut self, key: u64) -> bool {
        self.auto_fields
            .get_mut(&key)
            .is_some_and(|f| std::mem::take(&mut f.submitted))
    }

    /// Whether auto field `key` currently holds keyboard focus.
    #[must_use]
    pub fn is_auto_field_focused(&self, key: u64) -> bool {
        self.auto_field_focus == Some(key)
    }

    pub(super) fn navigate(
        buf: &mut EditBuffer,
        key: NamedKey,
        shift: bool,
        word: bool,
        line: bool,
    ) -> bool {
        match key {
            NamedKey::ArrowLeft => buf.step(false, shift, word, line),
            NamedKey::ArrowRight => buf.step(true, shift, word, line),
            NamedKey::ArrowUp => buf.vertical(false, shift),
            NamedKey::ArrowDown => buf.vertical(true, shift),
            NamedKey::Home => buf.home_end(false, shift),
            NamedKey::End => buf.home_end(true, shift),
            _ => return false,
        }
        true
    }
}
