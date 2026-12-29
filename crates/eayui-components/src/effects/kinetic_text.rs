//! [`KineticText`]: a headline whose letters keep moving in a loop.

use eayui_core::{
    AccessRole, Accessible, EayTheme, FontWeight, NodeId, Rgba, UiArena, div, text_no_wrap,
    text_weighted,
};
use std::f32::consts::{PI, TAU};
use unicode_segmentation::UnicodeSegmentation;

/// The loop every letter of a [`KineticText`] follows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum KineticMotion {
    /// Letters rise and fall along a travelling sine wave.
    #[default]
    Wave,
    /// Letters hop one after another, then rest.
    Bounce,
    /// Letters rock left and right like pendulums.
    Swing,
    /// A swell in size runs through the text.
    Pulse,
    /// Letters jitter nervously in place.
    Shake,
}

/// Where one letter of a [`KineticText`] is at a moment of its loop.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KineticPose {
    /// Horizontal shift in logical pixels.
    pub x: f32,
    /// Vertical shift in logical pixels; negative is up.
    pub y: f32,
    /// Clockwise turn in degrees.
    pub rotation: f32,
    /// Scale around the letter's centre.
    pub scale: f32,
    /// How far the letter is into its motion, `0..=1`. Drives the highlight colour.
    pub energy: f32,
}

impl KineticPose {
    /// A letter at rest.
    pub const REST: Self = Self {
        x: 0.0,
        y: 0.0,
        rotation: 0.0,
        scale: 1.0,
        energy: 0.0,
    };
}

/// Pose of letter `index` at loop `phase` (`0..1`). `reach` is the distance in logical
/// pixels that counts as full strength, and `lag` is the share of a loop by which each
/// letter trails the one before it.
#[must_use]
pub fn kinetic_pose(
    motion: KineticMotion,
    index: usize,
    phase: f32,
    lag: f32,
    reach: f32,
) -> KineticPose {
    let t = (phase - index as f32 * lag).rem_euclid(1.0);
    let wave = (t * TAU).sin();
    let rest = KineticPose::REST;
    match motion {
        KineticMotion::Wave => KineticPose {
            y: -wave * reach,
            energy: (wave + 1.0) * 0.5,
            ..rest
        },
        KineticMotion::Bounce => {
            // Hop during the first 40% of the loop, rest for the remainder.
            let hop = (t / 0.4).min(1.0);
            let lift = (hop * PI).sin().max(0.0);
            KineticPose {
                y: -lift * reach * 1.4,
                energy: lift,
                ..rest
            }
        }
        KineticMotion::Swing => KineticPose {
            x: wave * reach * 0.25,
            rotation: wave * reach * 2.0,
            energy: wave.abs(),
            ..rest
        },
        KineticMotion::Pulse => {
            let swell = wave.max(0.0).powi(2);
            KineticPose {
                scale: 1.0 + swell * (reach / 20.0).min(1.0),
                energy: swell,
                ..rest
            }
        }
        KineticMotion::Shake => {
            // Whole numbers of cycles keep the loop seamless.
            let seed = index as f32 * 2.399;
            let a = (phase * TAU * 3.0 + seed).sin();
            let b = (phase * TAU * 5.0 + seed * 1.7).cos();
            KineticPose {
                x: a * reach * 0.3,
                y: b * reach * 0.3,
                rotation: a * b * reach,
                energy: a.abs(),
                ..rest
            }
        }
    }
}

/// Per-instance style overrides for [`KineticText`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct KineticTextStyle {
    /// Override font size.
    pub size: Option<f32>,
    /// Override text colour.
    pub color: Option<Rgba>,
    /// Colour letters take on at the peak of their motion. Off by default.
    pub highlight: Option<Rgba>,
    /// Override font weight.
    pub weight: Option<FontWeight>,
}

/// Fully resolved visual properties for [`KineticText`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedKineticTextStyle {
    /// Font size.
    pub size: f32,
    /// Text colour at rest.
    pub color: Rgba,
    /// Text colour at the peak of the motion.
    pub highlight: Rgba,
    /// Font weight.
    pub weight: FontWeight,
    /// Space between words.
    pub word_gap: f32,
}

