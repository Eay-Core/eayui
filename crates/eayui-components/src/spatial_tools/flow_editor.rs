use crate::BORDER_W;
use eayui_core::{
    ActionId, CursorStyle, EayTheme, GpuShape, NodeId, Rgba, UiArena, div, text, text_medium,
    text_mono, text_semibold,
};
use std::borrow::Cow;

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

impl<'a> FlowEditor<'a> {
    /// Creates a new [`FlowEditor`] for `nodes` and `edges`.
    pub fn new(nodes: &'a [FlowNode<'a>], edges: &'a [FlowEdge<'a>]) -> Self {
        Self {
            nodes,
            edges,
            selected: None,
            zoom: 1.0,
            width: 680.0,
            height: 360.0,
            show_grid: true,
            on_node_click_base: None,
            on_canvas_drag: None,
            on_zoom_in: None,
            on_zoom_out: None,
            on_add_node: None,
            on_reset: None,
            style: FlowEditorStyle::default(),
        }
    }

    /// Sets the currently selected node index.
    pub fn selected(mut self, idx: Option<usize>) -> Self {
        self.selected = idx;
        self
    }

    /// Sets the canvas zoom factor (`0.6..=1.5`).
    pub fn zoom(mut self, zoom: f32) -> Self {
        self.zoom = zoom.clamp(0.6, 1.5);
        self
    }

    /// Sets the canvas dimensions in logical pixels.
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = width.max(320.0);
        self.height = height.max(220.0);
        self
    }

    /// Toggles the subtle background alignment grid.
    pub fn show_grid(mut self, show: bool) -> Self {
        self.show_grid = show;
        self
    }

    /// Sets base [`ActionId`] for clicking node `i` (`base + i`).
    pub fn on_node_click_base(mut self, base: ActionId) -> Self {
        self.on_node_click_base = Some(base);
        self
    }

    /// Sets drag [`ActionId`] on the canvas to reposition the selected node smoothly.
    pub fn on_canvas_drag(mut self, action: ActionId) -> Self {
        self.on_canvas_drag = Some(action);
        self
    }

    /// Sets zoom-in and zoom-out toolbar actions.
    pub fn on_zoom(mut self, zoom_out: ActionId, zoom_in: ActionId) -> Self {
        self.on_zoom_out = Some(zoom_out);
        self.on_zoom_in = Some(zoom_in);
        self
    }

    /// Sets action for the `+ Add Node` toolbar button.
    pub fn on_add_node(mut self, action: ActionId) -> Self {
        self.on_add_node = Some(action);
        self
    }

    /// Sets action for resetting node positions.
    pub fn on_reset(mut self, action: ActionId) -> Self {
        self.on_reset = Some(action);
        self
    }

    /// Applies style overrides.
    pub fn style(mut self, style: FlowEditorStyle) -> Self {
        self.style = style;
        self
    }

    /// Builds the flow editor widget into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let s = resolve_flow_editor_style(theme, self.style);
        let z = self.zoom;
        let nw = (NODE_W * z).round();
        let nh = (NODE_H * z).round();

        // Top toolbar
        let mut left_info = vec![
            text_semibold(arena, "Flow Graph", c.text, 12.5),
            div()
                .px(6.0)
                .py(2.0)
                .rounded(theme.radius.sm)
                .bg(c.hover)
                .child(text_mono(
                    arena,
                    format!("{} nodes · {} edges", self.nodes.len(), self.edges.len()),
                    c.text_muted,
                    10.5,
                ))
                .build(arena),
        ];
        if self.on_canvas_drag.is_some() {
            left_info.push(text(arena, "Drag canvas to move selected node", c.text_muted, 11.0));
        }

        let mut actions = Vec::new();
        let mk_tool_btn = |arena: &mut UiArena, label: &str, act: Option<ActionId>, accent: bool| {
            let mut b = div()
                .px(8.0)
                .py(4.0)
                .rounded(theme.radius.sm)
                .bg(if accent { c.accent.with_alpha(0.14) } else { c.surface })
                .hover_bg(c.hover)
                .border(BORDER_W, if accent { c.accent.with_alpha(0.4) } else { c.border })
                .child(text_medium(
                    arena,
                    label,
                    if accent { c.accent } else { c.text },
                    11.0,
                ));
            if let Some(a) = act {
                b = b.on_click(a);
            }
            b.build(arena)
        };
        if self.on_zoom_out.is_some() || self.on_zoom_in.is_some() {
            actions.push(mk_tool_btn(arena, "-", self.on_zoom_out, false));
            actions.push(
                div()
                    .px(6.0)
                    .py(4.0)
                    .child(text_mono(arena, format!("{}%", (z * 100.0).round() as i32), c.text_muted, 11.0))
                    .build(arena),
            );
            actions.push(mk_tool_btn(arena, "+", self.on_zoom_in, false));
        }
        if self.on_add_node.is_some() {
            actions.push(mk_tool_btn(arena, "+ Add Node", self.on_add_node, true));
        }
        if self.on_reset.is_some() {
            actions.push(mk_tool_btn(arena, "Reset", self.on_reset, false));
        }

        let toolbar = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(12.0)
            .py(8.0)
            .bg(c.surface)
            .border(BORDER_W, c.border)
            .child(div().row().items_center().gap(8.0).children(left_info).build(arena))
            .child(div().row().items_center().gap(6.0).children(actions).build(arena))
            .build(arena);

        // Canvas layers
        let mut layers = Vec::new();
        if self.show_grid {
            let step = (36.0 * z).max(20.0);
            let grid_col = c.border.with_alpha(0.32);
            let mut gx = step;
            while gx < self.width {
                layers.push(
                    div().absolute().inset(Some(0.0), None, Some(0.0), Some(gx)).w(1.0).bg(grid_col).build(arena),
                );
                gx += step;
            }
            let mut gy = step;
            while gy < self.height {
                layers.push(
                    div().absolute().inset(Some(gy), Some(0.0), None, Some(0.0)).h(1.0).bg(grid_col).build(arena),
                );
                gy += step;
            }
        }

        // Vector edges (3-segment smooth elbow / bezier approximation using GpuShape::Line)
        for edge in self.edges {
            let (Some(src), Some(dst)) = (self.nodes.get(edge.from), self.nodes.get(edge.to)) else {
                continue;
            };
            let (x0, y0) = (src.x * z + nw, src.y * z + nh * 0.5);
            let (x1, y1) = (dst.x * z, dst.y * z + nh * 0.5);
            let mx = (x0 + x1) * 0.5;
            let pts = [(x0, y0), (x0 + (mx - x0) * 0.8, y0), (x1 - (x1 - mx) * 0.8, y1), (x1, y1)];
            let edge_col = if edge.active || self.selected == Some(edge.from) || self.selected == Some(edge.to) {
                c.accent
            } else {
                c.text_muted.with_alpha(0.55)
            };
            let thickness = if edge.active { 2.2 } else { 1.6 };
            for pair in pts.windows(2) {
                layers.push(emit_segment(arena, pair[0], pair[1], edge_col, thickness));
            }
            if let Some(ref lbl) = edge.label {
                let lx = (mx - 28.0).clamp(4.0, (self.width - 64.0).max(4.0));
                let ly = ((y0 + y1) * 0.5 - 10.0).clamp(4.0, (self.height - 22.0).max(4.0));
                layers.push(
                    div()
                        .absolute().inset(Some(ly), None, None, Some(lx))
                        .px(6.0).py(2.0).rounded(theme.radius.sm)
                        .bg(c.surface).border(BORDER_W, edge_col.with_alpha(0.45))
                        .child(text_mono(arena, lbl.as_ref(), c.text_muted, 9.5))
                        .build(arena),
                );
            }
        }

        // Draggable / selectable node cards
        for (idx, node) in self.nodes.iter().enumerate() {
            let (nx, ny) = (node.x * z, node.y * z);
            let is_sel = self.selected == Some(idx);
            let tone_col = match node.tone {
                FlowNodeTone::Neutral => c.text_muted,
                FlowNodeTone::Accent => c.accent,
                FlowNodeTone::Success => c.success,
                FlowNodeTone::Warning => c.warning,
                FlowNodeTone::Danger => c.danger,
            };

            let dot = div().w(7.0).h(7.0).rounded(theme.radius.full).bg(tone_col).build(arena);
            let title_row = div()
                .row().items_center().gap(6.0)
                .child(dot)
                .child(text_semibold(arena, node.title.as_ref(), c.text, (11.5 * z).clamp(9.5, 13.0)))
                .build(arena);
            let header = div()
                .row().w_full().items_center().justify_between().px(8.0).py(5.0)
                .bg(tone_col.with_alpha(if is_sel { 0.18 } else { 0.10 }))
                .child(title_row)
                .child(text_mono(arena, node.kind.as_ref(), tone_col, (9.5 * z).clamp(8.0, 11.0)))
                .build(arena);
            let body = div()
                .col().w_full().px(8.0).py(6.0).gap(2.0)
                .child(text(
                    arena,
                    if node.subtitle.is_empty() { "Ready" } else { node.subtitle.as_ref() },
                    c.text_muted,
                    (10.5 * z).clamp(8.5, 12.0),
                ))
                .build(arena);

            let mut card = div()
                .absolute().inset(Some(ny), None, None, Some(nx))
                .col().w(nw).h(nh).clip().rounded(theme.radius.md).bg(c.surface)
                .border(if is_sel { 1.5 } else { BORDER_W }, if is_sel { c.accent } else { c.border })
                .cursor(if self.on_canvas_drag.is_some() { CursorStyle::Grab } else { CursorStyle::Pointer })
                .child(header)
                .child(body);
            if let Some(base) = self.on_node_click_base {
                card = card.on_click(base + idx as ActionId);
            }
            layers.push(card.build(arena));

            // Input & output port dots
            if node.inputs > 0 {
                layers.push(
                    div().absolute().inset(Some(ny + nh * 0.5 - 5.0), None, None, Some((nx - 5.0).max(0.0)))
                        .w(10.0).h(10.0).rounded(theme.radius.full).bg(c.surface).border(1.5, tone_col).build(arena),
                );
            }
            if node.outputs > 0 {
                layers.push(
                    div().absolute().inset(Some(ny + nh * 0.5 - 5.0), None, None, Some(nx + nw - 5.0))
                        .w(10.0).h(10.0).rounded(theme.radius.full).bg(tone_col).border(1.5, c.surface).build(arena),
                );
            }
        }

        let mut canvas = div().w_full().h(self.height).clip().bg(s.canvas_bg).children(layers);
        if let Some(drag) = self.on_canvas_drag {
            canvas = canvas.on_drag(drag).cursor(CursorStyle::Grab);
        }

        let inspector_txt = if let Some(idx) = self.selected && let Some(n) = self.nodes.get(idx) {
            format!("Selected: {} ({}) · pos ({:.0}, {:.0}) · in:{} out:{}", n.title, n.id, n.x, n.y, n.inputs, n.outputs)
        } else {
            "Click any node to inspect or drag on canvas to move".to_string()
        };
        let footer = div()
            .row().w_full().items_center().justify_between().px(12.0).py(6.0)
            .bg(c.surface).border(BORDER_W, c.border)
            .child(text_mono(arena, inspector_txt, c.text_muted, 10.5))
            .build(arena);

        div()
            .col().w(self.width).clip().rounded(s.radius).border(BORDER_W, s.border).bg(s.canvas_bg)
            .child(toolbar)
            .child(canvas.build(arena))
            .child(footer)
            .build(arena)
    }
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
