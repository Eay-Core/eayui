use crate::element::{ActionId, NodeId, Rect, ScrollId, UiArena};
use crate::error::{EayError, Result};
use crate::layout::compute_layout;
use crate::renderer::{DrawCmd, FrameDrawList, GlobalsUniform, RectInstance, collect_instances};
use crate::text::{ATLAS_INITIAL_SIZE, GlyphAtlas, GlyphInstance, TextEngine};
use crate::theme::EayTheme;
use bytemuck::bytes_of;
use std::sync::Arc;
use wgpu::util::DeviceExt;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, KeyEvent, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent};
#[cfg(target_arch = "wasm32")]
use winit::event_loop::EventLoopProxy;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, ModifiersState, NamedKey};
use winit::window::{Window, WindowId};

#[cfg(target_arch = "wasm32")]
enum UserEvent {
    GpuReady(Result<(Arc<Window>, GpuContext)>),
}

/// Per-frame UI context passed to application callbacks.
pub struct UiContext {
    /// Current keyboard modifier flags.
    pub modifiers: ModifiersState,
}

/// Application trait implemented by `eayui` desktop programs.
pub trait EayApp {
    /// Window title displayed in the OS title bar.
    fn title(&self) -> &str {
        "eayui application"
    }

    /// Active design theme used to style the frame.
    fn theme(&self) -> &EayTheme;

    /// Dispatched when a clickable node with an [`ActionId`] is activated.
    fn on_action(&mut self, action_id: ActionId);

    /// Dispatched on pointer press and drag over a node with [`crate::DivBuilder::on_drag`].
    ///
    /// `ratio_x` and `ratio_y` are normalized `[0.0, 1.0]` positions within the target node's bounds.
    fn on_drag(&mut self, _action_id: ActionId, _ratio_x: f32, _ratio_y: f32) {}

    /// Dispatched when text characters are typed into the focused window.
    fn on_text_input(&mut self, _text: &str) {}

    /// Dispatched on named key presses (arrows, Enter, Escape, shortcuts).
    fn on_key_named(&mut self, _key: NamedKey, _modifiers: ModifiersState) {}

    /// Builds the declarative UI tree for the current frame and returns the root [`NodeId`].
    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId;
}

/// Initializes the window, `wgpu` surface, and event loop for `app`.
///
/// # Errors
/// Returns [`EayError`] if the event loop, window, or GPU device cannot be created.
pub fn run_app<A: EayApp + 'static>(app: A) -> Result<()> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let event_loop = EventLoop::new()?;
        event_loop.set_control_flow(ControlFlow::Wait);
        let mut runner = EayWindowRunner {
            app,
            window: None,
            gpu: None,
            arena: UiArena::default(),
            text_engine: TextEngine::new(),
            draw_list: FrameDrawList::default(),
            cursor_pos: (0.0, 0.0),
            scale_factor: 1.0,
            modifiers: ModifiersState::default(),
            drag_target: None,
            scrollbar_drag: None,
            touch_scroll: None,
            #[cfg(not(target_arch = "wasm32"))]
            last_frame: std::time::Instant::now(),
            startup_error: None,
        };
        event_loop.run_app(&mut runner)?;
        if let Some(err) = runner.startup_error {
            return Err(err);
        }
        Ok(())
    }
    #[cfg(target_arch = "wasm32")]
    {
        use winit::platform::web::EventLoopExtWebSys;
        let event_loop = EventLoop::<UserEvent>::with_user_event().build()?;
        event_loop.set_control_flow(ControlFlow::Wait);
        let proxy = event_loop.create_proxy();
        let runner = EayWindowRunner {
            app,
            window: None,
            gpu: None,
            proxy: Some(proxy),
            arena: UiArena::default(),
            text_engine: TextEngine::new(),
            draw_list: FrameDrawList::default(),
            cursor_pos: (0.0, 0.0),
            scale_factor: 1.0,
            modifiers: ModifiersState::default(),
            drag_target: None,
            scrollbar_drag: None,
            touch_scroll: None,
            #[cfg(not(target_arch = "wasm32"))]
            last_frame: std::time::Instant::now(),
            #[cfg(target_arch = "wasm32")]
            last_frame_ms: None,
            startup_error: None,
        };
        event_loop.spawn_app(runner);
        Ok(())
    }
}

struct GpuContext {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    scale_factor: f32,
    pipeline: wgpu::RenderPipeline,
    text_pipeline: wgpu::RenderPipeline,
    atlas_texture: wgpu::Texture,
    atlas_bind_group: wgpu::BindGroup,
    globals_buffer: wgpu::Buffer,
    globals_bind_group: wgpu::BindGroup,
}

