//! [`ScrambleText`]: text that decodes itself out of random characters.

use super::kinetic_text::letter_words;
use eayui_core::{
    AccessRole, Accessible, EayTheme, FontFamily, FontWeight, NodeId, Rgba, UiArena, div,
    text_no_wrap, text_with_family,
};
use std::hash::{DefaultHasher, Hash, Hasher};
use unicode_segmentation::UnicodeSegmentation;

const SCRAMBLE_KEY: u64 = 0x5343_524D_0000_0000;
const GLYPHS: &str = "ABCDEFGHJKLMNPQRSTUVWXYZ0123456789#%&*+=?<>/";
/// Share of the run each letter spends scrambling before it settles.
const WINDOW: f32 = 0.2;
/// New random characters per second.
const FLICKER: f32 = 24.0;

/// The order in which the letters of a [`ScrambleText`] settle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScrambleOrder {
    /// From the first letter to the last.
    #[default]
    Forward,
    /// From the last letter to the first.
    Backward,
    /// From the middle out to both ends.
    Center,
    /// In a scattered order.
    Random,
}

fn mix(mut v: u64) -> u64 {
    v = (v ^ (v >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    v = (v ^ (v >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    v ^ (v >> 31)
}

/// Whether letter `index` of `count` has settled at `progress` (`0..=1`).
#[must_use]
pub fn scramble_settled(order: ScrambleOrder, index: usize, count: usize, progress: f32) -> bool {
    if progress >= 1.0 {
        return true;
    }
    let last = count.saturating_sub(1).max(1) as f32;
    let at = (index as f32 / last).clamp(0.0, 1.0);
    let turn = match order {
        ScrambleOrder::Forward => at,
        ScrambleOrder::Backward => 1.0 - at,
        ScrambleOrder::Center => (at - 0.5).abs() * 2.0,
        ScrambleOrder::Random => (mix(index as u64 + 1) % 1000) as f32 / 999.0,
    };
    progress >= WINDOW + turn * (1.0 - WINDOW)
}

/// Per-instance style overrides for [`ScrambleText`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ScrambleTextStyle {
    /// Override font size.
    pub size: Option<f32>,
    /// Override colour of settled letters.
    pub color: Option<Rgba>,
    /// Override colour of letters that are still scrambling.
    pub noise: Option<Rgba>,
    /// Override font weight.
    pub weight: Option<FontWeight>,
}

/// Fully resolved visual properties for [`ScrambleText`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedScrambleTextStyle {
    /// Font size.
    pub size: f32,
    /// Colour of settled letters.
    pub color: Rgba,
    /// Colour of letters that are still scrambling.
    pub noise: Rgba,
    /// Font weight.
    pub weight: FontWeight,
    /// Font family.
    pub family: FontFamily,
    /// Space between words.
    pub word_gap: f32,
}

/// Pure style-resolution function for [`ScrambleText`].
#[must_use]
pub fn resolve_scramble_text_style(
    theme: &EayTheme,
    mono: bool,
    overrides: ScrambleTextStyle,
) -> ResolvedScrambleTextStyle {
    let size = overrides.size.unwrap_or(theme.type_scale.heading).max(1.0);
    let (family, gap) = if mono {
        (FontFamily::Mono, 0.6)
    } else {
        (FontFamily::Sans, 0.27)
    };
    ResolvedScrambleTextStyle {
        size,
        color: overrides.color.unwrap_or(theme.colors.text),
        noise: overrides.noise.unwrap_or(theme.colors.text_muted),
        weight: overrides.weight.unwrap_or(FontWeight::Medium),
        family,
        word_gap: size * gap,
    }
}

/// Text that appears as flickering random characters and settles, letter by letter, into
/// the real words.
///
/// It plays when it first appears, whenever the text changes, and whenever the value given
/// to [`Self::replay`] changes. Each letter keeps the width of its real character, so the
/// layout does not jitter. Under `UiArena::reduced_motion` the text is simply shown.
#[derive(Debug, Clone)]
pub struct ScrambleText {
    key: u64,
    text: String,
    order: ScrambleOrder,
    glyphs: String,
    duration_ms: u32,
    delay_ms: u32,
    replay: u64,
    on_hover: bool,
    mono: bool,
    centered: bool,
    style: ScrambleTextStyle,
}

impl ScrambleText {
    /// Creates the text; `key` must be stable and unique on screen.
    #[must_use]
    pub fn new(key: u64, text: impl Into<String>) -> Self {
        Self {
            key,
            text: text.into(),
            order: ScrambleOrder::Forward,
            glyphs: GLYPHS.to_owned(),
            duration_ms: 1100,
            delay_ms: 0,
            replay: 0,
            on_hover: false,
            mono: true,
            centered: false,
            style: ScrambleTextStyle::default(),
        }
    }

    /// Order in which letters settle (default [`ScrambleOrder::Forward`]).
    #[must_use]
    pub const fn order(mut self, order: ScrambleOrder) -> Self {
        self.order = order;
        self
    }

    /// Characters shown while scrambling (default capitals, digits and symbols).
    #[must_use]
    pub fn glyphs(mut self, glyphs: impl Into<String>) -> Self {
        let glyphs = glyphs.into();
        if !glyphs.is_empty() {
            self.glyphs = glyphs;
        }
        self
    }

    /// Length of the whole run in milliseconds (default `1100`).
    #[must_use]
    pub const fn duration_ms(mut self, ms: u32) -> Self {
        self.duration_ms = ms;
        self
    }

    /// Time spent scrambling before the run starts, in milliseconds (default `0`).
    #[must_use]
    pub const fn delay_ms(mut self, ms: u32) -> Self {
        self.delay_ms = ms;
        self
    }

    /// Plays again whenever `run` changes, for example a counter behind a button.
    #[must_use]
    pub const fn replay(mut self, run: u64) -> Self {
        self.replay = run;
        self
    }

    /// Plays again each time the pointer enters the text.
    #[must_use]
    pub const fn on_hover(mut self, on_hover: bool) -> Self {
        self.on_hover = on_hover;
        self
    }

    /// Uses the monospace font (default `true`) or the interface font.
    #[must_use]
    pub const fn mono(mut self, mono: bool) -> Self {
        self.mono = mono;
        self
    }

    /// Centres the lines instead of starting them at the left edge.
    #[must_use]
    pub const fn centered(mut self, centered: bool) -> Self {
        self.centered = centered;
        self
    }

    /// Font size (default `theme.type_scale.heading`).
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.style.size = Some(size);
        self
    }

    /// Colour of settled letters (default `theme.colors.text`).
    #[must_use]
    pub const fn color(mut self, color: Rgba) -> Self {
        self.style.color = Some(color);
        self
    }

    /// Colour of scrambling letters (default `theme.colors.text_muted`).
    #[must_use]
    pub const fn noise(mut self, color: Rgba) -> Self {
        self.style.noise = Some(color);
        self
    }

    /// Font weight (default [`FontWeight::Medium`]).
    #[must_use]
    pub const fn weight(mut self, weight: FontWeight) -> Self {
        self.style.weight = Some(weight);
        self
    }

    /// Replaces every style override, including those set by [`Self::size`] and the like.
    #[must_use]
    pub const fn style(mut self, style: ScrambleTextStyle) -> Self {
        self.style = style;
        self
    }

    /// Progress `0..=1` of the current run, restarting it when something asks for that.
    fn progress(&self, arena: &mut UiArena, key: u64) -> f32 {
        let mut hasher = DefaultHasher::new();
        (&self.text, self.replay).hash(&mut hasher);
        let stamp = hasher.finish();
        let mut restart = arena
            .transition_keys
            .insert(key, stamp)
            .is_some_and(|seen| seen != stamp);
        if self.on_hover {
            let inside = usize::from(arena.pointer_in(key).is_some());
            restart |= inside == 1 && arena.last_hover_index(key) != Some(1);
            arena.set_last_hover_index(key, inside);
        }
        if restart {
            arena.stagger_starts.insert(key, arena.elapsed_secs);
        }
        let secs = |ms: u32| ms as f32 / 1000.0;
        let progress = arena.stagger_progress(key, secs(self.delay_ms), secs(self.duration_ms));
        // Letters flicker through the delay too.
        arena.wants_smooth_frame |= progress < 1.0;
        progress
    }

    /// Emits the wrapping row of letters into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_scramble_text_style(theme, self.mono, self.style);
        let key = SCRAMBLE_KEY ^ self.key.wrapping_mul(8191);
        let progress = self.progress(arena, key);
        let tick = (arena.elapsed_secs * FLICKER) as u64;
        let noise: Vec<&str> = self.glyphs.graphemes(true).collect();
        let split = letter_words(&self.text);
        let count = split.iter().map(Vec::len).sum();

        let glyph = |arena: &mut UiArena, letter: &str, color: Rgba| {
            let node = text_with_family(arena, letter, color, s.size, s.weight, s.family);
            text_no_wrap(arena, node)
        };
        let mut index = 0;
        let mut words = Vec::with_capacity(split.len());
        for word in &split {
            let mut letters = Vec::with_capacity(word.len());
            for &letter in word {
                let mut cell = div().row().shrink_0();
                if scramble_settled(self.order, index, count, progress) {
                    cell = cell.child(glyph(arena, letter, s.color));
                } else {
                    let pick = mix(key ^ ((index as u64) << 32) ^ tick) as usize % noise.len();
                    let shown = glyph(arena, noise[pick], s.noise);
                    let over = div()
                        .absolute()
                        .inset_all(0.0)
                        .row()
                        .justify_center()
                        .child(shown)
                        .build(arena);
                    // The real letter, unseen, holds the width.
                    cell = cell
                        .child(glyph(arena, letter, s.color.with_alpha(0.0)))
                        .child(over);
                }
                letters.push(cell.build(arena));
                index += 1;
            }
            words.push(div().row().shrink_0().children(letters).build(arena));
        }

        let mut row = div()
            .row()
            .wrap()
            .gap(s.word_gap)
            .accessible(Accessible::new(AccessRole::Label, self.text.clone()))
            .children(words);
        if self.on_hover {
            row = row.track_bounds(key);
        }
        if self.centered {
            row = row.w_full().justify_center();
        }
        row.build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eayui_core::Rect;

    /// Number of letters still scrambling.
    fn unsettled(arena: &mut UiArena, text: &str, run: u64) -> usize {
        arena.clear();
        let row = ScrambleText::new(1, text)
            .replay(run)
            .on_hover(true)
            .build(arena, &EayTheme::dark());
        let children = |id: NodeId| arena.nodes[id].children.clone();
        children(row)
            .into_iter()
            .flat_map(children)
            .filter(|&cell| children(cell).len() == 2)
            .count()
    }

    #[test]
    fn scramble_style_should_follow_the_theme_and_family() {
        let theme = EayTheme::dark();
        let s = resolve_scramble_text_style(&theme, true, ScrambleTextStyle::default());
        assert_eq!(
            (s.color, s.noise),
            (theme.colors.text, theme.colors.text_muted)
        );
        assert_eq!(s.family, FontFamily::Mono);
        let over = ScrambleTextStyle {
            noise: Some(theme.colors.accent),
            ..Default::default()
        };
        let s = resolve_scramble_text_style(&theme, false, over);
        assert_eq!((s.family, s.noise), (FontFamily::Sans, theme.colors.accent));
    }

    #[test]
    fn scramble_order_should_decide_which_letter_settles_first() {
        assert!(scramble_settled(ScrambleOrder::Forward, 0, 9, 0.4));
        assert!(!scramble_settled(ScrambleOrder::Forward, 8, 9, 0.4));
        assert!(scramble_settled(ScrambleOrder::Backward, 8, 9, 0.4));
        assert!(scramble_settled(ScrambleOrder::Center, 4, 9, 0.4));
        assert!(!scramble_settled(ScrambleOrder::Center, 0, 9, 0.4));
        assert!(!scramble_settled(ScrambleOrder::Random, 0, 1, 0.0));
        assert!((0..9).all(|i| scramble_settled(ScrambleOrder::Random, i, 9, 1.0)));
    }

    #[test]
    fn scramble_text_should_replay_on_change_and_hover() {
        let mut arena = UiArena::default();
        assert_eq!(unsettled(&mut arena, "Hello you", 0), 8);
        arena.elapsed_secs = 0.7;
        assert!((1..8).contains(&unsettled(&mut arena, "Hello you", 0)));
        arena.elapsed_secs = 2.0;
        assert_eq!(unsettled(&mut arena, "Hello you", 0), 0);
        assert_eq!(unsettled(&mut arena, "Hello you", 1), 8);
        arena.elapsed_secs = 4.0;
        assert_eq!(unsettled(&mut arena, "Bye", 1), 3);
        arena.elapsed_secs = 6.0;
        assert_eq!(unsettled(&mut arena, "Bye", 1), 0);

        let bounds = Rect {
            x: 0.0,
            y: 0.0,
            width: 100.0,
            height: 30.0,
        };
        let key = SCRAMBLE_KEY ^ 1_u64.wrapping_mul(8191);
        arena.pointer.tracked_rects.insert(key, (bounds, None));
        arena.pointer.pos = Some((10.0, 10.0));
        assert_eq!(unsettled(&mut arena, "Bye", 1), 3);
        arena.elapsed_secs = 8.0;
        // Staying inside does not start it again.
        assert_eq!(unsettled(&mut arena, "Bye", 1), 0);
        arena.reduced_motion = true;
        assert_eq!(unsettled(&mut arena, "Bye", 2), 0);
    }
}
