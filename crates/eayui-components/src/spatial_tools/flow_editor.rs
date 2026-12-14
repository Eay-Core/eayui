use crate::BORDER_W;
use eayui_core::{
    ActionId, CursorStyle, EayTheme, GpuShape, NodeId, Rgba, UiArena, div, text, text_medium,
    text_mono, text_semibold,
};
use std::borrow::Cow;

mod parts;
#[allow(unused_imports)]
pub(crate) use parts::*;

/// Semantic accent tone for a [`FlowNode`] header indicator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FlowNodeTone {
    /// Neutral border/accent tone.
    #[default]
    Neutral,
    /// Primary theme accent tone.
    Accent,
    /// Positive/output tone.
    Success,
    /// Transform/warning tone.
    Warning,
    /// Error/branch tone.
    Danger,
}

/// A single node inside a [`FlowEditor`] graph canvas.
#[derive(Debug, Clone)]
pub struct FlowNode<'a> {
    /// Unique identifier shown in the inspector.
    pub id: Cow<'a, str>,
    /// Primary node title.
    pub title: Cow<'a, str>,
    /// Secondary subtitle or parameter summary.
    pub subtitle: Cow<'a, str>,
    /// Short category badge (e.g. `"Trigger"`, `"Model"`, `"Output"`).
    pub kind: Cow<'a, str>,
    /// Horizontal canvas coordinate in logical pixels (`0.0..canvas_w`).
    pub x: f32,
    /// Vertical canvas coordinate in logical pixels (`0.0..canvas_h`).
    pub y: f32,
    /// Semantic header accent tone.
    pub tone: FlowNodeTone,
    /// Number of input ports on the left side.
    pub inputs: u8,
    /// Number of output ports on the right side.
    pub outputs: u8,
}

impl<'a> FlowNode<'a> {
    /// Creates a new [`FlowNode`] at `(x, y)`.
    pub fn new(
        id: impl Into<Cow<'a, str>>,
        title: impl Into<Cow<'a, str>>,
        kind: impl Into<Cow<'a, str>>,
        x: f32,
        y: f32,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: Cow::Borrowed(""),
            kind: kind.into(),
            x,
            y,
            tone: FlowNodeTone::Accent,
            inputs: 1,
            outputs: 1,
        }
    }

    /// Sets the subtitle displayed inside the node body.
    pub fn subtitle(mut self, subtitle: impl Into<Cow<'a, str>>) -> Self {
        self.subtitle = subtitle.into();
        self
    }

    /// Sets the semantic accent tone.
    pub fn tone(mut self, tone: FlowNodeTone) -> Self {
        self.tone = tone;
        self
    }

    /// Sets input and output port counts.
    pub fn ports(mut self, inputs: u8, outputs: u8) -> Self {
        self.inputs = inputs;
        self.outputs = outputs;
        self
    }
}

/// Directed edge connecting two nodes by index inside [`FlowEditor`].
#[derive(Debug, Clone)]
pub struct FlowEdge<'a> {
    /// Source node index.
    pub from: usize,
    /// Destination node index.
    pub to: usize,
    /// Optional edge label rendered at the midpoint.
    pub label: Option<Cow<'a, str>>,
    /// Whether the edge is currently highlighted/active.
    pub active: bool,
}

impl<'a> FlowEdge<'a> {
    /// Creates an edge connecting `from` -> `to`.
    pub fn new(from: usize, to: usize) -> Self {
        Self {
            from,
            to,
            label: None,
            active: false,
        }
    }

    /// Sets an optional midpoint label.
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Marks the edge as active (highlighted in accent colour).
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }
}

/// Per-instance visual overrides for [`FlowEditor`].
#[derive(Debug, Clone, Copy, Default)]
pub struct FlowEditorStyle {
    /// Canvas background override.
    pub canvas_bg: Option<Rgba>,
    /// Outer border override.
    pub border: Option<Rgba>,
    /// Corner radius override.
    pub radius: Option<f32>,
}

