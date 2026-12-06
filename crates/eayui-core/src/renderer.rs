use crate::element::{NodeId, NodeKind, Rect, UiArena};
use crate::text::{GlyphInstance, TextEngine};
use bytemuck::{Pod, Zeroable};
use std::ops::Range;

/// A contiguous draw batch sharing a single `clip_rect` scissor.
#[derive(Clone, Debug)]
pub struct DrawBatch<T> {
    /// Optional logical scissor rectangle.
    pub clip_rect: Option<Rect>,
    /// Instances in this batch.
    pub instances: Vec<T>,
}

/// Index range into an instance buffer paired with its logical scissor rectangle.
#[derive(Clone, Debug)]
pub struct ScissorRange {
    /// Optional logical scissor rectangle.
    pub clip_rect: Option<Rect>,
    /// Range of instances covered by this scissor.
    pub range: Range<u32>,
}

/// Per-frame GPU instance buffers and scissor-batched draw ranges.
#[derive(Default)]
pub struct FrameDrawList {
    /// Instanced SDF rectangles.
    pub rects: Vec<RectInstance>,
    /// Scissor ranges partitioning `rects`.
    pub rect_batches: Vec<ScissorRange>,
    /// Instanced rasterized glyph quads.
    pub glyphs: Vec<GlyphInstance>,
    /// Scissor ranges partitioning `glyphs`.
    pub glyph_batches: Vec<ScissorRange>,
}

impl FrameDrawList {
    /// Clears all instances and batches for reuse on the next frame.
    pub fn clear(&mut self) {
        self.rects.clear();
        self.rect_batches.clear();
        self.glyphs.clear();
        self.glyph_batches.clear();
    }

    fn push_rect(&mut self, clip_rect: Option<Rect>, instance: RectInstance) {
        let idx = self.rects.len() as u32;
        self.rects.push(instance);
        Self::extend_batch(&mut self.rect_batches, clip_rect, idx, idx + 1);
    }

    fn push_glyph_range(&mut self, clip_rect: Option<Rect>, start: u32, end: u32) {
        if start < end {
            Self::extend_batch(&mut self.glyph_batches, clip_rect, start, end);
        }
    }

    fn extend_batch(
        batches: &mut Vec<ScissorRange>,
        clip_rect: Option<Rect>,
        start: u32,
        end: u32,
    ) {
        if let Some(last) = batches.last_mut()
            && last.clip_rect == clip_rect
            && last.range.end == start
        {
            last.range.end = end;
            return;
        }
        batches.push(ScissorRange {
            clip_rect,
            range: start..end,
        });
    }
}

/// Per-instance GPU payload for the SDF rounded-rectangle shader.
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct RectInstance {
    /// Logical `[x, y, width, height]` bounds.
    pub rect: [f32; 4],
    /// Fill RGBA colour.
    pub fill_color: [f32; 4],
    /// Border RGBA colour.
    pub border_color: [f32; 4],
    /// Shader parameters: `[radius, border_width, 0.0, 0.0]`.
    pub params: [f32; 4], // [radius, border_width, 0.0, 0.0]
}

/// Global uniform buffer shared across SDF rect and glyph shaders.
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct GlobalsUniform {
    /// Physical framebuffer `[width, height]`.
    pub viewport_size: [f32; 2],
    /// HiDPI scale factor (`>= 0.1`).
    pub scale_factor: f32,
    /// Padding for 16-byte WGSL alignment.
    pub _pad: f32,
}

impl GlobalsUniform {
    /// Constructs a [`GlobalsUniform`] from physical framebuffer dimensions and `scale_factor`.
    pub fn new(physical_width: u32, physical_height: u32, scale_factor: f32) -> Self {
        Self {
            viewport_size: [physical_width as f32, physical_height as f32],
            scale_factor: scale_factor.max(0.1),
            _pad: 0.0,
        }
    }
}

/// Collects instanced SDF rectangles and shaped glyphs from `arena` into `draw_list`.
pub fn collect_instances(
    arena: &UiArena,
    root: NodeId,
    scale_factor: f32,
    text_engine: &mut TextEngine,
    draw_list: &mut FrameDrawList,
) {
    if arena.nodes.is_empty() {
        return;
    }
    if arena.paint_order.is_empty() {
        emit_subtree(arena, root, scale_factor, text_engine, draw_list);
    } else {
        for &node_id in &arena.paint_order {
            emit_single_node(arena, node_id, scale_factor, text_engine, draw_list);
        }
    }
}

