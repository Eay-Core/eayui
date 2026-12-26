//! Pointer and caret navigation for auto text fields: click / press / drag,
//! visual-line Up / Down and Home / End, and plain key navigation.

use super::{EditBuffer, EditKind, LastPress, MULTI_CLICK_SECS, auto_field_action, auto_field_of};
use crate::element::{ActionId, UiArena};
use winit::keyboard::NamedKey;

use super::{AUTO_FIELD_MASK, AutoField};

/// High bits that mark an [`ActionId`] as a clear-and-refocus button of a field (#216).
const CLEAR_TAG: ActionId = 0xA0F6 << 48;

/// Counts visible characters (Unicode extended grapheme clusters) in `s` (#216).
#[must_use]
pub fn grapheme_count(s: &str) -> usize {
    unicode_segmentation::UnicodeSegmentation::graphemes(s, true).count()
}

/// Normalises Windows (`\r\n`) and lone `\r` line endings to `\n` without allocating (#184).
pub(super) fn normalize_line_endings(s: &str) -> std::borrow::Cow<'_, str> {
    if !s.contains('\r') {
        std::borrow::Cow::Borrowed(s)
    } else {
        std::borrow::Cow::Owned(s.replace("\r\n", "\n").replace('\r', "\n"))
    }
}

impl UiArena {
    /// Gives auto field `key` (or a [`Self::text_field`] id) keyboard focus.
    ///
    /// The field may not exist yet: call this once when a dialog opens, from `EayApp::on_frame`
    /// or before `view` builds the field, and the field takes focus when it appears. If it does
    /// not appear in this frame or the next one, the request is dropped.
    pub fn focus_auto_field(&mut self, key: u64) {
        let key = key & !AUTO_FIELD_MASK;
        if self.auto_fields.contains_key(&key) && self.touched_this_frame(key) {
            self.set_field_focus(key);
        } else {
            self.auto_field_pending_focus = Some((key, false));
        }
    }

    /// Focuses field `key` if a [`Self::focus_auto_field`] call was waiting for it.
    pub(super) fn apply_pending_field_focus(&mut self, key: u64) {
        if self.auto_field_pending_focus.is_some_and(|(k, _)| k == key) {
            self.set_field_focus(key);
        }
    }

    /// Drops a focus request that the frame just finished did not use.
    pub(crate) fn age_pending_field_focus(&mut self) {
        self.auto_field_pending_focus = self
            .auto_field_pending_focus
            .filter(|&(_, waited)| !waited)
            .map(|(key, _)| (key, true));
    }

    fn set_field_focus(&mut self, key: u64) {
        self.auto_field_pending_focus = None;
        self.auto_field_focus = Some(key);
        self.keyboard_focus_action = Some(auto_field_action(key));
    }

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
        let now = self.now.as_secs_f32();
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

    /// Whether auto field `key` hides its text.
    #[cfg(target_os = "android")]
    pub(crate) fn auto_field_masked(&self, key: u64) -> bool {
        self.auto_fields.get(&key).is_some_and(|f| f.masked)
    }