/// Resolved visual tokens for [`FlowEditor`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedFlowEditorStyle {
    /// Canvas background.
    pub canvas_bg: Rgba,
    /// Outer border colour.
    pub border: Rgba,
    /// Corner radius.
    pub radius: f32,
}

/// Resolves theme tokens and overrides for [`FlowEditor`].
#[must_use]
pub fn resolve_flow_editor_style(
    theme: &EayTheme,
    style: FlowEditorStyle,
) -> ResolvedFlowEditorStyle {
    ResolvedFlowEditorStyle {
        canvas_bg: style.canvas_bg.unwrap_or(theme.colors.canvas),
        border: style.border.unwrap_or(theme.colors.border),
        radius: style.radius.unwrap_or(theme.radius.lg),
    }
}

const NODE_W: f32 = 166.0;
const NODE_H: f32 = 76.0;

/// Returns the index of the topmost node containing `(canvas_x, canvas_y)`.
#[must_use]
pub fn hit_test_flow_node(
    nodes: &[FlowNode<'_>],
    canvas_x: f32,
    canvas_y: f32,
    zoom: f32,
) -> Option<usize> {
    let z = zoom.clamp(0.6, 1.5);
    let w = NODE_W * z;
    let h = NODE_H * z;
    for (idx, n) in nodes.iter().enumerate().rev() {
        let nx = n.x * z;
        let ny = n.y * z;
        if canvas_x >= nx && canvas_x <= nx + w && canvas_y >= ny && canvas_y <= ny + h {
            return Some(idx);
        }
    }
    None
}

/// GPU node-graph and workflow pipeline editor with draggable nodes and vector edge curves.
pub struct FlowEditor<'a> {
    nodes: &'a [FlowNode<'a>],
    edges: &'a [FlowEdge<'a>],
    selected: Option<usize>,
    zoom: f32,
    width: f32,
    height: f32,
    show_grid: bool,
    on_node_click_base: Option<ActionId>,
    on_canvas_drag: Option<ActionId>,
    on_zoom_in: Option<ActionId>,
    on_zoom_out: Option<ActionId>,
    on_add_node: Option<ActionId>,
    on_reset: Option<ActionId>,
    style: FlowEditorStyle,
}

fn emit_segment(
    arena: &mut UiArena,
    a: (f32, f32),
    b: (f32, f32),
    color: Rgba,
    thickness: f32,
) -> NodeId {
    let pad = thickness + 2.0;
    let min_x = a.0.min(b.0) - pad;
    let min_y = a.1.min(b.1) - pad;
    let max_x = a.0.max(b.0) + pad;
    let max_y = a.1.max(b.1) + pad;
    let w = (max_x - min_x).max(4.0);
    let h = (max_y - min_y).max(4.0);
    let p0 = [(a.0 - min_x) / w, (a.1 - min_y) / h];
    let p1 = [(b.0 - min_x) / w, (b.1 - min_y) / h];
    div()
        .absolute()
        .inset(Some(min_y), None, None, Some(min_x))
        .w(w)
        .h(h)
        .bg(color)
        .gpu_shape(GpuShape::Line {
            p0,
            p1,
            thickness,
            dash: 0.0,
        })
        .build(arena)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hit_test_prefers_topmost_node_and_scales_with_zoom() {
        let nodes = [
            FlowNode::new("a", "A", "src", 0.0, 0.0),
            FlowNode::new("b", "B", "dst", 100.0, 40.0),
        ];
        assert_eq!(hit_test_flow_node(&nodes, 10.0, 10.0, 1.0), Some(0));
        assert_eq!(hit_test_flow_node(&nodes, 120.0, 60.0, 1.0), Some(1)); // overlap: later node is on top
        assert_eq!(hit_test_flow_node(&nodes, 500.0, 500.0, 1.0), None);
        assert_eq!(hit_test_flow_node(&nodes, NODE_W + 5.0, 5.0, 1.0), None);
        assert_eq!(hit_test_flow_node(&nodes, NODE_W + 5.0, 5.0, 1.5), Some(0));
    }
}
