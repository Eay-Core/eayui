//! Keyboard and assistive-technology adjustment of sliders, knobs and spin buttons
//! (#191, #185).
//!
//! A component registers its drag action with [`UiArena::bind_adjust`] each frame.
//! The runner then turns arrow, Page, Home and End keys on the focused control, and
//! AccessKit `Increment` / `Decrement` requests, into the same ratio the pointer
//! drag would produce, so app-owned and built-in state both work unchanged.

use super::{ActionId, UiArena};
use winit::keyboard::NamedKey;

/// How one adjustable control maps keys to a new ratio along its track.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AdjustSpec {
    /// Current position, `0.0..=1.0`.
    pub ratio: f32,
    /// Ratio change for one arrow press.
    pub step: f32,
    /// Ratio change for Page Up / Page Down.
    pub page: f32,
    /// `true` when the track runs right to left, so Left increases the value.
    pub rtl: bool,
}

/// New ratio after `key`, or `None` when `key` does not adjust a control.
#[must_use]
pub fn adjusted_ratio(spec: AdjustSpec, key: NamedKey) -> Option<f32> {
    let forward = if spec.rtl {
        NamedKey::ArrowLeft
    } else {
        NamedKey::ArrowRight
    };
    let backward = if spec.rtl {
        NamedKey::ArrowRight
    } else {
        NamedKey::ArrowLeft
    };
    let next = match key {
        NamedKey::ArrowUp | NamedKey::PageUp => {
            spec.ratio
                + if key == NamedKey::PageUp {
                    spec.page
                } else {
                    spec.step
                }
        }
        NamedKey::ArrowDown | NamedKey::PageDown => {
            spec.ratio
                - if key == NamedKey::PageDown {
                    spec.page
                } else {
                    spec.step
                }
        }
        k if k == forward => spec.ratio + spec.step,
        k if k == backward => spec.ratio - spec.step,
        NamedKey::Home => 0.0,
        NamedKey::End => 1.0,
        _ => return None,
    };
    Some(next.clamp(0.0, 1.0))
}

/// Assistive-technology request routed by the runner (#185). Mirrors the AccessKit
/// actions the engine handles, without depending on AccessKit outside native builds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccessRequest {
    /// Move keyboard focus to the control.
    Focus,
    /// Activate the control (for a text field: focus it for typing).
    Click,
    /// Replace a text field's value.
    SetValue(String),
    /// Step a slider or spin button up (`true`) or down (`false`).
    Step(bool),
}

/// Click actions registered for a spin button (`ArrowUp`/`ArrowDown` and `PageUp`/`PageDown`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpinBinding {
    /// Single-step decrement action (`ArrowDown` / AccessKit Decrement).
    pub decrement: ActionId,
    /// Single-step increment action (`ArrowUp` / AccessKit Increment).
    pub increment: ActionId,
    /// Optional large-step decrement action (`PageDown`). When `None`, `decrement` repeats `page_steps` times.
    pub page_decrement: Option<ActionId>,
    /// Optional large-step increment action (`PageUp`). When `None`, `increment` repeats `page_steps` times.
    pub page_increment: Option<ActionId>,
    /// Number of single steps for `PageUp`/`PageDown` when no explicit page action is set.
    pub page_steps: u8,
}

/// Delay in seconds before a held repeat button begins repeating.
pub const REPEAT_INITIAL_DELAY_SECS: f32 = 0.40;
/// Interval in seconds between repeated activations while a repeat button is held.
pub const REPEAT_INTERVAL_SECS: f32 = 0.06;

impl UiArena {
    /// Registers drag `action` as adjustable this frame (sliders, range thumbs, knobs).
    pub fn bind_adjust(&mut self, action: ActionId, spec: AdjustSpec) {
        self.adjusts.insert(action, spec);
    }

    /// Adjustment spec registered for `action` this frame.
    #[must_use]
    pub fn adjust_spec(&self, action: ActionId) -> Option<AdjustSpec> {
        self.adjusts.get(&action).copied()
    }

    /// Registers a spin button: `action` is the id assistive technology and keyboard
    /// focus see, and `decrement` / `increment` are the click actions of its two buttons.
    pub fn bind_spin(&mut self, action: ActionId, decrement: ActionId, increment: ActionId) {
        self.spins.insert(
            action,
            SpinBinding {
                decrement,
                increment,
                page_decrement: None,
                page_increment: None,
                page_steps: 10,
            },
        );
    }

