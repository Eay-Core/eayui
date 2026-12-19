//! [`LoadingDots`]: the three-dot "working on it" indicator.

use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div};
use std::f32::consts::TAU;

/// How the dots of a [`LoadingDots`] move.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DotsMotion {
    /// Each dot hops up in turn (typing indicators).
    #[default]
    Bounce,
    /// Each dot swells and brightens in turn.
    Pulse,
    /// Each dot brightens in turn without moving (quiet, inline use).
    Fade,
}

/// How far dot `index` of `count` is into its beat at loop `phase` (`0..1`):
/// `0.0` at rest, `1.0` at the peak.
///
/// Every dot is active for half the loop and starts a little after the one
/// before it, so the beat travels along the row and then pauses.
#[must_use]
pub fn dot_level(phase: f32, index: usize, count: usize) -> f32 {
    let lag = index as f32 * 0.5 / count.max(1) as f32;
    let local = (phase - lag).rem_euclid(1.0);
    if local < 0.5 {
        (local * TAU).sin().max(0.0)
    } else {
        0.0
    }
}

/// A short row of dots that take turns moving, for "typing", "thinking" and
/// other waits too brief or too vague for a progress bar.
///
/// Like `Spinner`, it keeps running under `UiArena::reduced_motion`; pass
/// `.paused(true)` when it is off screen to stop requesting frames.
#[derive(Debug, Clone, Copy)]
pub struct LoadingDots {
    count: usize,
    size: f32,
    gap: Option<f32>,
    color: Option<Rgba>,
    motion: DotsMotion,
    period_secs: f32,
    paused: bool,
}

impl Default for LoadingDots {
    fn default() -> Self {
        Self::new()
    }
}

impl LoadingDots {
    /// Creates three 6 px bouncing dots.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            count: 3,
            size: 6.0,
            gap: None,
            color: None,
            motion: DotsMotion::Bounce,
            period_secs: 1.1,
            paused: false,
        }
    }

    /// Number of dots (default `3`).
    #[must_use]
    pub const fn count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }

    /// Dot diameter in logical pixels (default `6`).
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Space between dots (default two thirds of the dot size).
    #[must_use]
    pub const fn gap(mut self, gap: f32) -> Self {
        self.gap = Some(gap);
        self
    }

    /// Dot colour (default `theme.colors.text_muted`).
    #[must_use]
    pub const fn color(mut self, color: Rgba) -> Self {
        self.color = Some(color);
        self
    }

    /// Motion style (default [`DotsMotion::Bounce`]).
    #[must_use]
    pub const fn motion(mut self, motion: DotsMotion) -> Self {
        self.motion = motion;
        self
    }

    /// Seconds for one full pass along the row, pause included (default `1.1`).
    #[must_use]
    pub const fn period_secs(mut self, secs: f32) -> Self {
        self.period_secs = secs;
        self
    }

    /// Holds the dots at rest and stops requesting frames.
    #[must_use]
    pub const fn paused(mut self, paused: bool) -> Self {
        self.paused = paused;
        self
    }

    /// Emits the row of dots into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let color = self.color.unwrap_or(theme.colors.text_muted);
        let size = self.size.max(1.0);
        let count = self.count.max(1);
        let phase = if self.paused {
            None
        } else {
            Some(arena.loop_phase(self.period_secs.max(0.2)))
        };
        let dots: Vec<NodeId> = (0..count)
            .map(|i| {
                let level = phase.map_or(0.0, |p| dot_level(p, i, count));
                let dot = div().w(size).h(size).shrink_0().rounded(size / 2.0);
                match self.motion {
                    // Rests just below the centre line and peaks just above it.
                    DotsMotion::Bounce => dot
                        .bg(color.with_alpha(color.a * (0.55 + 0.45 * level)))
                        .translate(0.0, (0.5 - level) * size * 0.8),
                    DotsMotion::Pulse => dot
                        .bg(color.with_alpha(color.a * (0.4 + 0.6 * level)))
                        .scale(0.6 + 0.4 * level),
                    DotsMotion::Fade => dot.bg(color.with_alpha(color.a * (0.25 + 0.75 * level))),
                }
                .build(arena)
            })
            .collect();
        div()
            .row()
            .items_center()
            .shrink_0()
            .h(size * 1.8)
            .gap(self.gap.unwrap_or(size * 0.66))
            .children(dots)
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dot_level_should_travel_along_the_row_then_rest() {
        // A quarter of the way through its half-loop beat, a dot is at its peak.
        assert!((dot_level(0.25, 0, 3) - 1.0).abs() < 1e-4);
        assert_eq!(dot_level(0.0, 0, 3), 0.0);
        assert_eq!(dot_level(0.75, 0, 3), 0.0);
        // The next dot peaks one step later, and wraps around the loop end.
        let step = 0.5 / 3.0;
        assert!((dot_level(0.25 + step, 1, 3) - 1.0).abs() < 1e-4);
        assert!(dot_level(0.25, 1, 3) < dot_level(0.25, 0, 3));
        assert!((dot_level(0.25 + 2.0 * step - 1.0, 2, 3) - 1.0).abs() < 1e-4);
    }

    #[test]
    fn loading_dots_should_build_each_dot_and_rest_when_paused() {
        let theme = EayTheme::dark();
        let mut arena = UiArena::default();
        let row = LoadingDots::new()
            .count(4)
            .paused(true)
            .build(&mut arena, &theme);
        assert_eq!(arena.nodes[row].children.len(), 4);
        assert!(!arena.wants_continuous_frame);
        let row = LoadingDots::new()
            .motion(DotsMotion::Pulse)
            .build(&mut arena, &theme);
        assert_eq!(arena.nodes[row].children.len(), 3);
        assert!(arena.wants_continuous_frame);
    }
}
