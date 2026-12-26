//! What the pointer does between press and release: sliding a control
//! ([`UiArena::slide_press`]) and the elastic give of a pressed surface
//! ([`crate::DivBuilder::press_effect`]). The motion constants come from
//! `rust-glass` (MIT/Apache-2.0, <https://github.com/MasterKPG/rust-glass>).

use super::{Action, ActionId, DRAG_SLOP, DivBuilder, NodeId, Rect, UiArena};
use crate::motion::Spring;
use std::collections::HashMap;
use std::time::Duration;

/// How long a finger rests before it drags a [`crate::DivBuilder::drag_after_hold`] node.
const DRAG_HOLD: Duration = Duration::from_millis(350);

/// How far an elastic edge gives when pulled by `distance`: it follows at first and never
/// goes past `limit`.
#[must_use]
pub fn rubber_band(distance: f32, limit: f32) -> f32 {
    if limit <= 0.0 {
        return 0.0;
    }
    let pull = distance.abs() * 0.55;
    distance.signum() * (1.0 - 1.0 / (pull / limit + 1.0)) * limit
}

/// The held pointer of a control that called [`UiArena::slide_press`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PressSlide {
    /// Logical pointer position at the press.
    pub start: (f32, f32),
    /// Current logical pointer position.
    pub pos: (f32, f32),
}

impl PressSlide {
    /// Sideways travel since the press, or `None` until it is more than a click.
    #[must_use]
    pub fn travel_x(&self) -> Option<f32> {
        let dx = self.pos.0 - self.start.0;
        (dx.abs() >= DRAG_SLOP).then_some(dx)
    }
}

/// Position and velocity of a spring.
type Sprung = (f32, f32);

/// The give of one pressed action; it outlives the press until it has settled.
#[derive(Debug, Clone, Copy)]
struct Give {
    press: Sprung,
    pull: [Sprung; 2],
    glow: Sprung,
    /// Where the pointer last touched it (logical px).
    at: (f32, f32),
    /// How far the surface can be pulled; depends on its height.
    limit: f32,
}

/// Pointer press of one window.
#[derive(Debug, Default)]
pub(crate) struct PressTracker {
    start: (f32, f32),
    pos: (f32, f32),
    /// A finger moved sideways on a sliding control, so it no longer scrolls the page.
    captured: bool,
    /// This frame's sliding controls, and what letting go of them does (`None`: a plain click).
    slides: HashMap<ActionId, Option<Option<ActionId>>>,
    gives: HashMap<ActionId, Give>,
}

impl PressTracker {
    /// Forgets the controls of the last frame. The press itself goes on.
    pub(crate) fn begin_frame(&mut self) {
        self.slides.clear();
    }
}

/// Settle time and damping ratio in, spring out.
fn tuned(response: f32, ratio: f32) -> Spring {
    Spring::with_duration(response, 1.0 - ratio)
}

/// Steps `s` towards `target`; `true` while it moves.
fn step(s: &mut Sprung, target: f32, spring: Spring, dt: f32) -> bool {
    *s = spring.step(s.0, s.1, target, dt);
    if (s.0 - target).abs() < 0.002 && s.1.abs() < 0.05 {
        *s = (target, 0.0);
        return false;
    }
    true
}

impl UiArena {
    /// Lets the pointer slide the clickable control `action` sideways, as a switch or a
    /// segmented control does. Call it every frame. Returns the pointer while `action` is held:
    /// every move then builds a new frame, and a sideways finger moves the control instead of
    /// scrolling the page. See [`Self::slide_release`] for what happens on release.
    pub fn slide_press(&mut self, action: impl Into<Action>) -> Option<PressSlide> {
        let action = action.into().id();
        self.press.slides.insert(action, None);
        (self.active_action == Some(action)).then_some(PressSlide {
            start: self.press.start,
            pos: self.press.pos,
        })
    }

    /// Decides what letting go of the sliding control `action` does, wherever the pointer is
    /// by then: run `run`, or nothing. Without this call the release is an ordinary click.
    pub fn slide_release(&mut self, action: impl Into<Action>, run: Option<ActionId>) {
        self.press.slides.insert(action.into().id(), Some(run));
    }

    /// The pointer went down at `pos`.
    pub(crate) fn begin_press(&mut self, pos: (f32, f32)) {
        (self.press.start, self.press.pos) = (pos, pos);
        self.press.captured = false;
    }

    /// The pointer moved to `pos`; `true` when a pressed control or a tracked region
    /// ([`super::PointerTracker`]) may want to follow it.
    pub(crate) fn pointer_followed(&mut self, pos: (f32, f32)) -> bool {
        self.press.pos = pos;
        let inside = self.pointer.contains_any(pos.0, pos.1);
        let was_inside = std::mem::replace(&mut self.pointer.was_in_tracked, inside);
        self.active_action.is_some() || inside || was_inside
    }

