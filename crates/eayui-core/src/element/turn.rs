//! Dragging, and dragging a control round its middle as one turns a knob.
//!
//! A drag normally tells how far across the node the pointer is. A control that called
//! [`UiArena::bind_turn`] gets the angle it was turned to instead, through the same messages.

use super::{ActionId, DragSession, NodeId, Rect, UiArena};
use std::f32::consts::{PI, TAU};

/// Pointer travel in logical pixels from one end to the other with [`TurnSpec::slide`].
const SLIDE_TRAVEL: (f32, f32) = (190.0, 190.0);
/// How far past an end the pointer is followed, in radians.
const PAST_END: f32 = 1.0;
/// Pointer travel in logical pixels up to which a drag is still a tap.
const TAP_SLOP: f32 = 4.0;

/// How one control turns. See [`UiArena::bind_turn`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TurnSpec {
    /// Current position, `0.0..=1.0`.
    pub ratio: f32,
    /// Angle from one end to the other in radians. One full turn when `endless`.
    pub sweep: f32,
    /// Steps from one end to the other; `0` turns smoothly.
    pub steps: u32,
    /// Has no ends: after `1.0` comes `0.0`.
    pub endless: bool,
    /// Follows a drag up or to the right instead of a drag around the middle.
    pub slide: bool,
}

/// The control being turned.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Turning {
    action: ActionId,
    last: (f32, f32),
    /// Position without steps; leaves `0..=1` past an end or after a full turn.
    raw: f32,
}

impl TurnSpec {
    /// The position `raw` stands for, on a step and between the ends.
    fn settled(&self, raw: f32) -> f32 {
        let steps = self.steps as f32;
        let on_step = if self.steps == 0 {
            raw
        } else {
            (raw * steps).round() / steps
        };
        if self.endless {
            on_step.rem_euclid(1.0)
        } else {
            on_step.clamp(0.0, 1.0)
        }
    }

    /// `raw` after the pointer went from `last` to `pos` on a control within `bounds`.
    /// Sliding, `travel` pixels lead from end to end; `0.0` leaves a direction out.
    fn turned(
        &self,
        raw: f32,
        bounds: Rect,
        travel: (f32, f32),
        last: (f32, f32),
        pos: (f32, f32),
    ) -> f32 {
        let sweep = if self.endless {
            TAU
        } else {
            self.sweep.max(0.01)
        };
        let by = if self.slide {
            let part = |by: f32, all: f32| if all > 0.0 { by / all } else { 0.0 };
            part(pos.0 - last.0, travel.0) - part(pos.1 - last.1, travel.1)
        } else {
            let (cx, cy) = (
                bounds.x + bounds.width * 0.5,
                bounds.y + bounds.height * 0.5,
            );
            let near = |p: (f32, f32)| (p.0 - cx).hypot(p.1 - cy) < bounds.width * 0.06;
            if near(last) || near(pos) {
                // The angle means nothing this close to the middle.
                return raw;
            }
            let angle = |p: (f32, f32)| (p.1 - cy).atan2(p.0 - cx);
            ((angle(pos) - angle(last) + PI).rem_euclid(TAU) - PI) / sweep
        };
        if self.endless {
            raw + by
        } else {
            (raw + by).clamp(-PAST_END / sweep, 1.0 + PAST_END / sweep)
        }
    }
}

impl UiArena {
    /// Makes a drag of `action` turn it round its middle. Call it every frame, next to
    /// [`crate::DivBuilder::on_drag`]. The drag then carries the position it was turned to,
    /// `0.0..=1.0`, and starts from `spec.ratio` wherever it is taken hold of.
    ///
    /// Returns the position without steps while it is held: past `0.0..=1.0` when pulled
    /// against an end or turned round fully.
    pub fn bind_turn(&mut self, action: ActionId, spec: TurnSpec) -> Option<f32> {
        self.bind_track(action, spec, SLIDE_TRAVEL)
    }

