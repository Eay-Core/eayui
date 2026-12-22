//! Keyboard and assistive-technology adjustment of focused sliders, knobs and
//! spin buttons (#191, #185). Every change goes through the same drag / click
//! delivery as the pointer, so app-owned and built-in state behave the same.

use super::EayApp;
use super::runner::EayWindowRunner;
use super::window_state::WindowState;
use crate::element::{AccessRequest, ActionId, adjusted_ratio};
use winit::keyboard::NamedKey;

impl<A: EayApp> EayWindowRunner<A> {
    /// Moves the focused adjustable control's value for `key`; `false` when the
    /// focused control is not adjustable or `key` does not adjust it.
    pub(super) fn adjust_focused_key(&mut self, win: &mut WindowState, key: NamedKey) -> bool {
        if !win.arena.is_keyboard_focus_visible() {
            return false;
        }
        let Some(action) = win.arena.keyboard_focus_action else {
            return false;
        };
        let Some(spec) = win.arena.adjust_spec(action) else {
            return false;
        };
        let Some(ratio) = adjusted_ratio(spec, key) else {
            return false;
        };
        self.apply_adjust(win, action, ratio);
        true
    }

    /// Delivers `ratio` to `action` exactly like a pointer drag to that position.
    fn apply_adjust(&mut self, win: &mut WindowState, action: ActionId, ratio: f32) {
        if !win.arena.auto_state_drag(action, ratio) {
            super::deliver::drag(&mut self.app, &win.arena, action, ratio, 0.5);
        }
        for other in self.windows.values() {
            other.request_redraw();
        }
        win.request_redraw();
    }

    /// Applies an assistive-technology request that plain focus / click routing does
    /// not cover: focusing or clicking a text field, setting its value, and stepping
    /// sliders and spin buttons. Returns `true` when the request was handled.
    pub(super) fn apply_access_request(
        &mut self,
        win: &mut WindowState,
        action: ActionId,
        request: &AccessRequest,
    ) -> bool {
        match request {
            AccessRequest::Focus | AccessRequest::Click
                if crate::auto_field_of(action).is_some() =>
            {
                win.arena.auto_field_click(Some(action));
                win.arena.keyboard_focus_action = Some(action);
                win.arena.keyboard_focus_visible = true;
                win.arena.reveal_focused_node();
                self.flush_auto_field_events(win);
                self.sync_ime(win);
                true
            }
            AccessRequest::Focus => {
                win.arena.reveal_focused_node();
                false
            }
            AccessRequest::SetValue(value) => {
                let Some(key) = crate::auto_field_of(action) else {
                    return false;
                };
                let Some((text, _, _)) = win.arena.auto_field_state(key) else {
                    return false;
                };
                let len = text.chars().count();
                win.arena.auto_field_replace(key, 0, len, value);
                self.flush_auto_field_events(win);
                true
            }
            AccessRequest::Step(up) => {
                if let Some(spec) = win.arena.adjust_spec(action) {
                    let delta = if *up { spec.step } else { -spec.step };
                    self.apply_adjust(win, action, (spec.ratio + delta).clamp(0.0, 1.0));
                    return true;
                }
                if let Some((dec, inc)) = win.arena.spin_actions(action) {
                    self.dispatch_action(win, if *up { inc } else { dec });
                    return true;
                }
                false
            }
            AccessRequest::Click => false,
        }
    }
}
