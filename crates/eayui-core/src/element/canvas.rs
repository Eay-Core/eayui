//! [`Canvas`]: a fixed-size clipped container whose content is drawn by a paint callback.

use super::canvas_paint::{CanvasPainter, PaintOp};
use super::{DivBuilder, NodeId, UiArena, UiMount, div};
use crate::theme::EayTheme;

/// Fixed-size custom-drawing node. Its paint callback records vector primitives
/// (arcs, lines, triangles, rounded boxes, and strokes) in canvas-local coordinates.
///
/// The canvas clips its content to its bounds, and each primitive is a child node,
/// so opacity, transforms, and z-order are inherited like any other node.
/// The callback runs while the view is built, so it reads the current state each frame.
///
/// ```ignore
/// Canvas::new(160.0, 160.0).paint(|p| {
///     p.arc((80.0, 80.0), 70.0, 56.0, -FRAC_PI_2, TAU, theme.colors.border);
///     p.line((80.0, 80.0), (120.0, 40.0), 3.0, theme.colors.accent);
/// })
/// .build(arena)
/// ```
pub struct Canvas {
    base: DivBuilder,
    ops: Vec<PaintOp>,
}

impl Canvas {
    /// Creates an empty `width` × `height` logical-pixel canvas.
    #[must_use]
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            base: div().w(width).h(height).clip(),
            ops: Vec::new(),
        }
    }

    /// Applies container styling (margin, grow, decoration, and so on) to the canvas box.
    #[must_use]
    pub fn style(mut self, configure: impl FnOnce(DivBuilder) -> DivBuilder) -> Self {
        self.base = configure(self.base);
        self
    }

    /// Runs `paint` now and records every primitive it draws. Calling `paint` more than
    /// once appends to the same canvas, in call order.
    #[must_use]
    pub fn paint(mut self, paint: impl FnOnce(&mut CanvasPainter)) -> Self {
        let mut painter = CanvasPainter::default();
        paint(&mut painter);
        self.ops.extend(painter.ops);
        self
    }

    /// Allocates the canvas and its primitive child nodes inside `arena`.
    pub fn build(self, arena: &mut UiArena) -> NodeId {
        let children: Vec<NodeId> = self.ops.into_iter().map(|op| op.emit(arena)).collect();
        self.base.children(children).build(arena)
    }
}

impl UiMount for Canvas {
    fn mount(self, arena: &mut UiArena, _theme: &EayTheme) -> NodeId {
        self.build(arena)
    }
}

#[cfg(test)]
#[path = "canvas_tests.rs"]
mod tests;
