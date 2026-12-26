//! Uncontrolled ("auto") text fields: when a text component is built without an
//! app-owned click action, the arena keeps its text, caret, selection and focus so
//! it works like a normal input out of the box (click/drag to select, Shift+arrows,
//! word/line jumps, double-click word, select all, copy/cut/paste). The runner
//! routes pointer, typing, paste and edit keys here before the app sees them.

use super::edit_buffer::EditBuffer;
use super::{ActionId, NodeId, NodeKind, TextEdit, UiArena};
use crate::theme::Rgba;
use nav::normalize_line_endings;
use std::time::Duration;
use winit::keyboard::NamedKey;

/// High bits that mark an [`ActionId`] as an auto-field focus action.
const AUTO_FIELD_TAG: ActionId = 0xA0F0 << 48;
const AUTO_FIELD_MASK: ActionId = 0xFFFF << 48;
/// High bits that mark an [`ActionId`] as a formatting (wrap) button of a field.
const WRAP_TAG: ActionId = 0xA0F5 << 48;
/// Max seconds between presses that still count as a double / triple click.
const MULTI_CLICK_SECS: f32 = 0.4;
/// Undo steps kept per field.
const UNDO_LIMIT: usize = 100;
/// Total text bytes kept across a field's undo steps (at least one step is kept).
const UNDO_BYTE_CAP: usize = 4 * 1024 * 1024;

/// Kind of the last edit, so runs of typing / deleting undo as one step.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum EditKind {
    #[default]
    Other,
    Typing,
    Deleting,
}

/// Text state kept by the arena for one uncontrolled field.
#[derive(Debug, Clone, Default)]
pub(crate) struct AutoField {
    pub(super) buf: EditBuffer,
    accept: Option<fn(char) -> bool>,
    undo: Vec<EditBuffer>,
    redo: Vec<EditBuffer>,
    last: EditKind,
    /// Sticky x for repeated Up / Down, so the caret keeps its column across short lines.
    goal_x: Option<f32>,
    /// Controlled fields ([`UiArena::text_field`]): the value the app last saw.
    pub(super) synced: Option<String>,
    /// Text changed since the last [`UiArena::take_auto_field_changes`].
    pub(super) changed: bool,
    /// Enter submits (Shift+Enter inserts a newline in multi-line fields).
    enter_submits: bool,
    /// Enter was pressed to submit since the last [`UiArena::take_auto_field_submit`].
    submitted: bool,
    /// Action dispatched when Enter submits (e.g. a chat composer's send).
    submit_action: Option<ActionId>,
    /// App action dispatched when the field gains focus (its original `on_click`).
    focus_action: Option<ActionId>,
    /// Code editing: Tab / Shift+Tab indent, Enter keeps the line's indent.
    code: bool,
    /// Masked password field: blocks copy/cut and treats the value as one word (#179).
    pub(crate) masked: bool,
    /// Was masked at some time, so it holds a password also while the user looks at it.
    pub(super) secret: bool,
    /// Read-only selectable static text: allows selection and copy, blocks edits and IME (#255).
    pub(crate) read_only: bool,
    /// Optional visible-character (grapheme cluster) limit (#216).
    pub(crate) max_graphemes: Option<usize>,
}

impl AutoField {
    pub(super) fn new(initial: &str, accept: Option<fn(char) -> bool>) -> Self {
        let initial = normalize_line_endings(initial);
        Self {
            buf: EditBuffer::new(&initial),
            accept,
            ..Self::default()
        }
    }

    /// Applies a text edit, recording an undo step unless it continues a run of `kind`.
    fn edit(&mut self, kind: EditKind, f: impl FnOnce(&mut EditBuffer)) {
        if self.read_only {
            return;
        }
        self.goal_x = None;
        let before = self.buf.clone();
        f(&mut self.buf);
        if self.buf.text == before.text {
            return;
        }
        if kind == EditKind::Other || kind != self.last {
            if self.undo.len() == UNDO_LIMIT {
                self.undo.remove(0);
            }
            self.undo.push(before);
            // Memory cap: each step copies the whole text, so long fields keep fewer steps.
            while self.undo.len() > 1
                && self.undo.iter().map(|b| b.text.len()).sum::<usize>() > UNDO_BYTE_CAP
            {
                self.undo.remove(0);
            }
        }
        self.redo.clear();
        self.last = kind;
        self.changed = true;
    }

