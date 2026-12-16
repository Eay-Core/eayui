//! Text + caret + selection editing model behind uncontrolled text fields.
//! Positions are char indices; `anchor == caret` means no selection.

/// Editable string with a caret and a selection anchor.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct EditBuffer {
    pub(crate) text: String,
    pub(crate) caret: usize,
    pub(crate) anchor: usize,
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

impl EditBuffer {
    /// Buffer holding `text` with the caret at the end.
    pub(crate) fn new(text: &str) -> Self {
        let n = text.chars().count();
        Self {
            text: text.to_owned(),
            caret: n,
            anchor: n,
        }
    }

    fn chars(&self) -> Vec<char> {
        self.text.chars().collect()
    }

    pub(crate) fn len(&self) -> usize {
        self.text.chars().count()
    }

    fn byte(&self, i: usize) -> usize {
        self.text
            .char_indices()
            .nth(i)
            .map_or(self.text.len(), |(b, _)| b)
    }

    /// Selected range `lo..hi`, if any.
    pub(crate) fn selection(&self) -> Option<(usize, usize)> {
        (self.caret != self.anchor)
            .then(|| (self.caret.min(self.anchor), self.caret.max(self.anchor)))
    }

    /// Currently selected text (empty when nothing is selected).
    pub(crate) fn selected_text(&self) -> String {
        self.selection().map_or_else(String::new, |(lo, hi)| {
            self.text[self.byte(lo)..self.byte(hi)].to_owned()
        })
    }

    /// Re-clamps caret/anchor after the text changed underneath.
    pub(crate) fn clamp(&mut self) {
        let n = self.len();
        self.caret = self.caret.min(n);
        self.anchor = self.anchor.min(n);
    }

    fn delete_range(&mut self, lo: usize, hi: usize) {
        let (a, b) = (self.byte(lo), self.byte(hi));
        self.text.replace_range(a..b, "");
        self.caret = lo;
        self.anchor = lo;
    }

    /// Replaces the selection (or inserts at the caret) with `s`.
    pub(crate) fn insert(&mut self, s: &str) {
        if let Some((lo, hi)) = self.selection() {
            self.delete_range(lo, hi);
        }
        let at = self.byte(self.caret);
        self.text.insert_str(at, s);
        self.caret += s.chars().count();
        self.anchor = self.caret;
    }

    /// Removes and returns the selection.
    pub(crate) fn cut(&mut self) -> String {
        let out = self.selected_text();
        if let Some((lo, hi)) = self.selection() {
            self.delete_range(lo, hi);
        }
        out
    }

    /// Start of the word before `i` (skipping separators first).
    fn word_left(&self, i: usize) -> usize {
        let c = self.chars();
        let mut j = i.min(c.len());
        while j > 0 && !is_word(c[j - 1]) {
            j -= 1;
        }
        while j > 0 && is_word(c[j - 1]) {
            j -= 1;
        }
        j
    }

    /// End of the word after `i` (skipping separators first).
    fn word_right(&self, i: usize) -> usize {
        let c = self.chars();
        let mut j = i.min(c.len());
        while j < c.len() && !is_word(c[j]) {
            j += 1;
        }
        while j < c.len() && is_word(c[j]) {
            j += 1;
        }
        j
    }

    fn line_start(&self, i: usize) -> usize {
        let c = self.chars();
        (0..i.min(c.len()))
            .rev()
            .find(|&k| c[k] == '\n')
            .map_or(0, |k| k + 1)
    }

    fn line_end(&self, i: usize) -> usize {
        let c = self.chars();
        (i.min(c.len())..c.len())
            .find(|&k| c[k] == '\n')
            .unwrap_or(c.len())
    }

    /// Leading spaces / tabs of the caret's line, up to the caret (auto-indent).
    pub(crate) fn indent_prefix(&self) -> String {
        let ls = self.line_start(self.caret);
        let c = self.chars();
        c[ls..self.caret.min(c.len())]
            .iter()
            .take_while(|&&ch| ch == ' ' || ch == '\t')
            .collect()
    }

