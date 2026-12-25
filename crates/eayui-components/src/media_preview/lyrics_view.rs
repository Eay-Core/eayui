//! [`LyricsView`]: the words of a song, moving along with it.

use super::lyrics_motion::{LyricsMotion, Words};
use eayui_core::{
    AccessRole, Accessible, Action, ActionId, CursorStyle, EayTheme, NodeId, Rgba, Spring, UiArena,
    div,
};
use std::borrow::Cow;
use std::hash::{DefaultHasher, Hash, Hasher};

/// Seconds the last line takes to fill.
const LAST_LINE: f32 = 4.0;

/// Colour overrides for [`LyricsView`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LyricsViewStyle {
    /// Colour of words that are sung.
    pub sung: Option<Rgba>,
    /// Colour of words still to come.
    pub waiting: Option<Rgba>,
}

/// Resolved colours for [`LyricsView`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedLyricsViewStyle {
    /// Colour of words that are sung.
    pub sung: Rgba,
    /// Colour of words still to come.
    pub waiting: Rgba,
}

/// Resolves the colours of a [`LyricsView`] from `theme` and `overrides`.
#[must_use]
pub fn resolve_lyrics_view_style(
    theme: &EayTheme,
    overrides: LyricsViewStyle,
) -> ResolvedLyricsViewStyle {
    ResolvedLyricsViewStyle {
        sung: overrides.sung.unwrap_or(theme.colors.text),
        waiting: overrides.waiting.unwrap_or(theme.colors.text_muted),
    }
}

/// The line sung `at` seconds, if the first one has begun.
#[must_use]
pub fn lyrics_line_at(starts: &[f32], at: f32) -> Option<usize> {
    starts.iter().rposition(|&s| s <= at)
}

/// The words of a song. The line that is sung stands in the middle and comes alive in one of
/// seven ways ([`LyricsMotion`]); the others glide after it one by one and fade with distance.
///
/// Lines are `(second they start, words)`, in order. A line without words is a pause and shows
/// three dots. The app owns the clock and passes the time with every frame.
#[derive(Debug, Clone)]
pub struct LyricsView<'a> {
    lines: Vec<(f32, Cow<'a, str>)>,
    at: f32,
    height: f32,
    text_size: f32,
    motion: LyricsMotion,
    on_line: Vec<ActionId>,
    style: LyricsViewStyle,
}