    fn undo(&mut self, redo: bool) {
        let (from, to) = if redo {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        if let Some(prev) = from.pop() {
            to.push(std::mem::replace(&mut self.buf, prev));
            self.changed = true;
        }
        self.last = EditKind::Other;
    }

    fn accepts(&self, c: char) -> bool {
        self.accept.map_or(c != '\n' && c != '\r', |f| f(c))
    }
}

/// Last pointer press on an auto field, for double / triple click detection.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct LastPress {
    key: u64,
    index: usize,
    at: f32,
    count: u8,
}

/// Click action that focuses auto field `key`.
#[must_use]
pub const fn auto_field_action(key: u64) -> ActionId {
    AUTO_FIELD_TAG | (key & !AUTO_FIELD_MASK)
}

/// Auto field key behind `action`, if it is an auto-field action.
#[must_use]
pub const fn auto_field_of(action: ActionId) -> Option<u64> {
    if action & AUTO_FIELD_MASK == AUTO_FIELD_TAG {
        Some(action & !AUTO_FIELD_MASK)
    } else {
        None
    }
}

impl UiArena {
    /// Stable key for the next uncontrolled field built from `seed` this frame
    /// (e.g. a hash of its label, placeholder and initial value). Repeated seeds
    /// get distinct keys by occurrence order.
    pub fn auto_field_key(&mut self, seed: u64) -> u64 {
        let seed = self.scoped_seed(seed);
        let n = self.auto_field_seen.entry(seed).or_insert(0);
        *n += 1;
        (seed ^ u64::from(*n).wrapping_mul(0x9E37_79B9_7F4A_7C15)) & !AUTO_FIELD_MASK
    }

    /// Current text of auto field `key` (seeded with `initial` on first sight) and
    /// whether it holds keyboard focus. Claims text capture while focused.
    /// `accept` filters typed characters (`None` = any single-line text); a filter
    /// that accepts `'\n'` makes Enter insert a newline instead of blurring.
    pub fn auto_field(
        &mut self,
        key: u64,
        initial: &str,
        accept: Option<fn(char) -> bool>,
    ) -> (String, bool) {
        self.touch_state(key);
        let field = self
            .auto_fields
            .entry(key)
            .or_insert_with(|| AutoField::new(initial, accept));
        field.accept = accept;
        let text = field.buf.text.clone();
        self.apply_pending_field_focus(key);
        let focused = self.auto_field_focus == Some(key);
        if focused {
            self.text_capture = true;
        }
        (text, focused)
    }

    /// Controlled text field `id` (app-chosen, low 48 bits): the arena edits it like
    /// any uncontrolled field (caret, selection, undo, clipboard, scrolling) while the
    /// app owns `value`. Edits reach the app via `EayApp::on_field_change(id, text)`;
    /// when the app passes a different `value` (e.g. clears it after sending), the
    /// field resets to it. Returns the text to show and whether it is focused.
    pub fn text_field(
        &mut self,
        id: u64,
        value: &str,
        accept: Option<fn(char) -> bool>,
    ) -> (String, bool) {
        let key = id & !AUTO_FIELD_MASK;
        let norm = normalize_line_endings(value);
        let field = self
            .auto_fields
            .entry(key)
            .or_insert_with(|| AutoField::new(&norm, accept));
        if field.synced.as_deref() != Some(norm.as_ref()) {
            if field.buf.text != norm.as_ref() {
                field.buf = EditBuffer::new(&norm);
                field.undo.clear();
                field.redo.clear();
            }
            field.synced = Some(norm.into_owned());
        }
        self.auto_field(key, value, accept)
    }

    /// Marks auto field `key` as masked (password). Masked fields ignore copy and cut
    /// and treat the whole value as a single word for jumps and double-click (#179).
    pub fn set_auto_field_masked(&mut self, key: u64, masked: bool) {
        if let Some(f) = self.auto_fields.get_mut(&key) {
            f.masked = masked;
            f.secret |= masked;
        }
    }

    /// Makes Enter submit auto field `key` (`EayApp::on_field_submit`, plus
    /// `action` when given) instead of inserting a newline; Shift+Enter still
    /// inserts one in multi-line fields.
    pub fn set_auto_field_submit(
        &mut self,
        key: u64,
        enter_submits: bool,
        action: Option<ActionId>,
    ) {
        if let Some(f) = self.auto_fields.get_mut(&key) {
            f.enter_submits = enter_submits;
            f.submit_action = action;
        }
    }