/// Pure style-resolution function for [`KineticText`].
#[must_use]
pub fn resolve_kinetic_text_style(
    theme: &EayTheme,
    overrides: KineticTextStyle,
) -> ResolvedKineticTextStyle {
    let size = overrides.size.unwrap_or(theme.type_scale.title).max(1.0);
    let color = overrides.color.unwrap_or(theme.colors.text);
    ResolvedKineticTextStyle {
        size,
        color,
        highlight: overrides.highlight.unwrap_or(color),
        weight: overrides.weight.unwrap_or(theme.font.heading_weight),
        word_gap: size * 0.27,
    }
}

/// Splits `text` into words and each word into the letters a reader sees, so emoji and
/// combined characters stay whole.
pub(super) fn letter_words(text: &str) -> Vec<Vec<&str>> {
    text.split_whitespace()
        .map(|word| word.graphemes(true).collect())
        .collect()
}

/// Text whose letters move in an endless loop: a wave, a hop, a swing, a swell or a jitter.
///
/// Only the picture of each letter moves, so the layout around the text stays still.
/// Letters are grouped by word and wrap between words. Under `UiArena::reduced_motion`
/// the text holds still.
#[derive(Debug, Clone)]
pub struct KineticText {
    text: String,
    motion: KineticMotion,
    amplitude: f32,
    period_secs: f32,
    lag: f32,
    paused: bool,
    centered: bool,
    style: KineticTextStyle,
}

