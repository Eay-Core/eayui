//! Pointer drag sessions and drop-target hit testing.

use super::{ActionId, DivBuilder, Rect, UiArena};

/// Pointer travel in logical pixels before a press counts as a drag
/// (see [`DragSession::is_dragging`]).
pub const DRAG_SLOP: f32 = 4.0;

/// Live pointer drag started on a node with [`crate::DivBuilder::on_drag`].
///
/// The runner stores it in [`UiArena::drag`] while the button is held, so views
/// can paint drag feedback, and hands the final value to
/// [`crate::EayApp::on_drop`] on release.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DragSession {
    /// Drag [`ActionId`] of the pressed node.
    pub source: ActionId,
    /// Bounds of the pressed node when the drag started.
    pub source_bounds: Rect,
    /// Logical pointer position at press.
    pub start: (f32, f32),
    /// Current (or final, on drop) logical pointer position.
    pub pos: (f32, f32),
    /// Topmost [`crate::DivBuilder::drop_target`] under the pointer.
    pub target: Option<ActionId>,
    /// Bounds of [`Self::target`], when there is one.
    pub target_bounds: Option<Rect>,
}

/// A finished drag whose source carried a typed message, handed to
/// [`crate::EayApp::on_drop`].
#[derive(Debug, Clone, PartialEq)]
pub struct DropEvent<M> {
    /// Message of the dragged node ([`crate::DivBuilder::on_drag`]).
    pub source: M,
    /// Message of the [`crate::DivBuilder::drop_target`] under the pointer, if any.
    pub target: Option<M>,
    /// Pointer travel and bounds of the drag.
    pub session: DragSession,
}

impl DragSession {
    /// Pointer travel `(dx, dy)` since the press.
    #[must_use]
    pub fn delta(&self) -> (f32, f32) {
        (self.pos.0 - self.start.0, self.pos.1 - self.start.1)
    }

    /// `true` once the pointer moved at least [`DRAG_SLOP`] from the press.
    #[must_use]
    pub fn is_dragging(&self) -> bool {
        let (dx, dy) = self.delta();
        dx.hypot(dy) >= DRAG_SLOP
    }

    /// Pointer position relative to the target's top-left, normalised to `0.0..=1.0`.
    #[must_use]
    pub fn target_ratio(&self) -> Option<(f32, f32)> {
        self.target_bounds.map(|b| {
            (
                ((self.pos.0 - b.x) / b.width.max(1.0)).clamp(0.0, 1.0),
                ((self.pos.1 - b.y) / b.height.max(1.0)).clamp(0.0, 1.0),
            )
        })
    }
}

impl DivBuilder {
    /// Measures the ratios of this node's [`Self::on_drag`] along its parent instead of the
    /// node itself: for a thumb that is dragged along a rail.
    pub fn drag_along_parent(mut self) -> Self {
        self.style.drag_along_parent = true;
        self
    }

    /// Lets a finger scroll the page from this node: only a finger that rests for a moment
    /// starts its [`Self::on_drag`]. For cards and rows that are moved by dragging; a mouse
    /// drags at once.
    pub fn drag_after_hold(mut self) -> Self {
        self.style.drag_after_hold = true;
        self
    }
}

impl UiArena {
    /// Returns the live drag when the node carrying `source` (a message or a
    /// plain id) is being dragged past [`DRAG_SLOP`], or was lifted by a resting finger
    /// ([`DivBuilder::drag_after_hold`]).
    #[must_use]
    pub fn dragging(&self, source: impl Into<super::Action>) -> Option<DragSession> {
        let source = source.into().id();
        self.active_drag().filter(|d| d.source == source)
    }

    /// Returns the live drag (past [`DRAG_SLOP`] or lifted) whatever its source.
    #[must_use]
    pub fn active_drag(&self) -> Option<DragSession> {
        self.drag.filter(|d| self.drag_lifted || d.is_dragging())
    }

    /// Returns the topmost drop target `(ActionId, Rect)` under logical `(x, y)`.
    pub fn hit_test_drop_target(&self, x: f32, y: f32) -> Option<(ActionId, Rect)> {
        let iter: Box<dyn Iterator<Item = usize>> = if self.paint_order.is_empty() {
            Box::new((0..self.nodes.len()).rev())
        } else {
            Box::new(self.paint_order.iter().copied().rev())
        };
        for id in iter {
            let Some(node) = self.nodes.get(id) else {
                continue;
            };
            if !node.contains_point(x, y) || !node.clip_rect.is_none_or(|clip| clip.contains(x, y))
            {
                continue;
            }
            if let Some(action) = node.style.drop_target {
                return Some((action, node.computed_bounds));
            }
            if node.style.blocks_pointer {
                return None;
            }
        }
        None
    }

    /// Updates [`Self::drag`] for a pointer move to `(x, y)`; returns the session.
    pub fn update_drag(&mut self, x: f32, y: f32) -> Option<DragSession> {
        let hit = self.hit_test_drop_target(x, y);
        let drag = self.drag.as_mut()?;
        drag.pos = (x, y);
        drag.target = hit.map(|h| h.0);
        drag.target_bounds = hit.map(|h| h.1);
        Some(*drag)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(pos: (f32, f32)) -> DragSession {
        DragSession {
            source: 1,
            source_bounds: Rect::default(),
            start: (10.0, 10.0),
            pos,
            target: None,
            target_bounds: Some(Rect {
                x: 0.0,
                y: 0.0,
                width: 100.0,
                height: 50.0,
            }),
        }
    }

    #[test]
    fn is_dragging_should_respect_slop() {
        assert!(!session((12.0, 11.0)).is_dragging());
        assert!(session((10.0, 15.0)).is_dragging());
    }

    #[test]
    fn target_ratio_should_normalise_and_clamp() {
        assert_eq!(session((50.0, 25.0)).target_ratio(), Some((0.5, 0.5)));
        assert_eq!(session((150.0, -5.0)).target_ratio(), Some((1.0, 0.0)));
    }
}
