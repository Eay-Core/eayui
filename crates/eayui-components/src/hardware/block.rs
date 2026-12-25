//! Rounded blocks with a height, shared by [`super::HardwareFader`] and [`super::Keycap`].

use super::{BLACK, Material};
use eayui_core::{BoxShadow, DivBuilder, Gradient, NodeId, UiArena, div};

/// CSS angle of a gradient that runs away from the light.
pub(super) const AWAY: f32 = 150.0;

/// A rectangle `[x, y, w, h]` with corners of radius `r`.
pub(super) fn rect([x, y, w, h]: [f32; 4], r: f32) -> DivBuilder {
    div()
        .absolute()
        .inset(Some(y), None, None, Some(x))
        .w(w)
        .h(h)
        .rounded(r)
}

/// `at` with every side moved out by `by`.
pub(super) fn grow([x, y, w, h]: [f32; 4], by: f32) -> [f32; 4] {
    [x - by, y - by, w + by * 2.0, h + by * 2.0]
}

/// A block that narrows from its foot to its top, both `[x, y, w, h]` and a corner radius.
pub(super) struct Block {
    pub foot: ([f32; 4], f32),
    pub top: ([f32; 4], f32),
}

impl Block {
    /// The sides, as rectangles stacked up from the foot to the top.
    pub fn sides(&self, arena: &mut UiArena, m: &Material, out: &mut Vec<NodeId>) {
        let ((foot, r0), (top, r1)) = (self.foot, self.top);
        let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
        // The largest way any edge goes tells how many it takes to look smooth.
        let far = |a: usize, b: usize| (foot[a] + foot[b] - top[a] - top[b]).abs();
        let way = (foot[0] - top[0]).abs().max((foot[1] - top[1]).abs());
        let way = way.max(far(0, 2)).max(far(1, 3));
        let layers = (way / 1.4).ceil().clamp(2.0, 14.0);
        for i in 0..layers as usize {
            let t = i as f32 / layers;
            let at = std::array::from_fn(|k| mix(foot[k], top[k], t));
            let up = 0.08 * t;
            let bands = [0.82 + up, 0.6 + up, 0.36 + up, 0.2 + up].map(|lit| m.at(lit));
            out.push(
                rect(at, mix(r0, r1, t))
                    .bg_gradient(Gradient::linear_stops(AWAY, &bands))
                    .build(arena),
            );
        }
    }

    /// The shadow on what it stands on, `up` pixels below it.
    pub fn shadow(&self, arena: &mut UiArena, up: f32, alpha: f32, out: &mut Vec<NodeId>) {
        let (at, r) = self.foot;
        let soft = BoxShadow::new(
            up * 0.35,
            up * 0.9,
            up * 1.6 + 1.0,
            0.0,
            BLACK.with_alpha(alpha),
        );
        let tight = BoxShadow::new(0.0, 1.0, 2.0, 0.0, BLACK.with_alpha(alpha));
        out.push(
            rect(at, r)
                .bg(BLACK.with_alpha(alpha))
                .box_shadow(soft)
                .box_shadow(tight)
                .build(arena),
        );
    }
}