    /// Tab / Shift+Tab over a selection spanning lines: (out)dents every selected
    /// line. `false` when the selection is within one line.
    pub(crate) fn indent_lines(&mut self, out: bool) -> bool {
        let Some((lo, hi)) = self.selection() else {
            return false;
        };
        let c = self.chars();
        if !c[lo..hi].contains(&'\n') {
            return false;
        }
        let mut starts = vec![self.line_start(lo)];
        // A line the selection only touches at its very start is left alone.
        starts.extend(
            (lo..hi)
                .filter(|&k| c[k] == '\n' && k + 1 < hi)
                .map(|k| k + 1),
        );
        for &ls in starts.iter().rev() {
            if out {
                self.outdent_at(ls);
            } else {
                self.text.insert_str(self.byte(ls), "    ");
                let shift = |i: usize| if i >= ls { i + 4 } else { i };
                (self.caret, self.anchor) = (shift(self.caret), shift(self.anchor));
            }
        }
        true
    }

    /// Shift+Tab: removes one indent level (a tab or up to 4 spaces) from the caret's line.
    pub(crate) fn outdent(&mut self) {
        self.outdent_at(self.line_start(self.caret));
    }

    fn outdent_at(&mut self, ls: usize) {
        let c = self.chars();
        let n = if c.get(ls) == Some(&'\t') {
            1
        } else {
            c[ls..].iter().take(4).take_while(|&&ch| ch == ' ').count()
        };
        let (a, b) = (self.byte(ls), self.byte(ls + n));
        self.text.replace_range(a..b, "");
        let shift = |i: usize| if i >= ls + n { i - n } else { i.min(ls) };
        (self.caret, self.anchor) = (shift(self.caret), shift(self.anchor));
    }

    /// Backspace: deletes the selection, else the previous char (or word).
    pub(crate) fn backspace(&mut self, word: bool) {
        if let Some((lo, hi)) = self.selection() {
            return self.delete_range(lo, hi);
        }
        let lo = if word {
            self.word_left(self.caret)
        } else {
            self.caret.saturating_sub(1)
        };
        self.delete_range(lo, self.caret);
    }

    /// Delete: deletes the selection, else the next char (or word).
    pub(crate) fn delete(&mut self, word: bool) {
        if let Some((lo, hi)) = self.selection() {
            return self.delete_range(lo, hi);
        }
        let hi = if word {
            self.word_right(self.caret)
        } else {
            (self.caret + 1).min(self.len())
        };
        let caret = self.caret;
        self.delete_range(caret, hi);
    }

    /// Moves the caret to `i`; `extend` keeps the anchor (Shift / drag).
    pub(crate) fn move_to(&mut self, i: usize, extend: bool) {
        self.caret = i.min(self.len());
        if !extend {
            self.anchor = self.caret;
        }
    }

    /// Left/Right: collapses a selection first, else steps by char, word or line.
    pub(crate) fn step(&mut self, forward: bool, extend: bool, word: bool, line: bool) {
        if !extend && let Some((lo, hi)) = self.selection() {
            return self.move_to(if forward { hi } else { lo }, false);
        }
        let i = match (forward, word, line) {
            (false, _, true) => self.line_start(self.caret),
            (true, _, true) => self.line_end(self.caret),
            (false, true, _) => self.word_left(self.caret),
            (true, true, _) => self.word_right(self.caret),
            (false, false, _) => self.caret.saturating_sub(1),
            (true, false, _) => self.caret + 1,
        };
        self.move_to(i, extend);
    }

    /// Home / End of the current line.
    pub(crate) fn home_end(&mut self, end: bool, extend: bool) {
        let i = if end {
            self.line_end(self.caret)
        } else {
            self.line_start(self.caret)
        };
        self.move_to(i, extend);
    }

    /// Up / Down: same column on the previous / next line (start / end at the edges).
    pub(crate) fn vertical(&mut self, down: bool, extend: bool) {
        let ls = self.line_start(self.caret);
        let col = self.caret - ls;
        let target = if down {
            let le = self.line_end(self.caret);
            if le >= self.len() {
                self.len()
            } else {
                let next = le + 1;
                next + col.min(self.line_end(next) - next)
            }
        } else if ls == 0 {
            0
        } else {
            let prev = self.line_start(ls - 1);
            prev + col.min(ls - 1 - prev)
        };
        self.move_to(target, extend);
    }

