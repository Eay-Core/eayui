//! [`Magnetic`]: a wrapper whose content leans toward the pointer.

use eayui_core::{NodeId, Spring, UiArena, div};

const MAGNET_KEY: u64 = 0x4D41_474E_0000_0000;

/// How far content of `size` should shift when the pointer is at `local`
/// (both measured from the content's top-left corner).
///
/// The shift is the pointer's distance from the centre times `strength`,
/// limited to `max` logical pixels in any direction.
#[must_use]
pub fn magnetic_offset(local: (f32, f32), size: (f32, f32), strength: f32, max: f32) -> (f32, f32) {
    let dx = (local.0 - size.0 / 2.0) * strength;
    let dy = (local.1 - size.1 / 2.0) * strength;
    let len = dx.hypot(dy);
    if len > max && len > 0.0 {
        (dx * max / len, dy * max / len)
    } else {
        (dx, dy)
    }
}

/// Pulls its child a few pixels toward the pointer while hovered and lets it
/// spring back on leave: the "magnetic button" effect.
///
/// Only the picture moves; the hover area and the layout stay where they are,
/// so the child never runs away from the pointer. Stays still under
/// `UiArena::reduced_motion`.
#[derive(Debug, Clone, Copy)]
pub struct Magnetic {
    key: u64,
    child: NodeId,
    strength: f32,
    max_offset: f32,
    spring: Spring,
}

impl Magnetic {
    /// Wraps `child`; `key` must be stable and unique on screen.
    #[must_use]
    pub const fn new(key: u64, child: NodeId) -> Self {
        Self {
            key,
            child,
            strength: 0.3,
            max_offset: 10.0,
            spring: Spring::new(220.0, 18.0),
        }
    }

    /// Share of the pointer's distance from the centre the child follows (default `0.3`).
    #[must_use]
    pub const fn strength(mut self, strength: f32) -> Self {
        self.strength = strength;
        self
    }

    /// Farthest the child may move, in logical pixels (default `10`).
    #[must_use]
    pub const fn max_offset(mut self, max_offset: f32) -> Self {
        self.max_offset = max_offset;
        self
    }

    /// Spring that follows the pointer and snaps back (default lightly bouncy).
    #[must_use]
    pub const fn spring(mut self, spring: Spring) -> Self {
        self.spring = spring;
        self
    }

    /// Emits the tracked wrapper into `arena`.
    pub fn build(self, arena: &mut UiArena) -> NodeId {
        let key = MAGNET_KEY ^ self.key.wrapping_mul(8191);
        let (tx, ty) = match arena.pointer_in(key) {
            Some((x, y, bounds)) if !arena.reduced_motion => magnetic_offset(
                (x, y),
                (bounds.width, bounds.height),
                self.strength,
                self.max_offset.max(0.0),
            ),
            _ => (0.0, 0.0),
        };
        let x = arena.animate_spring_with(key, tx, self.spring);
        let y = arena.animate_spring_with(key ^ 1, ty, self.spring);
        let inner = div().row().translate(x, y).child(self.child).build(arena);
        div()
            .row()
            .shrink_0()
            .track_bounds(key)
            .child(inner)
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eayui_core::Rect;

    #[test]
    fn magnetic_offset_should_follow_the_pointer_up_to_the_limit() {
        let size = (100.0, 40.0);
        assert_eq!(magnetic_offset((50.0, 20.0), size, 0.3, 10.0), (0.0, 0.0));
        let (dx, dy) = magnetic_offset((70.0, 20.0), size, 0.3, 10.0);
        assert!((dx - 6.0).abs() < 1e-5 && dy == 0.0);
        // Far corner: direction is kept, length is capped.
        let (dx, dy) = magnetic_offset((100.0, 40.0), size, 1.0, 10.0);
        assert!((dx.hypot(dy) - 10.0).abs() < 1e-4);
        assert!(dx > dy && dy > 0.0);
    }

    #[test]
    fn magnetic_should_lean_toward_the_pointer_and_return_on_leave() {
        let mut arena = UiArena::default();
        let key = MAGNET_KEY ^ 3_u64.wrapping_mul(8191);
        let frame = |arena: &mut UiArena| {
            arena.clear();
            let child = div().w(100.0).h(40.0).build(arena);
            let outer = Magnetic::new(3, child).build(arena);
            let inner = arena.nodes[outer].children[0];
            for _ in 0..60 {
                arena.step_animations(1.0 / 60.0);
            }
            arena.nodes[inner].style.translate_x
        };
        assert_eq!(frame(&mut arena), 0.0);
        let bounds = Rect {
            x: 10.0,
            y: 10.0,
            width: 100.0,
            height: 40.0,
        };
        arena.pointer.tracked_rects.insert(key, (bounds, None));
        arena.pointer.pos = Some((90.0, 30.0));
        frame(&mut arena);
        assert!((frame(&mut arena) - 9.0).abs() < 0.2);
        arena.pointer.pos = None;
        frame(&mut arena);
        assert!(frame(&mut arena).abs() < 0.2);
    }
}
