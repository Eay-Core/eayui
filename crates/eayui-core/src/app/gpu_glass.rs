//! Shader and uniform of [`LiquidGlass`]: the backdrop snapshot under the
//! element, redrawn refracted (shader ported from `rust-glass`, MIT/Apache-2.0).
//! The snapshot and the draw itself live in [`super::gpu_backdrop`].

use crate::LiquidGlass;
use crate::renderer::{BackdropBlurCmd, backdrop::MAX_DROPS};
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
    /// Touch light: x, y, strength, radius (physical px from the centre).
    glow: [f32; 4],
    /// Opacity, blur, offset y, tint.
    shadow: [f32; 4],
    /// Corner smoothing, fuse distance, shape count, padding of the quad.
    form: [f32; 4],
    shapes: [[f32; 4]; MAX_DROPS],
    shape_tints: [[f32; 4]; MAX_DROPS],
    shape_radii: [[f32; 4]; MAX_DROPS / 4],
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
        let [x, y, w, h] = cmd.rect;
        let from_center =
            |px: f32, py: f32| [(px - x - w * 0.5) * scale, (py - y - h * 0.5) * scale];
        let [glow_x, glow_y] = from_center(cmd.glow[0], cmd.glow[1]);
        let mut shapes = [[0.0; 4]; MAX_DROPS];
        let mut shape_tints = [[0.0; 4]; MAX_DROPS];
        let mut shape_radii = [[0.0; 4]; MAX_DROPS / 4];
        for (i, drop) in cmd.drops.iter().take(MAX_DROPS).enumerate() {
            let [dx, dy, dw, dh] = drop.rect;
            let [cx, cy] = from_center(dx + dw * 0.5, dy + dh * 0.5);
            shapes[i] = [cx, cy, dw * 0.5 * scale, dh * 0.5 * scale];
            shape_tints[i] = if drop.tint[3] > 0.0 { drop.tint } else { tint };
            shape_radii[i / 4][i % 4] = drop.radius.min(dw.min(dh) * 0.5) * scale;
        }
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
            glow: [
                glow_x,
                glow_y,
                cmd.glow[2],
                (w.max(h) * 0.5).clamp(22.0, 70.0) * scale,
            ],
            shadow: [
                g.shadow,
                g.shadow_blur.max(1.0) * scale,
                g.shadow_y * scale,
                g.shadow_tint,
            ],
            form: [
                g.smoothing,
                cmd.fuse * scale,
                cmd.drops.len().min(MAX_DROPS) as f32,
                2.0 + (g.shadow_reach() + cmd.fuse * 0.25) * scale,
            ],
            shapes,
            shape_tints,
            shape_radii,
        }
    }
}
