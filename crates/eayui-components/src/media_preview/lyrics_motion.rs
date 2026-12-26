//! How the words of a [`LyricsView`](super::LyricsView) come alive as they are sung.
//!
//! Everything is worked out from the time of the song, so it also fits after a jump.

use super::ResolvedLyricsViewStyle;
use crate::effects::{RevealUnit, reveal_units};
use eayui_core::{
    AccessRole, Accessible, FontWeight, NodeId, Rgba, UiArena, div, text_no_wrap, text_weighted,
};
use std::hash::{DefaultHasher, Hash, Hasher};

/// How the words of a [`LyricsView`](super::LyricsView) come alive as they are sung.
///
/// `Wave` and `Type` move single letters. Pick another one for scripts whose letters join up,
/// such as Arabic. With reduced motion every one of them is `Line`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LyricsMotion {
    /// The whole line lights up at once, for songs without exact times.
    Line,
    /// Word after word takes on the colour and rises a little.
    #[default]
    Fill,
    /// The colour runs through the letters from left to right, as in karaoke.
    Sweep,
    /// A ball hops from word to word.
    Ball,
    /// A wave runs through the letters.
    Wave,
    /// Words pop up when they are sung. Lines to come stay hidden.
    Pop,
    /// The line is typed letter by letter. Lines to come stay hidden.
    Type,
}

impl LyricsMotion {
    /// All motions, in the order of the documentation.
    pub const ALL: [Self; 7] = [
        Self::Line,
        Self::Fill,
        Self::Sweep,
        Self::Ball,
        Self::Wave,
        Self::Pop,
        Self::Type,
    ];

    /// Name for people.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Line => "Line",
            Self::Fill => "Fill",
            Self::Sweep => "Sweep",
            Self::Ball => "Ball",
            Self::Wave => "Wave",
            Self::Pop => "Pop",
            Self::Type => "Type",
        }
    }

    /// Whether lines to come are kept secret.
    pub(super) const fn hides_the_rest(self) -> bool {
        matches!(self, Self::Pop | Self::Type)
    }

    /// Space above and below a line, in sizes of its text.
    pub(super) const fn room(self) -> f32 {
        match self {
            Self::Ball | Self::Wave => 0.4,
            _ => 0.28,
        }
    }
}

/// One line and how far the song is in it.
pub(super) struct Words<'a> {
    pub text: &'a str,
    pub size: f32,
    pub key: u64,
    /// From the first word (`0.0`) to the last (`1.0`) on the line that is sung.
    pub sung: Option<f32>,
    /// What is left of the colour on a line that was sung.
    pub glow: f32,
    /// Seconds the line takes.
    pub secs: f32,
    pub ink: ResolvedLyricsViewStyle,
}

/// Starts at 0, goes a little past 1 and comes back.
fn back_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.9 * t * t * t + 1.9 * t * t
}

