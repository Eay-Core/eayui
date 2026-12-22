//! Pure UTF-8 text buffer and cursor editing model for [`super::CodeEditor`].

const MAX_UNDO_HISTORY: usize = 128;

#[derive(Debug, Clone, PartialEq, Eq)]
struct BufferSnapshot {
    source: String,
    cursor_line: usize,
    cursor_col: usize,
    selection_anchor: Option<(usize, usize)>,
}

/// Pure line/column source buffer supporting live keyboard editing, selection,
/// copy/cut/paste, multi-level undo/redo, auto-indent, Tab/Shift+Tab indentation,
/// Backspace/Delete, and Arrow/Word/Home/End navigation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeEditorBuffer {
    /// Full UTF-8 source text separated by `'\n'`.
    pub source: String,
    /// Zero-based active cursor line index.
    pub cursor_line: usize,
    /// Zero-based active cursor character column within `cursor_line`.
    pub cursor_col: usize,
    /// Optional zero-based `(line, col)` selection anchor (opposite end of cursor).
    pub selection_anchor: Option<(usize, usize)>,
    /// Whether the buffer has been edited since creation or last reset.
    pub dirty: bool,
    /// Number of spaces inserted by Tab (default `4`).
    pub tab_size: usize,
    undo_stack: Vec<BufferSnapshot>,
    redo_stack: Vec<BufferSnapshot>,
}

