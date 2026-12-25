#[path = "renderer_backdrop.rs"]
pub(crate) mod backdrop;
#[path = "renderer_cull.rs"]
mod cull;
#[path = "renderer_emit.rs"]
mod emit;
#[path = "renderer_emit_text.rs"]
mod emit_text;

use crate::element::{ImageId, NodeId, Rect, UiArena};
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

/// Per-instance GPU payload for textured [`crate::DecorationImage`] quads.
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct ImageInstance {
    /// Logical `[x, y, width, height]` bounds.
    pub rect: [f32; 4],
    /// Normalized `[u_min, v_min, u_max, v_max]` UV rect.
    pub uv_rect: [f32; 4],
    /// Logical per-corner radii `[tl, tr, br, bl]`.
    pub radii: [f32; 4],
    /// RGB tint and opacity `[r, g, b, alpha]`.
    pub tint: [f32; 4],
    /// 2D transform `[pivot_x, pivot_y, scale, rotate_rad]`.
    pub transform: [f32; 4],
    /// Logical rounded clip bounds `[x, y, w, h]`.
    pub clip_rect: [f32; 4],
    /// Logical rounded clip radii `[tl, tr, br, bl]`.
    pub clip_radii: [f32; 4],
}

/// Draw item binding a registered [`ImageId`] texture to its [`ImageInstance`].
#[derive(Clone, Debug)]
pub struct ImageDrawItem {
    /// Optional logical scissor rectangle.
    pub clip_rect: Option<Rect>,
    /// Texture identifier inside [`crate::ImageRegistry`].
    pub image_id: ImageId,
    /// GPU instance payload.
    pub instance: ImageInstance,
}

/// Draw command for a frosted (blurred) or [`crate::LiquidGlass`] surface over the scene behind it.
#[derive(Clone, Debug, PartialEq)]
pub struct BackdropBlurCmd {
    /// Optional logical scissor rectangle.
    pub clip_rect: Option<Rect>,
    /// Logical `[x, y, width, height]` bounds of the glass surface.
    pub rect: [f32; 4],
    /// Logical per-corner radii `[tl, tr, br, bl]`.
    pub radii: [f32; 4],
    /// Blur radius in logical pixels.
    pub blur_radius: f32,
    /// Logical rounded clip bounds `[x, y, w, h]`.
    pub rounded_clip_rect: [f32; 4],
    /// Logical rounded clip radii `[tl, tr, br, bl]`.
    pub rounded_clip_radii: [f32; 4],
    /// 2D transform `[pivot_x, pivot_y, scale, rotate_rad]`.
    pub transform: [f32; 4],
    /// Refracting glass drawn over the (optionally blurred) backdrop.
    pub glass: Option<crate::LiquidGlass>,
    /// Press feedback of the surface (`0.0..=1.0`); glass brightens with it.
    pub press: f32,
    /// Light where the pointer presses the glass: logical `[x, y, strength, 0]`.
    pub glow: [f32; 4],
    /// Shapes that make up a [`crate::DivBuilder::glass_group`]; empty for a plain surface.
    pub drops: Vec<GlassDrop>,
    /// Distance within which drops run together (logical px).
    pub fuse: f32,
}

/// One shape of a [`crate::DivBuilder::glass_group`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlassDrop {
    /// Logical `[x, y, width, height]` on screen.
    pub rect: [f32; 4],
    /// Logical corner radius.
    pub radius: f32,
    /// Own tint; without alpha the tint of the group applies.
    pub tint: [f32; 4],
}

/// Ordered GPU draw command interleaving SDF rects, textured images, backdrop blurs, and glyphs.
#[derive(Clone, Debug, PartialEq)]
pub enum DrawCmd {
    /// Draw a contiguous range of SDF rectangles from [`FrameDrawList::rects`].
    Rects(ScissorRange),
    /// Draw a single textured [`crate::DecorationImage`] at index into [`FrameDrawList::images`].
    Image(u32),
    /// Draw a frosted or glass surface over the previously rendered scene.
    BackdropBlur(Box<BackdropBlurCmd>),
    /// Draw a contiguous range of glyph quads from [`FrameDrawList::glyphs`].
    Glyphs(ScissorRange),
}

