//! 2D similarity transforms (`[a, b, tx, ty]`) for nested scale/rotation
//! composition, conservative AABB projection, and inverse hit-testing (#176).
//!
//! Each node stores a composed 2D similarity matrix:
//! `x' = a * x - b * y + tx`
//! `y' = b * x + a * y + ty`
//! where `a = s * cos(theta)` and `b = s * sin(theta)`.

use super::{Rect, UiNode};

/// Identity 2D similarity transform (`a = 1, b = 0, tx = 0, ty = 0`).
pub(crate) const TRANSFORM_IDENTITY: [f32; 4] = [1.0, 0.0, 0.0, 0.0];

/// Builds a 2D similarity transform rotating by `rot_rad` and scaling by `scale`
/// around `(pivot_x, pivot_y)`.
#[inline]
pub(crate) fn transform_around_pivot(
    pivot_x: f32,
    pivot_y: f32,
    scale: f32,
    rot_rad: f32,
) -> [f32; 4] {
    let (sin, cos) = rot_rad.sin_cos();
    let a = scale * cos;
    let b = scale * sin;
    let tx = pivot_x - (a * pivot_x - b * pivot_y);
    let ty = pivot_y - (b * pivot_x + a * pivot_y);
    [a, b, tx, ty]
}

/// Composes `parent` followed by `local` (`p' = parent(local(p))`).
#[inline]
pub(crate) fn compose_transform(parent: [f32; 4], local: [f32; 4]) -> [f32; 4] {
    let [pa, pb, ptx, pty] = parent;
    let [la, lb, ltx, lty] = local;
    [
        pa * la - pb * lb,
        pa * lb + pb * la,
        pa * ltx - pb * lty + ptx,
        pb * ltx + pa * lty + pty,
    ]
}

/// Applies `transform` (`[a, b, tx, ty]`) to `(x, y)`.
#[inline]
pub(crate) fn transform_point(transform: [f32; 4], x: f32, y: f32) -> (f32, f32) {
    let [a, b, tx, ty] = transform;
    (a * x - b * y + tx, b * x + a * y + ty)
}

/// The box around `rect` where `transform` paints it, and the scale it is painted at.
pub(crate) fn transform_rect(transform: [f32; 4], rect: Rect) -> (Rect, f32) {
    let [a, b, ..] = transform;
    let (cx, cy) = transform_point(
        transform,
        rect.x + rect.width * 0.5,
        rect.y + rect.height * 0.5,
    );
    let width = a.abs() * rect.width + b.abs() * rect.height;
    let height = b.abs() * rect.width + a.abs() * rect.height;
    let painted = Rect {
        x: cx - width * 0.5,
        y: cy - height * 0.5,
        width,
        height,
    };
    (painted, a.hypot(b))
}

/// Applies the inverse of `transform` (`[a, b, tx, ty]`) to screen-space `(x, y)`.
/// Returns `None` when the transform is degenerate (`scale == 0`).
#[inline]
pub(crate) fn inverse_transform_point(transform: [f32; 4], x: f32, y: f32) -> Option<(f32, f32)> {
    let [a, b, tx, ty] = transform;
    let det = a * a + b * b;
    if det < 1e-8 {
        return None;
    }
    let dx = x - tx;
    let dy = y - ty;
    Some(((a * dx + b * dy) / det, (-b * dx + a * dy) / det))
}

impl UiNode {
    /// Returns `true` when screen-space `(x, y)` maps into this node's layout
    /// `computed_bounds` through the inverse of `effective_transform`.
    #[inline]
    pub(crate) fn contains_point(&self, x: f32, y: f32) -> bool {
        let Some((lx, ly)) = inverse_transform_point(self.effective_transform, x, y) else {
            return false;
        };
        self.computed_bounds.contains(lx, ly)
    }

    /// The rounded clip as the shaders take it: rect and radii, all zero without a clip.
    /// Radii `-1 - r` tell them that the clip is turned as far as this node. A clip turned
    /// any other way is replaced by the box around it.
    pub(crate) fn clip_arrays(&self) -> ([f32; 4], [f32; 4]) {
        let Some((r, radii)) = self.rounded_clip else {
            return ([0.0; 4], [0.0; 4]);
        };
        let radii = radii.to_array();
        if self.clip_turn.abs() < 1e-4 {
            return ([r.x, r.y, r.width, r.height], radii);
        }
        let [a, b, ..] = self.effective_transform;
        if (b.atan2(a) - self.clip_turn).abs() < 1e-4 {
            return ([r.x, r.y, r.width, r.height], radii.map(|r| -1.0 - r));
        }
        self.clip_box()
    }

    /// Like [`Self::clip_arrays`], but always without a turn, for the backdrop shaders.
    pub(crate) fn clip_box(&self) -> ([f32; 4], [f32; 4]) {
        let Some((r, radii)) = self.rounded_clip else {
            return ([0.0; 4], [0.0; 4]);
        };
        let (cx, cy) = (r.x + r.width * 0.5, r.y + r.height * 0.5);
        let turn = transform_around_pivot(cx, cy, 1.0, self.clip_turn);
        let (r, _) = transform_rect(turn, r);
        ([r.x, r.y, r.width, r.height], radii.to_array())
    }
}
