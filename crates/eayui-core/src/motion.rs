//! Motion primitives: [`Easing`] curves, [`Spring`] physics presets, and time-based [`Tween`]s.
//!
//! These are pure value types; the per-key animation state lives on
//! [`crate::UiArena`] (`animate_tween`, `animate_spring_with`, `loop_phase`, ...).

use std::f32::consts::PI;

/// Timing curve mapping linear progress `0..=1` to eased progress.
///
/// `EaseOutBack` and `EaseOutElastic` intentionally overshoot past `1.0`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Easing {
    /// Constant speed.
    Linear,
    /// Cubic acceleration from rest.
    EaseIn,
    /// Cubic deceleration to rest (default, natural UI entrance).
    #[default]
    EaseOut,
    /// Cubic acceleration then deceleration.
    EaseInOut,
    /// Decelerates past the target, then settles back (~10% overshoot).
    EaseOutBack,
    /// Springy oscillation that decays onto the target.
    EaseOutElastic,
    /// Bounces against the target like a dropped ball.
    EaseOutBounce,
    /// CSS `cubic-bezier(x1, y1, x2, y2)`; `x1`/`x2` are clamped to `0..=1`.
    CubicBezier(f32, f32, f32, f32),
}

impl Easing {
    /// Every named curve (excludes [`Easing::CubicBezier`]).
    pub const ALL: [Self; 7] = [
        Self::Linear,
        Self::EaseIn,
        Self::EaseOut,
        Self::EaseInOut,
        Self::EaseOutBack,
        Self::EaseOutElastic,
        Self::EaseOutBounce,
    ];

    /// Material "standard" curve, `cubic-bezier(0.4, 0.0, 0.2, 1.0)`.
    pub const STANDARD: Self = Self::CubicBezier(0.4, 0.0, 0.2, 1.0);

    /// Maps linear progress `t` (clamped to `0..=1`) through this curve.
    #[must_use]
    pub fn apply(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Self::Linear => t,
            Self::EaseIn => t * t * t,
            Self::EaseOut => 1.0 - (1.0 - t).powi(3),
            Self::EaseInOut => {
                if t < 0.5 {
                    4.0 * t * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
                }
            }
            Self::EaseOutBack => {
                let c1 = 1.70158;
                let u = t - 1.0;
                1.0 + (c1 + 1.0) * u * u * u + c1 * u * u
            }
            Self::EaseOutElastic => {
                if t <= 0.0 || t >= 1.0 {
                    t
                } else {
                    2f32.powf(-10.0 * t) * ((t * 10.0 - 0.75) * (2.0 * PI / 3.0)).sin() + 1.0
                }
            }
            Self::EaseOutBounce => bounce_out(t),
            Self::CubicBezier(x1, y1, x2, y2) => {
                cubic_bezier(x1.clamp(0.0, 1.0), y1, x2.clamp(0.0, 1.0), y2, t)
            }
        }
    }
}

fn bounce_out(t: f32) -> f32 {
    let (n, d) = (7.5625, 2.75);
    if t < 1.0 / d {
        n * t * t
    } else if t < 2.0 / d {
        let u = t - 1.5 / d;
        n * u * u + 0.75
    } else if t < 2.5 / d {
        let u = t - 2.25 / d;
        n * u * u + 0.9375
    } else {
        let u = t - 2.625 / d;
        n * u * u + 0.984_375
    }
}

/// Solves `x(s) = x` for the curve parameter `s` (Newton, then bisection), returns `y(s)`.
fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32, x: f32) -> f32 {
    let curve = |a: f32, b: f32, s: f32| {
        let r = 1.0 - s;
        3.0 * a * s * r * r + 3.0 * b * r * s * s + s * s * s
    };
    let slope = |s: f32| {
        let r = 1.0 - s;
        3.0 * x1 * r * r + 6.0 * (x2 - x1) * r * s + 3.0 * (1.0 - x2) * s * s
    };
    let mut s = x;
    for _ in 0..8 {
        let err = curve(x1, x2, s) - x;
        if err.abs() < 1e-5 {
            return curve(y1, y2, s);
        }
        let d = slope(s);
        if d.abs() < 1e-6 {
            break;
        }
        s -= err / d;
    }
    let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
    s = x;
    for _ in 0..24 {
        let v = curve(x1, x2, s);
        if (v - x).abs() < 1e-5 {
            break;
        }
        if v < x {
            lo = s;
        } else {
            hi = s;
        }
        s = (lo + hi) * 0.5;
    }
    curve(y1, y2, s)
}

