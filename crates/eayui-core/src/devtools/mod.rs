//! Inspection data for developer tools (`devtools` feature, off by default).
//!
//! Every frame the runner stores an `InspectSnapshot`: how long the frame took, what it drew,
//! and a copy of each node's layout and style. It is plain data, so a viewer can live in the
//! same window, in another one, or outside the process.

mod events;
mod frame;
mod overlay;
#[cfg(test)]
mod overlay_tests;
mod panel;
#[cfg(test)]
mod panel_tests;
mod properties;
#[cfg(test)]
mod tests;
mod tree;

pub(crate) use events::EventLog;
pub use events::{EventKind, InspectEvent};
pub(crate) use frame::FrameRecorder;
pub(crate) use overlay::Overlay;

use crate::element::transform::{inverse_transform_point, transform_point};
use crate::element::{AccessRole, BoxStyle, NodeId, NodeKind, Rect, UiArena};

/// Longest text excerpt kept per node, in characters.
const TEXT_EXCERPT_CHARS: usize = 80;

/// Widget name and source position of a node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DebugTag {
    /// Widget name as written in `ui!`, or the label given to
    /// [`DivBuilder::debug_label`](crate::DivBuilder::debug_label).
    pub name: &'static str,
    /// Source file, as the compiler reports it.
    pub file: &'static str,
    /// 1-based line in `file`.
    pub line: u32,
}

/// What one frame cost and how much it drew. Times are CPU milliseconds.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
#[non_exhaustive]
pub struct FrameStats {
    /// Building the tree in `EayApp::view` (`0.0` when the frame reused the last tree).
    pub view_ms: f32,
    /// Layout, or re-applying positions when the frame reused the last tree.
    pub layout_ms: f32,
    /// Turning nodes into rects and glyphs, including text shaping.
    pub emit_ms: f32,
    /// Encoding and submitting GPU work. Includes waiting for the display when vsync blocks.
    /// While the frame itself is being drawn this is the previous frame's value.
    pub gpu_submit_ms: f32,
    /// Sum of the stages above.
    pub total_ms: f32,
    /// Frames per second over the last second or so of continuous drawing. Pauses do not count.
    pub fps: f32,
    /// Whether the frame skipped `view` and layout and reused the last tree.
    pub reused_layout: bool,
    /// Nodes in the arena.
    pub nodes: usize,
    /// Rectangle instances drawn.
    pub rects: usize,
    /// Glyph instances drawn.
    pub glyphs: usize,
    /// Images drawn.
    pub images: usize,
    /// GPU draw commands.
    pub commands: usize,
    /// Batches that share one scissor rectangle (rects and glyphs together).
    pub scissor_batches: usize,
    /// Text runs served from the shaping cache.
    pub shape_hits: u32,
    /// Text runs shaped from scratch.
    pub shape_misses: u32,
}

/// Layout, style and semantics of one node. The index in [`InspectSnapshot::nodes`] is its [`NodeId`].
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct InspectNode {
    /// Parent node; `None` for the root and for nodes that were built but never mounted.
    pub parent: Option<NodeId>,
    /// Child nodes in layout order.
    pub children: Vec<NodeId>,
    /// Widget name and source position, when known.
    pub tag: Option<DebugTag>,
    /// Start of the text of a text node.
    pub text: Option<String>,
    /// Computed bounds in logical pixels, before `transform`. Borders are drawn inside them
    /// and take no layout space.
    pub border_box: Rect,
    /// Layout and decoration properties the node was built with.
    pub style: BoxStyle,
    /// Visible area left by clipping ancestors.
    pub clip_rect: Option<Rect>,
    /// Stacking layer including ancestors.
    pub z_index: i32,
    /// Opacity including ancestors.
    pub opacity: f32,
    /// Scale and rotation including ancestors, `[a, b, tx, ty]`:
    /// `x = a * x0 - b * y0 + tx`, `y = b * x0 + a * y0 + ty`.
    pub transform: [f32; 4],
    /// Scroll offset `(x, y)`.
    pub scroll: (f32, f32),
    /// Largest scroll offset `(x, y)`.
    pub max_scroll: (f32, f32),
    /// Whether the node reacts to clicks, right-clicks or drags.
    pub interactive: bool,
    /// Accessibility role and label.
    pub access: Option<(AccessRole, String)>,
}

impl InspectNode {
    /// Bounds plus margin.
    #[must_use]
    pub fn margin_box(&self) -> Rect {
        let (b, m) = (self.border_box, self.style.margin);
        Rect {
            x: b.x - m.left,
            y: b.y - m.top,
            width: b.width + m.left + m.right,
            height: b.height + m.top + m.bottom,
        }
    }

    /// Bounds minus padding: the area children are laid out in.
    #[must_use]
    pub fn content_box(&self) -> Rect {
        let (b, p) = (self.border_box, self.style.padding);
        Rect {
            x: b.x + p.left,
            y: b.y + p.top,
            width: (b.width - p.left - p.right).max(0.0),
            height: (b.height - p.top - p.bottom).max(0.0),
        }
    }
}