impl GpuContext {
    #[cfg(not(target_arch = "wasm32"))]
    fn new(window: Arc<Window>) -> Result<Self> {
        pollster::block_on(Self::new_async(window))
    }

    async fn new_async(window: Arc<Window>) -> Result<Self> {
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

        let caps = surface.get_capabilities(&adapter);
        let format = *caps.formats.first().ok_or(EayError::UnsupportedSurface)?;
        let alpha_mode = *caps
            .alpha_modes
            .first()
            .ok_or(EayError::UnsupportedSurface)?;
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode,
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("eayui_sdf_shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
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
                visibility: wgpu::ShaderStages::VERTEX,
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
                        0 => Float32x4,
                        1 => Float32x4,
                        2 => Float32x4,
                        3 => Float32x4,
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
            source: wgpu::ShaderSource::Wgsl(include_str!("text_shader.wgsl").into()),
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
                        0 => Float32x4,
                        1 => Float32x4,
                        2 => Float32x4,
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
        })
    }

    fn write_globals(&self) {
        let globals = GlobalsUniform::new(self.config.width, self.config.height, self.scale_factor);
        self.queue
            .write_buffer(&self.globals_buffer, 0, bytes_of(&globals));
    }

    fn set_scale_factor(&mut self, scale_factor: f32) {
        self.scale_factor = scale_factor.max(0.1);
        self.write_globals();
    }

    fn resize(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            self.config.width = width;
            self.config.height = height;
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

    fn render_frame(
        &mut self,
        clear_color: wgpu::Color,
        draw_list: &FrameDrawList,
        atlas: &mut GlyphAtlas,
    ) {
        self.upload_atlas_if_dirty(atlas);

        if let Ok(frame) = self.surface.get_current_texture() {
            let view = frame
                .texture
                .create_view(&wgpu::TextureViewDescriptor::default());
            let mut encoder = self
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());

            let instance_buffer = if !draw_list.rects.is_empty() {
                Some(
                    self.device
                        .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                            label: Some("eayui_instance_buf"),
                            contents: bytemuck::cast_slice(&draw_list.rects),
                            usage: wgpu::BufferUsages::VERTEX,
                        }),
                )
            } else {
                None
            };

            let glyph_buffer = if !draw_list.glyphs.is_empty() {
                Some(
                    self.device
                        .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                            label: Some("eayui_glyph_buf"),
                            contents: bytemuck::cast_slice(&draw_list.glyphs),
                            usage: wgpu::BufferUsages::VERTEX,
                        }),
                )
            } else {
                None
            };

            let fb_width = self.config.width;
            let fb_height = self.config.height;

            {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("eayui_main_pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(clear_color),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });

                #[derive(PartialEq, Eq)]
                enum BoundPipeline {
                    None,
                    Rects,
                    Glyphs,
                }
                let mut bound = BoundPipeline::None;

                for cmd in &draw_list.commands {
                    match cmd {
                        DrawCmd::Rects(batch) => {
                            if let Some(ref buf) = instance_buffer {
                                let [sx, sy, sw, sh] = match batch.clip_rect {
                                    Some(rect) => rect.to_physical_scissor(
                                        self.scale_factor,
                                        fb_width,
                                        fb_height,
                                    ),
                                    None => [0, 0, fb_width, fb_height],
                                };
                                if sw > 0 && sh > 0 {
                                    if bound != BoundPipeline::Rects {
                                        pass.set_pipeline(&self.pipeline);
                                        pass.set_bind_group(0, &self.globals_bind_group, &[]);
                                        pass.set_vertex_buffer(0, buf.slice(..));
                                        bound = BoundPipeline::Rects;
                                    }
                                    pass.set_scissor_rect(sx, sy, sw, sh);
                                    pass.draw(0..6, batch.range.clone());
                                }
                            }
                        }
                        DrawCmd::Glyphs(batch) => {
                            if let Some(ref gbuf) = glyph_buffer {
                                let [sx, sy, sw, sh] = match batch.clip_rect {
                                    Some(rect) => rect.to_physical_scissor(
                                        self.scale_factor,
                                        fb_width,
                                        fb_height,
                                    ),
                                    None => [0, 0, fb_width, fb_height],
                                };
                                if sw > 0 && sh > 0 {
                                    if bound != BoundPipeline::Glyphs {
                                        pass.set_pipeline(&self.text_pipeline);
                                        pass.set_bind_group(0, &self.globals_bind_group, &[]);
                                        pass.set_bind_group(1, &self.atlas_bind_group, &[]);
                                        pass.set_vertex_buffer(0, gbuf.slice(..));
                                        bound = BoundPipeline::Glyphs;
                                    }
                                    pass.set_scissor_rect(sx, sy, sw, sh);
                                    pass.draw(0..6, batch.range.clone());
                                }
                            }
                        }
                    }
                }
            }

            self.queue.submit(Some(encoder.finish()));
            frame.present();
        }
    }
}

