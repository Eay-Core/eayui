//! [`DotMatrix`]: a series drawn as columns of small square lamps.

use std::borrow::Cow;

use eayui_core::{AccessRole, Accessible, EayTheme, GpuShape, NodeId, Rgba, UiArena, div};

/// Optional style overrides for [`DotMatrix`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DotMatrixStyle {
    /// Colour of a lit dot (default: the theme accent).
    pub lit: Option<Rgba>,
    /// Colour of an unlit dot (default: a faint `text`).
    pub track: Option<Rgba>,
    /// Colour of lit dots from [`DotMatrix::alert_from`] on (default: `warning`).
    pub alert: Option<Rgba>,
}

/// Resolved colours for [`DotMatrix`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedDotMatrixStyle {
    /// Colour of a lit dot.
    pub lit: Rgba,
    /// Colour of an unlit dot.
    pub track: Rgba,
    /// Colour of lit dots in the alert part.
    pub alert: Rgba,
}

/// Pure style resolution for [`DotMatrix`] using [`EayTheme`] tokens.
#[must_use]
pub fn resolve_dot_matrix_style(
    theme: &EayTheme,
    overrides: DotMatrixStyle,
) -> ResolvedDotMatrixStyle {
    let c = &theme.colors;
    ResolvedDotMatrixStyle {
        lit: overrides.lit.unwrap_or(c.accent),
        track: overrides.track.unwrap_or(c.text.with_alpha(0.08)),
        alert: overrides.alert.unwrap_or(c.warning),
    }
}

/// Rows `from..to` lit in a column of `rows` dots, counted from the bottom, for a band
/// between `floor` and `value` (both `0..1`).
///
/// A band above zero height always lights at least one dot, so small values stay visible.
#[must_use]
pub fn dot_band(floor: f32, value: f32, rows: usize) -> (usize, usize) {
    let clean = |v: f32| {
        if v.is_finite() {
            v.clamp(0.0, 1.0)
        } else {
            0.0
        }
    };
    let (floor, value) = (clean(floor), clean(value));
    if rows == 0 || value <= floor {
        return (0, 0);
    }
    let from = ((floor * rows as f32).round() as usize).min(rows - 1);
    let to = ((value * rows as f32).round() as usize).clamp(from + 1, rows);
    (from, to)
}

/// A series drawn as columns of small square lamps that flicker softly, for progress strips,
/// levels, and flows. Values run from `0.0` to `1.0`.
///
/// The columns are resampled to the width, so the series can have any length. Each column is
/// one or two dashed GPU lines, not a node per dot, so a wide chart stays cheap.
pub struct DotMatrix<'a> {
    values: &'a [f32],
    floors: &'a [f32],
    width: f32,
    height: f32,
    dot: f32,
    alert_from: f32,
    track: bool,
    paused: bool,
    label: Option<Cow<'a, str>>,
    style: DotMatrixStyle,
}

impl<'a> DotMatrix<'a> {
    /// Creates a matrix of `values` (`0.0..=1.0`), left to right.
    #[must_use]
    pub fn new(values: &'a [f32]) -> Self {
        Self {
            values,
            floors: &[],
            width: 240.0,
            height: 64.0,
            dot: 2.0,
            alert_from: 1.0,
            track: true,
            paused: false,
            label: None,
            style: DotMatrixStyle::default(),
        }
    }

    /// Where each column starts (`0.0..=1.0`, default `0.0`), for bands that float.
    #[must_use]
    pub fn floors(mut self, floors: &'a [f32]) -> Self {
        self.floors = floors;
        self
    }

