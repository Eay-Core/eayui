use super::gpu_backdrop::{BackdropGpu, BackdropPass};
use crate::element::{ImageId, ImageRegistry};
use crate::renderer::backdrop::BackdropPlan;
use crate::renderer::{FrameDrawList, ImageInstance};
use std::collections::HashMap;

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
    pub(super) blit_pipeline: wgpu::RenderPipeline,
    tex_bgl: wgpu::BindGroupLayout,
    linear_sampler: wgpu::Sampler,
    pub(super) images: HashMap<ImageId, CachedGpuImage>,
    pub(super) offscreen: Option<OffscreenTargets>,
    /// Frosted and glass surfaces (snapshots and their draws).
    pub(super) backdrop: BackdropPass,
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

        let img_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("eayui_image_shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../image_shader.wgsl").into()),
        });
        let img_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("eayui_image_layout"),
            bind_group_layouts: &[Some(globals_bgl), Some(&tex_bgl)],
            immediate_size: 0,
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
            multiview_mask: None,
            cache: None,
        });

        let blur_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("eayui_blur_shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../blur_shader.wgsl").into()),
        });
        let blit_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("eayui_blit_layout"),
            bind_group_layouts: &[Some(globals_bgl), Some(&tex_bgl)],
            immediate_size: 0,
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
            multiview_mask: None,
            cache: None,
        });

        let backdrop = BackdropPass::new(device, format, globals_bgl, &tex_bgl);
        Self {
            backdrop,
            image_pipeline,
            blit_pipeline,
            tex_bgl,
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
        self.images
            .retain(|id, _| registry.entries.contains_key(id));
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

    /// Lays out this frame's backdrop snapshots (see [`BackdropPass::prepare`]).
    pub(super) fn prepare_backdrops(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        plan: &BackdropPlan,
        list: &FrameDrawList,
        scale: f32,
        fb: (u32, u32),
        canvas_opaque: bool,
    ) {
        let gpu = BackdropGpu {
            canvas_opaque,
            device,
            queue,
            format,
            tex_bgl: &self.tex_bgl,
            sampler: &self.linear_sampler,
        };
        self.backdrop.prepare(&gpu, plan, list, scale, fb);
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
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.blit_pipeline);
        pass.set_bind_group(0, globals_bg, &[]);
        pass.set_bind_group(1, &targets.scene_bg, &[]);
        pass.draw(0..6, 0..1);
    }
}
