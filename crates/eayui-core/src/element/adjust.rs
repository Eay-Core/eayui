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

    /// Registers a spin button: `action` is the id assistive technology sees, and
    /// `decrement` / `increment` are the click actions of its two buttons.
    pub fn bind_spin(&mut self, action: ActionId, decrement: ActionId, increment: ActionId) {
        self.spins.insert(action, (decrement, increment));
    }

    /// `(decrement, increment)` actions of the spin button published as `action`.
    #[must_use]
    pub fn spin_actions(&self, action: ActionId) -> Option<(ActionId, ActionId)> {
        self.spins.get(&action).copied()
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
