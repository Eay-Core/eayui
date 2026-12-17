use super::gpu_glass::GlassPass;
use crate::element::{ImageId, ImageRegistry};
use crate::renderer::{BackdropBlurCmd, ImageInstance};
use bytemuck::{Pod, Zeroable, bytes_of};
use std::collections::HashMap;
use wgpu::util::DeviceExt;

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
struct BlurUniform {
    rect: [f32; 4],
    radii: [f32; 4],
    direction: [f32; 4],
    clip_rect: [f32; 4],
    clip_radii: [f32; 4],
    transform: [f32; 4],
}

pub(super) struct CachedGpuImage {
    pub(super) generation: u64,
    pub(super) _texture: wgpu::Texture,
    pub(super) bind_group: wgpu::BindGroup,
}

pub(super) struct OffscreenTargets {
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) scene_tex: wgpu::Texture,
    pub(super) scene_view: wgpu::TextureView,
    pub(super) scene_bg: wgpu::BindGroup,
    pub(super) temp_tex: wgpu::Texture,
    pub(super) temp_view: wgpu::TextureView,
    pub(super) temp_bg: wgpu::BindGroup,
}

pub(super) struct GpuEffects {
    pub(super) image_pipeline: wgpu::RenderPipeline,
    pub(super) blur_pipeline: wgpu::RenderPipeline,
    pub(super) blit_pipeline: wgpu::RenderPipeline,
    tex_bgl: wgpu::BindGroupLayout,
    blur_bgl: wgpu::BindGroupLayout,
    linear_sampler: wgpu::Sampler,
    pub(super) images: HashMap<ImageId, CachedGpuImage>,
    pub(super) offscreen: Option<OffscreenTargets>,
    glass: GlassPass,
}