struct EayWindowRunner<A: EayApp> {
    app: A,
    window: Option<Arc<Window>>,
    gpu: Option<GpuContext>,
    #[cfg(target_arch = "wasm32")]
    proxy: Option<EventLoopProxy<UserEvent>>,
    arena: UiArena,
    text_engine: TextEngine,
    draw_list: FrameDrawList,
    cursor_pos: (f32, f32),
    scale_factor: f32,
    modifiers: ModifiersState,
    drag_target: Option<(ActionId, Rect)>,
    scrollbar_drag: Option<(ScrollId, Rect, f32, f32, f32)>, // (scroll_id, track, thumb_h, max_scroll_y, grab_offset_y)
    touch_scroll: Option<(u64, f32)>,
    #[cfg(not(target_arch = "wasm32"))]
    last_frame: std::time::Instant,
    #[cfg(target_arch = "wasm32")]
    last_frame_ms: Option<f64>,
    startup_error: Option<EayError>,
}

/// Converts a physical cursor position to logical UI coordinates.
#[inline]
pub(crate) fn physical_to_logical(x: f64, y: f64, scale_factor: f32) -> (f32, f32) {
    let scale = scale_factor.max(0.1);
    (x as f32 / scale, y as f32 / scale)
}

/// Converts physical framebuffer dimensions to logical viewport dimensions.
#[inline]
pub(crate) fn logical_viewport_size(width: u32, height: u32, scale_factor: f32) -> (f32, f32) {
    let scale = scale_factor.max(0.1);
    (width as f32 / scale, height as f32 / scale)
}

impl<A: EayApp> EayWindowRunner<A> {
    fn hit_test(&self, x: f32, y: f32) -> Option<ActionId> {
        self.arena.hit_test(x, y)
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl<A: EayApp> ApplicationHandler for EayWindowRunner<A> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            let attrs = Window::default_attributes()
                .with_title(self.app.title())
                .with_inner_size(winit::dpi::LogicalSize::new(1120.0, 740.0));
            match event_loop.create_window(attrs) {
                Ok(win) => {
                    let window = Arc::new(win);
                    match GpuContext::new(window.clone()) {
                        Ok(gpu) => {
                            self.scale_factor = gpu.scale_factor;
                            self.window = Some(window);
                            self.gpu = Some(gpu);
                        }
                        Err(err) => {
                            self.startup_error = Some(err);
                            event_loop.exit();
                        }
                    }
                }
                Err(err) => {
                    self.startup_error = Some(EayError::WindowCreation(err));
                    event_loop.exit();
                }
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        self.handle_window_event(event_loop, event);
    }
}

#[cfg(target_arch = "wasm32")]
impl<A: EayApp> ApplicationHandler<UserEvent> for EayWindowRunner<A> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            use wasm_bindgen::JsCast;
            use winit::platform::web::WindowAttributesExtWebSys;

            let web_win = web_sys::window();
            let canvas = web_win
                .as_ref()
                .and_then(|w| w.document())
                .and_then(|d| d.get_element_by_id("eayui-canvas"))
                .and_then(|el| el.dyn_into::<web_sys::HtmlCanvasElement>().ok());

            let (logical_w, logical_h) = web_win
                .as_ref()
                .map(|w| {
                    let vw = w
                        .inner_width()
                        .ok()
                        .and_then(|v| v.as_f64())
                        .unwrap_or(1280.0);
                    let vh = w
                        .inner_height()
                        .ok()
                        .and_then(|v| v.as_f64())
                        .unwrap_or(800.0);
                    (vw.max(320.0), vh.max(240.0))
                })
                .unwrap_or((1280.0, 800.0));

            let mut attrs = Window::default_attributes()
                .with_title(self.app.title())
                .with_inner_size(winit::dpi::LogicalSize::new(logical_w, logical_h));
            if let Some(canvas) = canvas {
                attrs = attrs.with_canvas(Some(canvas));
            }

