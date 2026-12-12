use super::gpu_effects::GpuEffects;
use crate::element::ImageRegistry;
use crate::error::{EayError, Result};
use crate::renderer::{DrawCmd, FrameDrawList, GlobalsUniform, ImageInstance, RectInstance};
use crate::text::{ATLAS_INITIAL_SIZE, GlyphAtlas, GlyphInstance};
use bytemuck::bytes_of;
use std::sync::Arc;
use wgpu::util::DeviceExt;
use winit::window::Window;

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
        let instance = wgpu::Instance::default();
        #[cfg(target_arch = "wasm32")]
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::BROWSER_WEBGPU | wgpu::Backends::GL,
            ..Default::default()
        });
        let surface = instance.create_surface(window)?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .ok_or(EayError::NoGpuAdapter)?;

        #[cfg(not(target_arch = "wasm32"))]
        let limits = wgpu::Limits::default();
        #[cfg(target_arch = "wasm32")]
        let limits = wgpu::Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits());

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

    #[allow(clippy::too_many_arguments)]
    fn replay_slice(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        target_view: &wgpu::TextureView,
        load_op: wgpu::LoadOp<wgpu::Color>,
        draw_list: &FrameDrawList,
        cmds: &[DrawCmd],
        instance_buffer: Option<&wgpu::Buffer>,
        glyph_buffer: Option<&wgpu::Buffer>,
        image_buffer: Option<&wgpu::Buffer>,
        fb_width: u32,
        fb_height: u32,
    ) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("eayui_main_pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target_view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: load_op,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });

        #[derive(PartialEq, Eq)]
        enum Bound {
            None,
            Rects,
            Glyphs,
            Image,
        }
        let mut bound = Bound::None;

        for cmd in cmds {
            match cmd {
                DrawCmd::Rects(batch) => {
                    if let Some(buf) = instance_buffer {
                        let [sx, sy, sw, sh] = match batch.clip_rect {
                            Some(r) => r.to_physical_scissor(self.scale_factor, fb_width, fb_height),
                            None => [0, 0, fb_width, fb_height],
                        };
                        if sw > 0 && sh > 0 {
                            if bound != Bound::Rects {
                                pass.set_pipeline(&self.pipeline);
                                pass.set_bind_group(0, &self.globals_bind_group, &[]);
                                pass.set_vertex_buffer(0, buf.slice(..));
                                bound = Bound::Rects;
                            }
                            pass.set_scissor_rect(sx, sy, sw, sh);
                            pass.draw(0..6, batch.range.clone());
                        }
                    }
                }
                DrawCmd::Image(idx) => {
                    let item = &draw_list.images[*idx as usize];
                    if let (Some(ibuf), Some(cached)) =
                        (image_buffer, self.effects.images.get(&item.image_id))
                    {
                        let [sx, sy, sw, sh] = match item.clip_rect {
                            Some(r) => r.to_physical_scissor(self.scale_factor, fb_width, fb_height),
                            None => [0, 0, fb_width, fb_height],
                        };
                        if sw > 0 && sh > 0 {
                            if bound != Bound::Image {
                                pass.set_pipeline(&self.effects.image_pipeline);
                                pass.set_bind_group(0, &self.globals_bind_group, &[]);
                                pass.set_vertex_buffer(0, ibuf.slice(..));
                                bound = Bound::Image;
                            }
                            pass.set_bind_group(1, &cached.bind_group, &[]);
                            pass.set_scissor_rect(sx, sy, sw, sh);
                            pass.draw(0..6, *idx..(*idx + 1));
                        }
                    }
                }
                DrawCmd::Glyphs(batch) => {
                    if let Some(gbuf) = glyph_buffer {
                        let [sx, sy, sw, sh] = match batch.clip_rect {
                            Some(r) => r.to_physical_scissor(self.scale_factor, fb_width, fb_height),
                            None => [0, 0, fb_width, fb_height],
                        };
                        if sw > 0 && sh > 0 {
                            if bound != Bound::Glyphs {
                                pass.set_pipeline(&self.text_pipeline);
                                pass.set_bind_group(0, &self.globals_bind_group, &[]);
                                pass.set_bind_group(1, &self.atlas_bind_group, &[]);
                                pass.set_vertex_buffer(0, gbuf.slice(..));
                                bound = Bound::Glyphs;
                            }
                            pass.set_scissor_rect(sx, sy, sw, sh);
                            pass.draw(0..6, batch.range.clone());
                        }
                    }
                }
                DrawCmd::BackdropBlur(_) => {}
            }
        }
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

        if !draw_list.has_backdrop_blur {
            self.replay_slice(
                &mut encoder,
                &surface_view,
                wgpu::LoadOp::Clear(clear_color),
                draw_list,
                &draw_list.commands,
                instance_buffer.as_ref(),
                glyph_buffer.as_ref(),
                image_buffer.as_ref(),
                fb_width,
                fb_height,
            );
        } else {
            self.effects
                .ensure_offscreen(&self.device, self.config.format, fb_width, fb_height);
            let mut cursor = 0usize;
            let mut cleared = false;
            while cursor <= draw_list.commands.len() {
                let next_blur = draw_list.commands[cursor..]
                    .iter()
                    .position(|c| matches!(c, DrawCmd::BackdropBlur(_)))
                    .map(|p| cursor + p);
                let end = next_blur.unwrap_or(draw_list.commands.len());
                if end > cursor || !cleared {
                    let load = if cleared {
                        wgpu::LoadOp::Load
                    } else {
                        cleared = true;
                        wgpu::LoadOp::Clear(clear_color)
                    };
                    if let Some(targets) = &self.effects.offscreen {
                        self.replay_slice(
                            &mut encoder,
                            &targets.scene_view,
                            load,
                            draw_list,
                            &draw_list.commands[cursor..end],
                            instance_buffer.as_ref(),
                            glyph_buffer.as_ref(),
                            image_buffer.as_ref(),
                            fb_width,
                            fb_height,
                        );
                    }
                }
                if let Some(blur_idx) = next_blur {
                    if let DrawCmd::BackdropBlur(ref cmd) = draw_list.commands[blur_idx] {
                        self.effects.run_backdrop_blur(
                            &self.device,
                            &mut encoder,
                            &self.globals_bind_group,
                            cmd,
                            self.scale_factor,
                            fb_width,
                            fb_height,
                        );
                    }
                    cursor = blur_idx + 1;
                } else {
                    break;
                }
            }
            self.effects
                .blit_scene_to_surface(&mut encoder, &self.globals_bind_group, &surface_view);
        }

        self.queue.submit(Some(encoder.finish()));
        frame.present();
    }
}
