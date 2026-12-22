//! Text + caret + selection editing model behind uncontrolled text fields.
//! Positions are char indices; `anchor == caret` means no selection. Caret steps,
//! Backspace, Delete and pointer placement move by grapheme cluster (#178), so a
//! ZWJ emoji, a flag, a skin-tone sequence or a letter plus combining marks is
//! always treated as one character.

use unicode_segmentation::UnicodeSegmentation;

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

    /// Re-clamps caret/anchor after the text changed underneath, snapping both to
    /// grapheme cluster boundaries.
    pub(crate) fn clamp(&mut self) {
        let n = self.len();
        self.caret = self.snap_floor(self.caret.min(n));
        self.anchor = self.snap_floor(self.anchor.min(n));
    }

    /// Char index where the grapheme cluster containing char `i` starts (`i` itself
    /// when it is already a boundary or past the end).
    pub(crate) fn snap_floor(&self, i: usize) -> usize {
        let mut chars = 0usize;
        for g in self.text.graphemes(true) {
            let next = chars + g.chars().count();
            if i < next {
                return chars;
            }
            chars = next;
        }
        chars
    }

    /// Grapheme boundary nearest to char index `i` (ties go to the earlier one).
    pub(crate) fn snap_nearest(&self, i: usize) -> usize {
        let lo = self.snap_floor(i);
        if lo == i {
            return lo;
        }
        let hi = self.next_boundary(lo);
        if i - lo <= hi - i { lo } else { hi }
    }

    /// First grapheme boundary strictly after char index `i` (or the text length).
    fn next_boundary(&self, i: usize) -> usize {
        let mut chars = 0usize;
        for g in self.text.graphemes(true) {
            chars += g.chars().count();
            if chars > i {
                return chars;
            }
        }
        chars
    }

    /// Last grapheme boundary strictly before char index `i` (or `0`).
    fn prev_boundary(&self, i: usize) -> usize {
        if i == 0 {
            return 0;
        }
        self.snap_floor(i - 1)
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

    /// Backspace: deletes the selection, else the previous grapheme cluster (or word).
    pub(crate) fn backspace(&mut self, word: bool) {
        if let Some((lo, hi)) = self.selection() {
            return self.delete_range(lo, hi);
        }
        let caret = self.snap_floor(self.caret);
        let lo = if word {
            self.snap_floor(self.word_left(caret))
        } else {
            self.prev_boundary(caret)
        };
        self.delete_range(lo, caret);
    }

    /// Delete: deletes the selection, else the next grapheme cluster (or word).
    pub(crate) fn delete(&mut self, word: bool) {
        if let Some((lo, hi)) = self.selection() {
            return self.delete_range(lo, hi);
        }
        let caret = self.snap_floor(self.caret);
        let hi = if word {
            self.next_boundary_or_same(self.word_right(caret))
        } else {
            self.next_boundary(caret)
        };
        self.delete_range(caret, hi);
    }

    /// `i` when it is a grapheme boundary, else the next boundary after it.
    fn next_boundary_or_same(&self, i: usize) -> usize {
        let lo = self.snap_floor(i);
        if lo == i { i } else { self.next_boundary(lo) }
    }

    /// Moves the caret to the grapheme boundary nearest `i`; `extend` keeps the
    /// anchor (Shift / drag).
    pub(crate) fn move_to(&mut self, i: usize, extend: bool) {
        self.caret = self.snap_nearest(i.min(self.len()));
        if !extend {
            self.anchor = self.caret;
        }
    }

    /// Left/Right: collapses a selection first, else steps by grapheme, word or line.
    pub(crate) fn step(&mut self, forward: bool, extend: bool, word: bool, line: bool) {
        if !extend && let Some((lo, hi)) = self.selection() {
            return self.move_to(if forward { hi } else { lo }, false);
        }
        let caret = self.snap_floor(self.caret);
        let i = match (forward, word, line) {
            (false, _, true) => self.line_start(caret),
            (true, _, true) => self.line_end(caret),
            (false, true, _) => self.snap_floor(self.word_left(caret)),
            (true, true, _) => self.next_boundary_or_same(self.word_right(caret)),
            (false, false, _) => self.prev_boundary(caret),
            (true, false, _) => self.next_boundary(caret),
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
        self.move_to(self.snap_floor(target), extend);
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
        // Never split a grapheme cluster at either edge of the selection.
        self.anchor = self.snap_floor(lo);
        self.caret = self.next_boundary_or_same(hi);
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
    fn editing_moves_by_whole_grapheme_clusters() {
        let family = "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}";
        let flag = "\u{1F1EE}\u{1F1E9}";
        let toned = "\u{1F44D}\u{1F3FD}";
        let accented = "e\u{301}";
        for cluster in [family, flag, toned, accented] {
            let text = format!("a{cluster}b");
            let n = cluster.chars().count();

            let mut b = EditBuffer::new(&text);
            b.move_to(1 + n, false);
            b.backspace(false);
            assert_eq!(
                b.text, "ab",
                "backspace removes the whole cluster {cluster:?}"
            );

            let mut b = EditBuffer::new(&text);
            b.move_to(1, false);
            b.delete(false);
            assert_eq!(b.text, "ab", "delete removes the whole cluster {cluster:?}");

            let mut b = EditBuffer::new(&text);
            b.move_to(1, false);
            b.step(true, false, false, false);
            assert_eq!(b.caret, 1 + n, "Right skips the whole cluster");
            b.step(false, false, false, false);
            assert_eq!(b.caret, 1, "Left skips the whole cluster");

            // A click inside the cluster lands on its nearest edge, never inside.
            let mut b = EditBuffer::new(&text);
            b.move_to(2, false);
            assert!(
                b.caret == 1 || b.caret == 1 + n,
                "caret {} inside cluster",
                b.caret
            );
            assert_eq!(b.snap_floor(2), 1);
        }
    }

    #[test]
    fn word_selection_and_vertical_moves_keep_clusters_whole() {
        let mut b = EditBuffer::new("go \u{1F44D}\u{1F3FD}!");
        b.select_word(4);
        assert_eq!(b.selected_text(), "\u{1F44D}\u{1F3FD}");
        let mut b = EditBuffer::new("e\u{301}x\nab");
        b.move_to(5, false); // after 'a'
        b.vertical(false, false);
        assert_ne!(b.caret, 1, "Up never lands between e and its accent");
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
