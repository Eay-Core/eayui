//! [`TextReveal`]: a headline that assembles itself word by word or letter by letter.

use crate::{Animate, AnimatePreset};
use eayui_core::{
    AccessRole, Accessible, Easing, EayTheme, FontWeight, NodeId, Rgba, UiArena, div, text_no_wrap,
    text_weighted,
};

const REVEAL_KEY: u64 = 0x5245_5645_0000_0000;

/// The piece of text a [`TextReveal`] animates on its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RevealUnit {
    /// Whole words arrive one after another (headlines, hero copy).
    #[default]
    Word,
    /// Single letters arrive one after another (short titles, logos).
    Char,
}

/// Splits `text` into words, and each word into the pieces that animate
/// separately: the word itself for [`RevealUnit::Word`], its letters for
/// [`RevealUnit::Char`]. Letters stay grouped so a word never wraps in the middle.
#[must_use]
pub fn reveal_units(text: &str, unit: RevealUnit) -> Vec<Vec<String>> {
    text.split_whitespace()
        .map(|word| match unit {
            RevealUnit::Word => vec![word.to_owned()],
            RevealUnit::Char => word.chars().map(String::from).collect(),
        })
        .collect()
}

/// Text that reveals itself in a staggered sweep when it first appears.
///
/// Each word (or letter) fades and slides into place a moment after the one
/// before it. The entrance plays once per `key`; change the key to replay it.
/// Under `UiArena::reduced_motion` the text is simply shown.
#[derive(Debug, Clone)]
pub struct TextReveal {
    key: u64,
    text: String,
    unit: RevealUnit,
    preset: AnimatePreset,
    easing: Easing,
    stagger_ms: Option<u32>,
    duration_ms: Option<u32>,
    delay_ms: u32,
    size: Option<f32>,
    color: Option<Rgba>,
    weight: Option<FontWeight>,
    centered: bool,
    on_view: bool,
}

impl TextReveal {
    /// Creates the reveal; `key` must be stable and unique on screen.
    #[must_use]
    pub fn new(key: u64, text: impl Into<String>) -> Self {
        Self {
            key,
            text: text.into(),
            unit: RevealUnit::Word,
            preset: AnimatePreset::SlideUp,
            easing: Easing::EaseOutQuart,
            stagger_ms: None,
            duration_ms: None,
            delay_ms: 0,
            size: None,
            color: None,
            weight: None,
            centered: false,
            on_view: false,
        }
    }

    /// Animates whole words (default) or single letters.
    #[must_use]
    pub const fn by(mut self, unit: RevealUnit) -> Self {
        self.unit = unit;
        self
    }

    /// Entrance motion of each piece (default [`AnimatePreset::SlideUp`]).
    #[must_use]
    pub const fn preset(mut self, preset: AnimatePreset) -> Self {
        self.preset = preset;
        self
    }

    /// Timing curve of each piece (default [`Easing::EaseOutQuart`]).
    #[must_use]
    pub const fn easing(mut self, easing: Easing) -> Self {
        self.easing = easing;
        self
    }

    /// Gap between consecutive pieces in milliseconds (default `60` for words, `22` for letters).
    #[must_use]
    pub const fn stagger_ms(mut self, ms: u32) -> Self {
        self.stagger_ms = Some(ms);
        self
    }

    /// Duration of each piece's entrance (default `theme.motion.slow_ms`).
    #[must_use]
    pub const fn duration_ms(mut self, ms: u32) -> Self {
        self.duration_ms = Some(ms);
        self
    }

    /// Wait before the first piece starts, in milliseconds (default `0`).
    #[must_use]
    pub const fn delay_ms(mut self, ms: u32) -> Self {
        self.delay_ms = ms;
        self
    }

