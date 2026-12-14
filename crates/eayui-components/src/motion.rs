//! Transition wrappers beyond one-shot entrances: [`Presence`] (enter **and** exit),
//! [`AnimatedSwitcher`] (re-animates when its content key changes), and
//! [`AnimateLoop`] (ambient pulse / spin / float loops).

use crate::animate::{AnimatePreset, motion_wrapper};
use eayui_core::{Easing, NodeId, Spring, UiArena, div};
use std::f32::consts::TAU;

/// Spring-driven mount/unmount transition for conditionally rendered content.
///
/// Toggle `visible` and the content animates in, or animates out before it is
/// removed. Content that is already visible the first time a key is seen
/// appears without animating.
#[derive(Debug, Clone, Copy)]
pub struct Presence {
    key: u64,
    visible: bool,
    preset: AnimatePreset,
    spring: Spring,
    distance: f32,
    w_full: bool,
}

impl Presence {
    /// Creates a presence wrapper keyed by a stable `key`.
    #[must_use]
    pub const fn new(key: u64, visible: bool) -> Self {
        Self {
            key,
            visible,
            preset: AnimatePreset::Scale,
            spring: Spring::DEFAULT,
            distance: 16.0,
            w_full: false,
        }
    }

    /// Sets the enter/exit motion preset (default [`AnimatePreset::Scale`]).
    #[must_use]
    pub const fn preset(mut self, preset: AnimatePreset) -> Self {
        self.preset = preset;
        self
    }

    /// Sets the spring physics (default [`Spring::DEFAULT`]; try [`Spring::BOUNCY`]).
    #[must_use]
    pub const fn spring(mut self, spring: Spring) -> Self {
        self.spring = spring;
        self
    }

    /// Sets slide distance in logical pixels for slide presets (default `16.0`).
    #[must_use]
    pub const fn distance(mut self, distance: f32) -> Self {
        self.distance = distance;
        self
    }

    /// Makes the wrapper span `100%` of its parent width.
    #[must_use]
    pub const fn w_full(mut self, w_full: bool) -> Self {
        self.w_full = w_full;
        self
    }

    /// Emits the wrapper, or `None` once hidden and settled (`build_child` is then skipped).
    pub fn build(
        self,
        arena: &mut UiArena,
        build_child: impl FnOnce(&mut UiArena) -> NodeId,
    ) -> Option<NodeId> {
        let key = 0x5052_4553_0000_0000 ^ self.key;
        let target = if self.visible { 1.0 } else { 0.0 };
        let p = arena.animate_spring_with(key, target, self.spring);
        if !self.visible && p <= 0.005 {
            return None;
        }
        let child = build_child(arena);
        let mut b = motion_wrapper(self.preset, self.distance, p).child(child);
        if self.w_full {
            b = b.w_full();
        }
        Some(b.build(arena))
    }
}

/// Replays an entrance transition whenever `content_key` changes
/// (tab panes, wizard steps, carousels, counters).
///
/// The initial content appears without animating; only changes animate.
#[derive(Debug, Clone, Copy)]
pub struct AnimatedSwitcher {
    id: u64,
    content_key: u64,
    child: NodeId,
    preset: AnimatePreset,
    easing: Option<Easing>,
    duration_ms: Option<u32>,
    distance: f32,
    w_full: bool,
}

impl AnimatedSwitcher {
    /// Wraps `child`; `content_key` identifies which content is currently shown.
    #[must_use]
    pub const fn new(id: u64, content_key: u64, child: NodeId) -> Self {
        Self {
            id,
            content_key,
            child,
            preset: AnimatePreset::SlideLeft,
            easing: None,
            duration_ms: None,
            distance: 24.0,
            w_full: true,
        }
    }

    /// Sets the motion preset (default [`AnimatePreset::SlideLeft`]).
    #[must_use]
    pub const fn preset(mut self, preset: AnimatePreset) -> Self {
        self.preset = preset;
        self
    }

    /// Overrides the timing curve (default: [`AnimatePreset::default_easing`]).
    #[must_use]
    pub const fn easing(mut self, easing: Easing) -> Self {
        self.easing = Some(easing);
        self
    }

    /// Applies theme motion tokens: `normal_ms` duration and the theme easing
    /// (e.g. `.motion(theme.motion)`).
    #[must_use]
    pub const fn motion(mut self, motion: eayui_core::MotionScale) -> Self {
        self.duration_ms = Some(motion.normal_ms);
        self.easing = Some(motion.easing);
        self
    }

    /// Sets transition duration in milliseconds (default: theme `motion.normal_ms`).
    #[must_use]
    pub const fn duration_ms(mut self, duration_ms: u32) -> Self {
        self.duration_ms = Some(duration_ms);
        self
    }

    /// Sets slide distance in logical pixels (default `24.0`).
    #[must_use]
    pub const fn distance(mut self, distance: f32) -> Self {
        self.distance = distance;
        self
    }

    /// Controls whether the wrapper spans `100%` of its parent width (default `true`).
    #[must_use]
    pub const fn w_full(mut self, w_full: bool) -> Self {
        self.w_full = w_full;
        self
    }