impl Words<'_> {
    pub(super) fn build(&self, arena: &mut UiArena, motion: LyricsMotion) -> NodeId {
        let size = self.size;
        let long = self.text.chars().count().max(1) as f32;
        // The letter the song has come to.
        let at = self.sung.unwrap_or(1.0) * long;
        let singing = self.sung.is_some();
        let mut before = 0.0;
        let mut kids = Vec::new();
        let mut starts = Vec::new();
        for (i, word) in self.text.split_whitespace().enumerate() {
            let len = word.chars().count() as f32;
            let lit = ((at - before) / len).clamp(0.0, 1.0);
            // Seconds since the word began.
            let age = (at - before) / long * self.secs;
            starts.push(before);
            let mut hold = div().pr(size * 0.27).shrink_0();
            let inner = match motion {
                LyricsMotion::Line => self.word(arena, word, 1.0),
                LyricsMotion::Fill => {
                    hold = hold.translate(0.0, (1.0 - lit * self.shine()) * size * 0.05);
                    self.word(arena, word, lit)
                }
                LyricsMotion::Sweep => self.sweep(arena, word, i, lit),
                LyricsMotion::Ball => {
                    if singing && age >= 0.0 {
                        // It gives a little under the ball.
                        hold = hold.translate(0.0, size * 0.09 * (-age * 8.0).exp());
                    }
                    self.word(arena, word, lit)
                }
                LyricsMotion::Pop => {
                    if singing {
                        let grown = back_out(age / 0.28);
                        hold = hold
                            .scale(0.4 + 0.6 * grown)
                            .opacity((age / 0.1).clamp(0.0, 1.0));
                    }
                    self.word(arena, word, 1.0)
                }
                LyricsMotion::Wave | LyricsMotion::Type => {
                    self.letters(arena, word, at - before, motion)
                }
            };
            before += len + 1.0;
            let mut part = div().child(inner);
            if singing && matches!(motion, LyricsMotion::Sweep | LyricsMotion::Ball) {
                part = part.track_bounds(self.slot(i));
            }
            kids.push(hold.child(part.build(arena)).build(arena));
        }
        let mut row = div().row().w_full().wrap();
        if singing && motion == LyricsMotion::Ball {
            row = row.track_bounds(self.slot(usize::MAX));
            kids.extend(self.ball(arena, &starts, at, long));
        }
        row.accessible(Accessible::new(AccessRole::Label, self.text))
            .children(kids)
            .build(arena)
    }

    fn slot(&self, word: usize) -> u64 {
        let mut h = DefaultHasher::new();
        (self.key, "word", word).hash(&mut h);
        h.finish()
    }

    /// Strength of the colour of sung words: full on the line that is sung.
    fn shine(&self) -> f32 {
        if self.sung.is_some() { 1.0 } else { self.glow }
    }

    fn color(&self, lit: f32) -> Rgba {
        self.ink.waiting.lerp(self.ink.sung, lit * self.shine())
    }

    fn word(&self, arena: &mut UiArena, word: &str, lit: f32) -> NodeId {
        let id = text_weighted(arena, word, self.color(lit), self.size, FontWeight::Bold);
        text_no_wrap(arena, id)
    }

    /// The word in the waiting colour, under a piece of it in the other one.
    fn sweep(&self, arena: &mut UiArena, word: &str, i: usize, lit: f32) -> NodeId {
        // How wide the word is was measured in the last frame.
        let wide = arena.tracked_bounds(self.slot(i)).map(|b| b.width);
        let Some(wide) = wide.filter(|_| self.sung.is_some() && lit > 0.0 && lit < 1.0) else {
            return self.word(arena, word, lit);
        };
        let under = self.word(arena, word, 0.0);
        let over = self.word(arena, word, 1.0);
        let over = div().w(wide).shrink_0().child(over).build(arena);
        let cut = div()
            .row()
            .absolute()
            .inset(Some(0.0), None, Some(0.0), Some(0.0))
            .w(wide * lit)
            .clip()
            .child(over)
            .build(arena);
        div().children([under, cut]).build(arena)
    }

    /// The word in single letters; `at` is the letter the song has come to, from its first.
    fn letters(&self, arena: &mut UiArena, word: &str, at: f32, motion: LyricsMotion) -> NodeId {
        let size = self.size;
        let singing = self.sung.is_some();
        let letters = reveal_units(word, RevealUnit::Char).into_iter().flatten();
        let len = word.chars().count();
        let mut kids = Vec::new();
        for (k, letter) in letters.enumerate() {
            let past = at - k as f32;
            let lit = if motion == LyricsMotion::Wave {
                past.clamp(0.0, 1.0)
            } else {
                1.0
            };
            let id = self.word(arena, &letter, lit);
            let mut part = div().shrink_0().child(id);
            if singing && motion == LyricsMotion::Wave {
                let near = (past - 0.5) / 2.2;
                part = part.translate(0.0, -size * 0.3 * (-near * near).exp());
            } else if singing && past <= 0.0 {
                part = part.opacity(0.0);
            } else if singing && past <= if k + 1 == len { 2.0 } else { 1.0 } {
                // It waits at the end of the word while the space is typed.
                let caret = div()
                    .absolute()
                    .inset(
                        Some(size * 0.14),
                        Some(-size * 0.1),
                        Some(size * 0.14),
                        None,
                    )
                    .w((size * 0.07).max(1.5))
                    .bg(self.ink.sung)
                    .build(arena);
                part = part.child(caret);
            }
            kids.push(part.build(arena));
        }
        div().row().children(kids).build(arena)
    }

    /// The ball: it lands on a word when that begins, and is off to the next one.
    fn ball(&self, arena: &mut UiArena, starts: &[f32], at: f32, long: f32) -> Option<NodeId> {
        let i = starts.iter().rposition(|&s| s <= at)?;
        let row = arena.tracked_bounds(self.slot(usize::MAX))?;
        let from = arena.tracked_bounds(self.slot(i))?;
        let to = arena.tracked_bounds(self.slot(i + 1));
        let last = i + 1 == starts.len();
        let to = to.filter(|_| !last).unwrap_or(from);
        let end = starts.get(i + 1).copied().unwrap_or(long);
        let t = ((at - starts[i]) / (end - starts[i]).max(0.1)).clamp(0.0, 1.0);
        let r = self.size * 0.14;
        let mix = |a: f32, b: f32| a + (b - a) * t;
        let x = mix(from.x + from.width * 0.5, to.x + to.width * 0.5) - row.x;
        let hop = self.size * 0.6 * 4.0 * t * (1.0 - t);
        let y = mix(from.y, to.y) - row.y - hop;
        Some(
            div()
                .absolute()
                .inset(Some(y - r * 1.4), None, None, Some(x - r))
                .w(r * 2.0)
                .h(r * 2.0)
                .rounded(r)
                .bg(self.ink.sung)
                // It leaves after the last word.
                .opacity(if last { 1.0 - t } else { 1.0 })
                .build(arena),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_pops_past_its_size_and_comes_back() {
        assert!(back_out(0.0).abs() < 1e-4);
        assert!(back_out(0.7) > 1.02);
        assert!((back_out(1.0) - 1.0).abs() < 1e-4);
        assert!((back_out(9.0) - 1.0).abs() < 1e-4);
    }
}