    /// Font size (default `theme.type_scale.title`).
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = Some(size);
        self
    }

    /// Text colour (default `theme.colors.text`).
    #[must_use]
    pub const fn color(mut self, color: Rgba) -> Self {
        self.color = Some(color);
        self
    }

    /// Font weight (default `theme.font.heading_weight`).
    #[must_use]
    pub const fn weight(mut self, weight: FontWeight) -> Self {
        self.weight = Some(weight);
        self
    }

    /// Centres the lines instead of starting them at the left edge.
    #[must_use]
    pub const fn centered(mut self, centered: bool) -> Self {
        self.centered = centered;
        self
    }

    /// Holds the reveal until the text scrolls into view.
    #[must_use]
    pub const fn on_view(mut self, on_view: bool) -> Self {
        self.on_view = on_view;
        self
    }

    /// Emits the wrapping row of animated words into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let color = self.color.unwrap_or(theme.colors.text);
        let size = self.size.unwrap_or(theme.type_scale.title);
        let weight = self.weight.unwrap_or(theme.font.heading_weight);
        let duration = self.duration_ms.unwrap_or(theme.motion.slow_ms);
        let stagger = self.stagger_ms.unwrap_or(match self.unit {
            RevealUnit::Word => 60,
            RevealUnit::Char => 22,
        });
        let base = REVEAL_KEY ^ self.key.wrapping_mul(8191);

        let mut index = 0_u32;
        let mut words = Vec::new();
        for word in reveal_units(&self.text, self.unit) {
            let mut pieces = Vec::with_capacity(word.len());
            for piece in word {
                let label = text_weighted(arena, piece, color, size, weight);
                let label = text_no_wrap(arena, label);
                pieces.push(
                    Animate::new(base ^ u64::from(index), label)
                        .preset(self.preset)
                        .easing(self.easing)
                        .distance((size * 0.5).max(6.0))
                        .delay_ms(self.delay_ms.saturating_add(stagger.saturating_mul(index)))
                        .duration_ms(duration)
                        .on_view(self.on_view)
                        .build(arena),
                );
                index += 1;
            }
            words.push(div().row().shrink_0().children(pieces).build(arena));
        }

        // The gap stands in for the space character between words.
        let mut row = div()
            .row()
            .wrap()
            .gap(size * 0.27)
            .accessible(Accessible::new(AccessRole::Label, self.text))
            .children(words);
        if self.centered {
            row = row.w_full().justify_center();
        }
        row.build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reveal_units_should_keep_letters_grouped_by_word() {
        assert_eq!(
            reveal_units("Ship  it", RevealUnit::Word),
            vec![vec!["Ship".to_owned()], vec!["it".to_owned()]]
        );
        let letters = reveal_units("Ship it", RevealUnit::Char);
        assert_eq!(letters.len(), 2);
        assert_eq!(letters[0], ["S", "h", "i", "p"]);
        assert!(reveal_units("   ", RevealUnit::Char).is_empty());
    }

    #[test]
    fn text_reveal_should_stagger_pieces_and_show_everything_under_reduced_motion() {
        let theme = EayTheme::dark();
        let mut arena = UiArena::default();
        let build = |arena: &mut UiArena| {
            arena.clear();
            let row = TextReveal::new(1, "Fast by default")
                .stagger_ms(100)
                .build(arena, &theme);
            // Opacity of each word's animated wrapper.
            arena.nodes[row]
                .children
                .iter()
                .map(|w| arena.nodes[arena.nodes[*w].children[0]].style.opacity)
                .collect::<Vec<_>>()
        };
        assert_eq!(build(&mut arena), [0.0, 0.0, 0.0]);
        assert!(arena.wants_smooth_frame);
        arena.elapsed_secs = 0.15;
        let mid = build(&mut arena);
        assert!(mid[0] > mid[1] && mid[1] > 0.0 && mid[2] == 0.0, "{mid:?}");
        arena.reduced_motion = true;
        assert_eq!(build(&mut arena), [1.0, 1.0, 1.0]);
    }
}
