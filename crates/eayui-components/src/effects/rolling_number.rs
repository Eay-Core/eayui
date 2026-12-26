//! [`RollingNumber`]: an odometer whose digits roll to each new value.

use crate::format_number;
use eayui_core::{
    AccessRole, Accessible, EayTheme, FontWeight, NodeId, Rgba, Spring, UiArena, div, text_weighted,
};

const ROLL_KEY: u64 = 0x524F_4C4C_0000_0000;

/// Which two digits a rolling column shows at spring position `pos`, and how
/// far it is between them: `(showing, arriving, fraction)`.
///
/// `pos` counts digits without wrapping, so `9.5` is halfway from `9` to `0`.
#[must_use]
pub fn rolling_digit(pos: f32) -> (u8, u8, f32) {
    let wrapped = pos.rem_euclid(10.0);
    let low = wrapped.floor().min(9.0);
    let showing = low as u8;
    (showing, (showing + 1) % 10, wrapped - low)
}

/// How many digits a column must roll to get from `from` to `to`: forward
/// (positive) when the number went up, backward when it went down, never the
/// long way round.
#[must_use]
pub fn rolling_step(from: u8, to: u8, rising: bool) -> f32 {
    let (from, to) = (i16::from(from % 10), i16::from(to % 10));
    if rising {
        f32::from((to - from).rem_euclid(10))
    } else {
        -f32::from((from - to).rem_euclid(10))
    }
}

/// Width of one digit slot as a share of the font size: the advance of the
/// widest digit ("0") in the bundled Geist face at `weight`, rounded up.
#[must_use]
pub const fn digit_slot_ratio(weight: FontWeight) -> f32 {
    match weight {
        FontWeight::Regular => 0.67,
        FontWeight::Medium => 0.68,
        FontWeight::SemiBold => 0.69,
        _ => 0.70,
    }
}

/// A number whose digits roll like an odometer whenever the value changes.
///
/// Each digit sits in its own fixed-width slot, so the number never jitters
/// sideways while it counts. Digits roll up when the value rises and down when
/// it falls. Under `UiArena::reduced_motion` the new value is shown at once.
#[derive(Debug, Clone)]
pub struct RollingNumber {
    key: u64,
    value: f64,
    decimals: u8,
    grouping: bool,
    prefix: String,
    suffix: String,
    size: Option<f32>,
    color: Option<Rgba>,
    weight: Option<FontWeight>,
    spring: Spring,
    roll_in: bool,
    digit_width: Option<f32>,
}

impl RollingNumber {
    /// Creates the counter; `key` must be stable and unique on screen.
    #[must_use]
    pub fn new(key: u64, value: f64) -> Self {
        Self {
            key,
            value,
            decimals: 0,
            grouping: true,
            prefix: String::new(),
            suffix: String::new(),
            size: None,
            color: None,
            weight: None,
            spring: Spring::SMOOTH,
            roll_in: false,
            digit_width: None,
        }
    }

    /// Fixed number of decimal places (default `0`).
    #[must_use]
    pub const fn decimals(mut self, decimals: u8) -> Self {
        self.decimals = decimals;
        self
    }

    /// Whether to insert thousands separators (default `true`).
    #[must_use]
    pub const fn grouping(mut self, grouping: bool) -> Self {
        self.grouping = grouping;
        self
    }

