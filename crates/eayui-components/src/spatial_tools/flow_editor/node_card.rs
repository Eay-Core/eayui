//! Node card variants and direct node dragging for `FlowEditor`.

use super::*;
use eayui_core::Action;
use eayui_core::{BoxShadow, Gradient};

/// Visual style of a [`FlowNode`] card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FlowNodeVariant {
    /// Elevated card with tone-tinted header, kind pill, and soft shadow.
    #[default]
    Card,
    /// Single-row pill: dot, title and kind.
    Compact,
    /// Left tone stripe with title and subtitle.
    Stripe,
    /// Solid tone header with contrasting text.
    Solid,
    /// Transparent body with a tone border.
    Outline,
}

impl FlowNodeVariant {
    /// Unscaled card height in canvas units (width is always 166).
    #[must_use]
    pub fn height(self) -> f32 {
        match self {
            Self::Compact => 40.0,
            Self::Stripe => 64.0,
            Self::Card | Self::Solid | Self::Outline => 84.0,
        }
    }
}

/// Node move decoded from a drag on `FlowEditor::on_node_drag` (see [`flow_node_move`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlowNodeMove {
    /// Dragged node index.
    pub index: usize,
    /// Horizontal travel in canvas units.
    pub dx: f32,
    /// Vertical travel in canvas units.
    pub dy: f32,
    /// Grid step to snap the final position to, if any.
    pub snap: Option<f32>,
}

impl FlowNodeMove {
    /// Position `node` ends up at.
    #[must_use]
    pub fn target(&self, node: &FlowNode<'_>) -> (f32, f32) {
        let (x, y) = ((node.x + self.dx).max(0.0), (node.y + self.dy).max(0.0));
        match self.snap {
            Some(step) if step > 0.0 => ((x / step).round() * step, (y / step).round() * step),
            _ => (x, y),
        }
    }

    /// Moves `node` to [`Self::target`].
    pub fn apply(&self, node: &mut FlowNode<'_>) {
        (node.x, node.y) = self.target(node);
    }
}

/// Grid step in canvas units used by [`FlowEditor::snap_to_grid`].
pub const FLOW_GRID_STEP: f32 = 36.0;

/// Decodes a node drag; `None` for other sources or plain clicks.
#[must_use]
pub fn flow_node_move(
    drag: &eayui_core::DragSession,
    base: ActionId,
    node_count: usize,
    zoom: f32,
    snap: bool,
) -> Option<FlowNodeMove> {
    let index = usize::try_from(drag.source.checked_sub(base)?)
        .ok()
        .filter(|i| *i < node_count)?;
    if !drag.is_dragging() {
        return None;
    }
    let z = zoom.clamp(0.6, 1.5);
    let (dx, dy) = drag.delta();
    Some(FlowNodeMove {
        index,
        dx: dx / z,
        dy: dy / z,
        snap: snap.then_some(FLOW_GRID_STEP),
    })
}

pub(super) struct NodePaint {
    pub(super) pos: (f32, f32),
    pub(super) size: (f32, f32),
    pub(super) zoom: f32,
    pub(super) variant: FlowNodeVariant,
    pub(super) selected: bool,
    pub(super) lifted: bool,
    pub(super) click: Option<ActionId>,
    pub(super) drag: Option<ActionId>,
    pub(super) grab_cursor: bool,
}

pub(super) fn tone_color(theme: &EayTheme, tone: FlowNodeTone) -> Rgba {
    let c = &theme.colors;
    match tone {
        FlowNodeTone::Neutral => c.text_muted,
        FlowNodeTone::Accent => c.accent,
        FlowNodeTone::Success => c.success,
        FlowNodeTone::Warning => c.warning,
        FlowNodeTone::Danger => c.danger,
    }
}

fn kind_pill(arena: &mut UiArena, theme: &EayTheme, kind: &str, tone: Rgba, sz: f32) -> NodeId {
    div()
        .px(6.0)
        .py(2.0)
        .rounded(theme.radius.full)
        .bg(tone.with_alpha(0.14))
        .border(BORDER_W, tone.with_alpha(0.35))
        .child(text_mono(arena, kind, tone, sz))
        .build(arena)
}