    /// [`Self::bind_turn`] for a control that slides ([`TurnSpec::slide`]) along a track:
    /// `travel` is how many logical pixels to the right and up lead from one end to the other.
    /// `0.0` leaves a direction out, so `(0.0, 180.0)` is a fader 180 pixels long.
    pub fn bind_track(
        &mut self,
        action: ActionId,
        spec: TurnSpec,
        travel: (f32, f32),
    ) -> Option<f32> {
        self.turns.insert(action, (spec, travel));
        let held = self.drag.is_some_and(|d| d.source == action);
        let turning = self.turning.filter(|t| held && t.action == action);
        turning.map(|t| t.raw)
    }

    /// Starts dragging `action` at `pos` and returns the ratio across and down `bounds`.
    pub(crate) fn begin_drag(
        &mut self,
        action: ActionId,
        bounds: Rect,
        pos: (f32, f32),
    ) -> (f32, f32) {
        self.drag = Some(DragSession {
            source: action,
            source_bounds: bounds,
            start: pos,
            pos,
            target: None,
            target_bounds: None,
        });
        self.drag_still = true;
        self.drag_lifted = false;
        self.turning = self.turns.get(&action).map(|(spec, _)| Turning {
            action,
            last: pos,
            raw: spec.ratio,
        });
        self.drag_ratio(action, bounds, pos)
    }

    /// Moves the drag of `action` to `pos` and returns the ratio across and down `bounds`.
    pub(crate) fn follow_drag(
        &mut self,
        action: ActionId,
        bounds: Rect,
        pos: (f32, f32),
    ) -> (f32, f32) {
        self.update_drag(pos.0, pos.1);
        if let Some(d) = self.drag {
            self.drag_still &= (pos.0 - d.start.0).hypot(pos.1 - d.start.1) <= TAP_SLOP;
        }
        self.drag_ratio(action, bounds, pos)
    }

    /// The click of the node that was dragged by `action`, if the drag never went anywhere:
    /// a node with both [`crate::DivBuilder::on_drag`] and [`crate::DivBuilder::on_click`]
    /// can be dragged and tapped. A button inside it is tapped before the node itself.
    pub(crate) fn drag_tap(&self, action: ActionId) -> Option<ActionId> {
        if !self.drag_still {
            return None;
        }
        let id = self.nodes.iter().position(|n| n.on_drag == Some(action))?;
        let inside = self.last_drop.and_then(|d| self.click_within(id, d.start));
        inside.or(self.nodes[id].on_click)
    }

    /// The click of the topmost node under `pos` in the tree of `id`.
    fn click_within(&self, id: NodeId, pos: (f32, f32)) -> Option<ActionId> {
        let node = self.nodes.get(id)?;
        if !node.contains_point(pos.0, pos.1) {
            return None;
        }
        let mut children = node.children.iter().rev();
        children
            .find_map(|child| self.click_within(*child, pos))
            .or(node.on_click)
    }

    /// The action that arrow keys move while `action` has the focus: a node that can be both
    /// clicked and dragged is focused by its click.
    pub(crate) fn adjusted_by(&self, action: ActionId) -> ActionId {
        let mut nodes = self.nodes.iter().filter(|n| n.on_click == Some(action));
        nodes.find_map(|n| n.on_drag).unwrap_or(action)
    }