    /// A finger moved to `pos`; `true` when it slides a control and must not scroll.
    pub(crate) fn finger_slides(&mut self, pos: (f32, f32)) -> bool {
        self.press.pos = pos;
        let slides = |a: ActionId| self.press.slides.contains_key(&a);
        if !self.active_action.is_some_and(slides) {
            return false;
        }
        let (dx, dy) = (pos.0 - self.press.start.0, pos.1 - self.press.start.1);
        self.press.captured |= dx.abs() >= DRAG_SLOP && dx.abs() > dy.abs();
        self.press.captured
    }

    /// A finger went down on a draggable node: `true` when the drag has to wait until the
    /// finger has rested ([`DivBuilder::drag_after_hold`]).
    pub(crate) fn hold_before_drag(&mut self, node: NodeId, action: ActionId) -> bool {
        let waits = self.nodes[node].style.drag_after_hold;
        self.touch_hold = waits.then_some((action, self.now + DRAG_HOLD));
        if waits {
            self.redraw_after(DRAG_HOLD);
        }
        waits
    }

    /// The draggable node under `pos` once the finger has rested on it long enough.
    pub(crate) fn take_held_drag(&mut self, pos: (f32, f32)) -> Option<(NodeId, ActionId, Rect)> {
        let (action, _) = self.touch_hold.take_if(|(_, at)| *at <= self.now)?;
        self.hit_test_drag(pos.0, pos.1)
            .filter(|(_, a, _)| *a == action && !self.press.captured)
    }

    /// The action a release over `hit` runs after a press on `pressed`.
    pub(crate) fn released_action(
        &self,
        pressed: Option<ActionId>,
        hit: Option<ActionId>,
    ) -> Option<ActionId> {
        match self.press.slides.get(&pressed?) {
            Some(Some(run)) => *run,
            _ => pressed.filter(|_| pressed == hit),
        }
    }

    /// Advances the give of pressed surfaces; `true` while one moves.
    pub(crate) fn step_press_gives(&mut self, dt: f32) -> bool {
        let (start, pos) = match self.drag {
            Some(drag) => (drag.start, drag.pos),
            None => (self.press.start, self.press.pos),
        };
        let held = self.active_action;
        // Sliding off cancels the click, and the surface shows it.
        let inside = self
            .active_node
            .and_then(|n| self.nodes.get(n))
            .is_some_and(|n| n.contains_point(pos.0, pos.1));
        if let Some(action) = held {
            self.press.gives.entry(action).or_insert(Give {
                press: (0.0, 0.0),
                pull: [(0.0, 0.0); 2],
                glow: (0.0, 0.0),
                at: pos,
                limit: 12.0,
            });
        }
        let mut moving = false;
        let slides = &self.press.slides;
        self.press.gives.retain(|&action, g| {
            let held = held == Some(action);
            // A sliding control moves its thumb instead of leaning to the pointer.
            let slides = slides.contains_key(&action);
            let (press, spring) = match (held, inside || slides) {
                (true, true) => (1.0, tuned(0.24, 0.78)),
                (true, false) => (0.55, tuned(0.24, 0.78)),
                (false, _) => (0.0, tuned(0.40, 0.80)),
            };
            let mut moves = step(&mut g.press, press, spring, dt);
            if held {
                g.at = pos;
            }
            let pull = if held && !slides {
                [pos.0 - start.0, pos.1 - start.1].map(|d| rubber_band(d, g.limit))
            } else {
                [0.0; 2]
            };
            let spring = tuned(if held { 0.16 } else { 0.42 }, 0.62);
            for (s, target) in g.pull.iter_mut().zip(pull) {
                moves |= step(s, target, spring, dt);
            }
            let (glow, response) = if held { (1.0, 0.16) } else { (0.0, 0.55) };
            moves |= step(&mut g.glow, glow, tuned(response, 1.0), dt);
            moving |= moves;
            held || moves
        });
        moving
    }

    fn give_of(&self, node: NodeId) -> Option<&Give> {
        self.press.gives.get(&self.nodes[node].style.press_effect?)
    }

    /// Box of `node`, laid out at `rest`, under the pointer that presses it, and the scale of
    /// its content.
    pub(crate) fn press_shape(&mut self, node: NodeId, rest: Rect) -> (Rect, f32) {
        let Some(action) = self.nodes[node].style.press_effect else {
            return (rest, 1.0);
        };
        let Some(g) = self.press.gives.get_mut(&action) else {
            return (rest, 1.0);
        };
        g.limit = (rest.height * 0.42).clamp(4.0, 18.0);
        if self.reduced_motion {
            return (rest, 1.0);
        }
        // A fixed amount rather than a factor, so wide surfaces do not balloon.
        let grow = (rest.height * 0.16).min(7.0) * g.press.0;
        let (px, py) = (g.pull[0].0, g.pull[1].0);
        let w = (rest.width + grow + px.abs() * 0.55 - py.abs() * 0.22).max(1.0);
        let h = (rest.height + grow + py.abs() * 0.55 - px.abs() * 0.22).max(1.0);
        let shape = Rect {
            x: rest.x + (rest.width - w + px) * 0.5,
            y: rest.y + (rest.height - h + py) * 0.5,
            width: w,
            height: h,
        };
        (shape, 1.0 + grow.max(0.0) / rest.height.max(1.0) * 0.45)
    }