    /// Size in logical pixels (default `240 × 64`).
    #[must_use]
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = width.max(8.0);
        self.height = height.max(4.0);
        self
    }

    /// Side of one dot in logical pixels (default `2.0`). The gap between dots is as wide.
    #[must_use]
    pub fn dot(mut self, px: f32) -> Self {
        self.dot = px.clamp(1.0, 8.0);
        self
    }

    /// Share of the width (`0.0..=1.0`) from which lit dots take the alert colour.
    #[must_use]
    pub fn alert_from(mut self, ratio: f32) -> Self {
        self.alert_from = ratio;
        self
    }

    /// Shows the unlit dots (default `true`).
    #[must_use]
    pub fn track(mut self, show: bool) -> Self {
        self.track = show;
        self
    }

    /// Holds the flicker still, which also stops asking for frames.
    #[must_use]
    pub fn paused(mut self, paused: bool) -> Self {
        self.paused = paused;
        self
    }

    /// What the chart says, for screen readers.
    #[must_use]
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Colour of the lit dots.
    #[must_use]
    pub fn color(mut self, color: Rgba) -> Self {
        self.style.lit = Some(color);
        self
    }

    /// Applies style overrides.
    #[must_use]
    pub fn style(mut self, style: DotMatrixStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the matrix into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_dot_matrix_style(theme, self.style);
        let pitch = self.dot * 2.0;
        let columns = ((self.width + self.dot) / pitch) as usize;
        let rows = (((self.height + self.dot) / pitch) as usize).max(1);
        let moves = !self.paused && !arena.reduced_motion && !self.values.is_empty();
        if moves {
            arena.wants_continuous_frame = true;
        }
        let now = if moves { arena.elapsed_secs } else { 0.0 };

        let mut dots = Vec::with_capacity(columns * 2);
        for k in 0..columns {
            let x = k as f32 * pitch;
            let at = k as f32 / columns as f32;
            let sample = |series: &[f32]| {
                let i = (at * series.len() as f32) as usize;
                series.get(i).copied().unwrap_or(0.0)
            };
            let (from, to) = dot_band(sample(self.floors), sample(self.values), rows);
            if self.track && to - from < rows {
                dots.push(self.column(arena, (x, 0, rows), s.track));
            }
            if to > from {
                let color = if at >= self.alert_from {
                    s.alert
                } else {
                    s.lit
                };
                // Each column has its own pace, so neighbours never blink together.
                let seed = (k * 37 % 101) as f32;
                let glow = (now * (1.4 + seed * 0.017) + seed).sin() * 0.5 + 0.5;
                let alpha = color.a * (0.45 + 0.55 * glow);
                dots.push(self.column(arena, (x, from, to), color.with_alpha(alpha)));
            }
        }

        let plot = div().shrink_0().w(self.width).h(self.height).children(dots);
        match self.label {
            Some(label) => plot
                .accessible(Accessible::new(AccessRole::Image, label))
                .build(arena),
            None => plot.build(arena),
        }
    }

    /// Dots `from..to` of the column at `x`, as one line dashed from the bottom up.
    fn column(
        &self,
        arena: &mut UiArena,
        (x, from, to): (f32, usize, usize),
        color: Rgba,
    ) -> NodeId {
        let pitch = self.dot * 2.0;
        let tall = (to - from) as f32 * pitch - self.dot;
        div()
            .absolute()
            .inset(
                Some(self.height - from as f32 * pitch - tall),
                None,
                None,
                Some(x),
            )
            .w(self.dot)
            .h(tall)
            .bg(color)
            .gpu_shape(GpuShape::Line {
                p0: [0.5, 1.0],
                p1: [0.5, 0.0],
                thickness: self.dot,
                dash: self.dot,
            })
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_small_value_still_lights_one_dot_and_a_bad_one_lights_none() {
        assert_eq!(dot_band(0.0, 0.01, 10), (0, 1));
        assert_eq!(dot_band(0.0, 1.0, 10), (0, 10));
        assert_eq!(dot_band(0.5, 0.8, 10), (5, 8));
        assert_eq!(dot_band(1.0, 1.0, 10), (0, 0));
        assert_eq!(dot_band(0.99, 1.0, 10), (9, 10));
        assert_eq!(dot_band(0.0, f32::NAN, 10), (0, 0));
        assert_eq!(dot_band(0.0, 1.0, 0), (0, 0));
    }

    #[test]
    fn style_comes_from_the_theme_until_overridden() {
        let theme = EayTheme::dark();
        let base = resolve_dot_matrix_style(&theme, DotMatrixStyle::default());
        assert_eq!(base.lit, theme.colors.accent);
        let own = DotMatrixStyle {
            lit: Some(theme.colors.info),
            ..DotMatrixStyle::default()
        };
        assert_eq!(resolve_dot_matrix_style(&theme, own).lit, theme.colors.info);
    }

    #[test]
    fn it_only_asks_for_frames_while_it_moves() {
        let theme = EayTheme::dark();
        for (values, paused, calm, moves) in [
            (&[0.5_f32, 1.0][..], false, false, true),
            (&[0.5, 1.0], true, false, false),
            (&[0.5, 1.0], false, true, false),
            (&[], false, false, false),
        ] {
            let mut arena = UiArena::default();
            arena.reduced_motion = calm;
            DotMatrix::new(values)
                .paused(paused)
                .build(&mut arena, &theme);
            assert_eq!(arena.wants_continuous_frame, moves);
        }
    }
}
