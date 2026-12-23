use super::{Rect, UiArena};
use std::collections::HashMap;

/// Continuous logical pointer state and tracked bounding boxes for hover-driven widgets (e.g., charts).
#[derive(Debug, Default)]
pub struct PointerTracker {
    /// Current logical pointer coordinates `(x, y)` inside the window, or `None` when outside.
    pub pos: Option<(f32, f32)>,
    /// Tracked node `(computed_bounds, clip_rect)` entries populated during layout.
    pub tracked_rects: HashMap<u64, (Rect, Option<Rect>)>,
    /// Whether the pointer was inside any tracked region on the previous move event.
    pub was_in_tracked: bool,
    /// Last active hovered data index per tracked widget key (for smooth exit transitions).
    pub last_indices: HashMap<u64, usize>,
    /// Per-frame monotonic counter used to assign deterministic fallback keys to untracked widgets.
    pub auto_key_counter: u64,
    /// Widths this frame's view was built from, see [`UiArena::watched_width`].
    watched_widths: Vec<(u64, f32)>,
    /// Sizes this frame's view was built from, see [`UiArena::watched_size`].
    watched_sizes: Vec<(u64, Option<(f32, f32)>)>,
    /// Last size of every watched node, also while it is not built.
    pub(super) last_sizes: HashMap<u64, (f32, f32)>,
}

impl PointerTracker {
    /// Resets per-frame counters at the start of a new UI pass.
    pub fn begin_frame(&mut self) {
        self.auto_key_counter = 0;
        self.watched_widths.clear();
        self.watched_sizes.clear();
    }

    /// Returns `true` if logical point `(x, y)` lies inside any tracked region.
    #[must_use]
    pub fn contains_any(&self, x: f32, y: f32) -> bool {
        self.tracked_rects
            .values()
            .any(|(bounds, clip)| bounds.contains(x, y) && clip.is_none_or(|c| c.contains(x, y)))
    }
}

impl UiArena {
    /// Whether a logical position is inside the window.
    pub(crate) fn in_viewport(&self, (x, y): (f32, f32)) -> bool {
        (0.0..self.viewport_width).contains(&x) && (0.0..self.viewport_height).contains(&y)
    }

    /// Returns a deterministic per-frame auto key (reset every frame in [`Self::clear`]).
    pub fn next_auto_key(&mut self) -> u64 {
        self.pointer.auto_key_counter = self.pointer.auto_key_counter.wrapping_add(1);
        self.pointer.auto_key_counter
    }

    /// Returns `(local_x, local_y, bounds)` if the pointer currently lies inside the tracked node `key`.
    ///
    /// Returns `None` when the pointer is outside the window, clipped by an ancestor scroll/clip box,
    /// or covered by a high-`z_index` overlay (such as a modal, popover, or menu).
    #[must_use]
    pub fn pointer_in(&self, key: u64) -> Option<(f32, f32, Rect)> {
        let (px, py) = self.pointer.pos?;
        let &(bounds, clip) = self.pointer.tracked_rects.get(&key)?;
        if bounds.width <= 0.5 || bounds.height <= 0.5 {
            return None;
        }
        if !bounds.contains(px, py) {
            return None;
        }
        if let Some(c) = clip
            && !c.contains(px, py)
        {
            return None;
        }
        if let Some(hovered_id) = self.hovered_node
            && let Some(node) = self.nodes.get(hovered_id)
            && node.effective_z >= 50
        {
            return None;
        }
        Some((px - bounds.x, py - bounds.y, bounds))
    }

    /// Returns the last recorded hover index for `key`, if any.
    #[must_use]
    pub fn last_hover_index(&self, key: u64) -> Option<usize> {
        self.pointer.last_indices.get(&key).copied()
    }

    /// Stores the latest hovered item index for `key` so fade-out transitions keep their label.
    pub fn set_last_hover_index(&mut self, key: u64, index: usize) {
        self.pointer.last_indices.insert(key, index);
    }

    /// Returns the previously laid-out bounds for tracked node `key`, if available.
    #[must_use]
    pub fn tracked_bounds(&self, key: u64) -> Option<Rect> {
        self.pointer.tracked_rects.get(&key).map(|(b, _)| *b)
    }

    /// Width that tracked node `key` got in the last layout, for a view that depends on it.
    /// One more frame is drawn when this frame's layout gives it another width, so the view
    /// never stays on an old one. `None` until the node has been laid out once.
    pub fn watched_width(&mut self, key: u64) -> Option<f32> {
        let width = self.tracked_bounds(key).map(|b| b.width);
        self.pointer
            .watched_widths
            .push((key, width.unwrap_or(-1.0)));
        width
    }

    /// Last `(width, height)` of tracked node `key`, for a view that animates to it. One more
    /// frame is drawn when this frame's layout gives it another size. The size is remembered
    /// while the node is not built. `None` until the node has been laid out once.
    pub fn watched_size(&mut self, key: u64) -> Option<(f32, f32)> {
        self.touch_state(key);
        let size = self.pointer.last_sizes.get(&key).copied();
        self.pointer.watched_sizes.push((key, size));
        size
    }

    /// Asks for one more frame when a [`Self::watched_width`] or [`Self::watched_size`]
    /// changed in this layout.
    pub(crate) fn check_watched_sizes(&mut self) {
        let tracked = &self.pointer.tracked_rects;
        for &(key, used) in &self.pointer.watched_sizes {
            let Some((b, _)) = tracked.get(&key) else {
                continue;
            };
            self.pointer.last_sizes.insert(key, (b.width, b.height));
            self.wants_continuous_frame |=
                used.is_none_or(|(w, h)| (b.width - w).abs() > 0.1 || (b.height - h).abs() > 0.1);
        }
        self.wants_continuous_frame |= self.pointer.watched_widths.iter().any(|(key, used)| {
            tracked
                .get(key)
                .is_some_and(|(b, _)| (b.width - used).abs() > 0.1)
        });
    }

    /// Whether tracked node `key` was visible last frame: its bounds overlap its clip
    /// and the viewport. `false` until the node has been laid out once.
    #[must_use]
    pub fn in_view(&self, key: u64) -> bool {
        let Some(&(bounds, clip)) = self.pointer.tracked_rects.get(&key) else {
            return false;
        };
        let viewport = Rect {
            x: 0.0,
            y: 0.0,
            width: self.viewport_width,
            height: self.viewport_height,
        };
        let mut visible = bounds.intersect(&viewport);
        if let Some(clip) = clip {
            visible = visible.intersect(&clip);
        }
        visible.width > 0.0 && visible.height > 0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_view_respects_viewport_and_clip() {
        let mut arena = UiArena::default();
        let r = |y| Rect {
            x: 0.0,
            y,
            width: 10.0,
            height: 10.0,
        };
        assert!(!arena.in_view(1));
        arena.pointer.tracked_rects.insert(1, (r(10.0), None));
        arena.pointer.tracked_rects.insert(2, (r(5000.0), None));
        arena
            .pointer
            .tracked_rects
            .insert(3, (r(10.0), Some(r(100.0))));
        assert!(arena.in_view(1));
        assert!(!arena.in_view(2));
        assert!(!arena.in_view(3));
    }
}