    /// Light where the pointer pressed `node`: position in the node's own space, and strength.
    pub(crate) fn press_glow(&self, node: NodeId) -> Option<([f32; 2], f32)> {
        let g = self.give_of(node).filter(|g| g.glow.0 > 0.003)?;
        let xform = self.nodes[node].effective_transform;
        let (x, y) = super::transform::inverse_transform_point(xform, g.at.0, g.at.1)?;
        Some(([x, y], g.glow.0.clamp(0.0, 1.0)))
    }
}

impl DivBuilder {
    /// Makes this surface give way while `action` is pressed: it swells, stretches towards the
    /// pointer, lights up where it is touched and springs back on release. `action` is usually
    /// the one of this node's own `on_click`, but it can belong to a parent (the box of a
    /// checkbox whose whole row is clickable). Under [`UiArena::reduced_motion`] only the light
    /// is left.
    pub fn press_effect(mut self, action: impl Into<Action>) -> Self {
        self.style.press_effect = Some(action.into().id());
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::div;

    const REST: Rect = Rect {
        x: 100.0,
        y: 50.0,
        width: 120.0,
        height: 32.0,
    };

    fn pressed() -> (UiArena, NodeId) {
        let mut arena = UiArena::default();
        let node = div()
            .on_click(Action::from_id(7))
            .press_effect(Action::from_id(7))
            .build(&mut arena);
        arena.nodes[node].computed_bounds = REST;
        arena.active_action = Some(7);
        arena.active_node = Some(node);
        arena.begin_press((160.0, 66.0));
        (arena, node)
    }

    fn run(arena: &mut UiArena, frames: usize) -> bool {
        (0..frames).fold(false, |_, _| arena.step_press_gives(1.0 / 60.0))
    }

    #[test]
    fn rubber_band_should_follow_but_never_pass_its_limit() {
        assert_eq!(rubber_band(0.0, 10.0), 0.0);
        assert!(rubber_band(4.0, 10.0) > 1.0);
        assert!(rubber_band(1e6, 10.0) <= 10.0 && rubber_band(-1e6, 10.0) >= -10.0);
        assert_eq!(rubber_band(5.0, 0.0), 0.0);
    }

    #[test]
    fn a_pressed_surface_swells_leans_to_the_pointer_and_settles_back() {
        let (mut arena, node) = pressed();
        run(&mut arena, 40);
        let (held, scale) = arena.press_shape(node, REST);
        assert!((held.height - 32.0 * 1.16).abs() < 0.2, "{held:?}");
        assert!((held.x + held.width * 0.5 - 160.0).abs() < 0.1 && scale > 1.0);

        arena.pointer_followed((200.0, 66.0));
        run(&mut arena, 40);
        let (pulled, _) = arena.press_shape(node, REST);
        assert!(pulled.width > held.width + 2.0 && pulled.x + pulled.width * 0.5 > 163.0);

        (arena.active_action, arena.active_node) = (None, None);
        assert!(!run(&mut arena, 180), "it comes to rest");
        assert_eq!(arena.press_shape(node, REST), (REST, 1.0));
        assert!(arena.press_glow(node).is_none());
    }

    #[test]
    fn reduced_motion_keeps_the_shape_and_the_light() {
        let (mut arena, node) = pressed();
        arena.reduced_motion = true;
        run(&mut arena, 40);
        assert_eq!(arena.press_shape(node, REST), (REST, 1.0));
        assert!(arena.press_glow(node).is_some_and(|(_, s)| s > 0.9));
    }

    #[test]
    fn release_is_a_click_unless_the_slide_decided() {
        let mut arena = UiArena {
            active_action: Some(1),
            ..Default::default()
        };
        assert!(arena.slide_press(Action::from_id(1)).is_some());
        assert!(arena.slide_press(Action::from_id(2)).is_none());
        assert_eq!(arena.released_action(Some(1), Some(1)), Some(1));
        assert_eq!(arena.released_action(Some(1), None), None);
        arena.slide_release(Action::from_id(1), Some(2));
        assert_eq!(arena.released_action(Some(1), None), Some(2));
        arena.slide_release(Action::from_id(1), None);
        assert_eq!(arena.released_action(Some(1), Some(1)), None);
        assert_eq!(arena.released_action(None, Some(1)), None);
    }

    #[test]
    fn a_finger_slides_sideways_and_scrolls_down() {
        let mut arena = UiArena {
            active_action: Some(1),
            ..Default::default()
        };
        arena.begin_press((0.0, 0.0));
        assert!(!arena.finger_slides((20.0, 0.0)), "not a sliding control");
        arena.slide_press(Action::from_id(1));
        assert!(!arena.finger_slides((2.0, 12.0)));
        assert!(arena.finger_slides((14.0, 12.0)));
        assert!(arena.finger_slides((14.0, 90.0)), "it keeps the finger");
    }
}
