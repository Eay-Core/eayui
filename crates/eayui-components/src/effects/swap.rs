//! [`Swap`]: two states of one control that trade places with a transition.

use eayui_core::{NodeId, Spring, UiArena, div};

const SWAP_KEY: u64 = 0x5357_4150_0000_0000;

/// How a [`Swap`] trades one child for the other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SwapMotion {
    /// Cross-fade in place.
    Fade,
    /// Quarter turn while cross-fading (menu ↔ close, sun ↔ moon).
    #[default]
    Rotate,
    /// One shrinks away as the other grows in (play ↔ pause).
    Scale,
    /// The old one leaves upward as the new one rises from below (copy ↔ copied).
    Slide,
}

/// `(opacity, scale, rotation in degrees, vertical offset)` of a [`Swap`] child
/// that is `presence` of the way in (`1.0` = fully shown).
///
/// `entering` is `true` for the child of the active state; the leaving child
/// turns and travels the opposite way so the two read as one motion.
#[must_use]
pub fn swap_pose(
    motion: SwapMotion,
    presence: f32,
    entering: bool,
    distance: f32,
) -> (f32, f32, f32, f32) {
    let dir = if entering { 1.0 } else { -1.0 };
    let rest = 1.0 - presence;
    let opacity = presence.clamp(0.0, 1.0);
    match motion {
        SwapMotion::Fade => (opacity, 1.0, 0.0, 0.0),
        SwapMotion::Rotate => (opacity, 0.5 + 0.5 * presence, -dir * 90.0 * rest, 0.0),
        SwapMotion::Scale => (opacity, 0.5 + 0.5 * presence, 0.0, 0.0),
        SwapMotion::Slide => (opacity, 1.0, 0.0, dir * distance * rest),
    }
}

/// Shows `on` while `active` and `off` otherwise, animating between the two.
///
/// Built for icon and label toggles: theme switch, play / pause, menu / close,
/// copy / copied. Put the click handler on the parent; the child that is
/// fully hidden is left out of the tree, so it can never take a click.
#[derive(Debug, Clone, Copy)]
pub struct Swap {
    key: u64,
    active: bool,
    on: NodeId,
    off: NodeId,
    motion: SwapMotion,
    spring: Spring,
    distance: f32,
}

impl Swap {
    /// Creates a swap keyed by a stable `key`: `on` shows while `active`, `off` otherwise.
    #[must_use]
    pub const fn new(key: u64, active: bool, on: NodeId, off: NodeId) -> Self {
        Self {
            key,
            active,
            on,
            off,
            motion: SwapMotion::Rotate,
            spring: Spring::SNAPPY,
            distance: 12.0,
        }
    }

    /// Transition style (default [`SwapMotion::Rotate`]).
    #[must_use]
    pub const fn motion(mut self, motion: SwapMotion) -> Self {
        self.motion = motion;
        self
    }

    /// Spring driving the transition (default [`Spring::SNAPPY`]; try [`Spring::BOUNCY`]).
    #[must_use]
    pub const fn spring(mut self, spring: Spring) -> Self {
        self.spring = spring;
        self
    }

    /// Travel in logical pixels for [`SwapMotion::Slide`] (default `12`).
    #[must_use]
    pub const fn distance(mut self, distance: f32) -> Self {
        self.distance = distance;
        self
    }

    /// Emits the stacked pair into `arena`.
    pub fn build(self, arena: &mut UiArena) -> NodeId {
        let target = if self.active { 1.0 } else { 0.0 };
        let t = arena.animate_spring_with(SWAP_KEY ^ self.key, target, self.spring);
        // The active child is laid out normally and sizes the box; the other
        // one is stacked on top of it for as long as it is still visible.
        let (shown, hidden, presence) = if self.active {
            (self.on, self.off, t)
        } else {
            (self.off, self.on, 1.0 - t)
        };
        let pose = |child: NodeId, presence: f32, entering: bool| {
            let (opacity, scale, rotate, dy) =
                swap_pose(self.motion, presence, entering, self.distance);
            div()
                .row()
                .items_center()
                .justify_center()
                .opacity(opacity)
                .scale(scale)
                .rotate(rotate)
                .translate(0.0, dy)
                .child(child)
        };
        let mut kids = vec![pose(shown, presence, true).build(arena)];
        if 1.0 - presence > 0.01 {
            kids.push(
                pose(hidden, 1.0 - presence, false)
                    .absolute()
                    .inset_all(0.0)
                    .build(arena),
            );
        }
        div()
            .row()
            .items_center()
            .justify_center()
            .shrink_0()
            .children(kids)
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swap_pose_should_meet_at_rest_and_mirror_the_two_children() {
        for motion in [
            SwapMotion::Fade,
            SwapMotion::Rotate,
            SwapMotion::Scale,
            SwapMotion::Slide,
        ] {
            assert_eq!(swap_pose(motion, 1.0, true, 12.0), (1.0, 1.0, 0.0, 0.0));
            assert_eq!(swap_pose(motion, 0.0, false, 12.0).0, 0.0);
        }
        let (_, _, turn_in, _) = swap_pose(SwapMotion::Rotate, 0.5, true, 12.0);
        let (_, _, turn_out, _) = swap_pose(SwapMotion::Rotate, 0.5, false, 12.0);
        assert_eq!((turn_in, turn_out), (-45.0, 45.0));
        let (_, _, _, rise) = swap_pose(SwapMotion::Slide, 0.0, true, 12.0);
        let (_, _, _, leave) = swap_pose(SwapMotion::Slide, 0.0, false, 12.0);
        assert_eq!((rise, leave), (12.0, -12.0));
    }

    #[test]
    fn swap_should_stack_both_children_only_while_changing() {
        let mut arena = UiArena::default();
        let frame = |arena: &mut UiArena, active: bool| {
            arena.clear();
            let on = div().w(16.0).h(16.0).build(arena);
            let off = div().w(16.0).h(16.0).build(arena);
            let swap = Swap::new(1, active, on, off).build(arena);
            (arena.nodes[swap].children.clone(), on, off)
        };
        // At rest only the current child is in the tree.
        let (kids, _, off) = frame(&mut arena, false);
        assert_eq!(kids.len(), 1);
        assert_eq!(arena.nodes[kids[0]].children, [off]);
        // Mid-change the new child sizes the box and the old one fades out on top.
        frame(&mut arena, true);
        arena.step_animations(1.0 / 60.0);
        let (kids, on, off) = frame(&mut arena, true);
        assert_eq!(kids.len(), 2);
        assert_eq!(arena.nodes[kids[0]].children, [on]);
        assert_eq!(arena.nodes[kids[1]].children, [off]);
        assert!(arena.nodes[kids[1]].style.position_absolute);
        for _ in 0..120 {
            arena.step_animations(1.0 / 60.0);
        }
        let (kids, on, _) = frame(&mut arena, true);
        assert_eq!(kids.len(), 1);
        assert_eq!(arena.nodes[kids[0]].children, [on]);
    }
}