/// Per-frame GPU instance buffers and z-ordered scissor-batched draw commands.
#[derive(Default)]
pub struct FrameDrawList {
    /// Instanced SDF rectangles (boxes, gradients, borders, shadows, shapes).
    pub rects: Vec<RectInstance>,
    /// Scissor ranges partitioning `rects`.
    pub rect_batches: Vec<ScissorRange>,
    /// Textured image quads emitted during the frame.
    pub images: Vec<ImageDrawItem>,
    /// Instanced rasterized glyph quads.
    pub glyphs: Vec<GlyphInstance>,
    /// Scissor ranges partitioning `glyphs`.
    pub glyph_batches: Vec<ScissorRange>,
    /// Z-ordered sequence of GPU draw commands for replay.
    pub commands: Vec<DrawCmd>,
    /// True when at least one `DrawCmd::BackdropBlur` was emitted this frame.
    pub has_backdrop_blur: bool,
    layer_rect_start: usize,
    layer_glyph_start: usize,
}

impl FrameDrawList {
    /// Clears all instances and batches for reuse on the next frame.
    pub fn clear(&mut self) {
        self.rects.clear();
        self.rect_batches.clear();
        self.images.clear();
        self.glyphs.clear();
        self.glyph_batches.clear();
        self.commands.clear();
        self.has_backdrop_blur = false;
        self.layer_rect_start = 0;
        self.layer_glyph_start = 0;
    }

