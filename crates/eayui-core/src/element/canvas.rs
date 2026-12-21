//! [`Canvas`]: a fixed-size clipped container whose content is drawn by a paint callback.

#[path = "path_raster.rs"]
pub(crate) mod path_raster;
#[path = "vector_path.rs"]
pub(crate) mod vector_path;

pub use vector_path::{FillRule, LineCap, LineJoin, PathBuilder, StrokeStyle, VectorPath};

use super::canvas_paint::{CanvasPainter, PaintOp};
use super::{DivBuilder, NodeId, UiArena, UiMount, div};
use crate::theme::EayTheme;
use path_raster::{PathDrawOp, emit_path_run};

/// Fixed-size custom-drawing node. Its paint callback records vector primitives
/// (arcs, lines, triangles, rounded boxes, strokes, and arbitrary vector paths)
/// in canvas-local coordinates.
///
/// The canvas clips its content to its bounds, and each primitive or path layer is
/// a child node, so opacity, transforms, and z-order are inherited like any other node.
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
    width: f32,
    height: f32,
    base: DivBuilder,
    ops: Vec<PaintOp>,
}

impl Canvas {
    /// Creates an empty `width` × `height` logical-pixel canvas.
    #[must_use]
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            width: width.max(0.0),
            height: height.max(0.0),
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

    /// Allocates the canvas and its primitive / cached vector-path child nodes inside `arena`.
    pub fn build(self, arena: &mut UiArena) -> NodeId {
        let mut children = Vec::with_capacity(self.ops.len());
        let mut pending_paths: Vec<PathDrawOp> = Vec::new();
        for op in self.ops {
            match op {
                PaintOp::Path(path_op) => pending_paths.push(path_op),
                other => {
                    if !pending_paths.is_empty() {
                        if let Some(node) =
                            emit_path_run(arena, &pending_paths, self.width, self.height)
                        {
                            children.push(node);
                        }
                        pending_paths.clear();
                    }
                    children.push(other.emit(arena));
                }
            }
        }
        if !pending_paths.is_empty()
            && let Some(node) = emit_path_run(arena, &pending_paths, self.width, self.height)
        {
            children.push(node);
        }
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

#[cfg(test)]
#[path = "path_tests.rs"]
mod path_tests;