impl InspectNode {
    /// Smallest upright rectangle around the node as drawn, including its transform.
    #[must_use]
    pub fn screen_bounds(&self) -> Rect {
        let b = self.border_box;
        let corners = [
            (b.x, b.y),
            (b.x + b.width, b.y),
            (b.x, b.y + b.height),
            (b.x + b.width, b.y + b.height),
        ]
        .map(|(x, y)| transform_point(self.transform, x, y));
        let min = corners
            .iter()
            .fold((f32::MAX, f32::MAX), |m, c| (m.0.min(c.0), m.1.min(c.1)));
        let max = corners
            .iter()
            .fold((f32::MIN, f32::MIN), |m, c| (m.0.max(c.0), m.1.max(c.1)));
        Rect {
            x: min.0,
            y: min.1,
            width: max.0 - min.0,
            height: max.1 - min.1,
        }
    }

    /// The part of [`Self::screen_bounds`] that clipping ancestors leave visible.
    #[must_use]
    pub fn visible_bounds(&self) -> Rect {
        let bounds = self.screen_bounds();
        self.clip_rect
            .map_or(bounds, |clip| bounds.intersect(&clip))
    }

    /// The clip rectangle, when it hides some of the node.
    #[must_use]
    pub fn hidden_by(&self) -> Option<Rect> {
        let (all, seen) = (self.screen_bounds(), self.visible_bounds());
        let hidden = all.width - seen.width > 0.5 || all.height - seen.height > 0.5;
        self.clip_rect.filter(|_| hidden)
    }
}

/// Everything known about one drawn frame.
#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct InspectSnapshot {
    /// Root node, if the frame had one.
    pub root: Option<NodeId>,
    /// Logical viewport size.
    pub viewport: (f32, f32),
    /// All nodes, indexed by [`NodeId`].
    pub nodes: Vec<InspectNode>,
    /// Mounted nodes from back to front.
    pub paint_order: Vec<NodeId>,
    /// Node with the pointer over it, when it reacts to that.
    pub hovered: Option<NodeId>,
    /// Node being pressed.
    pub active: Option<NodeId>,
    /// Node with keyboard focus.
    pub focused: Option<NodeId>,
    /// What reached the app lately, oldest first.
    pub events: Vec<InspectEvent>,
    /// Timings and draw counts. Empty when captured outside the runner.
    pub stats: FrameStats,
}

impl InspectSnapshot {
    /// Copies the laid-out tree in `arena`. Does not change the arena.
    #[must_use]
    pub fn capture(arena: &UiArena) -> Self {
        let mut nodes: Vec<InspectNode> = arena
            .nodes
            .iter()
            .map(|n| InspectNode {
                parent: None,
                children: n.children.clone(),
                tag: n.debug,
                text: match &n.kind {
                    NodeKind::Text { content, .. } => {
                        Some(content.chars().take(TEXT_EXCERPT_CHARS).collect())
                    }
                    NodeKind::Container => None,
                },
                border_box: n.computed_bounds,
                style: n.style.clone(),
                clip_rect: n.clip_rect,
                z_index: n.effective_z,
                opacity: n.effective_opacity,
                transform: n.effective_transform,
                scroll: (n.scroll_offset_x, n.scroll_offset_y),
                max_scroll: (n.max_scroll_x, n.max_scroll_y),
                interactive: n.on_click.is_some()
                    || n.on_context_menu.is_some()
                    || n.on_drag.is_some(),
                access: n.accessible.as_ref().map(|a| (a.role, a.label.clone())),
            })
            .collect();
        for (id, node) in arena.nodes.iter().enumerate() {
            for &child in &node.children {
                if let Some(child) = nodes.get_mut(child) {
                    child.parent = Some(id);
                }
            }
        }
        Self {
            root: arena.root_node,
            viewport: (arena.viewport_width, arena.viewport_height),
            nodes,
            paint_order: arena.paint_order.clone(),
            hovered: arena.hovered_node,
            active: arena.active_node,
            focused: arena
                .keyboard_focus_action
                .and_then(|id| arena.nodes.iter().position(|n| n.on_click == Some(id))),
            events: arena.events.borrow().entries(),
            stats: FrameStats {
                nodes: arena.nodes.len(),
                ..FrameStats::default()
            },
        }
    }

    /// The named widget `id` belongs to: itself, or its closest ancestor with a name. Widgets
    /// build inner nodes (a button's text, a card's rows) that have no name of their own.
    #[must_use]
    pub fn widget_of(&self, id: NodeId) -> Option<(NodeId, DebugTag)> {
        let mut at = Some(id);
        while let Some(id) = at {
            let node = self.nodes.get(id)?;
            if let Some(tag) = node.tag {
                return Some((id, tag));
            }
            at = node.parent;
        }
        None
    }

    /// The topmost visible node at a point of the window.
    #[must_use]
    pub fn node_at(&self, x: f32, y: f32) -> Option<NodeId> {
        self.paint_order.iter().copied().rev().find(|&id| {
            let node = &self.nodes[id];
            node.opacity > 0.0
                && node.clip_rect.is_none_or(|clip| clip.contains(x, y))
                && inverse_transform_point(node.transform, x, y)
                    .is_some_and(|(x, y)| node.border_box.contains(x, y))
        })
    }
}

impl UiArena {
    /// The last frame drawn in this window. During `view` that is the previous frame;
    /// `None` before the first one.
    #[must_use]
    pub fn inspect_snapshot(&self) -> Option<&InspectSnapshot> {
        self.inspect.as_deref()
    }
}
