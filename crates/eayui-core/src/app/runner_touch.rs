//! Touch gesture handling (#170) and press/release click matching (#172).
//!
//! Single-finger touch gestures distinguish taps (within `TOUCH_SLOP`) from scroll
//! drags (vertical and horizontal) and `on_drag` controls. A slider follows the finger at
//! once; a `Draggable` card waits until the finger rests (`drag_after_hold`).
//! Momentum / flick velocity is intentionally omitted for now: `UiArena::scroll_by`
//! already applies damped scroll smoothing, and adding flick inertia is deferred
//! until mobile targets (#124, #125).

use super::EayApp;
use super::runner::EayWindowRunner;
use super::window_state::WindowState;
use crate::element::{ActionId, NodeId, Rect, UiArena};
use winit::event::{Touch, TouchPhase};

/// Logical-pixel movement threshold before a touch press turns into a scroll gesture.
pub(crate) const TOUCH_SLOP: f32 = 8.0;

/// Active single-finger touch gesture tracked per window.
#[derive(Debug, Clone, Copy)]
pub(super) struct TouchState {
    pub(super) id: u64,
    pub(super) start: (f32, f32),
    pub(super) last: (f32, f32),
    pub(super) scrolling: bool,
    pub(super) pressed_action: Option<ActionId>,
}

/// Returns `Some(action)` only when press and release landed on the exact same
/// [`ActionId`] (#172). Sliding off cancels the click; sliding off and back on still
/// activates because `pressed` is preserved until release.
#[must_use]
pub(crate) fn should_activate_release(
    pressed: Option<ActionId>,
    released: Option<ActionId>,
) -> Option<ActionId> {
    match (pressed, released) {
        (Some(p), Some(r)) if p == r => Some(r),
        _ => None,
    }
}

/// Starts dragging `node`; `true` when the app heard of it.
pub(super) fn start_drag<A: EayApp>(
    app: &mut A,
    arena: &mut UiArena,
    drag_target: &mut Option<(ActionId, Rect)>,
    (node, action, bounds): (NodeId, ActionId, Rect),
    pos: (f32, f32),
) -> bool {
    arena.active_node = Some(node);
    arena.active_action = Some(action);
    *drag_target = Some((action, bounds));
    let (rx, ry) = arena.begin_drag(action, bounds, pos);
    !arena.auto_state_drag(action, rx) && super::deliver::drag(app, arena, action, rx, ry)
}

/// Starts the drag a resting finger has waited for. Call it before each frame is built;
/// `None` when nothing starts, else whether the app heard of it.
pub(super) fn start_held_drag<A: EayApp>(
    app: &mut A,
    arena: &mut UiArena,
    touch: &mut Option<TouchState>,
    drag_target: &mut Option<(ActionId, Rect)>,
) -> Option<bool> {
    let pos = touch.map_or((0.0, 0.0), |ts| ts.last);
    let hit = arena.take_held_drag(pos)?;
    let ts = touch.as_mut().filter(|ts| !ts.scrolling)?;
    ts.pressed_action = Some(hit.1);
    let heard = start_drag(app, arena, drag_target, hit, pos);
    arena.drag_lifted = true;
    arena.drag_still = false;
    Some(heard)
}