            match event_loop.create_window(attrs) {
                Ok(win) => {
                    let window = Arc::new(win);
                    self.window = Some(window.clone());
                    if let Some(proxy) = self.proxy.clone() {
                        wasm_bindgen_futures::spawn_local(async move {
                            let res = GpuContext::new_async(window.clone())
                                .await
                                .map(|gpu| (window, gpu));
                            let _ = proxy.send_event(UserEvent::GpuReady(res));
                        });
                    }
                }
                Err(err) => {
                    self.startup_error = Some(EayError::WindowCreation(err));
                    event_loop.exit();
                }
            }
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
        match event {
            UserEvent::GpuReady(Ok((window, mut gpu))) => {
                let scale = (window.scale_factor() as f32).max(0.1);
                gpu.set_scale_factor(scale);
                let size = window.inner_size();
                if size.width > 0 && size.height > 0 {
                    gpu.resize(size.width, size.height);
                }
                self.scale_factor = scale;
                self.gpu = Some(gpu);
                window.request_redraw();
            }
            UserEvent::GpuReady(Err(err)) => {
                let msg = format!("eayui GPU init failed: {err}");
                web_sys::console::error_1(&msg.clone().into());
                if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
                    if let Some(overlay) = doc.get_element_by_id("boot-overlay") {
                        let _ = overlay.set_attribute("class", "");
                    }
                    if let Some(err_el) = doc.get_element_by_id("boot-error") {
                        let _ = err_el.set_attribute("style", "display: block");
                        err_el.set_text_content(Some(&msg));
                    }
                }
                self.startup_error = Some(err);
                event_loop.exit();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        self.handle_window_event(event_loop, event);
    }
}

