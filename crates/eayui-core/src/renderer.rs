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
#[derive(Clone, Debug, PartialEq)]
pub struct ScissorRange {
    /// Optional logical scissor rectangle.
    pub clip_rect: Option<Rect>,
    /// Range of instances covered by this scissor.
    pub range: Range<u32>,
}

/// Ordered GPU draw command interleaving SDF rectangles and glyph quads across z-layers.
#[derive(Clone, Debug, PartialEq)]
pub enum DrawCmd {
    /// Draw a contiguous range of SDF rectangles from [`FrameDrawList::rects`].
    Rects(ScissorRange),
    /// Draw a contiguous range of glyph quads from [`FrameDrawList::glyphs`].
    Glyphs(ScissorRange),
}

/// Per-frame GPU instance buffers and z-ordered scissor-batched draw commands.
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
    /// Z-ordered sequence of rect and glyph draw commands for GPU replay.
    pub commands: Vec<DrawCmd>,
    layer_rect_start: usize,
    layer_glyph_start: usize,
}

impl FrameDrawList {
    /// Clears all instances and batches for reuse on the next frame.
    pub fn clear(&mut self) {
        self.rects.clear();
        self.rect_batches.clear();
        self.glyphs.clear();
        self.glyph_batches.clear();
        self.commands.clear();
        self.layer_rect_start = 0;
        self.layer_glyph_start = 0;
    }

    fn push_rect(&mut self, clip_rect: Option<Rect>, instance: RectInstance) {
        let idx = self.rects.len() as u32;
        self.rects.push(instance);
        Self::extend_batch(
            &mut self.rect_batches,
            self.layer_rect_start,
            clip_rect,
            idx,
            idx + 1,
        );
    }

    fn push_glyph_range(&mut self, clip_rect: Option<Rect>, start: u32, end: u32) {
        if start < end {
            Self::extend_batch(
                &mut self.glyph_batches,
                self.layer_glyph_start,
                clip_rect,
                start,
                end,
            );
        }
    }

    fn flush_layer(&mut self) {
        for batch in &self.rect_batches[self.layer_rect_start..] {
            self.commands.push(DrawCmd::Rects(batch.clone()));
        }
        for batch in &self.glyph_batches[self.layer_glyph_start..] {
            self.commands.push(DrawCmd::Glyphs(batch.clone()));
        }
        self.layer_rect_start = self.rect_batches.len();
        self.layer_glyph_start = self.glyph_batches.len();
    }

    fn extend_batch(
        batches: &mut Vec<ScissorRange>,
        layer_start: usize,
        clip_rect: Option<Rect>,
        start: u32,
        end: u32,
    ) {
        if batches.len() > layer_start
            && let Some(last) = batches.last_mut()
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
        draw_list.flush_layer();
    } else {
        let mut pending_scrollbars: Vec<NodeId> = Vec::new();
        let mut current_z: Option<i32> = None;
        for &node_id in &arena.paint_order {
            let z = arena.nodes[node_id].effective_z;
            if current_z.is_some_and(|prev_z| z != prev_z) {
                draw_list.flush_layer();
                if !pending_scrollbars.is_empty() {
                    for sb_node in pending_scrollbars.drain(..) {
                        emit_scrollbar(arena, sb_node, draw_list);
                    }
                    draw_list.flush_layer();
                }
            }
            current_z = Some(z);
            emit_single_node(arena, node_id, scale_factor, text_engine, draw_list);
            if arena.nodes[node_id].style.scroll_id.is_some()
                && arena.nodes[node_id].max_scroll_y > 0.5
            {
                pending_scrollbars.push(node_id);
            }
        }
        draw_list.flush_layer();
        if !pending_scrollbars.is_empty() {
            for sb_node in pending_scrollbars {
                emit_scrollbar(arena, sb_node, draw_list);
            }
            draw_list.flush_layer();
        }
    }
}

