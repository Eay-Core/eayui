//! Continuation of `flow_editor.rs` (split to stay under 600 lines).

use super::*;
use eayui_core::Action;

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
            on_node_drag_base: None,
            node_variant: FlowNodeVariant::Card,
            edge_curve: FlowEdgeCurve::Smooth,
            edge_anim: FlowEdgeAnim::Flow,
            snap: false,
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

    /// Sets the message for clicking node `i`: `make(i)` for index `i` (`base + i`).
    pub fn on_node_click<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_node_click_base = Some(eayui_core::indexed(make));
        self
    }

    /// Sets drag [`ActionId`] on the canvas to reposition the selected node smoothly.
    pub fn on_canvas_drag(mut self, action: impl Into<eayui_core::Action>) -> Self {
        self.on_canvas_drag = Some(action.into().id());
        self
    }

    /// Sets zoom-in and zoom-out toolbar actions.
    pub fn on_zoom(
        mut self,
        zoom_out: impl Into<eayui_core::Action>,
        zoom_in: impl Into<eayui_core::Action>,
    ) -> Self {
        self.on_zoom_out = Some(zoom_out.into().id());
        self.on_zoom_in = Some(zoom_in.into().id());
        self
    }

    /// Sets action for the `+ Add Node` toolbar button.
    pub fn on_add_node(mut self, action: impl Into<eayui_core::Action>) -> Self {
        self.on_add_node = Some(action.into().id());
        self
    }

    /// Sets action for resetting node positions.
    pub fn on_reset(mut self, action: impl Into<eayui_core::Action>) -> Self {
        self.on_reset = Some(action.into().id());
        self
    }

    /// Makes nodes draggable (`base + i`); decode drops with [`flow_node_move`].
    ///
    /// Takes over the press, so a click selects via the app's `on_drop` handler.
    pub fn on_node_drag<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_node_drag_base = Some(eayui_core::indexed(make));
        self
    }

    /// Default card variant for nodes without their own [`FlowNode::variant`].
    pub fn node_variant(mut self, variant: FlowNodeVariant) -> Self {
        self.node_variant = variant;
        self
    }

    /// Sets the path drawn for edges (`Smooth` / `Soft` / `Step` / `Orthogonal` / `Straight`).
    pub fn edge_curve(mut self, curve: FlowEdgeCurve) -> Self {
        self.edge_curve = curve;
        self
    }

    /// Motion for active edges (`Flow` by default; use [`FlowEdgeAnim::None`] to disable).
    pub fn edge_anim(mut self, anim: FlowEdgeAnim) -> Self {
        self.edge_anim = anim;
        self
    }

    /// Snaps dragged nodes to the [`FLOW_GRID_STEP`] grid.
    pub fn snap_to_grid(mut self, snap: bool) -> Self {
        self.snap = snap;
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
            left_info.push(text(
                arena,
                "Drag canvas to move selected node",
                c.text_muted,
                11.0,
            ));
        }

        let mut actions = Vec::new();
        let mk_tool_btn =
            |arena: &mut UiArena, label: &str, act: Option<ActionId>, accent: bool| {
                let mut b = div()
                    .px(8.0)
                    .py(4.0)
                    .rounded(theme.radius.sm)
                    .bg(if accent {
                        c.accent.with_alpha(0.14)
                    } else {
                        c.surface
                    })
                    .hover_bg(c.hover)
                    .border(
                        BORDER_W,
                        if accent {
                            c.accent.with_alpha(0.4)
                        } else {
                            c.border
                        },
                    )
                    .child(text_medium(
                        arena,
                        label,
                        if accent { c.accent } else { c.text },
                        11.0,
                    ));
                if let Some(a) = act {
                    let a11y = match label {
                        "-" => "Zoom out",
                        "+" => "Zoom in",
                        _ => label,
                    };
                    b = b
                        .on_click(Action::from_id(a))
                        .accessible(eayui_core::Accessible::new(
                            eayui_core::AccessRole::Button,
                            a11y,
                        ));
                }
                b.build(arena)
            };
        if self.on_zoom_out.is_some() || self.on_zoom_in.is_some() {
            actions.push(mk_tool_btn(arena, "-", self.on_zoom_out, false));
            actions.push(
                div()
                    .px(6.0)
                    .py(4.0)
                    .child(text_mono(
                        arena,
                        format!("{}%", (z * 100.0).round() as i32),
                        c.text_muted,
                        11.0,
                    ))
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
            .child(
                div()
                    .row()
                    .items_center()
                    .gap(8.0)
                    .children(left_info)
                    .build(arena),
            )
            .child(
                div()
                    .row()
                    .items_center()
                    .gap(6.0)
                    .children(actions)
                    .build(arena),
            )
            .build(arena);

        // Canvas layers
        let mut layers = Vec::new();
        if self.show_grid {
            let step = (36.0 * z).max(20.0);
            let grid_col = c.border.with_alpha(0.32);
            let mut gx = step;
            while gx < self.width {
                layers.push(
                    div()
                        .absolute()
                        .inset(Some(0.0), None, Some(0.0), Some(gx))
                        .w(1.0)
                        .bg(grid_col)
                        .build(arena),
                );
                gx += step;
            }
            let mut gy = step;
            while gy < self.height {
                layers.push(
                    div()
                        .absolute()
                        .inset(Some(gy), Some(0.0), None, Some(0.0))
                        .h(1.0)
                        .bg(grid_col)
                        .build(arena),
                );
                gy += step;
            }
        }

        // Effective node positions/sizes (the dragged node follows the pointer).
        let live = self.on_node_drag_base.and_then(|b| {
            let d = arena.active_drag()?;
            flow_node_move(&d, b, self.nodes.len(), z, self.snap)
        });
        let variant_of = |n: &FlowNode<'_>| n.variant.unwrap_or(self.node_variant);
        let geo: Vec<((f32, f32), (f32, f32))> = self
            .nodes
            .iter()
            .enumerate()
            .map(|(i, n)| {
                let (x, y) = match live {
                    Some(m) if m.index == i => m.target(n),
                    _ => (n.x, n.y),
                };
                ((x * z, y * z), (nw, (variant_of(n).height() * z).round()))
            })
            .collect();

        // Vector edges (sampled curves + optional motion)
        for edge in self.edges {
            let (Some(&(sp, ss)), Some(&(dp, ds))) = (geo.get(edge.from), geo.get(edge.to)) else {
                continue;
            };
            let (x0, y0) = (sp.0 + ss.0 - 2.0, sp.1 + ss.1 * 0.5);
            let (x1, y1) = (dp.0 + 2.0, dp.1 + ds.1 * 0.5);
            let mx = (x0 + x1) * 0.5;
            let curve = edge.curve.unwrap_or(self.edge_curve);
            let pts = curve.points((x0, y0), (x1, y1));
            let hot =
                edge.active || self.selected == Some(edge.from) || self.selected == Some(edge.to);
            let edge_col = if hot {
                c.accent
            } else {
                c.text_muted.with_alpha(0.55)
            };
            let thickness = if edge.active { 2.35 } else { 1.7 };
            let anim = edge.anim.unwrap_or(if hot {
                self.edge_anim
            } else {
                FlowEdgeAnim::None
            });
            layers.extend(emit_edge_path(
                arena,
                &pts,
                edge_col,
                thickness,
                edge.dashed,
                anim,
            ));
            if let Some(ref lbl) = edge.label {
                let mid = pts
                    .get(pts.len() / 2)
                    .copied()
                    .unwrap_or((mx, (y0 + y1) * 0.5));
                let lx = (mid.0 - 28.0).clamp(4.0, (self.width - 64.0).max(4.0));
                let ly = (mid.1 - 10.0).clamp(4.0, (self.height - 22.0).max(4.0));
                layers.push(
                    div()
                        .absolute()
                        .inset(Some(ly), None, None, Some(lx))
                        .px(7.0)
                        .py(2.0)
                        .rounded(theme.radius.full)
                        .bg(c.surface)
                        .border(BORDER_W, edge_col.with_alpha(0.5))
                        .box_shadow(theme.shadow.sm)
                        .child(text_mono(arena, lbl.as_ref(), c.text, 9.5))
                        .build(arena),
                );
            }
        }

        // Node cards (lifted node painted last so it sits on top)
        let mut order: Vec<usize> = (0..self.nodes.len()).collect();
        if let Some(m) = live {
            order.retain(|i| *i != m.index);
            order.push(m.index);
            let n = &self.nodes[m.index];
            layers.push(node_ghost(arena, theme, (n.x * z, n.y * z), geo[m.index].1));
        }
        for idx in order {
            let node = &self.nodes[idx];
            let (pos, size) = geo[idx];
            let paint = NodePaint {
                pos,
                size,
                zoom: z,
                variant: variant_of(node),
                selected: self.selected == Some(idx),
                lifted: live.is_some_and(|m| m.index == idx),
                click: self.on_node_click_base.map(|b| b + idx as ActionId),
                drag: self.on_node_drag_base.map(|b| b + idx as ActionId),
                grab_cursor: self.on_canvas_drag.is_some(),
            };
            layers.extend(node_layers(arena, theme, node, &paint));
        }

        let mut canvas = div()
            .w_full()
            .h(self.height)
            .clip()
            .bg(s.canvas_bg)
            .children(layers);
        if let Some(drag) = self.on_canvas_drag {
            canvas = canvas
                .on_drag(Action::from_id(drag))
                .accessible(eayui_core::Accessible::new(
                    eayui_core::AccessRole::Region,
                    "Flow editor canvas",
                ))
                .cursor(CursorStyle::Grab);
        }

        let inspector_txt = if let Some(idx) = self.selected
            && let Some(n) = self.nodes.get(idx)
        {
            format!(
                "Selected: {} ({}) · pos ({:.0}, {:.0}) · in:{} out:{}",
                n.title, n.id, n.x, n.y, n.inputs, n.outputs
            )
        } else {
            if self.on_node_drag_base.is_some() {
                "Drag a node to move it · click to select".to_string()
            } else {
                "Click any node to inspect or drag on canvas to move".to_string()
            }
        };
        let footer = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(12.0)
            .py(6.0)
            .bg(c.surface)
            .border(BORDER_W, c.border)
            .child(text_mono(arena, inspector_txt, c.text_muted, 10.5))
            .build(arena);

        div()
            .col()
            .w(self.width)
            .clip()
            .rounded(s.radius)
            .border(BORDER_W, s.border)
            .bg(s.canvas_bg)
            .child(toolbar)
            .child(canvas.build(arena))
            .child(footer)
            .build(arena)
    }
}