impl KineticText {
    /// Creates moving text with the default [`KineticMotion::Wave`].
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            motion: KineticMotion::Wave,
            amplitude: 1.0,
            period_secs: 1.6,
            lag: 0.08,
            paused: false,
            centered: false,
            style: KineticTextStyle::default(),
        }
    }

    /// The loop each letter follows (default [`KineticMotion::Wave`]).
    #[must_use]
    pub const fn motion(mut self, motion: KineticMotion) -> Self {
        self.motion = motion;
        self
    }

    /// Strength of the motion as a multiple of the default (`1.0`).
    #[must_use]
    pub const fn amplitude(mut self, amplitude: f32) -> Self {
        self.amplitude = amplitude;
        self
    }

    /// Length of one loop in seconds (default `1.6`).
    #[must_use]
    pub const fn period_secs(mut self, secs: f32) -> Self {
        self.period_secs = secs;
        self
    }

    /// Share of a loop by which each letter trails the one before it (default `0.08`).
    /// `0` moves every letter together.
    #[must_use]
    pub const fn lag(mut self, lag: f32) -> Self {
        self.lag = lag;
        self
    }

    /// Holds the letters at rest.
    #[must_use]
    pub const fn paused(mut self, paused: bool) -> Self {
        self.paused = paused;
        self
    }

    /// Centres the lines instead of starting them at the left edge.
    #[must_use]
    pub const fn centered(mut self, centered: bool) -> Self {
        self.centered = centered;
        self
    }

    /// Font size (default `theme.type_scale.title`).
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.style.size = Some(size);
        self
    }

    /// Text colour (default `theme.colors.text`).
    #[must_use]
    pub const fn color(mut self, color: Rgba) -> Self {
        self.style.color = Some(color);
        self
    }

    /// Colour the letters take on at the peak of their motion.
    #[must_use]
    pub const fn highlight(mut self, color: Rgba) -> Self {
        self.style.highlight = Some(color);
        self
    }

    /// Font weight (default `theme.font.heading_weight`).
    #[must_use]
    pub const fn weight(mut self, weight: FontWeight) -> Self {
        self.style.weight = Some(weight);
        self
    }

    /// Replaces every style override, including those set by [`Self::size`] and the like.
    #[must_use]
    pub const fn style(mut self, style: KineticTextStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the wrapping row of moving letters into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_kinetic_text_style(theme, self.style);
        let moving = !self.paused && !arena.reduced_motion && self.amplitude > 0.0;
        let phase = moving.then(|| arena.loop_phase(self.period_secs));
        let reach = s.size * 0.2 * self.amplitude.max(0.0);

        let mut index = 0;
        let mut words = Vec::new();
        for word in letter_words(&self.text) {
            let mut letters = Vec::with_capacity(word.len());
            for letter in word {
                let pose = phase.map_or(KineticPose::REST, |phase| {
                    kinetic_pose(self.motion, index, phase, self.lag, reach)
                });
                index += 1;
                let color = s.color.lerp(s.highlight, pose.energy);
                let glyph = text_weighted(arena, letter, color, s.size, s.weight);
                let glyph = text_no_wrap(arena, glyph);
                letters.push(
                    div()
                        .row()
                        .shrink_0()
                        .translate(pose.x, pose.y)
                        .rotate(pose.rotation)
                        .scale(pose.scale)
                        .child(glyph)
                        .build(arena),
                );
            }
            words.push(div().row().shrink_0().children(letters).build(arena));
        }

        let mut row = div()
            .row()
            .wrap()
            .gap(s.word_gap)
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

    const ALL: [KineticMotion; 5] = [
        KineticMotion::Wave,
        KineticMotion::Bounce,
        KineticMotion::Swing,
        KineticMotion::Pulse,
        KineticMotion::Shake,
    ];

    #[test]
    fn kinetic_style_should_follow_the_theme_and_overrides() {
        let theme = EayTheme::dark();
        let s = resolve_kinetic_text_style(&theme, KineticTextStyle::default());
        assert_eq!(s.size, theme.type_scale.title);
        assert_eq!(
            (s.color, s.highlight),
            (theme.colors.text, theme.colors.text)
        );
        let s = resolve_kinetic_text_style(
            &theme,
            KineticTextStyle {
                size: Some(40.0),
                highlight: Some(theme.colors.accent),
                ..Default::default()
            },
        );
        assert_eq!((s.size, s.highlight), (40.0, theme.colors.accent));
    }

    #[test]
    fn every_motion_should_loop_without_a_jump() {
        for motion in ALL {
            let a = kinetic_pose(motion, 3, 0.0, 0.08, 6.0);
            let b = kinetic_pose(motion, 3, 1.0, 0.08, 6.0);
            assert!((a.x - b.x).abs() < 1e-3 && (a.y - b.y).abs() < 1e-3);
            assert!((a.rotation - b.rotation).abs() < 1e-2);
            assert!((0.0..=1.0).contains(&a.energy));
            assert_ne!(a, kinetic_pose(motion, 4, 0.5, 0.08, 6.0), "{motion:?}");
        }
        // A quarter into the loop the first letter is at the top of the wave.
        assert!((kinetic_pose(KineticMotion::Wave, 0, 0.25, 0.1, 6.0).y + 6.0).abs() < 1e-4);
    }

    #[test]
    fn kinetic_text_should_move_letters_and_rest_under_reduced_motion() {
        let theme = EayTheme::dark();
        let mut arena = UiArena::default();
        arena.elapsed_secs = 0.4;
        let lift = |arena: &mut UiArena, paused| {
            arena.clear();
            let row = KineticText::new("Go on")
                .paused(paused)
                .build(arena, &theme);
            assert_eq!(arena.nodes[row].children.len(), 2);
            let word = arena.nodes[row].children[0];
            arena.nodes[arena.nodes[word].children[0]].style.translate_y
        };
        assert!(lift(&mut arena, false) < -1.0);
        assert!(arena.wants_continuous_frame);
        assert_eq!(lift(&mut arena, true), 0.0);
        arena.reduced_motion = true;
        assert_eq!(lift(&mut arena, false), 0.0);
    }

    #[test]
    fn letter_words_should_keep_combined_characters_whole() {
        assert_eq!(
            letter_words("e\u{301}a b"),
            [vec!["e\u{301}", "a"], vec!["b"]]
        );
    }
}