    /// Registers a spin button with explicit page-step actions or repeat count.
    pub fn bind_spin_page(&mut self, action: ActionId, binding: SpinBinding) {
        self.spins.insert(action, binding);
    }

    /// `(decrement, increment)` actions of the spin button published as `action`.
    #[must_use]
    pub fn spin_actions(&self, action: ActionId) -> Option<(ActionId, ActionId)> {
        self.spins.get(&action).map(|b| (b.decrement, b.increment))
    }

    /// Full [`SpinBinding`] registered for `action` this frame.
    #[must_use]
    pub fn spin_binding(&self, action: ActionId) -> Option<SpinBinding> {
        self.spins.get(&action).copied()
    }

    /// Marks `action` as a hold-to-repeat button this frame (e.g. spin `-` / `+` buttons).
    pub fn bind_repeat(&mut self, action: ActionId) {
        self.repeat_actions.insert(action);
    }

    /// Advances the pointer hold-repeat timer by `dt` seconds and returns `Some(action)`
    /// whenever a held repeat button fires a step.
    pub fn step_repeat(&mut self, dt: f32) -> Option<ActionId> {
        let Some(act) = self.active_action else {
            self.repeat_hold = (None, 0.0, 0);
            return None;
        };
        if !self.repeat_actions.contains(&act) {
            self.repeat_hold = (None, 0.0, 0);
            return None;
        }
        self.wants_continuous_frame = true;
        if self.repeat_hold.0 != Some(act) {
            self.repeat_hold = (Some(act), 0.0, 0);
        }
        self.repeat_hold.1 += dt.max(0.0);
        let threshold = if self.repeat_hold.2 == 0 {
            REPEAT_INITIAL_DELAY_SECS
        } else {
            REPEAT_INTERVAL_SECS
        };
        if self.repeat_hold.1 >= threshold {
            self.repeat_hold.1 -= threshold;
            self.repeat_hold.2 = self.repeat_hold.2.saturating_add(1);
            Some(act)
        } else {
            None
        }
    }

    /// Whether `action` already fired at least one repeat step during the current hold.
    #[must_use]
    pub fn repeat_fired_for(&self, action: ActionId) -> bool {
        self.repeat_hold.0 == Some(action) && self.repeat_hold.2 > 0
    }

    /// Resets hold-to-repeat tracking (called on pointer release).
    pub fn clear_repeat_hold(&mut self) {
        self.repeat_hold = (None, 0.0, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_step_page_and_jump_to_limits_and_follow_rtl() {
        let spec = AdjustSpec {
            ratio: 0.5,
            step: 0.1,
            page: 0.25,
            rtl: false,
        };
        let near = |a: Option<f32>, b: f32| (a.unwrap() - b).abs() < 1e-5;
        assert!(near(adjusted_ratio(spec, NamedKey::ArrowRight), 0.6));
        assert!(near(adjusted_ratio(spec, NamedKey::ArrowLeft), 0.4));
        assert!(near(adjusted_ratio(spec, NamedKey::ArrowUp), 0.6));
        assert!(near(adjusted_ratio(spec, NamedKey::ArrowDown), 0.4));
        assert!(near(adjusted_ratio(spec, NamedKey::PageUp), 0.75));
        assert!(near(adjusted_ratio(spec, NamedKey::PageDown), 0.25));
        assert_eq!(adjusted_ratio(spec, NamedKey::Home), Some(0.0));
        assert_eq!(adjusted_ratio(spec, NamedKey::End), Some(1.0));
        assert_eq!(adjusted_ratio(spec, NamedKey::Enter), None);
        let rtl = AdjustSpec { rtl: true, ..spec };
        assert!(near(adjusted_ratio(rtl, NamedKey::ArrowLeft), 0.6));
        assert!(near(adjusted_ratio(rtl, NamedKey::ArrowRight), 0.4));
        let edge = AdjustSpec {
            ratio: 0.95,
            ..spec
        };
        assert_eq!(adjusted_ratio(edge, NamedKey::ArrowRight), Some(1.0));
    }
}
