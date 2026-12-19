use super::gpu_effects::GpuEffects;
use crate::element::ImageRegistry;
use crate::error::{EayError, Result};
use crate::renderer::backdrop::plan_backdrops;
use crate::renderer::{DrawCmd, FrameDrawList, GlobalsUniform, ImageInstance, RectInstance};
use crate::text::{ATLAS_INITIAL_SIZE, GlyphAtlas, GlyphInstance};
use bytemuck::bytes_of;
use std::sync::Arc;
use wgpu::util::DeviceExt;
use winit::window::Window;

mod replay;

pub(super) struct GpuContext {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    pub(super) scale_factor: f32,
    pipeline: wgpu::RenderPipeline,
    text_pipeline: wgpu::RenderPipeline,
    atlas_texture: wgpu::Texture,
    atlas_bind_group: wgpu::BindGroup,
    globals_buffer: wgpu::Buffer,
    globals_bind_group: wgpu::BindGroup,
    effects: GpuEffects,
}

impl GpuContext {
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn new(window: Arc<Window>) -> Result<Self> {
        pollster::block_on(Self::new_async(window))
    }

    pub(super) async fn new_async(window: Arc<Window>) -> Result<Self> {
        let size = window.inner_size();
        let scale_factor = (window.scale_factor() as f32).max(0.1);
        #[cfg(not(target_arch = "wasm32"))]
        let (surface, adapter) = {
            let instance = wgpu::Instance::default();
            let surface = instance.create_surface(window)?;
            let adapter = instance
                .request_adapter(&wgpu::RequestAdapterOptions {
                    power_preference: wgpu::PowerPreference::HighPerformance,
                    compatible_surface: Some(&surface),
                    force_fallback_adapter: false,
                })
                .await
                .ok_or(EayError::NoGpuAdapter)?;
            (surface, adapter)
        };
        #[cfg(target_arch = "wasm32")]
        let (surface, adapter) = {
            let webgpu = wgpu::Instance::new(&wgpu::InstanceDescriptor {
                backends: wgpu::Backends::BROWSER_WEBGPU,
                ..Default::default()
            });
            let has_webgpu = webgpu
                .request_adapter(&wgpu::RequestAdapterOptions {
                    power_preference: wgpu::PowerPreference::HighPerformance,
                    compatible_surface: None,
                    force_fallback_adapter: false,
                })
                .await
                .is_some();
            let mut found = None;
            if has_webgpu
                && let Ok(surface) = webgpu.create_surface(window.clone())
                && let Some(adapter) = webgpu
                    .request_adapter(&wgpu::RequestAdapterOptions {
                        power_preference: wgpu::PowerPreference::HighPerformance,
                        compatible_surface: Some(&surface),
                        force_fallback_adapter: false,
                    })
                    .await
            {
                found = Some((surface, adapter));
            }
            if found.is_none() {
                let gl = wgpu::Instance::new(&wgpu::InstanceDescriptor {
                    backends: wgpu::Backends::GL,
                    ..Default::default()
                });
                if let Ok(surface) = gl.create_surface(window) {
                    let mut adapter = gl
                        .request_adapter(&wgpu::RequestAdapterOptions {
                            power_preference: wgpu::PowerPreference::HighPerformance,
                            compatible_surface: Some(&surface),
                            force_fallback_adapter: false,
                        })
                        .await;
                    if adapter.is_none() {
                        adapter = gl
                            .request_adapter(&wgpu::RequestAdapterOptions {
                                power_preference: wgpu::PowerPreference::LowPower,
                                compatible_surface: Some(&surface),
                                force_fallback_adapter: true,
                            })
                            .await;
                    }
                    if let Some(adapter) = adapter {
                        found = Some((surface, adapter));
                    }
                }
            }
            found.ok_or(EayError::NoGpuAdapter)?
        };

        #[cfg(not(target_arch = "wasm32"))]
        let limits = wgpu::Limits::default();
        #[cfg(target_arch = "wasm32")]
        let limits = {
            let adapter_limits = adapter.limits();
            let mut l =
                wgpu::Limits::downlevel_webgl2_defaults().using_resolution(adapter_limits.clone());
            l.max_inter_stage_shader_components = adapter_limits.max_inter_stage_shader_components;
            l
        };

        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    label: Some("eayui_device"),
                    required_features: wgpu::Features::empty(),
                    required_limits: limits,
                    memory_hints: wgpu::MemoryHints::default(),
                },
                None,
            )
            .await?;

        device.on_uncaptured_error(Box::new(|err| {
            let msg = format!("eayui wgpu uncaptured error: {err}");
            #[cfg(target_arch = "wasm32")]
            web_sys::console::error_1(&msg.into());
            #[cfg(not(target_arch = "wasm32"))]
            eprintln!("{msg}");
        }));

        let caps = surface.get_capabilities(&adapter);
        let format = *caps
            .formats
            .iter()
            .find(|f| !f.is_srgb())
            .or(caps.formats.first())
            .ok_or(EayError::UnsupportedSurface)?;
        let alpha_mode = *caps
            .alpha_modes
            .first()
            .ok_or(EayError::UnsupportedSurface)?;
        let present_mode = if caps.present_modes.contains(&wgpu::PresentMode::Fifo) {
            wgpu::PresentMode::Fifo
        } else {
            *caps
                .present_modes
                .first()
                .unwrap_or(&wgpu::PresentMode::Fifo)
        };
        let max_dim = device.limits().max_texture_dimension_2d.max(1);
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.clamp(1, max_dim),
            height: size.height.clamp(1, max_dim),
            present_mode,
            alpha_mode,
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("eayui_sdf_shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../shader.wgsl").into()),
        });

        let globals = GlobalsUniform::new(config.width, config.height, scale_factor);
        let globals_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("eayui_globals_buf"),
            contents: bytes_of(&globals),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("eayui_globals_bgl"),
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

        let globals_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("eayui_globals_bg"),
            layout: &bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: globals_buffer.as_entire_binding(),
            }],
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("eayui_pipeline_layout"),
            bind_group_layouts: &[&bind_group_layout],
            push_constant_ranges: &[],
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("eayui_sdf_pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<RectInstance>() as wgpu::BufferAddress,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &wgpu::vertex_attr_array![
                        0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4,
                        4 => Float32x4, 5 => Float32x4, 6 => Float32x4, 7 => Float32x4,
                        8 => Float32x4, 9 => Float32x4, 10 => Float32x4, 11 => Float32x4,
                        12 => Float32x4, 13 => Float32x4,
                    ],
                }],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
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

        let text_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("eayui_text_shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../text_shader.wgsl").into()),
        });

        let atlas_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("eayui_glyph_atlas"),
            size: wgpu::Extent3d {
                width: ATLAS_INITIAL_SIZE,
                height: ATLAS_INITIAL_SIZE,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let atlas_view = atlas_texture.create_view(&wgpu::TextureViewDescriptor::default());
        let atlas_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("eayui_glyph_sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        let atlas_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("eayui_atlas_bgl"),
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

        let atlas_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("eayui_atlas_bg"),
            layout: &atlas_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&atlas_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&atlas_sampler),
                },
            ],
        });

        let text_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("eayui_text_pipeline_layout"),
            bind_group_layouts: &[&bind_group_layout, &atlas_bind_group_layout],
            push_constant_ranges: &[],
        });

        let text_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("eayui_text_pipeline"),
            layout: Some(&text_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &text_shader,
                entry_point: Some("vs_main"),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<GlyphInstance>() as wgpu::BufferAddress,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &wgpu::vertex_attr_array![
                        0 => Float32x4, 1 => Float32x4, 2 => Float32x4,
                        3 => Float32x4, 4 => Float32x4, 5 => Float32x4,
                    ],
                }],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &text_shader,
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

        let effects = GpuEffects::new(&device, format, &bind_group_layout);

        Ok(Self {
            surface,
            device,
            queue,
            config,
            scale_factor,
            pipeline,
            text_pipeline,
            atlas_texture,
            atlas_bind_group,
            globals_buffer,
            globals_bind_group,
            effects,
        })
    }

    fn write_globals(&self) {
        let globals = GlobalsUniform::new(self.config.width, self.config.height, self.scale_factor);
        self.queue
            .write_buffer(&self.globals_buffer, 0, bytes_of(&globals));
    }

    pub(super) fn set_scale_factor(&mut self, scale_factor: f32) {
        self.scale_factor = scale_factor.max(0.1);
        self.write_globals();
    }

    pub(super) fn resize(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            let max_dim = self.device.limits().max_texture_dimension_2d.max(1);
            let next_w = width.clamp(1, max_dim);
            let next_h = height.clamp(1, max_dim);
            if self.config.width == next_w && self.config.height == next_h {
                return;
            }
            self.config.width = next_w;
            self.config.height = next_h;
            self.surface.configure(&self.device, &self.config);
            self.write_globals();
        }
    }

    fn upload_atlas_if_dirty(&self, atlas: &mut GlyphAtlas) {
        if !atlas.dirty {
            return;
        }
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.atlas_texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &atlas.data,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(atlas.size),
                rows_per_image: Some(atlas.size),
            },
            wgpu::Extent3d {
                width: atlas.size,
                height: atlas.size,
                depth_or_array_layers: 1,
            },
        );
        atlas.dirty = false;
    }

    pub(super) fn render_frame(
        &mut self,
        clear_color: wgpu::Color,
        draw_list: &FrameDrawList,
        atlas: &mut GlyphAtlas,
        image_registry: &ImageRegistry,
    ) {
        self.upload_atlas_if_dirty(atlas);
        if !draw_list.images.is_empty() {
            self.effects
                .sync_images(&self.device, &self.queue, image_registry);
        }

        let frame = match self.surface.get_current_texture() {
            Ok(frame) => frame,
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                self.surface.configure(&self.device, &self.config);
                return;
            }
            Err(_) => return,
        };
        let fb_width = frame.texture.width();
        let fb_height = frame.texture.height();
        if fb_width == 0 || fb_height == 0 {
            return;
        }

        let surface_view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());

        let instance_buffer = (!draw_list.rects.is_empty()).then(|| {
            self.device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("eayui_instance_buf"),
                    contents: bytemuck::cast_slice(&draw_list.rects),
                    usage: wgpu::BufferUsages::VERTEX,
                })
        });
        let glyph_buffer = (!draw_list.glyphs.is_empty()).then(|| {
            self.device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("eayui_glyph_buf"),
                    contents: bytemuck::cast_slice(&draw_list.glyphs),
                    usage: wgpu::BufferUsages::VERTEX,
                })
        });
        let image_buffer = (!draw_list.images.is_empty()).then(|| {
            let instances: Vec<ImageInstance> =
                draw_list.images.iter().map(|i| i.instance).collect();
            self.device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("eayui_image_buf"),
                    contents: bytemuck::cast_slice(&instances),
                    usage: wgpu::BufferUsages::VERTEX,
                })
        });

        // Frosted and glass surfaces read the scene behind them, so a frame
        // that has any is drawn into a texture and copied to the surface last.
        let plan = draw_list
            .has_backdrop_blur
            .then(|| {
                let k = self.scale_factor;
                plan_backdrops(draw_list, k, fb_width as f32 / k, fb_height as f32 / k)
            })
            .filter(|plan| !plan.groups.is_empty());
        let buffers = (
            instance_buffer.as_ref(),
            glyph_buffer.as_ref(),
            image_buffer.as_ref(),
        );
        let clear = wgpu::LoadOp::Clear(clear_color);
        let fb = (fb_width, fb_height);
        let Some(plan) = plan else {
            self.effects.backdrop.clear();
            let cmds = &draw_list.commands;
            self.replay_slice(
                &mut encoder,
                &surface_view,
                clear,
                draw_list,
                cmds,
                0,
                buffers,
                fb,
            );
            self.queue.submit(Some(encoder.finish()));
            frame.present();
            return;
        };
        let format = self.config.format;
        self.effects
            .ensure_offscreen(&self.device, format, fb_width, fb_height);
        self.effects.prepare_backdrops(
            &self.device,
            &self.queue,
            format,
            &plan,
            draw_list,
            self.scale_factor,
            fb,
        );
        if let Some(targets) = &self.effects.offscreen {
            // Main pass, interrupted before each group to take its snapshot.
            let mut cursor = 0usize;
            let mut load = clear;
            for (group, g) in plan.groups.iter().enumerate() {
                let cmds = &draw_list.commands[cursor..g.start];
                let view = &targets.scene_view;
                self.replay_slice(
                    &mut encoder,
                    view,
                    load,
                    draw_list,
                    cmds,
                    cursor,
                    buffers,
                    fb,
                );
                load = wgpu::LoadOp::Load;
                self.effects.backdrop.snapshot(
                    &mut encoder,
                    &self.globals_bind_group,
                    targets,
                    group,
                );
                cursor = g.start;
            }
            let cmds = &draw_list.commands[cursor..];
            let view = &targets.scene_view;
            self.replay_slice(
                &mut encoder,
                view,
                load,
                draw_list,
                cmds,
                cursor,
                buffers,
                fb,
            );
        }
        self.effects
            .blit_scene_to_surface(&mut encoder, &self.globals_bind_group, &surface_view);

        self.queue.submit(Some(encoder.finish()));
        frame.present();
    }
}