impl CodeEditorBuffer {
    /// Creates a new buffer initialized with `source`, placing the cursor at line 0, col 0.
    #[must_use]
    pub fn new(source: impl Into<String>) -> Self {
        Self {
            source: source.into(),
            cursor_line: 0,
            cursor_col: 0,
            selection_anchor: None,
            dirty: false,
            tab_size: 4,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    /// Creates a buffer with an explicit initial `(line, col)` cursor position.
    #[must_use]
    pub fn with_cursor(mut self, line: usize, col: usize) -> Self {
        self.cursor_line = line;
        self.cursor_col = col;
        self.clamp_cursor();
        self
    }

    /// Total number of lines in the buffer (at least 1).
    #[must_use]
    pub fn line_count(&self) -> usize {
        self.source.split('\n').count().max(1)
    }

    /// Character length of `line_idx`, or `0` if out of bounds.
    #[must_use]
    pub fn line_char_len(&self, line_idx: usize) -> usize {
        self.source
            .split('\n')
            .nth(line_idx)
            .map_or(0, |l| l.chars().count())
    }

    /// Ensures `(cursor_line, cursor_col)` and any selection anchor point to valid
    /// coordinates on grapheme cluster boundaries (#178).
    pub fn clamp_cursor(&mut self) {
        let count = self.line_count();
        self.cursor_line = self.cursor_line.min(count.saturating_sub(1));
        self.cursor_col = self.snap_col(self.cursor_line, self.cursor_col);
        if let Some((al, ac)) = self.selection_anchor {
            let l = al.min(count.saturating_sub(1));
            self.selection_anchor = Some((l, self.snap_col(l, ac)));
        }
    }

    /// Column of the grapheme boundary at or before `col` on `line` (clamped to the line).
    pub(crate) fn snap_col(&self, line: usize, col: usize) -> usize {
        use unicode_segmentation::UnicodeSegmentation;
        let text = self.source.split('\n').nth(line).unwrap_or("");
        let col = col.min(text.chars().count());
        let mut chars = 0usize;
        for g in text.graphemes(true) {
            let next = chars + g.chars().count();
            if col < next {
                return chars;
            }
            chars = next;
        }
        chars
    }

    /// Column of the first grapheme boundary after `col` on `line`.
    pub(crate) fn next_col(&self, line: usize, col: usize) -> usize {
        let start = self.snap_col(line, col);
        let len = self.line_char_len(line);
        let mut c = start + 1;
        while c < len && self.snap_col(line, c) == start {
            c += 1;
        }
        c.min(len)
    }

    /// Column of the last grapheme boundary before `col` on `line`.
    pub(crate) fn prev_col(&self, line: usize, col: usize) -> usize {
        let col = col.min(self.line_char_len(line));
        if col == 0 {
            0
        } else {
            self.snap_col(line, col - 1)
        }
    }

    /// Computes the exact UTF-8 byte offset in `self.source` for `(line, col)`.
    #[must_use]
    pub fn byte_offset_at(&self, target_line: usize, target_col: usize) -> usize {
        let mut offset = 0usize;
        for (idx, line) in self.source.split('\n').enumerate() {
            if idx == target_line {
                let col_bytes = line
                    .char_indices()
                    .nth(target_col)
                    .map_or(line.len(), |(b, _)| b);
                return offset + col_bytes;
            }
            offset += line.len() + 1;
        }
        self.source.len()
    }

    /// Computes the exact UTF-8 byte offset in `self.source` for the current cursor.
    #[must_use]
    pub fn byte_offset(&self) -> usize {
        self.byte_offset_at(self.cursor_line, self.cursor_col)
    }

    /// Returns the ordered `((start_line, start_col), (end_line, end_col))` selection range,
    /// or `None` if no non-empty selection is active.
    #[must_use]
    pub fn selection_range(&self) -> Option<((usize, usize), (usize, usize))> {
        let anchor = self.selection_anchor?;
        let cursor = (self.cursor_line, self.cursor_col);
        if anchor == cursor {
            None
        } else if anchor < cursor {
            Some((anchor, cursor))
        } else {
            Some((cursor, anchor))
        }
    }

    /// Returns `true` when a non-empty text selection is active.
    #[must_use]
    pub fn has_selection(&self) -> bool {
        self.selection_range().is_some()
    }

    /// Clears any active selection without moving the cursor.
    pub fn clear_selection(&mut self) {
        self.selection_anchor = None;
    }

    /// Selects the entire buffer (`Cmd/Ctrl + A`).
    pub fn select_all(&mut self) {
        self.selection_anchor = Some((0, 0));
        let last_line = self.line_count().saturating_sub(1);
        self.cursor_line = last_line;
        self.cursor_col = self.line_char_len(last_line);
    }

    /// Returns the currently selected text, or `None` when nothing is selected.
    #[must_use]
    pub fn selected_text(&self) -> Option<String> {
        let ((sl, sc), (el, ec)) = self.selection_range()?;
        let start = self.byte_offset_at(sl, sc);
        let end = self.byte_offset_at(el, ec);
        (start < end).then(|| self.source[start..end].to_string())
    }

    /// Returns selected text for `Cmd/Ctrl + C`, falling back to the full current line.
    #[must_use]
    pub fn copy_text(&self) -> String {
        if let Some(sel) = self.selected_text() {
            return sel;
        }
        self.source
            .split('\n')
            .nth(self.cursor_line)
            .unwrap_or("")
            .to_string()
    }

    /// Cuts the active selection (or current line if nothing is selected) for `Cmd/Ctrl + X`.
    pub fn cut_text(&mut self) -> Option<String> {
        self.clamp_cursor();
        if let Some(sel) = self.selected_text() {
            self.push_undo();
            self.delete_selection_raw();
            self.dirty = true;
            return Some(sel);
        }
        if self.source.is_empty() {
            return None;
        }
        self.push_undo();
        let line_text = self
            .source
            .split('\n')
            .nth(self.cursor_line)
            .unwrap_or("")
            .to_string();
        let start = self.line_start_byte(self.cursor_line);
        let mut end = start + line_text.len();
        if end < self.source.len() && self.source.as_bytes()[end] == b'\n' {
            end += 1;
        } else if start > 0 && self.source.as_bytes()[start - 1] == b'\n' {
            // Last line: also remove preceding newline.
            self.source.drain(start - 1..end);
            self.cursor_line = self.cursor_line.saturating_sub(1);
            self.cursor_col = 0;
            self.clamp_cursor();
            self.dirty = true;
            return Some(format!("{line_text}\n"));
        }
        self.source.drain(start..end);
        self.cursor_col = 0;
        self.clamp_cursor();
        self.dirty = true;
        Some(format!("{line_text}\n"))
    }

    /// Pastes arbitrary text (normalizing CRLF), replacing any active selection in one undo step.
    pub fn paste(&mut self, raw: &str) {
        if raw.is_empty() {
            return;
        }
        let clean = raw.replace("\r\n", "\n").replace('\r', "\n");
        self.insert_str(&clean);
    }

    /// Deletes the active selection if present, returning `true` when something was removed.
    pub fn delete_selection(&mut self) -> bool {
        if !self.has_selection() {
            return false;
        }
        self.push_undo();
        self.delete_selection_raw();
        self.dirty = true;
        true
    }

    /// Returns `true` if at least one undo snapshot is available.
    #[must_use]
    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    /// Returns `true` if at least one redo snapshot is available.
    #[must_use]
    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    /// Reverts the last edit (`Cmd/Ctrl + Z`), returning `true` if state changed.
    pub fn undo(&mut self) -> bool {
        let Some(prev) = self.undo_stack.pop() else {
            return false;
        };
        self.redo_stack.push(self.snapshot());
        self.restore(prev);
        self.dirty = !self.undo_stack.is_empty();
        true
    }

    /// Re-applies the last undone edit (`Cmd/Ctrl + Shift + Z` / `Ctrl + Y`).
    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo_stack.pop() else {
            return false;
        };
        self.undo_stack.push(self.snapshot());
        self.restore(next);
        self.dirty = true;
        true
    }

    /// Moves the cursor to the end of `line` (0-based, clamped to valid range).
    pub fn select_line(&mut self, line: usize) {
        let count = self.line_count();
        self.selection_anchor = None;
        self.cursor_line = line.min(count.saturating_sub(1));
        self.cursor_col = self.line_char_len(self.cursor_line);
    }

    /// Inserts arbitrary UTF-8 text at the cursor (replacing any active selection).
    pub fn insert_str(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        self.clamp_cursor();
        self.push_undo();
        self.delete_selection_raw();
        self.insert_str_raw(text);
        self.dirty = true;
    }

    /// Inserts a newline at the cursor with smart auto-indentation matching the current line
    /// (plus an extra indent level when the text before the cursor ends with `{`, `[`, or `(`).
    pub fn insert_newline(&mut self) {
        self.clamp_cursor();
        self.push_undo();
        self.delete_selection_raw();
        let current_line = self.source.split('\n').nth(self.cursor_line).unwrap_or("");
        let leading_spaces = current_line
            .chars()
            .take_while(|c| *c == ' ')
            .count()
            .min(self.cursor_col);
        let before_byte = current_line
            .char_indices()
            .nth(self.cursor_col)
            .map_or(current_line.len(), |(b, _)| b);
        let trimmed_before = current_line[..before_byte].trim_end();
        let extra = if matches!(trimmed_before.chars().last(), Some('{' | '[' | '(')) {
            self.tab_size
        } else {
            0
        };
        let indent = " ".repeat(leading_spaces + extra);
        let inserted = format!("\n{indent}");
        self.insert_str_raw(&inserted);
        self.dirty = true;
    }

    /// Indents by `tab_size` spaces, or outdents the current line when `shift` is `true`.
    pub fn insert_tab(&mut self, shift: bool) {
        self.clamp_cursor();
        if !shift {
            let spaces = " ".repeat(self.tab_size.max(1));
            self.insert_str(&spaces);
            return;
        }
        let line_start = self.line_start_byte(self.cursor_line);
        let line = self.source.split('\n').nth(self.cursor_line).unwrap_or("");
        let removable = line
            .chars()
            .take(self.tab_size.max(1))
            .take_while(|c| *c == ' ')
            .count();
        if removable > 0 {
            self.push_undo();
            self.source.drain(line_start..line_start + removable);
            self.cursor_col = self.cursor_col.saturating_sub(removable);
            self.selection_anchor = None;
            self.dirty = true;
        }
    }

    /// Deletes the active selection, or the grapheme cluster before the cursor (#178).
    pub fn backspace(&mut self) {
        self.clamp_cursor();
        if self.delete_selection() {
            return;
        }
        let pos = self.byte_offset();
        if pos == 0 {
            return;
        }
        let at_line_start = self.cursor_col == 0;
        let prev_col = if at_line_start {
            None
        } else {
            Some(self.prev_col(self.cursor_line, self.cursor_col))
        };
        let start = match prev_col {
            Some(col) => self.byte_offset_at(self.cursor_line, col),
            None => pos - '\n'.len_utf8(),
        };
        self.push_undo();
        let prev_len = if at_line_start && self.cursor_line > 0 {
            Some(self.line_char_len(self.cursor_line - 1))
        } else {
            None
        };
        self.source.drain(start..pos);
        if let Some(prev_col) = prev_len {
            self.cursor_line -= 1;
            self.cursor_col = prev_col;
        } else if let Some(col) = prev_col {
            self.cursor_col = col;
        }
        self.dirty = true;
    }

    /// Deletes the active selection, or the grapheme cluster at the cursor (#178).
    pub fn delete_forward(&mut self) {
        self.clamp_cursor();
        if self.delete_selection() {
            return;
        }
        let pos = self.byte_offset();
        if pos >= self.source.len() {
            return;
        }
        let end = if self.cursor_col >= self.line_char_len(self.cursor_line) {
            pos + '\n'.len_utf8()
        } else {
            self.byte_offset_at(
                self.cursor_line,
                self.next_col(self.cursor_line, self.cursor_col),
            )
        };
        self.push_undo();
        self.source.drain(pos..end.min(self.source.len()));
        self.dirty = true;
    }

    fn snapshot(&self) -> BufferSnapshot {
        BufferSnapshot {
            source: self.source.clone(),
            cursor_line: self.cursor_line,
            cursor_col: self.cursor_col,
            selection_anchor: self.selection_anchor,
        }
    }

    fn restore(&mut self, snap: BufferSnapshot) {
        self.source = snap.source;
        self.cursor_line = snap.cursor_line;
        self.cursor_col = snap.cursor_col;
        self.selection_anchor = snap.selection_anchor;
        self.clamp_cursor();
    }

    fn push_undo(&mut self) {
        if self.undo_stack.len() >= MAX_UNDO_HISTORY {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(self.snapshot());
        self.redo_stack.clear();
    }

    fn delete_selection_raw(&mut self) {
        let Some(((sl, sc), (el, ec))) = self.selection_range() else {
            self.selection_anchor = None;
            return;
        };
        let start = self.byte_offset_at(sl, sc);
        let end = self.byte_offset_at(el, ec);
        if start < end {
            self.source.drain(start..end);
        }
        self.cursor_line = sl;
        self.cursor_col = sc;
        self.selection_anchor = None;
    }

    fn insert_str_raw(&mut self, text: &str) {
        let pos = self.byte_offset();
        self.source.insert_str(pos, text);
        let mut newlines = 0usize;
        let mut last_len = 0usize;
        for ch in text.chars() {
            if ch == '\n' {
                newlines += 1;
                last_len = 0;
            } else {
                last_len += 1;
            }
        }
        if newlines > 0 {
            self.cursor_line += newlines;
            self.cursor_col = last_len;
        } else {
            self.cursor_col += last_len;
        }
    }

    fn line_start_byte(&self, line_idx: usize) -> usize {
        let mut offset = 0usize;
        for (idx, line) in self.source.split('\n').enumerate() {
            if idx == line_idx {
                return offset;
            }
            offset += line.len() + 1;
        }
        self.source.len()
    }
}
