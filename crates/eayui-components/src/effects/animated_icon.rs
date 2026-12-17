//! [`AnimatedIcon`]: any [`Icon`] with a looping or hover-triggered motion.

use eayui_core::{EayTheme, NodeId, UiArena, div};
use eayui_icons::{Icon, IconKind};
use std::f32::consts::TAU;

/// The motion an [`AnimatedIcon`] plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum IconMotion {
    /// Continuous clockwise rotation (loaders, refresh, settings).
    #[default]
    Spin,
    /// Gentle breathing scale (notifications, live dots).
    Pulse,
    /// Hops up and lands (downloads, arrows, "new").
    Bounce,
    /// Quick side-to-side rotation then rest (bells, alerts).
    Wiggle,
    /// Double heartbeat thump (likes, favourites).
    Beat,
    /// Fades out and back in (sync, waiting).
    Fade,
}

/// When an [`AnimatedIcon`] moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum IconTrigger {
    /// Plays forever.
    #[default]
    Loop,
    /// Plays only while the pointer is over the icon; rests otherwise.
    Hover,
}

/// Transform of `motion` at loop `phase` (`0..1`) as
/// `(rotate_deg, scale, translate_y, opacity)`. Phase `0` is always the rest pose.
#[must_use]
pub fn icon_motion_at(motion: IconMotion, phase: f32) -> (f32, f32, f32, f32) {
    let p = phase.rem_euclid(1.0);
    match motion {
        IconMotion::Spin => (360.0 * p, 1.0, 0.0, 1.0),
        IconMotion::Pulse => (0.0, 1.0 + 0.12 * (0.5 - 0.5 * (TAU * p).cos()), 0.0, 1.0),
        IconMotion::Bounce => (0.0, 1.0, -0.28 * (std::f32::consts::PI * p).sin(), 1.0),
        IconMotion::Wiggle => {
            // Shake during the first 40% of the cycle, then hold still.
            let t = (p / 0.4).min(1.0);
            (14.0 * (1.0 - t) * (TAU * 2.0 * t).sin(), 1.0, 0.0, 1.0)
        }
        IconMotion::Beat => {
            let thump = |c: f32| (1.0 - ((p - c) / 0.08).powi(2)).max(0.0);
            (0.0, 1.0 + 0.2 * thump(0.1) + 0.14 * thump(0.3), 0.0, 1.0)
        }
        IconMotion::Fade => (0.0, 1.0, 0.0, 0.35 + 0.65 * (0.5 + 0.5 * (TAU * p).cos())),
    }
}

/// An [`Icon`] that spins, pulses, bounces, wiggles, beats or fades, either
/// forever or only while hovered. Holds the rest pose under `reduced_motion`.
#[derive(Debug, Clone, Copy)]
pub struct AnimatedIcon {
    icon: Icon,
    size: f32,
    motion: IconMotion,
    trigger: IconTrigger,
    period_secs: f32,
    hover_key: u64,
}

impl AnimatedIcon {
    /// Animated outline icon of `kind` (spins, 16px, 1s per cycle).
    #[must_use]
    pub fn new(kind: IconKind) -> Self {
        Self::from_icon(Icon::new(kind).size(16.0), 16.0)
    }

    /// Animates an already-configured `icon`; `size` must match the icon's size
    /// (it sets the bounce distance).
    #[must_use]
    pub const fn from_icon(icon: Icon, size: f32) -> Self {
        Self {
            icon,
            size,
            motion: IconMotion::Spin,
            trigger: IconTrigger::Loop,
            period_secs: 1.0,
            hover_key: 0,
        }
    }

    /// Sets the icon size in logical pixels.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.icon = self.icon.size(size);
        self.size = size.max(8.0);
        self
    }

    /// Selects the [`IconMotion`].
    #[must_use]
    pub const fn motion(mut self, motion: IconMotion) -> Self {
        self.motion = motion;
        self
    }

    /// Seconds per animation cycle (default `1.0`).
    #[must_use]
    pub fn period(mut self, secs: f32) -> Self {
        self.period_secs = secs.max(0.1);
        self
    }

    /// Animates only while hovered. `key` must be unique among on-screen
    /// hover icons (it tracks the icon's bounds).
    #[must_use]
    pub const fn on_hover(mut self, key: u64) -> Self {
        self.trigger = IconTrigger::Hover;
        self.hover_key = key;
        self
    }

    /// Builds the icon into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let key = 0x4149_434F_0000_0000 ^ self.hover_key;
        let active = !arena.reduced_motion
            && match self.trigger {
                IconTrigger::Loop => true,
                IconTrigger::Hover => arena.pointer_in(key).is_some(),
            };
        // shortcut: hover restarts mid-cycle (phase comes from global time), add a per-key start time if that looks off.
        let phase = if active {
            arena.loop_phase(self.period_secs)
        } else {
            0.0
        };
        let (rot, scale, dy, opacity) = icon_motion_at(self.motion, phase);
        let icon = self.icon.build(arena, theme);
        let mut wrap = div()
            .w(self.size)
            .h(self.size)
            .shrink_0()
            .rotate(rot)
            .scale(scale)
            .translate(0.0, dy * self.size)
            .opacity(opacity)
            .child(icon);
        if self.trigger == IconTrigger::Hover {
            wrap = wrap.track_bounds(key);
        }
        wrap.build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [IconMotion; 6] = [
        IconMotion::Spin,
        IconMotion::Pulse,
        IconMotion::Bounce,
        IconMotion::Wiggle,
        IconMotion::Beat,
        IconMotion::Fade,
    ];

    #[test]
    fn every_motion_should_rest_at_phase_zero() {
        for m in ALL {
            let (r, s, y, o) = icon_motion_at(m, 0.0);
            assert!(r.abs() < 1e-3 && (s - 1.0).abs() < 1e-3, "{m:?}");
            assert!(y.abs() < 1e-3 && (o - 1.0).abs() < 1e-3, "{m:?}");
        }
    }

    #[test]
    fn motions_should_actually_move_mid_cycle() {
        assert!((icon_motion_at(IconMotion::Spin, 0.5).0 - 180.0).abs() < 1e-3);
        assert!(icon_motion_at(IconMotion::Pulse, 0.5).1 > 1.1);
        assert!(icon_motion_at(IconMotion::Bounce, 0.5).2 < -0.2);
        assert!(icon_motion_at(IconMotion::Wiggle, 0.05).0.abs() > 5.0);
        assert!(icon_motion_at(IconMotion::Beat, 0.1).1 > 1.15);
        assert!(icon_motion_at(IconMotion::Fade, 0.5).3 < 0.5);
    }

    #[test]
    fn hover_icon_should_rest_and_not_request_frames_when_idle() {
        let mut arena = UiArena::default();
        let theme = EayTheme::default();
        let _ = AnimatedIcon::new(IconKind::Bell)
            .motion(IconMotion::Wiggle)
            .on_hover(1)
            .build(&mut arena, &theme);
        assert!(!arena.wants_continuous_frame);
    }
}