    /// Text shown before the number, such as `"$"`.
    #[must_use]
    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = prefix.into();
        self
    }

    /// Text shown after the number, such as `"%"`.
    #[must_use]
    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = suffix.into();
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

    /// Spring that rolls the digits (default [`Spring::SMOOTH`]).
    #[must_use]
    pub const fn spring(mut self, spring: Spring) -> Self {
        self.spring = spring;
        self
    }

    /// Rolls every digit up from zero the first time the number appears.
    #[must_use]
    pub const fn roll_in(mut self, roll_in: bool) -> Self {
        self.roll_in = roll_in;
        self
    }

    /// Width of each digit slot in logical pixels. The default fits the bundled
    /// Geist face; set it when the theme uses a wider custom font.
    #[must_use]
    pub const fn digit_width(mut self, width: f32) -> Self {
        self.digit_width = Some(width);
        self
    }

    /// Emits the row of digit slots into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let color = self.color.unwrap_or(theme.colors.text);
        let size = self.size.unwrap_or(theme.type_scale.title);
        let weight = self.weight.unwrap_or(theme.font.heading_weight);
        let slot_w = self
            .digit_width
            .unwrap_or_else(|| (size * digit_slot_ratio(weight)).ceil());
        // Exactly one text line, as the text engine measures it.
        let slot_h = (size * theme.font.line_height.clamp(0.8, 3.0)).ceil();
        let base = ROLL_KEY ^ self.key.wrapping_mul(8191);
        let value = if self.value.is_finite() {
            self.value
        } else {
            0.0
        };
        let shown = format_number(value, self.decimals, self.grouping);
        let digits = shown.bytes().filter(u8::is_ascii_digit).count();

        // Direction of travel, and the places the previous value had that this one lacks.
        let previous = arena
            .transition_keys
            .insert(base, value.to_bits())
            .map(f64::from_bits);
        // Digits count magnitude, so a falling negative number still rolls forward.
        let rising = previous.is_none_or(|p| value.abs() >= p.abs());
        if let Some(p) = previous {
            let before = format_number(p, self.decimals, self.grouping);
            for gone in digits..before.bytes().filter(u8::is_ascii_digit).count() {
                arena.spring_values.remove(&(base ^ (gone as u64 + 1)));
            }
        }

        let whole = format!("{}{shown}{}", self.prefix, self.suffix);
        let label = |arena: &mut UiArena, s: String| text_weighted(arena, s, color, size, weight);
        let mut kids = Vec::with_capacity(shown.len() + 2);
        if !self.prefix.is_empty() {
            kids.push(label(arena, self.prefix));
        }
        let mut place = digits;
        for ch in shown.chars() {
            let Some(digit) = ch.to_digit(10) else {
                kids.push(label(arena, ch.to_string()));
                continue;
            };
            place -= 1;
            let digit = digit as u8;
            let key = base ^ (place as u64 + 1);
            // A place that is new on screen rolls up from zero when the number grew
            // into it (or on first paint with `roll_in`); otherwise it just appears.
            // An unchanged number whose springs were swept while off screen stays put.
            let from_zero = previous.map_or(self.roll_in, |p| rising && p != value);
            let start = if from_zero { 0.0 } else { f32::from(digit) };
            let entry = arena
                .spring_values
                .entry(key)
                .or_insert((start, 0.0, start));
            // Roll the short way in the direction the number moved, then fold the
            // position back into one turn so it never grows without bound.
            let from = entry.2.round().rem_euclid(10.0) as u8;
            let target = entry.2.round() + rolling_step(from, digit, rising);
            let turns = (target / 10.0).floor() * 10.0;
            entry.0 -= turns;
            entry.2 = target - turns;
            if arena.reduced_motion {
                (entry.0, entry.1) = (entry.2, 0.0);
            }
            let (pos, target) = (entry.0, entry.2);
            // Also marks the key as used, so the idle sweep keeps it.
            arena.animate_spring_with(key, target, self.spring);

            let (showing, arriving, frac) = rolling_digit(pos);
            let mut faces = Vec::with_capacity(2);
            for (face, offset) in [(showing, -frac), (arriving, 1.0 - frac)] {
                if offset.abs() > 0.99 {
                    continue;
                }
                let glyph = label(arena, face.to_string());
                faces.push(
                    div()
                        .absolute()
                        .inset_all(0.0)
                        .row()
                        .items_center()
                        .justify_center()
                        .translate(0.0, offset * slot_h)
                        .opacity(1.0 - offset.abs())
                        .child(glyph)
                        .build(arena),
                );
            }
            kids.push(
                div()
                    .w(slot_w)
                    .h(slot_h)
                    .shrink_0()
                    .clip()
                    .children(faces)
                    .build(arena),
            );
        }
        if !self.suffix.is_empty() {
            kids.push(label(arena, self.suffix));
        }
        div()
            .row()
            .items_center()
            .shrink_0()
            .accessible(Accessible::new(AccessRole::Label, whole))
            .children(kids)
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rolling_digit_should_wrap_from_nine_to_zero() {
        assert_eq!(rolling_digit(3.0), (3, 4, 0.0));
        let (showing, arriving, frac) = rolling_digit(9.5);
        assert_eq!((showing, arriving), (9, 0));
        assert!((frac - 0.5).abs() < 1e-5);
        assert_eq!(rolling_digit(-1.0), (9, 0, 0.0));
        assert_eq!(rolling_digit(10.0), (0, 1, 0.0));
    }

    #[test]
    fn rolling_step_should_follow_the_direction_of_the_change() {
        // 9 -> 0 while counting up is one step forward, not nine back.
        assert_eq!(rolling_step(9, 0, true), 1.0);
        assert_eq!(rolling_step(0, 9, false), -1.0);
        assert_eq!(rolling_step(2, 7, true), 5.0);
        assert_eq!(rolling_step(2, 7, false), -5.0);
        assert_eq!(rolling_step(4, 4, true), 0.0);
        assert_eq!(rolling_step(4, 4, false), 0.0);
    }

    /// Builds one frame and returns the number of faces drawn in each digit slot.
    fn faces(arena: &mut UiArena, value: f64) -> Vec<usize> {
        let theme = EayTheme::dark();
        arena.clear();
        let row = RollingNumber::new(7, value).build(arena, &theme);
        arena.nodes[row]
            .children
            .iter()
            .filter(|k| arena.nodes[**k].style.clip)
            .map(|k| arena.nodes[*k].children.len())
            .collect()
    }

    #[test]
    fn rolling_number_should_roll_only_the_digits_that_changed() {
        let mut arena = UiArena::default();
        // First paint is already settled: one face per digit, separator not a slot.
        assert_eq!(faces(&mut arena, 1299.0), [1, 1, 1, 1]);
        faces(&mut arena, 1300.0);
        for _ in 0..6 {
            arena.step_animations(1.0 / 60.0);
        }
        // 1,299 -> 1,300: the thousands digit stays put, the rest roll forward.
        assert_eq!(faces(&mut arena, 1300.0), [1, 2, 2, 2]);
        for _ in 0..240 {
            arena.step_animations(1.0 / 60.0);
        }
        assert_eq!(faces(&mut arena, 1300.0), [1, 1, 1, 1]);
        // Rolling past nine folds back into one turn instead of drifting upward.
        let ones = ROLL_KEY ^ 7_u64.wrapping_mul(8191) ^ 1;
        assert_eq!(arena.spring_values[&ones].2, 0.0);
    }

    #[test]
    fn an_unchanged_number_stays_still_while_frames_are_drawn_and_after_a_long_absence() {
        let mut arena = UiArena::default();
        faces(&mut arena, 147.0);
        for _ in 0..180 {
            arena.elapsed_secs += 1.0 / 60.0;
            arena.step_animations(1.0 / 60.0);
            assert_eq!(faces(&mut arena, 147.0), [1, 1, 1]);
        }
        let ones = ROLL_KEY ^ 7_u64.wrapping_mul(8191) ^ 1;
        arena.elapsed_secs += eayui_core::WIDGET_STATE_IDLE_SECS + 2.0;
        arena.clear();
        assert!(!arena.spring_values.contains_key(&ones), "swept off screen");
        faces(&mut arena, 147.0);
        assert_eq!(arena.spring_values[&ones].0, 7.0);
    }

    #[test]
    fn rolling_number_should_forget_places_that_disappear() {
        let mut arena = UiArena::default();
        faces(&mut arena, 100.0);
        assert_eq!(faces(&mut arena, 99.0).len(), 2);
        let hundreds = ROLL_KEY ^ 7_u64.wrapping_mul(8191) ^ 3;
        assert!(!arena.spring_values.contains_key(&hundreds));
    }
}