/// Damped spring physics parameters for [`crate::UiArena::animate_spring_with`].
///
/// Critical damping is `2 * sqrt(stiffness)`; lower damping overshoots and wobbles.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spring {
    /// Pull toward the target (higher = faster).
    pub stiffness: f32,
    /// Velocity friction (higher = less overshoot).
    pub damping: f32,
}

impl Spring {
    /// Critically damped, ~230 ms snappy settle (the engine default for overlays & collapsibles).
    pub const DEFAULT: Self = Self::new(300.0, 34.5);
    /// Soft and slow, no overshoot.
    pub const GENTLE: Self = Self::new(120.0, 22.0);
    /// Fast and crisp, no overshoot.
    pub const SNAPPY: Self = Self::new(420.0, 41.0);
    /// Noticeable single overshoot.
    pub const BOUNCY: Self = Self::new(260.0, 14.0);
    /// Several decaying oscillations.
    pub const WOBBLY: Self = Self::new(180.0, 9.0);

    /// Creates a spring with explicit `stiffness` and `damping`.
    #[must_use]
    pub const fn new(stiffness: f32, damping: f32) -> Self {
        Self { stiffness, damping }
    }
}

impl Default for Spring {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Time-based interpolation from `from` to `to`, started at `start_secs` on the arena clock.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tween {
    /// Value at `start_secs`.
    pub from: f32,
    /// Value once `duration_secs` has elapsed.
    pub to: f32,
    /// Start time on [`crate::UiArena::elapsed_secs`].
    pub start_secs: f32,
    /// Length of the tween in seconds.
    pub duration_secs: f32,
    /// Timing curve.
    pub easing: Easing,
}

impl Tween {
    /// Linear progress `0..=1` at arena time `now`.
    #[must_use]
    pub fn progress_at(&self, now: f32) -> f32 {
        ((now - self.start_secs) / self.duration_secs.max(0.001)).clamp(0.0, 1.0)
    }

    /// Eased value at arena time `now`.
    #[must_use]
    pub fn value_at(&self, now: f32) -> f32 {
        self.from + (self.to - self.from) * self.easing.apply(self.progress_at(now))
    }

    /// Returns `true` until the tween has finished (never for a zero-distance tween).
    #[must_use]
    pub fn is_active(&self, now: f32) -> bool {
        now < self.start_secs + self.duration_secs && (self.to - self.from).abs() > f32::EPSILON
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_easing_should_start_at_zero_and_end_at_one() {
        for e in Easing::ALL
            .into_iter()
            .chain([Easing::STANDARD, Easing::CubicBezier(0.0, 0.0, 1.0, 1.0)])
        {
            assert!(e.apply(0.0).abs() < 1e-3, "{e:?} at 0");
            assert!((e.apply(1.0) - 1.0).abs() < 1e-3, "{e:?} at 1");
        }
    }

    #[test]
    fn easing_shapes_should_match_their_names() {
        assert!(Easing::EaseIn.apply(0.5) < 0.5);
        assert!(Easing::EaseOut.apply(0.5) > 0.5);
        assert!((Easing::EaseInOut.apply(0.5) - 0.5).abs() < 1e-4);
        assert!((0..=100).any(|i| Easing::EaseOutBack.apply(i as f32 / 100.0) > 1.05));
        let linear_bezier = Easing::CubicBezier(0.25, 0.25, 0.75, 0.75);
        assert!((linear_bezier.apply(0.3) - 0.3).abs() < 1e-3);
        assert!((Easing::STANDARD.apply(0.5) - 0.78).abs() < 0.03);
    }

    #[test]
    fn tween_should_interpolate_and_finish() {
        let tw = Tween {
            from: 10.0,
            to: 20.0,
            start_secs: 1.0,
            duration_secs: 2.0,
            easing: Easing::Linear,
        };
        assert_eq!(tw.value_at(0.0), 10.0);
        assert_eq!(tw.value_at(2.0), 15.0);
        assert!(tw.is_active(2.9));
        assert!(!tw.is_active(3.0));
        assert_eq!(tw.value_at(5.0), 20.0);
    }
}