    /// Click action for a formatting button of auto field `key` (valid this frame):
    /// focuses the field and wraps its selection in `before` / `after`, or inserts
    /// both around the caret (e.g. `("**", "**")`, `("\n- ", "")`). Undoable.
    pub fn auto_field_wrap_action(
        &mut self,
        key: u64,
        before: &'static str,
        after: &'static str,
    ) -> ActionId {
        self.auto_field_wraps.push((key, before, after));
        WRAP_TAG | (self.auto_field_wraps.len() - 1) as ActionId
    }

    /// Applies a [`Self::auto_field_wrap_action`] click; `false` for other actions.
    pub fn auto_field_wrap_apply(&mut self, action: ActionId) -> bool {
        if action & AUTO_FIELD_MASK != WRAP_TAG {
            return false;
        }
        let idx = (action & !AUTO_FIELD_MASK) as usize;
        let Some(&(key, before, after)) = self.auto_field_wraps.get(idx) else {
            return false;
        };
        let Some(field) = self.auto_fields.get_mut(&key) else {
            return false;
        };
        field.edit(EditKind::Other, |b| b.wrap(before, after));
        self.auto_field_focus = Some(key);
        true
    }

    /// Dispatches the app's `action` whenever auto field `key` gains focus, so app
    /// focus state (e.g. opening a combobox popup) follows the built-in field.
    pub fn set_auto_field_focus_action(&mut self, key: u64, action: Option<ActionId>) {
        if let Some(f) = self.auto_fields.get_mut(&key) {
            f.focus_action = action;
        }
    }

    /// Code editing for auto field `key`: Tab inserts 4 spaces and Shift+Tab
    /// outdents (instead of moving focus), and Enter keeps the current indent.
    pub fn set_auto_field_code(&mut self, key: u64, code: bool) {
        if let Some(f) = self.auto_fields.get_mut(&key) {
            f.code = code;
        }
    }

    /// Drops focus from auto field `key` (no-op when another field is focused),
    /// e.g. when the app moved its own focus elsewhere.
    pub fn blur_auto_field(&mut self, key: u64) {
        if self.auto_field_focus == Some(key) {
            self.auto_field_focus = None;
        }
    }

    /// Focus change since the last call: `(blurred, focused, focus action)`.
    pub fn take_auto_field_focus_change(
        &mut self,
    ) -> Option<(Option<u64>, Option<u64>, Option<ActionId>)> {
        let now = self.auto_field_focus;
        let before = std::mem::replace(&mut self.auto_field_reported_focus, now);
        (before != now).then(|| {
            let action = now.and_then(|k| self.auto_fields.get(&k)?.focus_action);
            (before, now, action)
        })
    }

    /// Fields whose text changed since the last call, as `(key, text)`.
    pub fn take_auto_field_changes(&mut self) -> Vec<(u64, String)> {
        let mut out = Vec::new();
        for (&key, f) in &mut self.auto_fields {
            if std::mem::take(&mut f.changed) {
                if f.synced.is_some() {
                    f.synced = Some(f.buf.text.clone());
                }
                out.push((key, f.buf.text.clone()));
            }
        }
        out
    }

    /// Field submitted with Enter since the last call, with its submit action.
    pub fn take_auto_field_submit(&mut self) -> Option<(u64, Option<ActionId>)> {
        self.auto_fields
            .iter_mut()
            .find_map(|(&k, f)| std::mem::take(&mut f.submitted).then_some((k, f.submit_action)))
    }

    /// Registers `node` as the text node showing auto field `key` this frame, so
    /// pointer presses map to caret positions; while focused it also paints the
    /// caret and selection on it. An active IME composition is spliced into the node.
    pub fn bind_auto_field_text(&mut self, key: u64, node: NodeId, caret: Rgba, selection: Rgba) {
        self.auto_field_nodes.insert(key, node);
        let view = self.auto_field_preedit_view(key);
        if self.auto_field_focus == Some(key)
            && let Some(field) = self.auto_fields.get(&key)
            && let Some(n) = self.nodes.get_mut(node)
        {
            let (mut c, mut a) = (field.buf.caret, field.buf.anchor);
            let mut compose = None;
            if let Some(v) = view {
                if let NodeKind::Text { content, .. } = &mut n.kind {
                    *content = v.text;
                }
                (c, a) = (v.caret, v.caret);
                compose = Some(v.underline);
            }
            // Blink (~1 s period), solid again right after every caret move.
            let (now, mark) = (self.now.as_secs_f32(), (key, c, a));
            if (
                self.auto_field_blink.0,
                self.auto_field_blink.1,
                self.auto_field_blink.2,
            ) != mark
            {
                self.auto_field_blink = (mark.0, mark.1, mark.2, now);
            }
            let half = 0.53;
            let since = now - self.auto_field_blink.3;
            let on = ((since / half) as u32).is_multiple_of(2);
            n.style.text_edit = Some(Box::new(TextEdit {
                caret: c,
                anchor: a,
                caret_color: if on { caret } else { caret.with_alpha(0.0) },
                selection_color: selection,
                compose,
                compose_color: caret,
            }));
            self.redraw_after(Duration::from_secs_f32(half - since % half));
        }
    }

