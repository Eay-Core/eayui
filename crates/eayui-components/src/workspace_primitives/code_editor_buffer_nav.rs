//! Cursor & word navigation methods (with optional Shift-selection) for [`CodeEditorBuffer`].

use super::code_editor_buffer::CodeEditorBuffer;

impl CodeEditorBuffer {
    /// Moves cursor one character left, optionally extending the selection.
    pub fn move_left_ex(&mut self, extend: bool) {
        self.clamp_cursor();
        if !extend && let Some((start, _)) = self.selection_range() {
            self.cursor_line = start.0;
            self.cursor_col = start.1;
            self.selection_anchor = None;
            return;
        }
        self.prepare_move(extend);
        if self.cursor_col > 0 {
            self.cursor_col = self.prev_col(self.cursor_line, self.cursor_col);
        } else if self.cursor_line > 0 {
            self.cursor_line -= 1;
            self.cursor_col = self.line_char_len(self.cursor_line);
        }
    }

    /// Moves cursor one character left, wrapping to the end of the previous line.
    pub fn move_left(&mut self) {
        self.move_left_ex(false);
    }

    /// Moves cursor one character right, optionally extending the selection.
    pub fn move_right_ex(&mut self, extend: bool) {
        self.clamp_cursor();
        if !extend && let Some((_, end)) = self.selection_range() {
            self.cursor_line = end.0;
            self.cursor_col = end.1;
            self.selection_anchor = None;
            return;
        }
        self.prepare_move(extend);
        let max_col = self.line_char_len(self.cursor_line);
        if self.cursor_col < max_col {
            self.cursor_col = self.next_col(self.cursor_line, self.cursor_col);
        } else if self.cursor_line + 1 < self.line_count() {
            self.cursor_line += 1;
            self.cursor_col = 0;
        }
    }

    /// Moves cursor one character right, wrapping to the start of the next line.
    pub fn move_right(&mut self) {
        self.move_right_ex(false);
    }

    /// Moves cursor one word left (`Alt/Ctrl + Left`), optionally extending selection.
    pub fn move_word_left(&mut self, extend: bool) {
        self.clamp_cursor();
        self.prepare_move(extend);
        if self.cursor_col == 0 {
            if self.cursor_line > 0 {
                self.cursor_line -= 1;
                self.cursor_col = self.line_char_len(self.cursor_line);
            }
            return;
        }
        let chars: Vec<char> = self
            .source
            .split('\n')
            .nth(self.cursor_line)
            .unwrap_or("")
            .chars()
            .collect();
        let mut col = self.cursor_col.min(chars.len());
        while col > 0 && !is_word_char(chars[col - 1]) {
            col -= 1;
        }
        while col > 0 && is_word_char(chars[col - 1]) {
            col -= 1;
        }
        self.cursor_col = col;
    }

    /// Moves cursor one word right (`Alt/Ctrl + Right`), optionally extending selection.
    pub fn move_word_right(&mut self, extend: bool) {
        self.clamp_cursor();
        self.prepare_move(extend);
        let chars: Vec<char> = self
            .source
            .split('\n')
            .nth(self.cursor_line)
            .unwrap_or("")
            .chars()
            .collect();
        let len = chars.len();
        if self.cursor_col >= len {
            if self.cursor_line + 1 < self.line_count() {
                self.cursor_line += 1;
                self.cursor_col = 0;
            }
            return;
        }
        let mut col = self.cursor_col;
        while col < len && is_word_char(chars[col]) {
            col += 1;
        }
        while col < len && !is_word_char(chars[col]) {
            col += 1;
        }
        self.cursor_col = col;
    }

    /// Moves cursor one line up, optionally extending selection.
    pub fn move_up_ex(&mut self, extend: bool) {
        self.clamp_cursor();
        self.prepare_move(extend);
        if self.cursor_line > 0 {
            self.cursor_line -= 1;
            self.cursor_col = self.snap_col(self.cursor_line, self.cursor_col);
        }
    }

    /// Moves cursor one line up, preserving column when possible.
    pub fn move_up(&mut self) {
        self.move_up_ex(false);
    }

    /// Moves cursor one line down, optionally extending selection.
    pub fn move_down_ex(&mut self, extend: bool) {
        self.clamp_cursor();
        self.prepare_move(extend);
        if self.cursor_line + 1 < self.line_count() {
            self.cursor_line += 1;
            self.cursor_col = self.snap_col(self.cursor_line, self.cursor_col);
        }
    }

    /// Moves cursor one line down, preserving column when possible.
    pub fn move_down(&mut self) {
        self.move_down_ex(false);
    }

    /// Moves cursor to the first non-whitespace column (or column 0), optionally extending selection.
    pub fn move_home_ex(&mut self, extend: bool) {
        self.clamp_cursor();
        self.prepare_move(extend);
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

    /// Moves cursor to the first non-whitespace column (or column 0 if already there).
    pub fn move_home(&mut self) {
        self.move_home_ex(false);
    }

    /// Moves cursor to the end of the active line, optionally extending selection.
    pub fn move_end_ex(&mut self, extend: bool) {
        self.clamp_cursor();
        self.prepare_move(extend);
        self.cursor_col = self.line_char_len(self.cursor_line);
    }

    /// Moves cursor to the end of the active line.
    pub fn move_end(&mut self) {
        self.move_end_ex(false);
    }

    fn prepare_move(&mut self, extend: bool) {
        if extend {
            if self.selection_anchor.is_none() {
                self.selection_anchor = Some((self.cursor_line, self.cursor_col));
            }
        } else {
            self.selection_anchor = None;
        }
    }
}

fn is_word_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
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
    fn editing_and_navigation_keep_grapheme_clusters_whole() {
        let family = "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}";
        let mut buf = CodeEditorBuffer::new(format!("a{family}b")).with_cursor(0, 1 + 5);
        buf.backspace();
        assert_eq!(buf.source, "ab", "backspace removes the ZWJ sequence");

        let mut buf = CodeEditorBuffer::new("e\u{301}x").with_cursor(0, 0);
        buf.delete_forward();
        assert_eq!(buf.source, "x", "forward delete removes letter + accent");

        let mut buf = CodeEditorBuffer::new("\u{1F1EE}\u{1F1E9}z").with_cursor(0, 0);
        buf.move_right();
        assert_eq!(buf.cursor_col, 2, "Right skips the whole flag");
        buf.move_left();
        assert_eq!(buf.cursor_col, 0);

        let mut buf = CodeEditorBuffer::new("ab\ne\u{301}xy").with_cursor(0, 1);
        buf.move_down();
        assert_ne!(buf.cursor_col, 1, "Down never lands inside a cluster");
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

    #[test]
    fn select_copy_cut_paste_and_undo_redo_should_work() {
        let mut buf = CodeEditorBuffer::new("hello world");
        buf.move_word_right(true);
        assert_eq!(buf.selected_text().as_deref(), Some("hello "));
        assert_eq!(buf.cut_text().as_deref(), Some("hello "));
        assert_eq!(buf.source, "world");
        buf.paste("rust ");
        assert_eq!(buf.source, "rust world");
        assert!(buf.undo());
        assert_eq!(buf.source, "world");
        assert!(buf.undo());
        assert_eq!(buf.source, "hello world");
        assert!(buf.redo());
        assert_eq!(buf.source, "world");
        buf.select_all();
        assert_eq!(buf.copy_text(), "world");
        buf.backspace();
        assert_eq!(buf.source, "");
    }
}
