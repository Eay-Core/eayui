//! [`SpinText`]: a ring of text that turns around a centre.

use eayui_core::{
    AccessRole, Accessible, EayTheme, FontWeight, NodeId, Rgba, UiArena, div, text_no_wrap,
    text_weighted,
};
use std::f32::consts::TAU;
use unicode_segmentation::UnicodeSegmentation;

/// Rough advance of a character in ems, enough to space letters around a ring.
fn advance(letter: &str) -> f32 {
    match letter.chars().next().unwrap_or(' ') {
        'i' | 'j' | 'l' | 'I' | '.' | ',' | ':' | ';' | '\'' | '|' | '!' => 0.3,
        ' ' | 'f' | 't' | 'r' | '(' | ')' | '•' | '·' | '-' | '/' => 0.38,
        'm' | 'w' | 'M' | 'W' | '%' | '@' => 0.9,
        c if c.is_uppercase() => 0.7,
        c if c.is_ascii() => 0.56,
        _ => 0.9,
    }
}

/// Angle in degrees, clockwise from the top, of the middle of each letter in `text`.
///
/// Letters keep their relative widths and together fill `arc` degrees. A full circle
/// starts at the top; a shorter arc is centred on the top.
#[must_use]
pub fn spin_angles(text: &str, arc: f32) -> Vec<f32> {
    let widths: Vec<f32> = text.graphemes(true).map(advance).collect();
    let total: f32 = widths.iter().sum();
    if total <= 0.0 {
        return Vec::new();
    }
    let arc = arc.clamp(1.0, 360.0);
    let mut at = if arc >= 360.0 { 0.0 } else { -arc / 2.0 };
    widths
        .into_iter()
        .map(|w| {
            let span = w / total * arc;
            at += span;
            at - span / 2.0
        })
        .collect()
}

/// Per-instance style overrides for [`SpinText`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SpinTextStyle {
    /// Override font size.
    pub size: Option<f32>,
    /// Override text colour.
    pub color: Option<Rgba>,
    /// Override font weight.
    pub weight: Option<FontWeight>,
    /// Fill of the disc behind the text. None by default.
    pub bg: Option<Rgba>,
    /// Outline of the disc behind the text. None by default.
    pub border: Option<Rgba>,
}

/// Fully resolved visual properties for [`SpinText`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedSpinTextStyle {
    /// Font size.
    pub size: f32,
    /// Text colour.
    pub color: Rgba,
    /// Font weight.
    pub weight: FontWeight,
    /// Fill of the disc.
    pub bg: Option<Rgba>,
    /// Outline of the disc.
    pub border: Option<Rgba>,
    /// Distance from the edge of the disc to the text.
    pub inset: f32,
}

/// Pure style-resolution function for [`SpinText`]. Without a size override the letters
/// are sized to fill `arc` degrees of a ring `diameter` wide.
#[must_use]
pub fn resolve_spin_text_style(
    theme: &EayTheme,
    text: &str,
    diameter: f32,
    arc: f32,
    overrides: SpinTextStyle,
) -> ResolvedSpinTextStyle {
    let inset = if overrides.bg.is_some() || overrides.border.is_some() {
        theme.space.sm
    } else {
        0.0
    };
    let ems: f32 = text.graphemes(true).map(advance).sum();
    let turn = TAU * arc.clamp(1.0, 360.0) / 360.0;
    let radius = (diameter / 2.0 - inset).max(1.0);
    // Fit along the middle of the letters with some air between them, and keep short
    // text from filling the disc.
    let fitted =
        (radius * turn / (ems.max(1.0) * 1.2 + turn * 0.7)).clamp(6.0, (diameter * 0.12).max(6.0));
    ResolvedSpinTextStyle {
        size: overrides.size.unwrap_or(fitted).max(1.0),
        color: overrides.color.unwrap_or(theme.colors.text),
        weight: overrides.weight.unwrap_or(FontWeight::SemiBold),
        bg: overrides.bg,
        border: overrides.border,
        inset,
    }
}

/// Text set around a circle that turns slowly, like a rotating badge or sticker.
///
/// An optional child stays upright in the middle. Under `UiArena::reduced_motion` the
/// ring holds still.
#[derive(Debug, Clone)]
pub struct SpinText {
    text: String,
    child: Option<NodeId>,
    diameter: f32,
    period_secs: f32,
    arc: f32,
    repeat: usize,
    reverse: bool,
    paused: bool,
    style: SpinTextStyle,
}