    /// Registers `container` (a [`crate::element::BoxStyle::scroll_id`] box) as the
    /// scroll viewport of auto field `key`, so editing keeps its caret in view.
    pub fn bind_auto_field_scroll(&mut self, key: u64, container: NodeId) {
        self.auto_field_scrolls.insert(key, container);
    }

    /// Scroll viewport bound to auto field `key` this frame.
    #[must_use]
    pub fn auto_field_scroll(&self, key: u64) -> Option<NodeId> {
        self.auto_field_scrolls.get(&key).copied()
    }

    /// Caret char index of auto field `key`.
    #[must_use]
    pub fn auto_field_caret(&self, key: u64) -> Option<usize> {
        self.auto_fields.get(&key).map(|f| f.buf.caret)
    }

    /// Text node bound to auto field `key` this frame (see [`Self::bind_auto_field_text`]).
    #[must_use]
    pub fn auto_field_text_node(&self, key: u64) -> Option<NodeId> {
        self.auto_field_nodes.get(&key).copied()
    }

    /// Key of the focused auto field, if any.
    #[must_use]
    pub const fn focused_auto_field(&self) -> Option<u64> {
        self.auto_field_focus
    }

    /// Caps auto field `key` at `max` characters (e.g. OTP slots). The cut never
    /// splits a grapheme cluster: a cluster crossing the limit is dropped whole (#178).
    pub fn truncate_auto_field(&mut self, key: u64, max: usize) {
        if let Some(field) = self.auto_fields.get_mut(&key)
            && field.buf.len() > max
        {
            let keep = field.buf.snap_floor(max);
            let cut = field
                .buf
                .text
                .char_indices()
                .nth(keep)
                .map_or(field.buf.text.len(), |(b, _)| b);
            field.buf.text.truncate(cut);
            field.buf.clamp();
        }
    }

    /// Text, caret and anchor (char indices) of auto field `key`.
    pub(crate) fn auto_field_state(&self, key: u64) -> Option<(&str, usize, usize)> {
        self.auto_fields
            .get(&key)
            .map(|f| (f.buf.text.as_str(), f.buf.caret, f.buf.anchor))
    }

    /// Replaces chars `start..end` of auto field `key` with `text` as one edit (used to
    /// commit an IME composition over its range). `false` when `key` is unknown.
    pub(crate) fn auto_field_replace(
        &mut self,
        key: u64,
        start: usize,
        end: usize,
        text: &str,
    ) -> bool {
        let Some(field) = self.auto_fields.get_mut(&key) else {
            return false;
        };
        let norm = normalize_line_endings(text);
        let accepted: String = norm.chars().filter(|&c| field.accepts(c)).collect();
        let accepted = Self::clamp_insert_graphemes(field, &accepted, start, end);
        field.edit(EditKind::Other, |b| {
            b.caret = start;
            b.anchor = end;
            b.insert(&accepted);
        });
        true
    }

    fn focused_field_mut(&mut self) -> Option<&mut AutoField> {
        let key = self.auto_field_focus?;
        self.auto_fields.get_mut(&key)
    }

    /// Inserts typed or pasted text into the focused auto field (replacing the
    /// selection); `false` when no auto field is focused.
    pub fn auto_field_insert(&mut self, text: &str) -> bool {
        let Some(field) = self.focused_field_mut() else {
            return false;
        };
        let norm = normalize_line_endings(text);
        let accepted: String = norm.chars().filter(|&c| field.accepts(c)).collect();
        let (sel_start, sel_end) = field
            .buf
            .selection()
            .unwrap_or((field.buf.caret, field.buf.caret));
        let accepted = Self::clamp_insert_graphemes(field, &accepted, sel_start, sel_end);
        let mut chars = accepted.chars();
        let kind = match (chars.next(), chars.next()) {
            (Some(c), None) if !c.is_whitespace() => EditKind::Typing,
            _ => EditKind::Other,
        };
        field.edit(kind, |b| b.insert(&accepted));
        true
    }