    fn drag_ratio(&mut self, action: ActionId, bounds: Rect, pos: (f32, f32)) -> (f32, f32) {
        if let Some(turning) = self.turning.as_mut().filter(|t| t.action == action)
            && let Some(&(spec, travel)) = self.turns.get(&action)
        {
            turning.raw = spec.turned(turning.raw, bounds, travel, turning.last, pos);
            turning.last = pos;
            return (spec.settled(turning.raw), 0.5);
        }
        (
            ((pos.0 - bounds.x) / bounds.width.max(1.0)).clamp(0.0, 1.0),
            ((pos.1 - bounds.y) / bounds.height.max(1.0)).clamp(0.0, 1.0),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOX: Rect = Rect {
        x: 0.0,
        y: 0.0,
        width: 100.0,
        height: 100.0,
    };
    const KNOB: TurnSpec = TurnSpec {
        ratio: 0.5,
        sweep: PI,
        steps: 0,
        endless: false,
        slide: false,
    };

    fn at(turn: f32) -> (f32, f32) {
        (50.0 + 40.0 * turn.cos(), 50.0 + 40.0 * turn.sin())
    }

    #[test]
    fn a_plain_drag_is_a_ratio_of_the_box() {
        let mut arena = UiArena::default();
        assert_eq!(arena.begin_drag(1, BOX, (25.0, 50.0)), (0.25, 0.5));
        assert_eq!(arena.follow_drag(1, BOX, (300.0, -4.0)), (1.0, 0.0));
    }

    #[test]
    fn a_knob_turns_from_where_it_is_held_and_stops_at_its_ends() {
        let mut arena = UiArena::default();
        assert_eq!(arena.bind_turn(1, KNOB), None);
        // Across the seam of `atan2`, where the angle jumps from PI to -PI.
        assert_eq!(arena.begin_drag(1, BOX, at(PI - 0.2)).0, 0.5);
        let (r, _) = arena.follow_drag(1, BOX, at(PI + 0.2));
        assert!((r - (0.5 + 0.4 / PI)).abs() < 1e-3, "{r}");
        for i in 0..20 {
            arena.follow_drag(1, BOX, at(PI + 0.2 + i as f32 * 0.2));
        }
        assert_eq!(arena.follow_drag(1, BOX, at(PI + 4.0)).0, 1.0);
        let raw = arena.bind_turn(1, KNOB).unwrap();
        assert!(raw > 1.0 && raw <= 1.0 + PAST_END / PI + 1e-3, "{raw}");
        arena.drag = None;
        assert_eq!(arena.bind_turn(1, KNOB), None);
    }

    #[test]
    fn steps_snap_and_an_endless_knob_goes_round() {
        let stepped = TurnSpec { steps: 4, ..KNOB };
        assert_eq!(stepped.settled(0.6), 0.5);
        assert_eq!(stepped.settled(1.3), 1.0);
        let endless = TurnSpec {
            endless: true,
            steps: 8,
            ..KNOB
        };
        assert_eq!(endless.settled(1.13), 0.125);
        assert_eq!(endless.settled(-0.25), 0.75);
        assert_eq!(endless.settled(0.99), 0.0);
        let slide = TurnSpec {
            slide: true,
            ..KNOB
        };
        let up = |travel| slide.turned(0.5, BOX, travel, (0.0, 0.0), (50.0, -20.0));
        assert!((up((200.0, 200.0)) - 0.85).abs() < 1e-3);
        assert!(
            (up((0.0, 200.0)) - 0.6).abs() < 1e-3,
            "a fader goes up only"
        );
    }

    #[test]
    fn a_node_with_both_is_tapped_and_still_moves_with_the_arrows() {
        let mut arena = UiArena::default();
        let id = crate::Action::from_id;
        crate::div()
            .on_click(id(7))
            .on_drag(id(8))
            .build(&mut arena);
        assert_eq!((arena.adjusted_by(7), arena.adjusted_by(9)), (8, 9));
        let at = Rect {
            width: 100.0,
            height: 100.0,
            ..Default::default()
        };
        arena.begin_drag(8, at, (10.0, 10.0));
        arena.follow_drag(8, at, (12.0, 11.0));
        assert_eq!(arena.drag_tap(8), Some(7));
        arena.follow_drag(8, at, (60.0, 10.0));
        arena.follow_drag(8, at, (10.0, 10.0));
        assert_eq!(arena.drag_tap(8), None, "back again is no tap");
    }

    #[test]
    fn a_button_inside_a_draggable_node_is_tapped_first() {
        let mut arena = UiArena::default();
        let id = crate::Action::from_id;
        let button = crate::div().on_click(id(1)).build(&mut arena);
        let card = crate::div().on_click(id(2)).on_drag(id(3)).child(button);
        let card = card.build(&mut arena);
        arena.nodes[card].computed_bounds = BOX;
        arena.nodes[button].computed_bounds = Rect { width: 20.0, ..BOX };
        for (x, tapped) in [(10.0, 1), (60.0, 2)] {
            arena.begin_drag(3, BOX, (x, 10.0));
            arena.last_drop = arena.drag.take();
            assert_eq!(arena.drag_tap(3), Some(tapped));
        }
    }
}