    /// Emits the switcher wrapper into `arena`.
    pub fn build(self, arena: &mut UiArena) -> NodeId {
        let key = 0x5357_4954_0000_0000 ^ self.id;
        let prev = arena.transition_keys.insert(key, self.content_key);
        if prev.is_some_and(|k| k != self.content_key) {
            arena.tweens.remove(&key);
        }
        let initial = if prev.is_none() { 1.0 } else { 0.0 };
        let easing = self.easing.unwrap_or(self.preset.default_easing());
        let secs = self.duration_ms.unwrap_or(arena.motion.normal_ms).max(16) as f32 / 1000.0;
        let t = arena.animate_tween_from(key, initial, 1.0, secs, easing);
        let mut b = motion_wrapper(self.preset, self.distance, t).child(self.child);
        if self.w_full {
            b = b.w_full();
        }
        b.build(arena)
    }
}

/// Ambient looping motion applied by [`AnimateLoop`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LoopPreset {
    /// Gentle scale heartbeat (amplitude = extra scale, default `0.06`).
    #[default]
    Pulse,
    /// Continuous clockwise rotation (amplitude unused).
    Spin,
    /// Hovering up/down bob (amplitude = pixels, default `6.0`).
    Float,
    /// Side-to-side rotation (amplitude = degrees, default `8.0`).
    Wiggle,
    /// Opacity fade in and out (amplitude = opacity dip, default `0.5`).
    Breathe,
}

impl LoopPreset {
    /// Every loop preset, in declaration order.
    pub const ALL: [Self; 5] = [
        Self::Pulse,
        Self::Spin,
        Self::Float,
        Self::Wiggle,
        Self::Breathe,
    ];

    const fn default_amplitude(self) -> f32 {
        match self {
            Self::Pulse => 0.06,
            Self::Spin => 0.0,
            Self::Float => 6.0,
            Self::Wiggle => 8.0,
            Self::Breathe => 0.5,
        }
    }
}

/// Infinite ambient animation wrapper (loading hints, attention cues, decorative motion).
#[derive(Debug, Clone, Copy)]
pub struct AnimateLoop {
    child: NodeId,
    preset: LoopPreset,
    period_ms: u32,
    amplitude: Option<f32>,
    paused: bool,
}

impl AnimateLoop {
    /// Wraps `child` in a looping animation (default [`LoopPreset::Pulse`], 1.6 s period).
    #[must_use]
    pub const fn new(child: NodeId) -> Self {
        Self {
            child,
            preset: LoopPreset::Pulse,
            period_ms: 1600,
            amplitude: None,
            paused: false,
        }
    }

    /// Sets the loop preset.
    #[must_use]
    pub const fn preset(mut self, preset: LoopPreset) -> Self {
        self.preset = preset;
        self
    }

    /// Sets the duration of one cycle in milliseconds (default `1600`).
    #[must_use]
    pub const fn period_ms(mut self, period_ms: u32) -> Self {
        self.period_ms = period_ms;
        self
    }

    /// Overrides the preset's amplitude (units depend on [`LoopPreset`]).
    #[must_use]
    pub const fn amplitude(mut self, amplitude: f32) -> Self {
        self.amplitude = Some(amplitude);
        self
    }

    /// Freezes the loop at rest and stops requesting frames.
    #[must_use]
    pub const fn paused(mut self, paused: bool) -> Self {
        self.paused = paused;
        self
    }

    /// Emits the looping wrapper into `arena`.
    pub fn build(self, arena: &mut UiArena) -> NodeId {
        let b = div().col().child(self.child);
        if self.paused {
            return b.build(arena);
        }
        let phase = arena.loop_phase(self.period_ms.max(100) as f32 / 1000.0);
        let amp = self.amplitude.unwrap_or(self.preset.default_amplitude());
        let wave = (phase * TAU).sin();
        let rise = (1.0 - (phase * TAU).cos()) * 0.5;
        match self.preset {
            LoopPreset::Pulse => b.scale(1.0 + amp * rise),
            LoopPreset::Spin => b.rotate(phase * 360.0),
            LoopPreset::Float => b.translate(0.0, -amp * rise),
            LoopPreset::Wiggle => b.rotate(amp * wave),
            LoopPreset::Breathe => b.opacity(1.0 - amp * rise),
        }
        .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presence_should_animate_out_then_unmount() {
        let mut arena = UiArena::default();
        let leaf = |a: &mut UiArena| div().h(10.0).build(a);
        assert!(Presence::new(1, true).build(&mut arena, leaf).is_some());
        assert!(Presence::new(1, false).build(&mut arena, leaf).is_some());
        for _ in 0..120 {
            arena.step_animations(1.0 / 60.0);
        }
        assert!(Presence::new(1, false).build(&mut arena, leaf).is_none());
    }

    #[test]
    fn animated_switcher_should_only_animate_on_key_change() {
        let mut arena = UiArena::default();
        let child = div().build(&mut arena);
        let first = AnimatedSwitcher::new(3, 0, child).build(&mut arena);
        assert_eq!(arena.nodes[first].style.opacity, 1.0);
        let changed = AnimatedSwitcher::new(3, 1, child).build(&mut arena);
        assert_eq!(arena.nodes[changed].style.opacity, 0.0);
        assert!(arena.has_active_tweens());
    }

    #[test]
    fn animate_loop_should_request_frames_unless_paused() {
        let mut arena = UiArena::default();
        let child = div().build(&mut arena);
        AnimateLoop::new(child).paused(true).build(&mut arena);
        assert!(!arena.wants_continuous_frame);
        AnimateLoop::new(child)
            .preset(LoopPreset::Spin)
            .build(&mut arena);
        assert!(arena.wants_continuous_frame);
    }
}