impl GpuEffects {
    pub(super) fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        globals_bgl: &wgpu::BindGroupLayout,
    ) -> Self {
        let linear_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("eayui_effects_sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            ..Default::default()
        });

        let tex_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("eayui_tex_bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });

        let blur_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("eayui_blur_bgl"),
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

        let img_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("eayui_image_shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../image_shader.wgsl").into()),
        });
        let img_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("eayui_image_layout"),
            bind_group_layouts: &[globals_bgl, &tex_bgl],
            push_constant_ranges: &[],
        });
        let image_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("eayui_image_pipeline"),
            layout: Some(&img_layout),
            vertex: wgpu::VertexState {
                module: &img_shader,
                entry_point: Some("vs_main"),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<ImageInstance>() as wgpu::BufferAddress,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &wgpu::vertex_attr_array![
                        0 => Float32x4,
                        1 => Float32x4,
                        2 => Float32x4,
                        3 => Float32x4,
                        4 => Float32x4,
                        5 => Float32x4,
                        6 => Float32x4,
                    ],
                }],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &img_shader,
                entry_point: Some("fs_main"),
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

        let blur_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("eayui_blur_shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../blur_shader.wgsl").into()),
        });
        let blur_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("eayui_blur_layout"),
            bind_group_layouts: &[globals_bgl, &tex_bgl, &blur_bgl],
            push_constant_ranges: &[],
        });
        let blur_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("eayui_blur_pipeline"),
            layout: Some(&blur_layout),
            vertex: wgpu::VertexState {
                module: &blur_shader,
                entry_point: Some("vs_blur"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &blur_shader,
                entry_point: Some("fs_blur"),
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

        let blit_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("eayui_blit_layout"),
            bind_group_layouts: &[globals_bgl, &tex_bgl],
            push_constant_ranges: &[],
        });
        let blit_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("eayui_blit_pipeline"),
            layout: Some(&blit_layout),
            vertex: wgpu::VertexState {
                module: &blur_shader,
                entry_point: Some("vs_blit"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &blur_shader,
                entry_point: Some("fs_blit"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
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

        let glass = GlassPass::new(device, format, globals_bgl, &tex_bgl);
        Self {
            glass,
            image_pipeline,
            blur_pipeline,
            blit_pipeline,
            tex_bgl,
            blur_bgl,
            linear_sampler,
            images: HashMap::new(),
            offscreen: None,
        }
    }

    pub(super) fn sync_images(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        registry: &ImageRegistry,
    ) {
        for (&id, data) in &registry.entries {
            if self
                .images
                .get(&id)
                .is_some_and(|cached| cached.generation == data.generation)
            {
                continue;
            }
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("eayui_user_image"),
                size: wgpu::Extent3d {
                    width: data.width,
                    height: data.height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                &data.pixels,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(data.width * 4),
                    rows_per_image: Some(data.height),
                },
                wgpu::Extent3d {
                    width: data.width,
                    height: data.height,
                    depth_or_array_layers: 1,
                },
            );
            let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
            let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("eayui_user_image_bg"),
                layout: &self.tex_bgl,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&self.linear_sampler),
                    },
                ],
            });
            self.images.insert(
                id,
                CachedGpuImage {
                    generation: data.generation,
                    _texture: texture,
                    bind_group,
                },
            );
        }
    }

    pub(super) fn ensure_offscreen(
        &mut self,
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        width: u32,
        height: u32,
    ) -> &OffscreenTargets {
        let needs_new = self
            .offscreen
            .as_ref()
            .is_none_or(|o| o.width != width || o.height != height);
        if needs_new {
            let mk_tex = |label: &str| {
                device.create_texture(&wgpu::TextureDescriptor {
                    label: Some(label),
                    size: wgpu::Extent3d {
                        width,
                        height,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                        | wgpu::TextureUsages::TEXTURE_BINDING
                        | wgpu::TextureUsages::COPY_SRC
                        | wgpu::TextureUsages::COPY_DST,
                    view_formats: &[],
                })
            };
            let scene_tex = mk_tex("eayui_scene_offscreen");
            let scene_view = scene_tex.create_view(&wgpu::TextureViewDescriptor::default());
            let scene_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("eayui_scene_bg"),
                layout: &self.tex_bgl,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&scene_view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&self.linear_sampler),
                    },
                ],
            });
            let temp_tex = mk_tex("eayui_blur_temp");
            let temp_view = temp_tex.create_view(&wgpu::TextureViewDescriptor::default());
            let temp_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("eayui_blur_temp_bg"),
                layout: &self.tex_bgl,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&temp_view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&self.linear_sampler),
                    },
                ],
            });
            self.offscreen = Some(OffscreenTargets {
                width,
                height,
                scene_tex,
                scene_view,
                scene_bg,
                temp_tex,
                temp_view,
                temp_bg,
            });
        }
        self.offscreen.as_ref().expect("offscreen created")
    }

    /// Runs a backdrop command: the Gaussian blur (when it has a radius), then
    /// the [`crate::LiquidGlass`] pass on top of the blurred backdrop.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn run_backdrop_blur(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        globals_bg: &wgpu::BindGroup,
        cmd: &BackdropBlurCmd,
        scale_factor: f32,
        fb_width: u32,
        fb_height: u32,
    ) {
        if cmd.blur_radius > 0.05 {
            self.blur_passes(
                device,
                encoder,
                globals_bg,
                cmd,
                scale_factor,
                fb_width,
                fb_height,
            );
        }
        if let (Some(glass), Some(targets)) = (&cmd.glass, &self.offscreen) {
            self.glass.run(
                device,
                encoder,
                globals_bg,
                targets,
                cmd,
                glass,
                scale_factor,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn blur_passes(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        globals_bg: &wgpu::BindGroup,
        cmd: &BackdropBlurCmd,
        scale_factor: f32,
        fb_width: u32,
        fb_height: u32,
    ) {
        let Some(targets) = &self.offscreen else {
            return;
        };
        let make_bg = |dx: f32, dy: f32, mask_flag: f32| {
            let u = BlurUniform {
                rect: cmd.rect,
                radii: cmd.radii,
                direction: [dx, dy, cmd.blur_radius.clamp(1.0, 48.0), mask_flag],
                clip_rect: cmd.rounded_clip_rect,
                clip_radii: cmd.rounded_clip_radii,
                transform: cmd.transform,
            };
            let buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("eayui_blur_uniform"),
                contents: bytes_of(&u),
                usage: wgpu::BufferUsages::UNIFORM,
            });
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("eayui_blur_u_bg"),
                layout: &self.blur_bgl,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: buf.as_entire_binding(),
                }],
            })
        };

        // Pass 1: Horizontal Gaussian blur (scene_tex -> temp_tex, expanded padding)
        let h_bg = make_bg(1.0, 0.0, 0.0);
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("eayui_blur_h_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &targets.temp_view,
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
            pass.set_pipeline(&self.blur_pipeline);
            pass.set_bind_group(0, globals_bg, &[]);
            pass.set_bind_group(1, &targets.scene_bg, &[]);
            pass.set_bind_group(2, &h_bg, &[]);
            pass.draw(0..6, 0..1);
        }

        // Pass 2: Vertical Gaussian blur + exact SDF rounded mask (temp_tex -> scene_tex)
        let [sx, sy, sw, sh] = match cmd.clip_rect {
            Some(rect) => rect.to_physical_scissor(scale_factor, fb_width, fb_height),
            None => [0, 0, fb_width, fb_height],
        };
        if sw == 0 || sh == 0 {
            return;
        }
        let v_bg = make_bg(0.0, 1.0, 1.0);
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("eayui_blur_v_pass"),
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
            pass.set_pipeline(&self.blur_pipeline);
            pass.set_bind_group(0, globals_bg, &[]);
            pass.set_bind_group(1, &targets.temp_bg, &[]);
            pass.set_bind_group(2, &v_bg, &[]);
            pass.set_scissor_rect(sx, sy, sw, sh);
            pass.draw(0..6, 0..1);
        }
    }

    pub(super) fn blit_scene_to_surface(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        globals_bg: &wgpu::BindGroup,
        surface_view: &wgpu::TextureView,
    ) {
        let Some(targets) = &self.offscreen else {
            return;
        };
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("eayui_scene_blit_pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: surface_view,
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
        pass.set_pipeline(&self.blit_pipeline);
        pass.set_bind_group(0, globals_bg, &[]);
        pass.set_bind_group(1, &targets.scene_bg, &[]);
        pass.draw(0..6, 0..1);
    }
}
