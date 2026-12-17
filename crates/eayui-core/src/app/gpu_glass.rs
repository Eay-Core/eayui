//! GPU pass for [`LiquidGlass`]: snapshots the backdrop under the element and
//! redraws it refracted (shader ported from `rust-glass`, MIT/Apache-2.0).

use super::gpu_effects::OffscreenTargets;
use crate::LiquidGlass;
use crate::renderer::BackdropBlurCmd;
use bytemuck::{Pod, Zeroable, bytes_of};
use wgpu::util::DeviceExt;

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
struct GlassUniform {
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
}

impl GlassUniform {
    fn new(cmd: &BackdropBlurCmd, g: &LiquidGlass, scale: f32) -> Self {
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
        }
    }
}

pub(super) struct GlassPass {
    pipeline: wgpu::RenderPipeline,
    ubgl: wgpu::BindGroupLayout,
}

impl GlassPass {
    pub(super) fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        globals_bgl: &wgpu::BindGroupLayout,
        tex_bgl: &wgpu::BindGroupLayout,
    ) -> Self {
        let ubgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("eayui_glass_bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("eayui_glass_shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../glass_shader.wgsl").into()),
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("eayui_glass_layout"),
            bind_group_layouts: &[globals_bgl, tex_bgl, &ubgl],
            push_constant_ranges: &[],
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("eayui_glass_pipeline"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_glass"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_glass"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });
        Self { pipeline, ubgl }
    }

    /// Copies the backdrop around `cmd.rect` into the temp texture, then draws
    /// the refracted glass from it onto the scene.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn run(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        globals_bg: &wgpu::BindGroup,
        targets: &OffscreenTargets,
        cmd: &BackdropBlurCmd,
        glass: &LiquidGlass,
        scale: f32,
    ) {
        let [x, y, w, h] = cmd.rect;
        let xs = cmd.transform[2].max(1.0);
        // The lens samples a few px outside the outline (outer ring + AA);
        // scaled elements grow around their pivot, so pad by half the growth.
        let pad = glass.outer_refraction + glass.outer_depth + 8.0 + (w.max(h) * (xs - 1.0));
        let clampx = |v: f32| ((v * scale).max(0.0) as u32).min(targets.width);
        let clampy = |v: f32| ((v * scale).max(0.0) as u32).min(targets.height);
        let (x0, y0) = (clampx(x - pad), clampy(y - pad));
        let (x1, y1) = (clampx(x + w + pad), clampy(y + h + pad));
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let origin = wgpu::Origin3d { x: x0, y: y0, z: 0 };
        encoder.copy_texture_to_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &targets.scene_tex,
                mip_level: 0,
                origin,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyTextureInfo {
                texture: &targets.temp_tex,
                mip_level: 0,
                origin,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::Extent3d {
                width: x1 - x0,
                height: y1 - y0,
                depth_or_array_layers: 1,
            },
        );

        let [sx, sy, sw, sh] = match cmd.clip_rect {
            Some(rect) => rect.to_physical_scissor(scale, targets.width, targets.height),
            None => [0, 0, targets.width, targets.height],
        };
        if sw == 0 || sh == 0 {
            return;
        }
        let buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("eayui_glass_uniform"),
            contents: bytes_of(&GlassUniform::new(cmd, glass, scale)),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let ubg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("eayui_glass_u_bg"),
            layout: &self.ubgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: buf.as_entire_binding(),
            }],
        });
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("eayui_glass_pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &targets.scene_view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, globals_bg, &[]);
        pass.set_bind_group(1, &targets.temp_bg, &[]);
        pass.set_bind_group(2, &ubg, &[]);
        pass.set_scissor_rect(sx, sy, sw, sh);
        pass.draw(0..6, 0..1);
    }
}
