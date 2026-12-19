//! Shader and uniform of [`LiquidGlass`]: the backdrop snapshot under the
//! element, redrawn refracted (shader ported from `rust-glass`, MIT/Apache-2.0).
//! The snapshot and the draw itself live in [`super::gpu_backdrop`].

use crate::LiquidGlass;
use crate::renderer::BackdropBlurCmd;
use bytemuck::{Pod, Zeroable};

pub(super) const GLASS_SHADER: &str = include_str!("../glass_shader.wgsl");

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub(super) struct GlassUniform {
    rect: [f32; 4],
    radii: [f32; 4],
    clip_rect: [f32; 4],
    clip_radii: [f32; 4],
    transform: [f32; 4],
    /// Physical px: inner amount, inner height, outer amount, outer height.
    lens: [f32; 4],
    /// Dispersion, saturation, face lo, face hi.
    face: [f32; 4],
    /// Rim, rim width (physical px), rim base, dark edge.
    rim: [f32; 4],
    /// Inner glow, inner shadow, dark (0/1), tint follow.
    light: [f32; 4],
    tint: [f32; 4],
    /// Snapshot uv per physical pixel (x, y), press feedback, unused.
    backdrop: [f32; 4],
}

impl GlassUniform {
    pub(super) fn new(
        cmd: &BackdropBlurCmd,
        g: &LiquidGlass,
        scale: f32,
        backdrop: [f32; 4],
    ) -> Self {
        let (lo, hi) = if g.dark { g.dark_range } else { g.light_range };
        let tint = g.tint.map_or([0.0; 4], |c| c.to_array());
        Self {
            rect: cmd.rect,
            radii: cmd.radii,
            clip_rect: cmd.rounded_clip_rect,
            clip_radii: cmd.rounded_clip_radii,
            transform: cmd.transform,
            lens: [
                g.refraction * scale,
                g.depth * scale,
                g.outer_refraction * scale,
                g.outer_depth * scale,
            ],
            face: [g.dispersion, g.saturation, lo, hi],
            rim: [g.rim, g.rim_width * scale, g.rim_base, g.dark_edge],
            light: [
                g.inner_glow,
                g.inner_shadow,
                if g.dark { 1.0 } else { 0.0 },
                1.0,
            ],
            tint,
            backdrop,
        }
    }
}