fn node_content(
    arena: &mut UiArena,
    theme: &EayTheme,
    node: &FlowNode<'_>,
    p: &NodePaint,
    tone: Rgba,
) -> Vec<NodeId> {
    let c = &theme.colors;
    let z = p.zoom;
    let title_sz = (12.0 * z).clamp(9.5, 13.5);
    let kind_sz = (9.0 * z).clamp(7.5, 10.5);
    let sub = if node.subtitle.is_empty() {
        "Ready"
    } else {
        node.subtitle.as_ref()
    };
    let sub_sz = (10.5 * z).clamp(8.5, 12.0);
    let id_sz = (9.0 * z).clamp(7.5, 10.0);
    let dot = div()
        .w(8.0 * z.clamp(0.85, 1.15))
        .h(8.0 * z.clamp(0.85, 1.15))
        .rounded(theme.radius.full)
        .bg(tone)
        .box_shadow(BoxShadow::drop(0.0, 1.0, 4.0, tone.with_alpha(0.35)))
        .build(arena);
    match p.variant {
        FlowNodeVariant::Card | FlowNodeVariant::Solid => {
            let solid = p.variant == FlowNodeVariant::Solid;
            let (title_c, kind_c) = if solid {
                (c.on_accent, c.on_accent.with_alpha(0.85))
            } else {
                (c.text, tone)
            };
            let title_row = div()
                .row()
                .items_center()
                .gap(7.0)
                .child(if solid {
                    div().w(0.0).h(0.0).build(arena)
                } else {
                    dot
                })
                .child(text_semibold(arena, node.title.as_ref(), title_c, title_sz))
                .build(arena);
            let pill = if solid {
                text_mono(arena, node.kind.as_ref(), kind_c, kind_sz)
            } else {
                kind_pill(arena, theme, node.kind.as_ref(), tone, kind_sz)
            };
            let mut header = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .px(10.0)
                .py(7.0)
                .child(title_row)
                .child(pill);
            if solid {
                header = header.bg_gradient(Gradient::linear(135.0, tone, tone.with_alpha(0.82)));
            } else {
                header = header.bg(tone.with_alpha(if p.selected { 0.16 } else { 0.09 }));
            }
            let header = header.build(arena);
            let rule = div()
                .w_full()
                .h(1.0)
                .bg(if solid {
                    c.on_accent.with_alpha(0.12)
                } else {
                    c.border.with_alpha(0.65)
                })
                .build(arena);
            let body = div()
                .col()
                .w_full()
                .px(10.0)
                .py(7.0)
                .gap(3.0)
                .child(text(arena, sub, c.text_muted, sub_sz))
                .child(text_mono(
                    arena,
                    node.id.as_ref(),
                    c.text_muted.with_alpha(0.75),
                    id_sz,
                ))
                .build(arena);
            vec![header, rule, body]
        }
        FlowNodeVariant::Compact => vec![
            div()
                .row()
                .w_full()
                .h_full()
                .px(12.0)
                .items_center()
                .justify_between()
                .child(
                    div()
                        .row()
                        .items_center()
                        .gap(7.0)
                        .child(dot)
                        .child(text_semibold(arena, node.title.as_ref(), c.text, title_sz))
                        .build(arena),
                )
                .child(kind_pill(arena, theme, node.kind.as_ref(), tone, kind_sz))
                .build(arena),
        ],
        FlowNodeVariant::Stripe | FlowNodeVariant::Outline => {
            let mut row = div().row().w_full().h_full();
            if p.variant == FlowNodeVariant::Stripe {
                row = row.child(
                    div()
                        .w(4.0)
                        .h_full()
                        .bg_gradient(Gradient::linear(180.0, tone, tone.with_alpha(0.55)))
                        .build(arena),
                );
            }
            let text_col = div()
                .col()
                .grow(1.0)
                .px(11.0)
                .py(9.0)
                .gap(4.0)
                .child(
                    div()
                        .row()
                        .items_center()
                        .justify_between()
                        .gap(8.0)
                        .child(text_semibold(arena, node.title.as_ref(), c.text, title_sz))
                        .child(kind_pill(arena, theme, node.kind.as_ref(), tone, kind_sz))
                        .build(arena),
                )
                .child(text(arena, sub, c.text_muted, sub_sz))
                .build(arena);
            vec![row.child(text_col).build(arena)]
        }
    }
}