impl<'a> LyricsView<'a> {
    /// Creates the view of `lines` at `at` seconds.
    #[must_use]
    pub fn new<S: Into<Cow<'a, str>>>(lines: impl IntoIterator<Item = (f32, S)>, at: f32) -> Self {
        Self {
            lines: lines.into_iter().map(|(s, l)| (s, l.into())).collect(),
            at,
            height: 280.0,
            text_size: 22.0,
            motion: LyricsMotion::default(),
            on_line: Vec::new(),
            style: LyricsViewStyle::default(),
        }
    }

    /// Sets how high the window on the words is.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(40.0);
        self
    }

    /// Sets the size of the words.
    #[must_use]
    pub fn text_size(mut self, size: f32) -> Self {
        self.text_size = size.clamp(8.0, 96.0);
        self
    }

    /// Sets how the words come alive as they are sung.
    #[must_use]
    pub fn motion(mut self, motion: LyricsMotion) -> Self {
        self.motion = motion;
        self
    }

    /// Makes the lines clickable; `action` gets the number of the line, to go on from there.
    #[must_use]
    pub fn on_line<A: Into<Action>>(mut self, action: impl Fn(usize) -> A) -> Self {
        self.on_line = (0..self.lines.len())
            .map(|k| action(k).into().id())
            .collect();
        self
    }

    /// Overrides its colours.
    #[must_use]
    pub fn style(mut self, style: LyricsViewStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the words into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let colors = resolve_lyrics_view_style(theme, self.style);
        let starts: Vec<f32> = self.lines.iter().map(|l| l.0).collect();
        let now = lyrics_line_at(&starts, self.at);
        let mut h = DefaultHasher::new();
        for (start, words) in &self.lines {
            (start.to_bits(), words).hash(&mut h);
        }
        let seed = ("lyrics-view", h.finish());
        let key = crate::auto::key(arena, seed);
        let slot = |k: usize, of: u64| {
            let mut h = DefaultHasher::new();
            (key, k, of).hash(&mut h);
            h.finish()
        };

        let motion = if arena.reduced_motion {
            LyricsMotion::Line
        } else {
            self.motion
        };
        let pad = self.text_size * motion.room();
        let middle = now.unwrap_or(0);
        // Where the line sits was measured in the last frame; both move together.
        let to = arena
            .tracked_bounds(key)
            .zip(arena.tracked_bounds(slot(middle, 0)))
            .map_or_else(
                // Nothing is measured in the first frame: as if every line fits in one row.
                || {
                    let row = self.text_size * theme.font.line_height + pad * 2.0;
                    self.height * 0.5 - (middle as f32 + 0.5) * row
                },
                |(all, line)| self.height * 0.5 - (line.y - all.y + line.height * 0.5),
            );
        let mut rows = Vec::with_capacity(self.lines.len());
        for (k, (start, words)) in self.lines.iter().enumerate() {
            let away = k.abs_diff(middle);
            // Lines further down start later.
            let late = (k as f32 - middle as f32).clamp(0.0, 6.0);
            let spring = Spring::new(130.0 - 15.0 * late, 20.0 - 1.2 * late);
            let shown = arena.animate_spring_with(slot(k, 1), to, spring);
            let hidden = motion.hides_the_rest() && now.is_none_or(|n| k > n);
            let bright = if now == Some(k) {
                1.0
            } else if hidden {
                0.0
            } else {
                (0.62 - 0.13 * away as f32).max(0.1)
            };
            let bright = arena.animate_spring(slot(k, 2), bright);
            let end = starts.get(k + 1).copied().unwrap_or(start + LAST_LINE);
            let secs = (end - start).max(0.1);
            let sung = (now == Some(k)).then(|| ((self.at - start) / secs).clamp(0.0, 1.0));
            // The colour stays for a moment when the song goes on.
            let glow = arena.animate_spring(slot(k, 3), if sung.is_some() { 1.0 } else { 0.0 });
            let line = Words {
                text: if words.is_empty() {
                    "• • •"
                } else {
                    words
                },
                size: self.text_size,
                key: slot(k, 4),
                sung,
                glow,
                secs,
                ink: colors,
            }
            .build(arena, motion);
            let mut mover = div()
                .w_full()
                .py(pad)
                .translate(0.0, shown)
                .opacity(bright)
                .child(line);
            if let Some(&act) = self.on_line.get(k).filter(|_| !hidden) {
                let name = if words.is_empty() { "Pause" } else { words };
                mover = mover
                    .cursor(CursorStyle::Pointer)
                    .on_click(Action::from_id(act))
                    .accessible(Accessible::new(AccessRole::Button, name));
            }
            let mover = mover.build(arena);
            // Measured around what moves, so that the place does not depend on the motion.
            rows.push(
                div()
                    .w_full()
                    .shrink_0()
                    .track_bounds(slot(k, 0))
                    .child(mover)
                    .build(arena),
            );
        }
        let words = div()
            .col()
            .w_full()
            .shrink_0()
            .track_bounds(key)
            .children(rows)
            .build(arena);
        div()
            .col()
            .w_full()
            .h(self.height)
            .shrink_0()
            .clip()
            .child(words)
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_is_the_last_one_that_has_begun() {
        let starts = [2.0, 5.0, 9.0];
        assert_eq!(lyrics_line_at(&starts, 1.9), None);
        assert_eq!(lyrics_line_at(&starts, 5.0), Some(1));
        assert_eq!(lyrics_line_at(&starts, 90.0), Some(2));
    }

    #[test]
    fn style_overrides_win() {
        let theme = EayTheme::light();
        let base = resolve_lyrics_view_style(&theme, LyricsViewStyle::default());
        assert_eq!(base.sung, theme.colors.text);
        let own = LyricsViewStyle {
            sung: Some(theme.colors.accent),
            ..Default::default()
        };
        assert_eq!(
            resolve_lyrics_view_style(&theme, own).sung,
            theme.colors.accent
        );
    }

    #[test]
    fn no_lines_build() {
        let mut arena = UiArena::default();
        let none: [(f32, &str); 0] = [];
        LyricsView::new(none, 3.0).build(&mut arena, &EayTheme::dark());
    }
}
