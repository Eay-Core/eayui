//! Pure UTF-8 text buffer and cursor editing model for [`super::CodeEditor`].

/// Pure line/column source buffer supporting live keyboard editing, auto-indent,
/// Tab/Shift+Tab indentation, Backspace/Delete, and Arrow/Home/End navigation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeEditorBuffer {
    /// Full UTF-8 source text separated by `'\n'`.
    pub source: String,
    /// Zero-based active cursor line index.
    pub cursor_line: usize,
    /// Zero-based active cursor character column within `cursor_line`.
    pub cursor_col: usize,
    /// Whether the buffer has been edited since creation or last reset.
    pub dirty: bool,
    /// Number of spaces inserted by Tab (default `4`).
    pub tab_size: usize,
}

impl CodeEditorBuffer {
    /// Creates a new buffer initialized with `source`, placing the cursor at line 0, col 0.
    #[must_use]
    pub fn new(source: impl Into<String>) -> Self {
        Self {
            source: source.into(),
            cursor_line: 0,
            cursor_col: 0,
            dirty: false,
            tab_size: 4,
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

    /// Ensures `(cursor_line, cursor_col)` points to a valid line and character offset.
    pub fn clamp_cursor(&mut self) {
        let count = self.line_count();
        self.cursor_line = self.cursor_line.min(count.saturating_sub(1));
        let max_col = self.line_char_len(self.cursor_line);
        self.cursor_col = self.cursor_col.min(max_col);
    }

    /// Computes the exact UTF-8 byte offset in `self.source` for the current cursor.
    #[must_use]
    pub fn byte_offset(&self) -> usize {
        let mut offset = 0usize;
        for (idx, line) in self.source.split('\n').enumerate() {
            if idx == self.cursor_line {
                let col_bytes = line
                    .char_indices()
                    .nth(self.cursor_col)
                    .map_or(line.len(), |(b, _)| b);
                return offset + col_bytes;
            }
            offset += line.len() + 1;
        }
        self.source.len()
    }

    /// Moves the cursor to the end of `line` (0-based, clamped to valid range).
    pub fn select_line(&mut self, line: usize) {
        let count = self.line_count();
        self.cursor_line = line.min(count.saturating_sub(1));
        self.cursor_col = self.line_char_len(self.cursor_line);
    }

    /// Inserts arbitrary UTF-8 text at the cursor and advances `(cursor_line, cursor_col)`.
    pub fn insert_str(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        self.clamp_cursor();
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
        self.dirty = true;
    }

    /// Inserts a newline at the cursor with smart auto-indentation matching the current line
    /// (plus an extra indent level when the text before the cursor ends with `{`, `[`, or `(`).
    pub fn insert_newline(&mut self) {
        self.clamp_cursor();
        let current_line = self
            .source
            .split('\n')
            .nth(self.cursor_line)
            .unwrap_or("");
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
        self.insert_str(&inserted);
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
            self.source.drain(line_start..line_start + removable);
            self.cursor_col = self.cursor_col.saturating_sub(removable);
            self.dirty = true;
        }
    }

    /// Deletes one character before the cursor (or merges with the previous line at column 0).
    pub fn backspace(&mut self) {
        self.clamp_cursor();
        let pos = self.byte_offset();
        if pos == 0 {
            return;
        }
        let prev_char = self.source[..pos].chars().next_back();
        let Some(ch) = prev_char else {
            return;
        };
        let prev_len = if ch == '\n' && self.cursor_line > 0 {
            Some(self.line_char_len(self.cursor_line - 1))
        } else {
            None
        };
        self.source.drain(pos - ch.len_utf8()..pos);
        if let Some(prev_col) = prev_len {
            self.cursor_line -= 1;
            self.cursor_col = prev_col;
        } else {
            self.cursor_col = self.cursor_col.saturating_sub(1);
        }
        self.dirty = true;
    }

    /// Deletes one character at the cursor (forward delete).
    pub fn delete_forward(&mut self) {
        self.clamp_cursor();
        let pos = self.byte_offset();
        if pos >= self.source.len() {
            return;
        }
        if let Some(ch) = self.source[pos..].chars().next() {
            self.source.drain(pos..pos + ch.len_utf8());
            self.dirty = true;
        }
    }

    /// Moves cursor one character left, wrapping to the end of the previous line.
    pub fn move_left(&mut self) {
        self.clamp_cursor();
        if self.cursor_col > 0 {
            self.cursor_col -= 1;
        } else if self.cursor_line > 0 {
            self.cursor_line -= 1;
            self.cursor_col = self.line_char_len(self.cursor_line);
        }
    }

    /// Moves cursor one character right, wrapping to the start of the next line.
    pub fn move_right(&mut self) {
        self.clamp_cursor();
        let max_col = self.line_char_len(self.cursor_line);
        if self.cursor_col < max_col {
            self.cursor_col += 1;
        } else if self.cursor_line + 1 < self.line_count() {
            self.cursor_line += 1;
            self.cursor_col = 0;
        }
    }

    /// Moves cursor one line up, preserving column when possible.
    pub fn move_up(&mut self) {
        self.clamp_cursor();
        if self.cursor_line > 0 {
            self.cursor_line -= 1;
            self.cursor_col = self.cursor_col.min(self.line_char_len(self.cursor_line));
        }
    }

    /// Moves cursor one line down, preserving column when possible.
    pub fn move_down(&mut self) {
        self.clamp_cursor();
        if self.cursor_line + 1 < self.line_count() {
            self.cursor_line += 1;
            self.cursor_col = self.cursor_col.min(self.line_char_len(self.cursor_line));
        }
    }

    /// Moves cursor to the first non-whitespace column (or column 0 if already there).
    pub fn move_home(&mut self) {
        self.clamp_cursor();
        let first_non_ws = self
            .source
            .split('\n')
            .nth(self.cursor_line)
            .map_or(0, |l| l.chars().take_while(|c| *c == ' ').count());
        self.cursor_col = if self.cursor_col == first_non_ws {
            0
        } else {
            first_non_ws
        };
    }

    /// Moves cursor to the end of the active line.
    pub fn move_end(&mut self) {
        self.clamp_cursor();
        self.cursor_col = self.line_char_len(self.cursor_line);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_indent_and_tab_outdent_should_work() {
        let mut buf = CodeEditorBuffer::new("fn main() {").with_cursor(0, 11);
        buf.insert_newline();
        assert_eq!(buf.cursor_line, 1);
        assert_eq!(buf.cursor_col, 4);
        assert_eq!(buf.source, "fn main() {\n    ");
        buf.insert_str("let x = 1;");
        buf.insert_tab(true);
        assert_eq!(buf.source, "fn main() {\nlet x = 1;");
    }

    #[test]
    fn backspace_across_lines_and_arrow_navigation_should_work() {
        let mut buf = CodeEditorBuffer::new("ab\ncd").with_cursor(1, 0);
        buf.backspace();
        assert_eq!(buf.source, "abcd");
        assert_eq!((buf.cursor_line, buf.cursor_col), (0, 2));
        buf.move_left();
        assert_eq!(buf.cursor_col, 1);
        buf.move_end();
        assert_eq!(buf.cursor_col, 4);
    }
}