fn emit_scrollbar(arena: &UiArena, node_id: NodeId, draw_list: &mut FrameDrawList) {
    let node = &arena.nodes[node_id];
    let Some(scroll_id) = node.style.scroll_id else {
        return;
    };
    let Some((track, thumb)) = UiArena::scrollbar_rects(
        node.computed_bounds,
        node.scroll_offset_y,
        node.max_scroll_y,
    ) else {
        return;
    };
    let opacity = node.effective_opacity;
    if opacity <= 0.001 {
        return;
    }
    let is_active = arena.active_scrollbar == Some(scroll_id);
    let is_hovered = arena.hovered_scrollbar == Some(scroll_id);
    let track_alpha = if is_active || is_hovered { 0.16 } else { 0.08 } * opacity;
    let thumb_alpha = if is_active {
        0.78
    } else if is_hovered {
        0.58
    } else {
        0.36
    } * opacity;
    let clip = Some(match node.clip_rect {
        Some(prev) => prev.intersect(&node.computed_bounds),
        None => node.computed_bounds,
    });
    draw_list.push_rect(
        clip,
        RectInstance {
            rect: [track.x, track.y, track.width, track.height],
            fill_color: [0.52, 0.52, 0.56, track_alpha],
            border_color: [0.0; 4],
            params: [track.width * 0.5, 0.0, 0.0, 0.0],
        },
    );
    draw_list.push_rect(
        clip,
        RectInstance {
            rect: [thumb.x, thumb.y, thumb.width, thumb.height],
            fill_color: [0.55, 0.55, 0.60, thumb_alpha],
            border_color: [0.0; 4],
            params: [thumb.width * 0.5, 0.0, 0.0, 0.0],
        },
    );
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

    if let Some(shape) = node.style.gpu_shape {
        if let Some(col) = effective_bg {
            let fill = col.with_alpha(col.a * node_opacity).to_array();
            let (aux, params) = match shape {
                crate::element::GpuShape::Arc {
                    inner_ratio,
                    start_rad,
                    sweep_rad,
                    gap_px,
                    rounded_caps,
                } => (
                    [gap_px, if rounded_caps { 1.0 } else { 0.0 }, 0.0, 0.0],
                    [inner_ratio, start_rad, sweep_rad, 1.0],
                ),
                crate::element::GpuShape::Line {
                    p0,
                    p1,
                    thickness,
                    dash,
                } => ([p0[0], p0[1], p1[0], p1[1]], [thickness, dash, 0.0, 2.0]),
                crate::element::GpuShape::AreaTrap {
                    y0,
                    y1,
                    bottom_color,
                } => (
                    bottom_color
                        .with_alpha(bottom_color.a * node_opacity)
                        .to_array(),
                    [y0, y1, 0.0, 3.0],
                ),
                crate::element::GpuShape::Triangle { p0, p1, p2 } => {
                    ([p0[0], p0[1], p1[0], p1[1]], [p2[0], p2[1], 0.0, 4.0])
                }
            };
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
                    border_color: aux,
                    params,
                },
            );
        }
    } else if effective_bg.is_some()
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
        let max_width = if node.style.no_wrap {
            None
        } else {
            (node.computed_bounds.width > 0.0).then_some(node.computed_bounds.width + 1.0)
        };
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

    #[test]
    fn collect_instances_should_interleave_overlay_rects_after_base_glyphs() {
        use crate::element::{div, text};
        use crate::layout::compute_layout;
        use crate::theme::Rgba;

        let mut arena = UiArena::default();
        let mut engine = TextEngine::new();
        let mut draw_list = FrameDrawList::default();

        let base_lbl = text(
            &mut arena,
            "Background Page Title",
            Rgba::rgba8(240, 240, 240, 255),
            16.0,
        );
        let base_card = div()
            .w(300.0)
            .h(120.0)
            .bg(Rgba::rgba8(20, 20, 22, 255))
            .child(base_lbl)
            .build(&mut arena);

        let modal_lbl = text(
            &mut arena,
            "Modal Heading",
            Rgba::rgba8(255, 255, 255, 255),
            16.0,
        );
        let modal_card = div()
            .absolute()
            .inset(Some(10.0), None, None, Some(10.0))
            .w(240.0)
            .h(100.0)
            .bg(Rgba::rgba8(30, 30, 34, 255))
            .z_index(260)
            .child(modal_lbl)
            .build(&mut arena);

        let root = div()
            .w(400.0)
            .h(300.0)
            .children([base_card, modal_card])
            .build(&mut arena);

        compute_layout(&mut arena, root, 400.0, 300.0, &mut engine).expect("layout succeeds");
        collect_instances(&arena, root, 1.0, &mut engine, &mut draw_list);

        let kinds: Vec<&str> = draw_list
            .commands
            .iter()
            .map(|c| match c {
                DrawCmd::Rects(_) => "rects",
                DrawCmd::Glyphs(_) => "glyphs",
            })
            .collect();
        assert_eq!(kinds, vec!["rects", "glyphs", "rects", "glyphs"]);
    }
}