impl<A: EayApp> EayWindowRunner<A> {
    fn handle_window_event(&mut self, event_loop: &ActiveEventLoop, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::ModifiersChanged(new_mods) => {
                self.modifiers = new_mods.state();
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                let scale = (scale_factor as f32).max(0.1);
                self.scale_factor = scale;
                if let Some(gpu) = &mut self.gpu {
                    gpu.set_scale_factor(scale);
                }
                if let Some(win) = &self.window {
                    win.request_redraw();
                }
            }
            WindowEvent::Resized(size) => {
                if let Some(gpu) = &mut self.gpu {
                    gpu.resize(size.width, size.height);
                }
                if let Some(win) = &self.window {
                    win.request_redraw();
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor_pos = physical_to_logical(position.x, position.y, self.scale_factor);
                let (cx, cy) = self.cursor_pos;
                if let Some((scroll_id, track, thumb_h, max_scroll_y, grab_offset_y)) =
                    self.scrollbar_drag
                {
                    let travel = (track.height - thumb_h).max(1.0);
                    let ratio = ((cy - track.y - grab_offset_y) / travel).clamp(0.0, 1.0);
                    let next_offset = ratio * max_scroll_y;
                    self.arena.set_scroll_offset(scroll_id, next_offset);
                    self.arena
                        .visual_scroll_offsets
                        .insert(scroll_id, next_offset);
                    if let Some(win) = &self.window {
                        win.request_redraw();
                    }
                    return;
                }
                if let Some((action_id, bounds)) = self.drag_target {
                    let rx = ((cx - bounds.x) / bounds.width.max(1.0)).clamp(0.0, 1.0);
                    let ry = ((cy - bounds.y) / bounds.height.max(1.0)).clamp(0.0, 1.0);
                    self.app.on_drag(action_id, rx, ry);
                    if let Some(win) = &self.window {
                        win.request_redraw();
                    }
                    return;
                }
                let hit_sb = self.arena.hit_test_scrollbar(cx, cy).map(|(sid, ..)| sid);
                let hit = self.arena.hit_test_node(cx, cy);
                let hit_node = hit.map(|(n, _)| n);
                let hit_action = hit.and_then(|(_, a)| a);
                if hit_sb != self.arena.hovered_scrollbar
                    || hit_node != self.arena.hovered_node
                    || hit_action != self.arena.hovered_action
                {
                    self.arena.hovered_scrollbar = hit_sb;
                    self.arena.hovered_node = hit_node;
                    self.arena.hovered_action = hit_action;
                    if let Some(win) = &self.window {
                        win.request_redraw();
                    }
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                let (cx, cy) = self.cursor_pos;
                if let Some((scroll_id, track, thumb, max_scroll_y)) =
                    self.arena.hit_test_scrollbar(cx, cy)
                {
                    let grab_offset_y = if cy >= thumb.y && cy <= thumb.y + thumb.height {
                        cy - thumb.y
                    } else {
                        thumb.height * 0.5
                    };
                    let travel = (track.height - thumb.height).max(1.0);
                    let ratio = ((cy - track.y - grab_offset_y) / travel).clamp(0.0, 1.0);
                    let next_offset = ratio * max_scroll_y;
                    self.arena.set_scroll_offset(scroll_id, next_offset);
                    self.arena
                        .visual_scroll_offsets
                        .insert(scroll_id, next_offset);
                    self.arena.active_scrollbar = Some(scroll_id);
                    self.scrollbar_drag =
                        Some((scroll_id, track, thumb.height, max_scroll_y, grab_offset_y));
                    if let Some(win) = &self.window {
                        win.request_redraw();
                    }
                    return;
                }
                if let Some((node_id, action_id, bounds)) = self.arena.hit_test_drag(cx, cy) {
                    self.arena.active_node = Some(node_id);
                    self.arena.active_action = Some(action_id);
                    self.drag_target = Some((action_id, bounds));
                    let rx = ((cx - bounds.x) / bounds.width.max(1.0)).clamp(0.0, 1.0);
                    let ry = ((cy - bounds.y) / bounds.height.max(1.0)).clamp(0.0, 1.0);
                    self.app.on_drag(action_id, rx, ry);
                    if let Some(win) = &self.window {
                        win.request_redraw();
                    }
                    return;
                }
                let hit = self.arena.hit_test_node(cx, cy);
                self.arena.active_node = hit.map(|(n, _)| n);
                self.arena.active_action = hit.and_then(|(_, a)| a);
                if self.arena.active_node.is_some()
                    && let Some(win) = &self.window
                {
                    win.request_redraw();
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: MouseButton::Left,
                ..
            } => {
                if self.scrollbar_drag.take().is_some() {
                    self.arena.active_scrollbar = None;
                    if let Some(win) = &self.window {
                        win.request_redraw();
                    }
                    return;
                }
                if self.drag_target.take().is_some() {
                    self.arena.active_node = None;
                    self.arena.active_action = None;
                    if let Some(win) = &self.window {
                        win.request_redraw();
                    }
                    return;
                }
                self.arena.active_node = None;
                self.arena.active_action = None;
                if let Some(action) = self.hit_test(self.cursor_pos.0, self.cursor_pos.1) {
                    self.app.on_action(action);
                }
                if let Some(win) = &self.window {
                    win.request_redraw();
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let delta_y = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y * 42.0,
                    MouseScrollDelta::PixelDelta(pos) => pos.y as f32 / self.scale_factor.max(0.1),
                };
                if self
                    .arena
                    .scroll_page(self.cursor_pos.0, self.cursor_pos.1, delta_y)
                    && let Some(win) = &self.window
                {
                    win.request_redraw();
                }
            }
            WindowEvent::Touch(touch) => {
                let (lx, ly) =
                    physical_to_logical(touch.location.x, touch.location.y, self.scale_factor);
                self.cursor_pos = (lx, ly);
                match touch.phase {
                    TouchPhase::Started => {
                        self.touch_scroll = Some((touch.id, ly));
                    }
                    TouchPhase::Moved => {
                        if let Some((tid, last_y)) = self.touch_scroll
                            && tid == touch.id
                        {
                            let dy = ly - last_y;
                            self.touch_scroll = Some((tid, ly));
                            if self.arena.scroll_by(lx, ly, dy)
                                && let Some(win) = &self.window
                            {
                                win.request_redraw();
                            }
                        }
                    }
                    TouchPhase::Ended | TouchPhase::Cancelled => {
                        self.touch_scroll = None;
                    }
                }
            }
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        logical_key,
                        state: ElementState::Pressed,
                        text,
                        ..
                    },
                ..
            } => {
                match logical_key {
                    Key::Named(named) => {
                        match named {
                            NamedKey::PageDown => {
                                let step = (self.arena.viewport_height * 0.7).max(240.0);
                                let _ = self.arena.scroll_page(
                                    self.cursor_pos.0,
                                    self.cursor_pos.1,
                                    -step,
                                );
                            }
                            NamedKey::PageUp => {
                                let step = (self.arena.viewport_height * 0.7).max(240.0);
                                let _ = self.arena.scroll_page(
                                    self.cursor_pos.0,
                                    self.cursor_pos.1,
                                    step,
                                );
                            }
                            _ => {}
                        }
                        self.app.on_key_named(named, self.modifiers);
                    }
                    Key::Character(ref ch) => {
                        if self.modifiers.super_key() || self.modifiers.control_key() {
                            if ch.eq_ignore_ascii_case("k") {
                                self.app.on_key_named(NamedKey::F1, self.modifiers);
                            }
                        } else if let Some(txt) = text {
                            self.app.on_text_input(txt.as_str());
                        }
                    }
                    _ => {}
                }
                if let Some(win) = &self.window {
                    win.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => {
                if let (Some(win), Some(gpu)) = (&self.window, &mut self.gpu) {
                    let size = win.inner_size();
                    #[cfg(not(target_arch = "wasm32"))]
                    let dt = {
                        let now = std::time::Instant::now();
                        let elapsed = now.duration_since(self.last_frame).as_secs_f32();
                        self.last_frame = now;
                        if elapsed > 0.1 {
                            1.0 / 60.0
                        } else {
                            elapsed.clamp(0.001, 0.033)
                        }
                    };
                    #[cfg(target_arch = "wasm32")]
                    let dt = {
                        let now_ms = web_sys::window()
                            .and_then(|w| w.performance())
                            .map(|p| p.now());
                        match (now_ms, self.last_frame_ms) {
                            (Some(now), Some(prev)) => {
                                self.last_frame_ms = Some(now);
                                let elapsed = ((now - prev) / 1000.0) as f32;
                                if elapsed > 0.1 {
                                    1.0 / 60.0
                                } else {
                                    elapsed.clamp(0.001, 0.033)
                                }
                            }
                            (Some(now), None) => {
                                self.last_frame_ms = Some(now);
                                1.0 / 60.0
                            }
                            _ => 1.0 / 60.0,
                        }
                    };
                    let animating = self.arena.step_animations(dt);
                    self.arena.clear();
                    self.draw_list.clear();
                    self.text_engine.prepare_frame();

                    let (logical_w, logical_h) =
                        logical_viewport_size(size.width, size.height, self.scale_factor);
                    self.arena.viewport_width = logical_w;
                    self.arena.viewport_height = logical_h;

                    let theme = *self.app.theme();
                    let root = self.app.view(&mut self.arena, &theme);
                    if let Err(err) = compute_layout(
                        &mut self.arena,
                        root,
                        logical_w,
                        logical_h,
                        &mut self.text_engine,
                    ) {
                        self.startup_error = Some(err);
                        event_loop.exit();
                        return;
                    }
                    collect_instances(
                        &self.arena,
                        root,
                        self.scale_factor,
                        &mut self.text_engine,
                        &mut self.draw_list,
                    );

                    gpu.render_frame(
                        theme.colors.canvas.to_wgpu_color(),
                        &self.draw_list,
                        &mut self.text_engine.atlas,
                    );
                    let has_pending_anim = self
                        .arena
                        .animated_values
                        .values()
                        .any(|(cur, tgt)| (*tgt - *cur).abs() > 0.004);
                    let has_pending_spring = self
                        .arena
                        .spring_values
                        .values()
                        .any(|(cur, vel, tgt)| (*tgt - *cur).abs() > 0.0015 || vel.abs() > 0.005);
                    let has_pending_scroll = self.arena.scroll_offsets.iter().any(|(id, tgt)| {
                        let cur = self.arena.visual_scroll_offset(*id);
                        (*tgt - cur).abs() > 0.35
                    });
                    if animating
                        || has_pending_anim
                        || has_pending_spring
                        || has_pending_scroll
                        || self.arena.wants_continuous_frame
                        || self.text_engine.atlas_overflowed
                    {
                        win.request_redraw();
                    }
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::element::Rect;

    #[test]
    fn physical_to_logical_should_divide_by_scale_factor() {
        let (lx, ly) = physical_to_logical(400.0, 200.0, 2.0);
        assert_eq!((lx, ly), (200.0, 100.0));
    }

    #[test]
    fn logical_viewport_size_should_scale_physical_dimensions() {
        let (w, h) = logical_viewport_size(2240, 1480, 2.0);
        assert_eq!((w, h), (1120.0, 740.0));
    }

    #[test]
    fn logical_hit_test_should_align_with_scaled_physical_cursor() {
        let button_bounds = Rect {
            x: 100.0,
            y: 50.0,
            width: 120.0,
            height: 36.0,
        };
        let (lx, ly) = physical_to_logical(250.0, 130.0, 2.0);
        assert!(button_bounds.contains(lx, ly));
    }
}