    /// Selects all text of the focused auto field; `false` when none is focused.
    pub fn auto_field_select_all(&mut self) -> bool {
        self.focused_field_mut()
            .map(|f| f.buf.select_all())
            .is_some()
    }

    /// Copies (or cuts) the focused auto field's selection. `None` when no auto field
    /// is focused; `Some("")` when focused with nothing selected or when masked (#179).
    pub fn auto_field_copy(&mut self, cut: bool) -> Option<String> {
        let field = self.focused_field_mut()?;
        if field.masked {
            return Some(String::new());
        }
        let text = field.buf.selected_text();
        if cut {
            field.edit(EditKind::Other, |b| {
                b.cut();
            });
        }
        Some(text)
    }

    /// Handles an edit / navigation key for the focused auto field. `shift` extends
    /// the selection, `word` jumps by word (Alt / Ctrl), `line` to the line edge
    /// (Cmd). Returns `false` when the key is not consumed.
    pub fn auto_field_key_named(
        &mut self,
        key: NamedKey,
        shift: bool,
        word: bool,
        line: bool,
    ) -> bool {
        if self.auto_field_focus.is_none() {
            return false;
        }
        if key == NamedKey::Tab
            && let Some(f) = self.focused_field_mut()
            && f.code
        {
            f.edit(EditKind::Other, |b| {
                if !b.indent_lines(shift) {
                    if shift { b.outdent() } else { b.insert("    ") }
                }
            });
            return true;
        }
        if matches!(key, NamedKey::Escape | NamedKey::Tab) {
            // Controlled fields let the app see Escape too (close its popup / modal);
            // Tab preserves the current focus anchor so `focus_next` / `focus_prev`
            // advances from this field instead of restarting at the top of the page.
            let controlled = self.focused_field_mut().is_some_and(|f| f.synced.is_some());
            if key == NamedKey::Tab
                && let Some(field_key) = self.auto_field_focus
            {
                self.keyboard_focus_action = Some(auto_field_action(field_key));
            }
            self.auto_field_focus = None;
            return key == NamedKey::Escape && !controlled;
        }
        if key == NamedKey::Space {
            return self.auto_field_insert(" ");
        }
        if key == NamedKey::Enter {
            let Some(f) = self.focused_field_mut() else {
                return false;
            };
            // Multi-line: newline, unless Enter submits (then Shift+Enter is the newline).
            if f.accepts('\n') && (shift || !f.enter_submits) {
                let indent = if f.code {
                    f.buf.indent_prefix()
                } else {
                    String::new()
                };
                return self.auto_field_insert(&format!("\n{indent}"));
            }
            f.submitted = true;
            return true;
        }
        let Some(field) = self.focused_field_mut() else {
            return false;
        };
        // Masked password fields treat the entire value as one word (#179).
        let (eff_word, eff_line) = if field.masked && word {
            (false, true)
        } else {
            (word, line)
        };
        match key {
            // Empty field: let the app handle it (e.g. Backspace removes the last tag).
            NamedKey::Backspace | NamedKey::Delete if field.buf.text.is_empty() => return false,
            NamedKey::Backspace if field.masked && word => field.edit(EditKind::Deleting, |b| {
                b.move_to(0, true);
                b.backspace(false);
            }),
            NamedKey::Delete if field.masked && word => field.edit(EditKind::Deleting, |b| {
                let end = b.len();
                b.move_to(end, true);
                b.delete(false);
            }),
            NamedKey::Backspace => field.edit(EditKind::Deleting, |b| b.backspace(eff_word)),
            NamedKey::Delete => field.edit(EditKind::Deleting, |b| b.delete(eff_word)),
            NamedKey::ArrowUp | NamedKey::ArrowDown if !field.accepts('\n') => return false,
            _ => {
                field.last = EditKind::Other;
                field.goal_x = None;
                return Self::navigate(&mut field.buf, key, shift, eff_word, eff_line);
            }
        }
        true
    }

    /// Undoes (or redoes) the focused auto field's last edit; `false` when no auto
    /// field is focused (the app handles the shortcut).
    pub fn auto_field_undo(&mut self, redo: bool) -> bool {
        self.focused_field_mut().map(|f| f.undo(redo)).is_some()
    }
}

#[path = "auto_field_nav.rs"]
mod nav;
pub use nav::grapheme_count;

#[cfg(test)]
#[path = "auto_field_tests.rs"]
mod tests;