impl SpinText {
    /// Creates a ring of `text`. End the text with a separator such as `" • "` so the
    /// seam reads cleanly.
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            child: None,
            diameter: 160.0,
            period_secs: 14.0,
            arc: 360.0,
            repeat: 1,
            reverse: false,
            paused: false,
            style: SpinTextStyle::default(),
        }
    }

    /// Content that stays upright in the middle of the ring.
    #[must_use]
    pub const fn child(mut self, child: NodeId) -> Self {
        self.child = Some(child);
        self
    }

    /// Outer width and height in logical pixels (default `160`).
    #[must_use]
    pub const fn diameter(mut self, diameter: f32) -> Self {
        self.diameter = diameter;
        self
    }

    /// Seconds for one full turn (default `14`).
    #[must_use]
    pub const fn period_secs(mut self, secs: f32) -> Self {
        self.period_secs = secs;
        self
    }

    /// Degrees of the circle the text covers (default `360`). A shorter arc is centred
    /// on the top.
    #[must_use]
    pub const fn arc(mut self, degrees: f32) -> Self {
        self.arc = degrees;
        self
    }

    /// Writes the text `times` around the ring (default `1`, at most `12`).
    #[must_use]
    pub const fn repeat(mut self, times: usize) -> Self {
        self.repeat = times;
        self
    }

    /// Turns anticlockwise.
    #[must_use]
    pub const fn reverse(mut self, reverse: bool) -> Self {
        self.reverse = reverse;
        self
    }

    /// Holds the ring still.
    #[must_use]
    pub const fn paused(mut self, paused: bool) -> Self {
        self.paused = paused;
        self
    }

    /// Font size (default fitted to the ring).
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

    /// Font weight (default [`FontWeight::SemiBold`]).
    #[must_use]
    pub const fn weight(mut self, weight: FontWeight) -> Self {
        self.style.weight = Some(weight);
        self
    }

    /// Replaces every style override, including those set by [`Self::size`] and the like.
    #[must_use]
    pub const fn style(mut self, style: SpinTextStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the ring into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let diameter = self.diameter.max(24.0);
        let ring_text = self.text.repeat(self.repeat.clamp(1, 12));
        let s = resolve_spin_text_style(theme, &ring_text, diameter, self.arc, self.style);
        let turn = if self.paused || arena.reduced_motion {
            0.0
        } else {
            let degrees = arena.loop_phase(self.period_secs) * 360.0;
            if self.reverse { -degrees } else { degrees }
        };

        let mut spokes = Vec::new();
        for (letter, angle) in ring_text
            .graphemes(true)
            .zip(spin_angles(&ring_text, self.arc))
        {
            if letter.trim().is_empty() {
                continue;
            }
            let glyph = text_weighted(arena, letter, s.color, s.size, s.weight);
            let glyph = text_no_wrap(arena, glyph);
            // Each spoke fills the ring and turns about its centre, carrying its letter along.
            spokes.push(
                div()
                    .absolute()
                    .inset_all(0.0)
                    .col()
                    .items_center()
                    .pt(s.inset)
                    .rotate(angle)
                    .child(glyph)
                    .build(arena),
            );
        }
        let ring = div()
            .absolute()
            .inset_all(0.0)
            .rotate(turn)
            .children(spokes)
            .build(arena);

        let mut disc = div()
            .row()
            .items_center()
            .justify_center()
            .w(diameter)
            .h(diameter)
            .shrink_0()
            .rounded(diameter / 2.0)
            .accessible(Accessible::new(AccessRole::Group, self.text))
            .child(ring)
            .children(self.child);
        if let Some(bg) = s.bg {
            disc = disc.bg(bg);
        }
        if let Some(border) = s.border {
            disc = disc.border(crate::BORDER_W, border);
        }
        disc.build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spin_style_should_fit_the_text_to_the_ring() {
        let theme = EayTheme::dark();
        let plain = SpinTextStyle::default();
        let short = resolve_spin_text_style(&theme, "SPIN AROUND • ", 160.0, 360.0, plain);
        let long = resolve_spin_text_style(
            &theme,
            "SPIN AROUND • SPIN AROUND • SPIN AROUND • ",
            160.0,
            360.0,
            plain,
        );
        assert!(long.size < short.size);
        assert_eq!((short.color, short.inset), (theme.colors.text, 0.0));
        let over = SpinTextStyle {
            size: Some(11.0),
            bg: Some(theme.colors.elevated),
            ..plain
        };
        let s = resolve_spin_text_style(&theme, "SPIN", 160.0, 360.0, over);
        assert_eq!((s.size, s.inset), (11.0, theme.space.sm));
    }

    #[test]
    fn spin_angles_should_share_the_arc() {
        assert_eq!(spin_angles("OOOO", 360.0), [45.0, 135.0, 225.0, 315.0]);
        assert_eq!(spin_angles("OO", 90.0), [-22.5, 22.5]);
        assert!(spin_angles("", 360.0).is_empty());
    }

    #[test]
    fn spin_text_should_turn_and_rest_under_reduced_motion() {
        let theme = EayTheme::dark();
        let mut arena = UiArena::default();
        arena.elapsed_secs = 1.0;
        let turn = |arena: &mut UiArena, reverse| {
            arena.clear();
            let disc = SpinText::new("AB C")
                .repeat(2)
                .period_secs(4.0)
                .reverse(reverse)
                .build(arena, &theme);
            let ring = &arena.nodes[arena.nodes[disc].children[0]];
            assert_eq!(ring.children.len(), 6);
            ring.style.rotate_deg
        };
        assert!((turn(&mut arena, false) - 90.0).abs() < 1e-3);
        assert!((turn(&mut arena, true) + 90.0).abs() < 1e-3);
        arena.reduced_motion = true;
        assert_eq!(turn(&mut arena, false), 0.0);
    }
}
