//! Hover-lift and press-scale micro-interactions (see
//! [`crate::DivBuilder::hover_lift`] / [`crate::DivBuilder::press_scale`]).

use super::{NodeId, UiArena};
use crate::motion::Easing;

impl UiArena {
    fn micro_on(&self, node: NodeId) -> bool {
        !self.reduced_motion && self.nodes.get(node).is_some()
    }

    /// Own visual scale of `node` including its press feedback.
    pub(crate) fn micro_scale(&self, node: NodeId) -> f32 {
        let style = &self.nodes[node].style;
        let base = style.scale;
        if style.press_scale == 1.0 || !self.micro_on(node) {
            return base;
        }
        let t = self.node_press_progress.get(&node).copied().unwrap_or(0.0);
        base * (1.0 + (style.press_scale - 1.0) * Easing::EaseOut.apply(t))
    }

    /// Vertical offset (negative = up) of `node` from its hover lift.
    pub(crate) fn micro_lift(&self, node: NodeId) -> f32 {
        let lift = self.nodes[node].style.hover_lift;
        if lift == 0.0 || !self.micro_on(node) {
            return 0.0;
        }
        -lift * Easing::EaseOut.apply(self.node_hover_factor(node))
    }

    /// Advances press progress toward the pressed node; returns `true` while moving.
    pub(crate) fn step_press(&mut self, dt: f32) -> bool {
        // Press in over ~fast_ms, release a little slower so the bounce back reads.
        let fast = self.motion.fast_ms.max(1) as f32 / 1000.0;
        let (down, up) = (dt / (fast * 0.6), dt / fast);
        if let Some(n) = self.active_node {
            self.node_press_progress.entry(n).or_insert(0.0);
        }
        let active = self.active_node;
        let mut moving = self.step_press_gives(dt);
        self.node_press_progress.retain(|&n, p| {
            if active == Some(n) {
                *p = (*p + down).min(1.0);
                moving |= *p < 1.0;
            } else {
                *p = (*p - up).max(0.0);
                moving |= *p > 0.0;
            }
            *p > 0.0 || active == Some(n)
        });
        moving
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::div;
    use crate::element::Action;

    #[test]
    fn press_scale_should_ease_in_while_pressed_and_respect_reduced_motion() {
        let mut arena = UiArena::default();
        let n = div()
            .press_scale(0.9)
            .on_click(Action::from_id(1))
            .build(&mut arena);
        assert_eq!(arena.micro_scale(n), 1.0);
        arena.active_node = Some(n);
        for _ in 0..30 {
            arena.step_press(1.0 / 60.0);
        }
        assert!((arena.micro_scale(n) - 0.9).abs() < 1e-3);
        arena.reduced_motion = true;
        assert_eq!(arena.micro_scale(n), 1.0);
        arena.active_node = None;
        for _ in 0..30 {
            arena.step_press(1.0 / 60.0);
        }
        assert!(arena.node_press_progress.is_empty());
    }
}