/// Builds a node card plus its port dots, absolutely placed on the canvas.
pub(super) fn node_layers(
    arena: &mut UiArena,
    theme: &EayTheme,
    node: &FlowNode<'_>,
    p: &NodePaint,
) -> Vec<NodeId> {
    let c = &theme.colors;
    let tone = tone_color(theme, node.tone);
    let ((nx, ny), (nw, nh)) = (p.pos, p.size);
    let content = node_content(arena, theme, node, p, tone);
    let (bg, border_c, border_w) = match p.variant {
        FlowNodeVariant::Outline => (tone.with_alpha(0.04), tone, 1.5),
        _ if p.selected => (c.surface, c.accent, 1.5),
        _ => (c.surface, c.border.with_alpha(0.9), BORDER_W),
    };
    let radius = if p.variant == FlowNodeVariant::Compact {
        theme.radius.full
    } else {
        theme.radius.lg
    };
    let mut card = div()
        .absolute()
        .inset(Some(ny), None, None, Some(nx))
        .col()
        .w(nw)
        .h(nh)
        .clip()
        .rounded(radius)
        .bg(bg)
        .border(border_w, border_c)
        .box_shadow(if p.lifted {
            theme.shadow.lg
        } else if p.selected {
            theme.shadow.md
        } else {
            theme.shadow.sm
        })
        .children(content);
    if p.selected && p.variant == FlowNodeVariant::Outline {
        card = card.ring_offset(1.5, 2.0, c.accent);
    } else if p.selected {
        card = card.ring_offset(1.0, 2.5, c.accent.with_alpha(0.35));
    }
    card = if let Some(drag) = p.drag {
        card.on_drag(Action::from_id(drag)).cursor(if p.lifted {
            CursorStyle::Grabbing
        } else {
            CursorStyle::Grab
        })
    } else {
        let cur = if p.grab_cursor {
            CursorStyle::Grab
        } else {
            CursorStyle::Pointer
        };
        let card = card.cursor(cur);
        match p.click {
            Some(a) => card.on_click(Action::from_id(a)),
            None => card,
        }
    };
    card = card.accessible(
        eayui_core::Accessible::new(eayui_core::AccessRole::Button, node.title.as_ref())
            .selected(p.selected),
    );
    if p.lifted {
        card = card.z_index(3);
    }
    let mut out = vec![card.build(arena)];
    let port_y = ny + nh * 0.5 - 5.5;
    let port = |arena: &mut UiArena, x: f32, filled: bool| {
        div()
            .absolute()
            .inset(Some(port_y), None, None, Some(x))
            .w(11.0)
            .h(11.0)
            .rounded(theme.radius.full)
            .bg(if filled { tone } else { c.surface })
            .border(1.75, if filled { c.surface } else { tone })
            .box_shadow(theme.shadow.sm)
            .z_index(if p.lifted { 3 } else { 1 })
            .build(arena)
    };
    if node.inputs > 0 {
        out.push(port(arena, (nx - 5.5).max(0.0), false));
    }
    if node.outputs > 0 {
        out.push(port(arena, nx + nw - 5.5, true));
    }
    out
}

/// Dashed outline left at a dragged node's original slot.
pub(super) fn node_ghost(
    arena: &mut UiArena,
    theme: &EayTheme,
    pos: (f32, f32),
    size: (f32, f32),
) -> NodeId {
    div()
        .absolute()
        .inset(Some(pos.1), None, None, Some(pos.0))
        .w(size.0)
        .h(size.1)
        .rounded(theme.radius.lg)
        .border_dashed(1.0, theme.colors.accent.with_alpha(0.6), 5.0, 3.0)
        .build(arena)
}