fn emit_subtree(
    arena: &UiArena,
    node_id: NodeId,
    scale_factor: f32,
    text_engine: &mut TextEngine,
    draw_list: &mut FrameDrawList,
) {
    emit_single_node(arena, node_id, scale_factor, text_engine, draw_list);
    for &child in &arena.nodes[node_id].children {
        emit_subtree(arena, child, scale_factor, text_engine, draw_list);
    }
}

fn emit_single_node(
    arena: &UiArena,
    node_id: NodeId,
    scale_factor: f32,
    text_engine: &mut TextEngine,
    draw_list: &mut FrameDrawList,
) {
    let node = &arena.nodes[node_id];
    let node_opacity = node.effective_opacity;
    if node_opacity <= 0.001 {
        return;
    }
    let linear_hover = arena.node_hover_factor(node_id);
    // Smooth cubic ease-out for silky hover transitions on this exact node.
    let hover_t = if linear_hover > 0.0 {
        1.0 - (1.0 - linear_hover).powi(3)
    } else {
        0.0
    };

    let effective_bg = match (node.style.bg, node.style.hover_bg) {
        (Some(base), Some(hover)) if hover_t > 0.0 => Some(crate::theme::Rgba {
            r: base.r + (hover.r - base.r) * hover_t,
            g: base.g + (hover.g - base.g) * hover_t,
            b: base.b + (hover.b - base.b) * hover_t,
            a: base.a + (hover.a - base.a) * hover_t,
        }),
        (None, Some(hover)) if hover_t > 0.0 => Some(hover.with_alpha(hover.a * hover_t)),
        (base, _) => base,
    };

    if let Some(shadow_color) = node.style.shadow_color
        && node.style.shadow_blur > 0.0
    {
        let blur = node.style.shadow_blur;
        draw_list.push_rect(
            node.clip_rect,
            RectInstance {
                rect: [
                    node.computed_bounds.x - blur,
                    node.computed_bounds.y - blur + node.style.shadow_offset_y,
                    node.computed_bounds.width + blur * 2.0,
                    node.computed_bounds.height + blur * 2.0,
                ],
                fill_color: shadow_color
                    .with_alpha(shadow_color.a * node_opacity)
                    .to_array(),
                border_color: [0.0; 4],
                params: [node.style.radius, 0.0, blur, 0.0],
            },
        );
    }

    if effective_bg.is_some()
        || (node.style.border_color.is_some() && node.style.border_width > 0.0)
    {
        let is_active = arena.active_node == Some(node_id);
        let mut fill = effective_bg
            .map(|c| c.with_alpha(c.a * node_opacity).to_array())
            .unwrap_or([0.0; 4]);
        if is_active && fill[3] > 0.0 {
            // Subtle tactile press dim.
            fill[0] *= 0.92;
            fill[1] *= 0.92;
            fill[2] *= 0.92;
        }
        let border = node
            .style
            .border_color
            .map(|c| {
                if hover_t > 0.0 && node.on_click.is_some() {
                    // Gently brighten hairline borders on interactive hover.
                    let lift = 0.14 * hover_t;
                    [
                        (c.r + lift).min(1.0),
                        (c.g + lift).min(1.0),
                        (c.b + lift).min(1.0),
                        c.a * node_opacity,
                    ]
                } else {
                    c.with_alpha(c.a * node_opacity).to_array()
                }
            })
            .unwrap_or([0.0; 4]);

        draw_list.push_rect(
            node.clip_rect,
            RectInstance {
                rect: [
                    node.computed_bounds.x,
                    node.computed_bounds.y,
                    node.computed_bounds.width,
                    node.computed_bounds.height,
                ],
                fill_color: fill,
                border_color: border,
                params: [node.style.radius, node.style.border_width, 0.0, 0.0],
            },
        );
    }

    if let NodeKind::Text {
        content,
        color,
        font_size,
        weight,
        family,
    } = &node.kind
    {
        let start = draw_list.glyphs.len() as u32;
        let max_width =
            (node.computed_bounds.width > 0.0).then_some(node.computed_bounds.width + 1.0);
        text_engine.shape_text_styled_into(
            content,
            node.computed_bounds.x,
            node.computed_bounds.y,
            max_width,
            *font_size,
            *weight,
            *family,
            scale_factor,
            color.with_alpha(color.a * node_opacity).to_array(),
            &mut draw_list.glyphs,
        );
        let end = draw_list.glyphs.len() as u32;
        draw_list.push_glyph_range(node.clip_rect, start, end);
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