    /// Selects chars `start..end` of auto field `key`, with the caret at `end`.
    #[cfg(any(target_os = "android", test))]
    pub(crate) fn auto_field_select(&mut self, key: u64, start: usize, end: usize) {
        if let Some(field) = self.auto_fields.get_mut(&key) {
            field.buf.anchor = start;
            field.buf.caret = end;
            field.buf.clamp();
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

    /// Sets a visible-character (grapheme cluster) length limit on auto field `key` (#216).
    ///
    /// Applies to typing, paste, and IME input, and truncates existing content on whole
    /// grapheme boundaries if it already exceeds `max`.
    pub fn set_auto_field_max_length(&mut self, key: u64, max: Option<usize>) {
        if let Some(field) = self.auto_fields.get_mut(&key) {
            field.max_graphemes = max;
            if let Some(limit) = max {
                let text = &field.buf.text;
                if grapheme_count(text) > limit {
                    let cut: usize =
                        unicode_segmentation::UnicodeSegmentation::graphemes(text.as_str(), true)
                            .take(limit)
                            .map(str::len)
                            .sum();
                    field.buf.text.truncate(cut);
                    field.buf.clamp();
                }
            }
        }
    }

    /// Trims `accepted` so replacing `start..end` (char indices) stays within `field.max_graphemes`.
    pub(super) fn clamp_insert_graphemes(
        field: &AutoField,
        accepted: &str,
        start: usize,
        end: usize,
    ) -> String {
        let Some(limit) = field.max_graphemes else {
            return accepted.to_string();
        };
        let (lo, hi) = if start <= end {
            (start, end)
        } else {
            (end, start)
        };
        let total = grapheme_count(&field.buf.text);
        let lo_b = field
            .buf
            .text
            .char_indices()
            .nth(lo)
            .map_or(field.buf.text.len(), |(b, _)| b);
        let hi_b = field
            .buf
            .text
            .char_indices()
            .nth(hi)
            .map_or(field.buf.text.len(), |(b, _)| b);
        let replaced = grapheme_count(&field.buf.text[lo_b..hi_b]);
        let budget = limit.saturating_sub(total.saturating_sub(replaced));
        unicode_segmentation::UnicodeSegmentation::graphemes(accepted, true)
            .take(budget)
            .collect()
    }

    /// Returns an [`ActionId`] that clears auto field `key` and returns focus to it (#216).
    #[must_use]
    pub const fn auto_field_clear_action(&self, key: u64) -> ActionId {
        CLEAR_TAG | (key & !AUTO_FIELD_MASK)
    }

    /// Applies an [`Self::auto_field_clear_action`], clearing the field and returning focus (#216).
    pub fn auto_field_clear_apply(&mut self, action: ActionId) -> bool {
        if action & AUTO_FIELD_MASK != CLEAR_TAG {
            return false;
        }
        let masked = action & !AUTO_FIELD_MASK;
        let Some(&key) = self
            .auto_fields
            .keys()
            .find(|&&k| (k & !AUTO_FIELD_MASK) == masked)
        else {
            return false;
        };
        if let Some(field) = self.auto_fields.get_mut(&key) {
            field.edit(EditKind::Other, |b| {
                b.select_all();
                b.insert("");
            });
        }
        self.auto_field_focus = Some(key);
        self.keyboard_focus_action = Some(auto_field_action(key));
        self.keyboard_focus_visible = true;
        true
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

    /// Binds a static text node as read-only selectable text (#255): supports pointer drag,
    /// double-click word selection, Shift+arrows, `Cmd/Ctrl+A`, and `Cmd/Ctrl+C` copy, while
    /// blocking edits, IME, and blinking caret frames.
    pub(crate) fn bind_selectable_text(
        &mut self,
        node: crate::element::NodeId,
        content: &str,
        selection_color: crate::theme::Rgba,
    ) {
        const SELECTABLE_SEED: u64 = 0x5345_4C45_4354_0001;
        let key = self.auto_field_key(SELECTABLE_SEED);
        self.touch_state(key);
        let field = self.auto_fields.entry(key).or_insert_with(|| {
            let mut f = AutoField::new(content, None);
            f.read_only = true;
            f
        });
        field.read_only = true;
        if field.buf.text != content {
            field.buf.text = normalize_line_endings(content).into_owned();
            field.buf.clamp();
        }
        let (caret, anchor) = (field.buf.caret, field.buf.anchor);
        self.auto_field_nodes.insert(key, node);
        let focused = self.auto_field_focus == Some(key);
        if let Some(n) = self.nodes.get_mut(node) {
            n.style.cursor = Some(crate::element::CursorStyle::Text);
            if n.on_click.is_none() {
                n.on_click = Some(auto_field_action(key));
            }
            if focused && caret != anchor {
                let clear = selection_color.with_alpha(0.0);
                n.style.text_edit = Some(Box::new(crate::element::TextEdit {
                    caret,
                    anchor,
                    caret_color: clear,
                    selection_color,
                    compose: None,
                    compose_color: clear,
                }));
            }
        }
    }
}