impl<A: EayApp> EayWindowRunner<A> {
    /// Handles a touch event: tap activation, pressed feedback, `on_drag` controls,
    /// text-field focus/caret, vertical + horizontal scrolling, and cancellation (#170).
    pub(super) fn handle_touch(&mut self, win: &mut WindowState, touch: Touch) {
        let (lx, ly) = super::runner::physical_to_logical(
            touch.location.x,
            touch.location.y,
            win.scale_factor,
        );
        win.cursor_pos = (lx, ly);

        match touch.phase {
            TouchPhase::Started => {
                if win.touch.is_some() {
                    return;
                }
                win.arena.touch_hold = None;
                if let Some(hit) = win.arena.hit_test_drag(lx, ly)
                    && !win.arena.hold_before_drag(hit.0, hit.1)
                {
                    let (arena, target) = (&mut win.arena, &mut win.drag_target);
                    if start_drag(&mut self.app, arena, target, hit, (lx, ly)) {
                        self.mark_app_mutated();
                    }
                    win.touch = Some(TouchState {
                        id: touch.id,
                        start: (lx, ly),
                        last: (lx, ly),
                        scrolling: false,
                        pressed_action: Some(hit.1),
                    });
                    win.request_redraw();
                    return;
                }

                let hit = win.arena.hit_test_node(lx, ly);
                let pressed_action = hit.and_then(|(_, a)| a);
                if let Some(key) = pressed_action.and_then(crate::auto_field_of) {
                    let index = self.auto_field_index_at(win, key, lx, ly);
                    win.arena.auto_field_press(key, index, false);
                    self.sync_ime(win);
                }
                win.arena.active_node = hit.map(|(n, _)| n);
                win.arena.active_action = pressed_action;
                win.arena.begin_press((lx, ly));
                win.touch = Some(TouchState {
                    id: touch.id,
                    start: (lx, ly),
                    last: (lx, ly),
                    scrolling: false,
                    pressed_action,
                });
                win.request_redraw();
            }
            TouchPhase::Moved => {
                let Some(mut ts) = win.touch else {
                    return;
                };
                if ts.id != touch.id {
                    return;
                }
                if let Some((action_id, bounds)) = win.drag_target {
                    let (rx, ry) = win.arena.follow_drag(action_id, bounds, (lx, ly));
                    if !win.arena.auto_state_drag(action_id, rx)
                        && super::deliver::drag(&mut self.app, &win.arena, action_id, rx, ry)
                    {
                        self.mark_app_mutated();
                    }
                    ts.last = (lx, ly);
                    win.touch = Some(ts);
                    win.request_redraw();
                    return;
                }
                if !ts.scrolling && win.arena.finger_slides((lx, ly)) {
                    win.request_redraw();
                } else if !ts.scrolling {
                    let dist = (lx - ts.start.0).hypot(ly - ts.start.1);
                    if dist > TOUCH_SLOP {
                        ts.scrolling = true;
                        ts.pressed_action = None;
                        win.arena.active_node = None;
                        win.arena.active_action = None;
                        win.request_redraw();
                    }
                }
                if ts.scrolling {
                    let dx = lx - ts.last.0;
                    let dy = ly - ts.last.1;
                    let scrolled_y = win.arena.scroll_by(lx, ly, dy);
                    let scrolled_x = win.arena.scroll_by_x(lx, ly, dx);
                    if scrolled_y || scrolled_x {
                        win.request_redraw();
                    }
                }
                ts.last = (lx, ly);
                win.touch = Some(ts);
            }
            TouchPhase::Ended => {
                let Some(ts) = win.touch.take() else {
                    return;
                };
                if ts.id != touch.id {
                    win.touch = Some(ts);
                    return;
                }
                win.arena.hovered_node = None;
                win.arena.active_node = None;
                win.arena.active_action = None;
                if let Some((action_id, _)) = win.drag_target.take() {
                    let drop = win.arena.update_drag(lx, ly);
                    if drop.is_some() {
                        win.arena.last_drop = drop;
                    }
                    win.arena.drag = None;
                    if super::deliver::drag_end(&mut self.app, &win.arena, action_id, drop) {
                        self.mark_app_mutated();
                    }
                    if let Some(tap) = win.arena.drag_tap(action_id) {
                        self.dispatch_action(win, tap);
                    }
                    win.request_redraw();
                    return;
                }
                if !ts.scrolling {
                    let hit = win.arena.hit_test(lx, ly);
                    if let Some(action) = win.arena.released_action(ts.pressed_action, hit) {
                        if !win.arena.auto_field_click(Some(action)) {
                            win.arena.set_pointer_focus_action(Some(action));
                            self.dispatch_action(win, action);
                        }
                    } else if hit.is_none() {
                        win.arena.auto_field_click(None);
                        win.arena.set_keyboard_focus_visible(false);
                    }
                    self.sync_ime(win);
                    // Android's Back closes the keyboard but the field keeps focus.
                    #[cfg(target_os = "android")]
                    if ts.pressed_action.and_then(crate::auto_field_of).is_some()
                        && let Some(keyboard) = win.keyboard.as_mut()
                    {
                        keyboard.set_open(true);
                    }
                }
                win.request_redraw();
            }
            TouchPhase::Cancelled => {
                if win.touch.is_some_and(|ts| ts.id == touch.id) {
                    win.touch = None;
                }
                win.drag_target = None;
                win.arena.drag = None;
                win.arena.hovered_node = None;
                win.arena.active_node = None;
                win.arena.active_action = None;
                win.request_redraw();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_activates_only_when_press_and_release_match() {
        assert_eq!(should_activate_release(Some(10), Some(10)), Some(10));
        assert_eq!(should_activate_release(None, Some(10)), None);
        assert_eq!(should_activate_release(Some(10), None), None);
        assert_eq!(should_activate_release(Some(10), Some(20)), None);
        assert_eq!(should_activate_release(None, None), None);
    }
}