    pub(crate) fn push_rect(&mut self, clip_rect: Option<Rect>, instance: RectInstance) {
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

    pub(crate) fn push_image(&mut self, item: ImageDrawItem) {
        for batch in &self.rect_batches[self.layer_rect_start..] {
            self.commands.push(DrawCmd::Rects(batch.clone()));
        }
        self.layer_rect_start = self.rect_batches.len();
        let idx = self.images.len() as u32;
        self.images.push(item);
        self.commands.push(DrawCmd::Image(idx));
    }

    pub(crate) fn push_backdrop_blur(&mut self, cmd: BackdropBlurCmd) {
        self.flush_layer();
        self.has_backdrop_blur = true;
        self.commands.push(DrawCmd::BackdropBlur(Box::new(cmd)));
    }

    pub(crate) fn push_glyph_range(&mut self, clip_rect: Option<Rect>, start: u32, end: u32) {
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

/// Per-instance GPU payload for the upgraded BoxDecoration SDF shader.
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct RectInstance {
    /// Logical `[x, y, width, height]` bounds.
    pub rect: [f32; 4],
    /// Solid fill RGBA colour or gradient stop 0 RGBA.
    pub fill_color: [f32; 4],
    /// Border RGBA colour (or shape aux payload for modes 1..4).
    pub border_color: [f32; 4],
    /// Shader parameters: mode 0 `[shadow_blur (+drop/-inset), dash_len (+dash/-dot), dash_gap, mode]`.
    pub params: [f32; 4],
    /// Logical per-corner radii `[tl, tr, br, bl]`.
    pub radii: [f32; 4],
    /// Logical per-side border widths `[top, right, bottom, left]`.
    pub border_widths: [f32; 4],
    /// 2D transform `[pivot_x, pivot_y, scale, rotate_rad]`.
    pub transform: [f32; 4],
    /// Logical rounded clip bounds `[x, y, w, h]` (`w <= 0` = disabled).
    pub clip_rect: [f32; 4],
    /// Logical rounded clip radii `[tl, tr, br, bl]`.
    pub clip_radii: [f32; 4],
    /// Gradient stop 1 RGBA.
    pub grad_color1: [f32; 4],
    /// Gradient stop 2 RGBA.
    pub grad_color2: [f32; 4],
    /// Gradient config `[kind, p1, p2, p3]` or inset shadow `[ox, oy, spread, 0]`.
    pub grad_params: [f32; 4],
    /// Gradient stop 3 RGBA (used for 4- and 5-stop gradients).
    pub grad_color3: [f32; 4],
    /// Gradient stop 4 RGBA (used for 5-stop gradients).
    pub grad_color4: [f32; 4],
}

/// Global uniform buffer shared across SDF rect, image, blur, and glyph shaders.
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

/// Collects instanced SDF rectangles, images, backdrop blurs, and shaped glyphs from `arena`.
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
        emit::emit_subtree(arena, root, scale_factor, text_engine, draw_list);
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
            emit::emit_single_node(arena, node_id, scale_factor, text_engine, draw_list);
            let has_v = arena.nodes[node_id].style.scroll_id.is_some()
                && arena.nodes[node_id].max_scroll_y > 0.5;
            let has_h = arena.nodes[node_id].style.scroll_x_id.is_some()
                && arena.nodes[node_id].max_scroll_x > 0.5;
            if has_v || has_h {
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

/// Width of a resting scrollbar with [`UiArena::thin_scrollbars`].
const THIN_SCROLLBAR: f32 = 2.0;

fn emit_scrollbar(arena: &UiArena, node_id: NodeId, draw_list: &mut FrameDrawList) {
    let node = &arena.nodes[node_id];
    let opacity = node.effective_opacity;
    if opacity <= 0.001 || !cull::rect_is_visible(arena, node.computed_bounds, node.clip_rect) {
        return;
    }
    let clip = Some(match node.clip_rect {
        Some(prev) => prev.intersect(&node.computed_bounds),
        None => node.computed_bounds,
    });
    let mk_rect = |r: Rect, fill: [f32; 4], radius: f32| RectInstance {
        rect: [r.x, r.y, r.width, r.height],
        fill_color: fill,
        border_color: [0.0; 4],
        params: [0.0; 4],
        radii: [radius; 4],
        border_widths: [0.0; 4],
        transform: crate::element::transform::TRANSFORM_IDENTITY,
        clip_rect: [0.0; 4],
        clip_radii: [0.0; 4],
        grad_color1: [0.0; 4],
        grad_color2: [0.0; 4],
        grad_params: [0.0; 4],
        grad_color3: [0.0; 4],
        grad_color4: [0.0; 4],
    };
    if let Some(scroll_id) = node.style.scroll_id
        && let Some((track, thumb)) = UiArena::scrollbar_rects(
            node.computed_bounds,
            node.scroll_offset_y,
            node.max_scroll_y,
        )
    {
        let is_active = arena.active_scrollbar == Some(scroll_id);
        let is_hovered = arena.hovered_scrollbar == Some(scroll_id);
        let thin = arena.thin_scrollbars && !is_active && !is_hovered;
        let [track, thumb] = [track, thumb].map(|r| Rect {
            x: if thin {
                r.x + r.width - THIN_SCROLLBAR
            } else {
                r.x
            },
            width: if thin { THIN_SCROLLBAR } else { r.width },
            ..r
        });
        let track_alpha = if is_active || is_hovered { 0.16 } else { 0.08 } * opacity;
        let thumb_alpha = if is_active {
            0.78
        } else if is_hovered {
            0.58
        } else {
            0.36
        } * opacity;
        draw_list.push_rect(
            clip,
            mk_rect(track, [0.52, 0.52, 0.56, track_alpha], track.width * 0.5),
        );
        draw_list.push_rect(
            clip,
            mk_rect(thumb, [0.55, 0.55, 0.60, thumb_alpha], thumb.width * 0.5),
        );
    }
    if node.style.scroll_x_id.is_some()
        && let Some((track, thumb)) = UiArena::scrollbar_rects_x(
            node.computed_bounds,
            node.scroll_offset_x,
            node.max_scroll_x,
        )
    {
        let thin = arena.thin_scrollbars;
        let [track, thumb] = [track, thumb].map(|r| Rect {
            y: if thin {
                r.y + r.height - THIN_SCROLLBAR
            } else {
                r.y
            },
            height: if thin { THIN_SCROLLBAR } else { r.height },
            ..r
        });
        let track_alpha = 0.08 * opacity;
        let thumb_alpha = 0.38 * opacity;
        draw_list.push_rect(
            clip,
            mk_rect(track, [0.52, 0.52, 0.56, track_alpha], track.height * 0.5),
        );
        draw_list.push_rect(
            clip,
            mk_rect(thumb, [0.55, 0.55, 0.60, thumb_alpha], thumb.height * 0.5),
        );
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
    fn a_thin_scrollbar_should_have_its_full_width_under_the_pointer() {
        let mut arena = UiArena {
            thin_scrollbars: true,
            ..Default::default()
        };
        let mut engine = TextEngine::new();
        let tall = crate::div().w(80.0).h(900.0).shrink_0().build(&mut arena);
        let root = crate::div().w(100.0).h(100.0).scroll_y(7).child(tall);
        let root = root.build(&mut arena);
        crate::layout::compute_layout(&mut arena, root, 100.0, 100.0, &mut engine).unwrap();
        let mut bar = |arena: &UiArena| {
            let mut list = FrameDrawList::default();
            collect_instances(arena, root, 1.0, &mut engine, &mut list);
            let [x, _, width, _] = list.rects.last().unwrap().rect;
            (x, width)
        };
        assert_eq!(bar(&arena), (95.0, 2.0));
        arena.hovered_scrollbar = Some(7);
        assert_eq!(bar(&arena), (92.0, 5.0));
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
                DrawCmd::Image(_) => "image",
                DrawCmd::BackdropBlur(_) => "blur",
                DrawCmd::Glyphs(_) => "glyphs",
            })
            .collect();
        assert_eq!(kinds, vec!["rects", "glyphs", "rects", "glyphs"]);
    }
}
