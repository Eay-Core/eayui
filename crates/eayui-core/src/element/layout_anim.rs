//! Automatic layout (FLIP) animation for keyed nodes and drag-drop settle.
//!
//! A node with [`crate::DivBuilder::layout_key`] remembers where it was painted.
//! When layout moves it, the old-minus-new offset is applied as a translate and
//! sprung back to zero, so the node (and its subtree) glides to its new slot.

use super::{DragSession, NodeId, UiArena};

/// Per-key layout animation state.
#[derive(Debug, Clone, Copy, Default)]
pub struct LayoutAnim {
    target: (f32, f32),
    offset: (f32, f32),
    vel: (f32, f32),
    seen: bool,
}

/// Layout key a [`crate::DivBuilder::on_drag`] source uses for drop settle animation.
#[must_use]
pub const fn drag_layout_key(action: crate::ActionId) -> u64 {
    action | (1 << 63)
}

const SETTLED: f32 = 0.35;

impl UiArena {
    /// Starts a layout pass: every key must be seen again or it is dropped.
    pub(crate) fn layout_anims_begin(&mut self) {
        for a in self.layout_anims.values_mut() {
            a.seen = false;
        }
    }

    /// Ends a layout pass: forgets unseen keys, pending seeds and the consumed drop.
    pub(crate) fn layout_anims_end(&mut self) {
        self.layout_anims.retain(|_, a| a.seen);
        self.layout_seeds.clear();
        self.last_drop = None;
    }

    /// Applies the FLIP offset for `node` laid out at absolute `(x, y)`.
    ///
    /// `origin_y` is the nearest scroll container's content origin, so scrolling
    /// alone never starts an animation.
    pub(crate) fn flip(
        &mut self,
        node: NodeId,
        x: f32,
        y: f32,
        origin_y: Option<f32>,
    ) -> (f32, f32) {
        let Some(key) = self.nodes[node].style.layout_key else {
            return (x, y);
        };
        let rel = (x, y - origin_y.unwrap_or(0.0));
        if self.reduced_motion {
            self.layout_seeds.remove(&key);
            let a = self.layout_anims.entry(key).or_default();
            *a = LayoutAnim {
                target: rel,
                seen: true,
                ..LayoutAnim::default()
            };
            return (x, y);
        }
        let seed = self.layout_seeds.remove(&key);
        let a = self.layout_anims.entry(key).or_insert(LayoutAnim {
            target: rel,
            ..LayoutAnim::default()
        });
        if !a.seen {
            if let Some((sx, sy)) = seed {
                a.offset = (sx - x, sy - y);
                a.vel = (0.0, 0.0);
            } else {
                a.offset.0 += a.target.0 - rel.0;
                a.offset.1 += a.target.1 - rel.1;
            }
            a.target = rel;
            a.seen = true;
        }
        let (ox, oy) = a.offset;
        if ox.abs() > SETTLED || oy.abs() > SETTLED {
            self.wants_continuous_frame = true;
            if self.nodes[node].style.z_index == 0 {
                self.nodes[node].style.z_index = 2;
            }
        }
        (x + ox, y + oy)
    }

    /// Makes `key` start its next layout at absolute `(x, y)` and glide to its slot.
    pub fn seed_layout_from(&mut self, key: u64, pos: (f32, f32)) {
        self.layout_seeds.insert(key, pos);
    }

    /// The drag released since the last layout, if `source` started it.
    #[must_use]
    pub fn released_drag(&self, source: crate::ActionId) -> Option<DragSession> {
        self.last_drop.filter(|d| d.source == source)
    }

    /// Springs every offset toward zero; returns `true` while any is moving.
    pub(crate) fn step_layout_anims(&mut self, dt: f32) -> bool {
        // Critically damped; settles in about `motion.normal_ms`.
        let w = 6.0 / (self.motion.normal_ms.max(1) as f32 / 1000.0);
        let spring = crate::motion::Spring::new(w * w, 2.0 * w);
        let mut moving = false;
        for a in self.layout_anims.values_mut() {
            for (o, v) in [
                (&mut a.offset.0, &mut a.vel.0),
                (&mut a.offset.1, &mut a.vel.1),
            ] {
                if o.abs() <= SETTLED && v.abs() <= SETTLED {
                    (*o, *v) = (0.0, 0.0);
                    continue;
                }
                (*o, *v) = spring.step(*o, *v, 0.0, dt);
                moving = true;
            }
        }
        moving
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{div, layout::compute_layout, text::TextEngine};

    fn frame(arena: &mut UiArena, engine: &mut TextEngine, first: bool) -> f32 {
        arena.clear();
        let spacer = div().h(if first { 0.0 } else { 100.0 }).build(arena);
        let item = div().w(10.0).h(10.0).layout_key(7).build(arena);
        let root = div().col().child(spacer).child(item).build(arena);
        compute_layout(arena, root, 200.0, 200.0, engine).expect("layout");
        arena.nodes[item].computed_bounds.y
    }

    #[test]
    fn moved_key_should_start_at_old_position_and_settle() {
        let mut arena = UiArena::default();
        let mut engine = TextEngine::new();
        assert_eq!(frame(&mut arena, &mut engine, true), 0.0);
        assert!((frame(&mut arena, &mut engine, false) - 0.0).abs() < 0.01);
        for _ in 0..120 {
            arena.step_layout_anims(1.0 / 60.0);
        }
        assert!((frame(&mut arena, &mut engine, false) - 100.0).abs() < 0.5);
    }

    #[test]
    fn seed_should_override_previous_position() {
        let mut arena = UiArena::default();
        let mut engine = TextEngine::new();
        frame(&mut arena, &mut engine, true);
        arena.seed_layout_from(7, (0.0, 40.0));
        assert!((frame(&mut arena, &mut engine, true) - 40.0).abs() < 0.01);
    }
}
