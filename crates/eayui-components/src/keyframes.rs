//! Multi-track keyframe animation ([`Keyframes`]): opacity, translate, scale and
//! rotate each follow their own `(at, value)` stops on one shared timeline, played
//! once or looped. [`KeyframePreset`] ships common attention effects.

use eayui_core::{Easing, NodeId, UiArena, div};

/// One track: `(at, value)` stops, `at` in `0..=1` of the timeline, ascending.
pub type KeyframeTrack = Vec<(f32, f32)>;

/// Samples `track` at timeline position `t` (`0..=1`), easing each segment.
/// Before the first stop it holds the first value, after the last the last value.
#[must_use]
pub fn sample_keyframes(track: &[(f32, f32)], easing: Easing, t: f32) -> Option<f32> {
    let (&(first_at, first), &(last_at, last)) = (track.first()?, track.last()?);
    if t <= first_at {
        return Some(first);
    }
    if t >= last_at {
        return Some(last);
    }
    let i = track.windows(2).position(|w| t <= w[1].0)?;
    let ((a, va), (b, vb)) = (track[i], track[i + 1]);
    let local = if b > a { (t - a) / (b - a) } else { 1.0 };
    Some(va + (vb - va) * easing.apply(local))
}

/// Ready-made keyframe effects for [`Keyframes::preset`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyframePreset {
    /// Horizontal head-shake (invalid input, rejected action).
    Shake,
    /// Double scale pulse (likes, live indicators).
    Heartbeat,
    /// Decaying rotation wobble (attention, playful UI).
    Wobble,
    /// Fade in while overshooting scale (celebrations, new badges).
    BounceIn,
}

impl KeyframePreset {
    /// All presets, for galleries.
    pub const ALL: [Self; 4] = [Self::Shake, Self::Heartbeat, Self::Wobble, Self::BounceIn];

    /// Display label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Shake => "Shake",
            Self::Heartbeat => "Heartbeat",
            Self::Wobble => "Wobble",
            Self::BounceIn => "Bounce In",
        }
    }
}

/// Wraps a child in a keyframed transform timeline. Replay by changing `key`.
#[derive(Debug, Clone)]
pub struct Keyframes {
    key: u64,
    child: NodeId,
    duration_ms: u32,
    delay_ms: u32,
    repeat: bool,
    easing: Easing,
    opacity: KeyframeTrack,
    x: KeyframeTrack,
    y: KeyframeTrack,
    scale: KeyframeTrack,
    rotate: KeyframeTrack,
}

impl Keyframes {
    /// Creates an empty 1 s timeline for `child`, played once.
    #[must_use]
    pub const fn new(key: u64, child: NodeId) -> Self {
        Self {
            key,
            child,
            duration_ms: 1000,
            delay_ms: 0,
            repeat: false,
            easing: Easing::EaseInOut,
            opacity: Vec::new(),
            x: Vec::new(),
            y: Vec::new(),
            scale: Vec::new(),
            rotate: Vec::new(),
        }
    }

    /// Replaces all tracks and the duration with a [`KeyframePreset`].
    #[must_use]
    pub fn preset(mut self, preset: KeyframePreset) -> Self {
        match preset {
            KeyframePreset::Shake => {
                self.duration_ms = 600;
                self.x = vec![
                    (0.0, 0.0),
                    (0.15, -8.0),
                    (0.3, 8.0),
                    (0.45, -6.0),
                    (0.6, 6.0),
                    (0.75, -3.0),
                    (0.9, 3.0),
                    (1.0, 0.0),
                ];
            }
            KeyframePreset::Heartbeat => {
                self.duration_ms = 1100;
                self.scale = vec![
                    (0.0, 1.0),
                    (0.14, 1.18),
                    (0.28, 1.0),
                    (0.42, 1.18),
                    (0.7, 1.0),
                ];
            }
            KeyframePreset::Wobble => {
                self.duration_ms = 900;
                self.rotate = vec![
                    (0.0, 0.0),
                    (0.15, -10.0),
                    (0.3, 8.0),
                    (0.45, -6.0),
                    (0.6, 4.0),
                    (0.75, -2.0),
                    (1.0, 0.0),
                ];
            }
            KeyframePreset::BounceIn => {
                self.duration_ms = 750;
                self.opacity = vec![(0.0, 0.0), (0.4, 1.0)];
                self.scale = vec![(0.0, 0.3), (0.5, 1.08), (0.7, 0.95), (1.0, 1.0)];
            }
        }
        self
    }

