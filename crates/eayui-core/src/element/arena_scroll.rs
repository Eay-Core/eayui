use super::{CursorStyle, NodeId, Rect, ScrollId, UiArena};

impl UiArena {
    /// Returns the smoothly damped visual horizontal scroll offset for `scroll_id`.
    pub fn visual_scroll_offset_x(&self, scroll_id: ScrollId) -> f32 {
        self.visual_scroll_offsets_x
            .get(&scroll_id)
            .copied()
            .unwrap_or_else(|| self.scroll_offset_x(scroll_id))
    }

    /// Returns the stored horizontal scroll offset for `scroll_id` (default `0.0`).
    pub fn scroll_offset_x(&self, scroll_id: ScrollId) -> f32 {
        self.scroll_offsets_x
            .get(&scroll_id)
            .copied()
            .unwrap_or(0.0)
    }

    /// Sets the horizontal scroll offset for `scroll_id`, clamped to `>= 0.0`.
    pub fn set_scroll_offset_x(&mut self, scroll_id: ScrollId, offset: f32) {
        self.scroll_offsets_x.insert(scroll_id, offset.max(0.0));
    }

    /// Computes the `(track, thumb)` logical rectangles for a horizontal scrollbar inside `bounds`.
    ///
    /// Returns `None` when the container does not overflow horizontally (`max_scroll_x <= 0.5`).
    #[must_use]
    pub fn scrollbar_rects_x(
        bounds: Rect,
        scroll_offset_x: f32,
        max_scroll_x: f32,
    ) -> Option<(Rect, Rect)> {
        if !max_scroll_x.is_finite()
            || !bounds.width.is_finite()
            || !bounds.height.is_finite()
            || max_scroll_x <= 0.5
            || bounds.width < 24.0
            || bounds.height < 16.0
        {
            return None;
        }
        let pad_x = 4.0_f32;
        let track_h = 5.0_f32;
        let track_w = (bounds.width - pad_x * 2.0 - 8.0).max(16.0);
        let track = Rect {
            x: bounds.x + pad_x,
            y: bounds.y + bounds.height - track_h - 3.0,
            width: track_w,
            height: track_h,
        };
        let total_content = (bounds.width + max_scroll_x).max(1.0);
        let min_thumb = track_w.min(28.0);
        let thumb_w = ((bounds.width / total_content) * track_w).clamp(min_thumb, track_w);
        let travel = (track_w - thumb_w).max(0.0);
        let ratio = (scroll_offset_x / max_scroll_x).clamp(0.0, 1.0);
        let thumb = Rect {
            x: track.x + ratio * travel,
            y: track.y,
            width: thumb_w,
            height: track_h,
        };
        Some((track, thumb))
    }

    /// Applies a horizontal scroll `delta_x` to the topmost horizontally scrollable container
    /// under `(x, y)` (stopping at any `blocks_pointer` barrier).
    pub fn scroll_by_x(&mut self, x: f32, y: f32, delta_x: f32) -> bool {
        let iter: Box<dyn Iterator<Item = NodeId>> = if self.paint_order.is_empty() {
            Box::new((0..self.nodes.len()).rev())
        } else {
            Box::new(self.paint_order.iter().copied().rev())
        };
        for id in iter {
            let Some(node) = self.nodes.get(id) else {
                continue;
            };
            let in_bounds = node.computed_bounds.contains(x, y)
                && node.clip_rect.is_none_or(|clip| clip.contains(x, y));
            if !in_bounds {
                continue;
            }
            if let Some(scroll_id) = node.style.scroll_x_id
                && node.max_scroll_x > 0.5
            {
                let current = self.scroll_offset_x(scroll_id);
                let next = (current - delta_x).clamp(0.0, node.max_scroll_x);
                if (next - current).abs() > f32::EPSILON {
                    self.scroll_offsets_x.insert(scroll_id, next);
                    return true;
                }
            }
            if node.style.blocks_pointer {
                return false;
            }
        }
        false
    }

    /// Resolves the appropriate [`CursorStyle`] under logical coordinates `(x, y)`.
    ///
    /// Respects explicit [`crate::BoxStyle::cursor`] overrides, active drag states,
    /// scrollbars, clickable/draggable nodes, and [`crate::BoxStyle::blocks_pointer`] barriers.
    #[must_use]
    pub fn hit_test_cursor(&self, x: f32, y: f32, is_dragging: bool) -> CursorStyle {
        if self.active_scrollbar.is_some() {
            return CursorStyle::Grabbing;
        }
        if self.hit_test_scrollbar(x, y).is_some() {
            return CursorStyle::Pointer;
        }
        let iter: Box<dyn Iterator<Item = NodeId>> = if self.paint_order.is_empty() {
            Box::new((0..self.nodes.len()).rev())
        } else {
            Box::new(self.paint_order.iter().copied().rev())
        };
        for id in iter {
            let Some(node) = self.nodes.get(id) else {
                continue;
            };
            let in_bounds = node.computed_bounds.contains(x, y)
                && node.clip_rect.is_none_or(|clip| clip.contains(x, y));
            if !in_bounds {
                continue;
            }
            if let Some(cursor) = node.style.cursor {
                if is_dragging && cursor == CursorStyle::Grab {
                    return CursorStyle::Grabbing;
                }
                return cursor;
            }
            if node.on_drag.is_some() {
                return if is_dragging {
                    CursorStyle::Grabbing
                } else {
                    CursorStyle::Grab
                };
            }
            if node.on_click.is_some() || node.on_context_menu.is_some() {
                return CursorStyle::Pointer;
            }
            if node.style.blocks_pointer {
                return CursorStyle::Default;
            }
        }
        CursorStyle::Default
    }
}