    /// Wraps the selection in `before` / `after` (keeping the inner text selected), or
    /// inserts both around the caret. A leading `\n` in `before` is dropped when the
    /// caret already starts a line, so line prefixes (`- `, `> `) don't add blank lines.
    pub(crate) fn wrap(&mut self, before: &str, after: &str) {
        let (lo, _) = self.selection().unwrap_or((self.caret, self.caret));
        let at_line_start = lo == 0 || self.chars().get(lo - 1) == Some(&'\n');
        let before = if at_line_start {
            before.strip_prefix('\n').unwrap_or(before)
        } else {
            before
        };
        let inner = self.selected_text();
        self.insert(&format!("{before}{inner}{after}"));
        self.anchor = lo + before.chars().count();
        self.caret = self.anchor + inner.chars().count();
    }

    /// Selects everything.
    pub(crate) fn select_all(&mut self) {
        self.anchor = 0;
        self.caret = self.len();
    }

    /// Selects the word under char index `i` (double-click).
    pub(crate) fn select_word(&mut self, i: usize) {
        let c = self.chars();
        let i = i.min(c.len());
        let on_word = |k: usize| k < c.len() && is_word(c[k]);
        let (mut lo, mut hi) = (i, i);
        if on_word(i) || (i > 0 && on_word(i - 1)) {
            while lo > 0 && is_word(c[lo - 1]) {
                lo -= 1;
            }
            while hi < c.len() && is_word(c[hi]) {
                hi += 1;
            }
        } else if i < c.len() {
            hi = i + 1;
        }
        self.anchor = lo;
        self.caret = hi;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_replaces_selection_and_moves_caret() {
        let mut b = EditBuffer::new("hello world");
        b.move_to(6, false);
        b.move_to(11, true);
        assert_eq!(b.selected_text(), "world");
        b.insert("eayui");
        assert_eq!(
            (b.text.as_str(), b.caret, b.selection()),
            ("hello eayui", 11, None)
        );
        b.move_to(0, false);
        b.insert("> ");
        assert_eq!(b.text, "> hello eayui");
        assert_eq!(b.caret, 2);
    }

    #[test]
    fn word_and_line_navigation_with_shift_selection() {
        let mut b = EditBuffer::new("one two\nthree");
        b.step(false, false, true, false);
        assert_eq!(b.caret, 8, "word left lands on 'three'");
        b.step(false, true, false, true);
        assert_eq!(b.caret, 8, "already at line start");
        b.move_to(7, false);
        b.home_end(false, true);
        assert_eq!(b.selected_text(), "one two");
        b.step(true, false, false, false);
        assert_eq!(
            (b.caret, b.selection()),
            (7, None),
            "right collapses to the end"
        );
    }

    #[test]
    fn backspace_delete_cut_select_word_and_all() {
        let mut b = EditBuffer::new("héllo wörld");
        b.backspace(true);
        assert_eq!(b.text, "héllo ");
        b.move_to(0, false);
        b.delete(false);
        assert_eq!(b.text, "éllo ");
        b.select_word(2);
        assert_eq!(b.selected_text(), "éllo");
        assert_eq!(b.cut(), "éllo");
        assert_eq!(b.text, " ");
        b.select_all();
        b.insert("x");
        assert_eq!(b.text, "x");
    }

    #[test]
    fn vertical_keeps_column() {
        let mut b = EditBuffer::new(
            "abcd
xy
longer",
        );
        b.vertical(false, false);
        assert_eq!(b.caret, 7, "end of 'xy' (column clamped)");
        b.vertical(false, false);
        assert_eq!(b.caret, 2);
        b.vertical(true, true);
        assert_eq!(
            b.selected_text(),
            "cd
xy"
        );
    }

    #[test]
    fn wrap_selection_or_caret_and_line_prefixes() {
        let mut b = EditBuffer::new("make it bold");
        b.move_to(8, false);
        b.move_to(12, true);
        b.wrap("**", "**");
        assert_eq!(b.text, "make it **bold**");
        assert_eq!(b.selected_text(), "bold", "inner text stays selected");
        let mut b = EditBuffer::new("ab");
        b.wrap("`", "`");
        assert_eq!(
            (b.text.as_str(), b.caret),
            ("ab``", 3),
            "caret between the pair"
        );
        b.wrap("\n- ", "");
        assert_eq!(b.text, "ab`\n- `");
        let mut b = EditBuffer::new("");
        b.wrap("\n> ", "");
        assert_eq!(b.text, "> ", "no blank line at the start");
    }
}