    /// Timeline length in ms (default `1000`).
    #[must_use]
    pub const fn duration_ms(mut self, ms: u32) -> Self {
        self.duration_ms = ms;
        self
    }

    /// Wait before a one-shot timeline starts (ignored when repeating).
    #[must_use]
    pub const fn delay_ms(mut self, ms: u32) -> Self {
        self.delay_ms = ms;
        self
    }

    /// Loops the timeline forever.
    #[must_use]
    pub const fn repeat(mut self, repeat: bool) -> Self {
        self.repeat = repeat;
        self
    }

    /// Easing applied inside every segment (default [`Easing::EaseInOut`]).
    #[must_use]
    pub const fn easing(mut self, easing: Easing) -> Self {
        self.easing = easing;
        self
    }

    /// Opacity stops (`0..=1`).
    #[must_use]
    pub fn opacity(mut self, stops: impl IntoIterator<Item = (f32, f32)>) -> Self {
        self.opacity = stops.into_iter().collect();
        self
    }

    /// Horizontal offset stops in px.
    #[must_use]
    pub fn translate_x(mut self, stops: impl IntoIterator<Item = (f32, f32)>) -> Self {
        self.x = stops.into_iter().collect();
        self
    }

    /// Vertical offset stops in px.
    #[must_use]
    pub fn translate_y(mut self, stops: impl IntoIterator<Item = (f32, f32)>) -> Self {
        self.y = stops.into_iter().collect();
        self
    }

    /// Uniform scale stops (`1.0` = natural size).
    #[must_use]
    pub fn scale(mut self, stops: impl IntoIterator<Item = (f32, f32)>) -> Self {
        self.scale = stops.into_iter().collect();
        self
    }

    /// Rotation stops in degrees.
    #[must_use]
    pub fn rotate(mut self, stops: impl IntoIterator<Item = (f32, f32)>) -> Self {
        self.rotate = stops.into_iter().collect();
        self
    }

    /// Current timeline position `0..=1`; `1` (the rest pose) under reduced motion.
    pub fn progress(&self, arena: &mut UiArena) -> f32 {
        let secs = self.duration_ms.max(16) as f32 / 1000.0;
        if arena.reduced_motion {
            1.0
        } else if self.repeat {
            arena.loop_phase(secs)
        } else {
            let key = 0x4B45_5946_0000_0000 ^ self.key;
            arena.stagger_progress(key, self.delay_ms as f32 / 1000.0, secs)
        }
    }

    /// Emits the animated wrapper.
    pub fn build(self, arena: &mut UiArena) -> NodeId {
        let t = self.progress(arena);
        let at = |track: &[(f32, f32)], rest: f32| {
            sample_keyframes(track, self.easing, t).unwrap_or(rest)
        };
        div()
            .col()
            .opacity(at(&self.opacity, 1.0).clamp(0.0, 1.0))
            .translate(at(&self.x, 0.0), at(&self.y, 0.0))
            .scale(at(&self.scale, 1.0))
            .rotate(at(&self.rotate, 0.0))
            .child(self.child)
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_holds_ends_and_interpolates_segments() {
        let track = [(0.2, 0.0), (0.6, 10.0), (1.0, 0.0)];
        let s = |t| sample_keyframes(&track, Easing::Linear, t).unwrap();
        assert_eq!(s(0.0), 0.0);
        assert!((s(0.4) - 5.0).abs() < 1e-4);
        assert!((s(0.8) - 5.0).abs() < 1e-4);
        assert_eq!(s(1.0), 0.0);
        assert_eq!(sample_keyframes(&[], Easing::Linear, 0.5), None);
    }

    #[test]
    fn presets_end_at_rest_pose() {
        for p in KeyframePreset::ALL {
            let k = Keyframes::new(1, NodeId::default()).preset(p);
            let end = |tr: &[(f32, f32)], rest| sample_keyframes(tr, k.easing, 1.0).unwrap_or(rest);
            assert_eq!(end(&k.opacity, 1.0), 1.0, "{p:?}");
            assert_eq!(end(&k.x, 0.0), 0.0, "{p:?}");
            assert_eq!(end(&k.scale, 1.0), 1.0, "{p:?}");
            assert_eq!(end(&k.rotate, 0.0), 0.0, "{p:?}");
        }
    }
}
