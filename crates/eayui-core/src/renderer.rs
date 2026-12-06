use crate::element::{NodeId, NodeKind, UiArena};
use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct RectInstance {
    pub rect: [f32; 4],
    pub fill_color: [f32; 4],
    pub border_color: [f32; 4],
    pub params: [f32; 4], // [radius, border_width, 0.0, 0.0]
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct GlobalsUniform {
    pub viewport_size: [f32; 2],
    pub scale_factor: f32,
    pub _pad: f32,
}

impl GlobalsUniform {
    pub fn new(physical_width: u32, physical_height: u32, scale_factor: f32) -> Self {
        Self {
            viewport_size: [physical_width as f32, physical_height as f32],
            scale_factor: scale_factor.max(0.1),
            _pad: 0.0,
        }
    }
}

pub fn collect_instances(arena: &UiArena, root: NodeId, out: &mut Vec<RectInstance>) {
    if arena.nodes.is_empty() {
        return;
    }
    emit_node(arena, root, out);
}

fn emit_node(arena: &UiArena, node_id: NodeId, out: &mut Vec<RectInstance>) {
    let node = &arena.nodes[node_id];
    let is_hovered = node
        .on_click
        .map(|act| arena.hovered_action == Some(act))
        .unwrap_or(false);

    let effective_bg = if is_hovered {
        node.style.hover_bg.or(node.style.bg)
    } else {
        node.style.bg
    };

    if effective_bg.is_some() || (node.style.border_color.is_some() && node.style.border_width > 0.0)
    {
        let fill = effective_bg.map(|c| c.to_array()).unwrap_or([0.0; 4]);
        let border = node
            .style
            .border_color
            .map(|c| c.to_array())
            .unwrap_or([0.0; 4]);

        out.push(RectInstance {
            rect: [
                node.computed_bounds.x,
                node.computed_bounds.y,
                node.computed_bounds.width,
                node.computed_bounds.height,
            ],
            fill_color: fill,
            border_color: border,
            params: [node.style.radius, node.style.border_width, 0.0, 0.0],
        });
    }

    // Render sleek typographic placeholder bar for text nodes until glyph atlas is bound
    if let NodeKind::Text {
        color, font_size, ..
    } = &node.kind
    {
        let bar_h = (*font_size * 0.45).max(4.0);
        let y_offset = (node.computed_bounds.height - bar_h) * 0.5;
        out.push(RectInstance {
            rect: [
                node.computed_bounds.x,
                node.computed_bounds.y + y_offset,
                node.computed_bounds.width,
                bar_h,
            ],
            fill_color: color.with_alpha(0.85).to_array(),
            border_color: [0.0; 4],
            params: [bar_h * 0.5, 0.0, 0.0, 0.0],
        });
    }

    for &child in &node.children {
        emit_node(arena, child, out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn globals_uniform_should_clamp_non_positive_scale_factor() {
        let globals = GlobalsUniform::new(1920, 1080, 0.0);
        assert_eq!(globals.viewport_size, [1920.0, 1080.0]);
        assert!((globals.scale_factor - 0.1).abs() < f32::EPSILON);
    }
}
