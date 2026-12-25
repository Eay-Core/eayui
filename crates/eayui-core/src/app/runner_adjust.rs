//! Keyboard and assistive-technology adjustment of focused sliders, knobs and
//! spin buttons (#191, #185). Every change goes through the same drag / click
//! delivery as the pointer, so app-owned and built-in state behave the same.

use super::EayApp;
use super::runner::EayWindowRunner;
use super::window_state::WindowState;
use crate::element::{AccessRequest, ActionId, KeyBinding, adjusted_ratio};
use winit::keyboard::NamedKey;

impl<A: EayApp> EayWindowRunner<A> {
    /// Routes arrow / `Home` / `End` / `PageUp` / `PageDown` through any matching [`FocusNav`] group.
    pub(super) fn route_focus_group_key(
        &mut self,
        win: &mut WindowState,
        key: NamedKey,
        shift: bool,
    ) -> bool {
        match win.arena.focus_key_binding(key) {
            Some(KeyBinding::Dispatch(act)) => {
                self.dispatch_action(win, act);
                return true;
            }
            Some(KeyBinding::Focus(act)) => {
                win.arena.set_keyboard_focus_action(Some(act));
                win.arena.set_keyboard_focus_visible(true);
                return true;
            }
            None => {}
        }
        match win.arena.focus_group_key_mod(key, shift) {
            crate::element::FocusGroupStep::Unhandled => false,
            crate::element::FocusGroupStep::Moved(_) => true,
            crate::element::FocusGroupStep::MovedAndActivate(action) => {
                self.dispatch_action(win, action);
                true
            }
        }
    }

    /// Typeahead jump inside an open focus-trapped menu when no text field is focused (#215).
    pub(super) fn route_typeahead_char(&mut self, win: &mut WindowState, ch: &str) -> bool {
        if crate::is_primary_modifier(self.modifiers)
            || self.modifiers.alt_key()
            || win.arena.focused_auto_field().is_some()
        {
            return false;
        }
        let mut it = ch.chars();
        let (Some(c), None) = (it.next(), it.next()) else {
            return false;
        };
        win.arena.focus_group_typeahead(c).is_some()
    }

    /// Moves the focused adjustable control's value for `key`; `false` when the
    /// focused control is not adjustable or `key` does not adjust it.
    pub(super) fn adjust_focused_key(&mut self, win: &mut WindowState, key: NamedKey) -> bool {
        let spin_action = win
            .arena
            .auto_field_focus
            .map(crate::auto_field_action)
            .or_else(|| {
                win.arena
                    .is_keyboard_focus_visible()
                    .then_some(win.arena.keyboard_focus_action)
                    .flatten()
            });
        if let Some(action) = spin_action
            && let Some(binding) = win.arena.spin_binding(action)
        {
            match key {
                NamedKey::ArrowUp => {
                    self.dispatch_action(win, binding.increment);
                    return true;
                }
                NamedKey::ArrowDown => {
                    self.dispatch_action(win, binding.decrement);
                    return true;
                }
                NamedKey::PageUp => {
                    if let Some(page_act) = binding.page_increment {
                        self.dispatch_action(win, page_act);
                    } else {
                        for _ in 0..binding.page_steps.max(1) {
                            self.dispatch_action(win, binding.increment);
                        }
                    }
                    return true;
                }
                NamedKey::PageDown => {
                    if let Some(page_act) = binding.page_decrement {
                        self.dispatch_action(win, page_act);
                    } else {
                        for _ in 0..binding.page_steps.max(1) {
                            self.dispatch_action(win, binding.decrement);
                        }
                    }
                    return true;
                }
                _ => {}
            }
        }
        if !win.arena.is_keyboard_focus_visible() {
            return false;
        }
        let Some(action) = win.arena.keyboard_focus_action else {
            return false;
        };
        let action = win.arena.adjusted_by(action);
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
        if !win.arena.auto_state_drag(action, ratio)
            && super::deliver::drag(&mut self.app, &win.arena, action, ratio, 0.5)
        {
            self.mark_app_mutated();
        }
        win.request_redraw();
    }

    /// Runs an assistive-technology request through the same paths as keyboard input.
    pub(super) fn handle_access(
        &mut self,
        win: &mut WindowState,
        action: ActionId,
        request: &AccessRequest,
    ) {
        if !self.apply_access_request(win, action, request) {
            if matches!(request, AccessRequest::Focus | AccessRequest::Click) {
                // Leave a built-in text field, or typing would still go there.
                win.arena.auto_field_click(Some(action));
                self.flush_auto_field_events(win);
            }
            match request {
                AccessRequest::Focus => {
                    win.arena.keyboard_focus_action = Some(action);
                    win.arena.keyboard_focus_visible = true;
                    win.arena.reveal_focused_node();
                }
                AccessRequest::Click => {
                    // Like a pointer click, which also moves focus to the control.
                    win.arena.keyboard_focus_action = Some(action);
                    win.arena.keyboard_focus_visible = true;
                    self.dispatch_action(win, action);
                }
                AccessRequest::SetValue(_) | AccessRequest::Step(_) => return,
            }
        }
        win.request_redraw();
    }

    /// Applies an assistive-technology request that plain focus / click routing does
    /// not cover: focusing or clicking a text field, setting its value, and stepping
    /// sliders and spin buttons. Returns `true` when the request was handled.
    fn apply_access_request(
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
                let moved = win.arena.adjusted_by(action);
                if let Some(spec) = win.arena.adjust_spec(moved) {
                    let delta = if *up { spec.step } else { -spec.step };
                    self.apply_adjust(win, moved, (spec.ratio + delta).clamp(0.0, 1.0));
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
