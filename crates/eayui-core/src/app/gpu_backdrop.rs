//! GPU side of frosted and [`crate::LiquidGlass`] surfaces.
//!
//! Each group from [`plan_backdrops`](crate::renderer::backdrop::plan_backdrops)
//! gets one snapshot of the scene behind it: copied as is for clear glass, or
//! scaled down in halving steps and blurred there. The surfaces themselves are
//! then ordinary draws inside the main pass that read the snapshot, so a row
//! of glass controls interrupts the frame once instead of once per control.

use super::gpu_backdrop_parts::{
    KERNEL_REACH, Target, UniformPool, at_level, blur_level, grow, physical, scissor,
};
use super::gpu_effects::OffscreenTargets;
use super::gpu_glass::{GLASS_SHADER, GlassUniform};
use crate::renderer::backdrop::{BackdropPlan, MIN_SIGMA, blur_sigma};
use crate::renderer::{DrawCmd, FrameDrawList};
use bytemuck::{Pod, Zeroable, bytes_of};
use std::ops::Range;

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
struct BlurUniform {
    rect: [f32; 4],
    radii: [f32; 4],
    kernel: [f32; 4],
    source: [f32; 4],
    clip_rect: [f32; 4],
    clip_radii: [f32; 4],
    transform: [f32; 4],
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Tex {
    Scene,
    /// Full-size scratch: the sharp copy, or the first pass of a small blur.
    Temp,
    /// Full-size result of a small blur.
    Temp2,
    /// Downscaled scene at this level, and later its finished blur.
    Down(u32),
    /// First blur pass at this level.
    Side(u32),
}

enum Step {
    /// Copies the scene box `[x, y, w, h]` to the scratch target.
    Copy([u32; 4]),
    Pass {
        gauss: bool,
        src: Tex,
        dst: Tex,
        scissor: [u32; 4],
        uniform: usize,
    },
}

struct InlineDraw {
    glass: bool,
    src: Tex,
    uniform: usize,
    scissor: [u32; 4],
}

/// Devices handed to [`BackdropPass::prepare`].
pub(super) struct BackdropGpu<'a> {
    pub(super) device: &'a wgpu::Device,
    pub(super) queue: &'a wgpu::Queue,
    pub(super) format: wgpu::TextureFormat,
    pub(super) tex_bgl: &'a wgpu::BindGroupLayout,
    pub(super) sampler: &'a wgpu::Sampler,
    /// Whether the frame starts from an opaque colour.
    pub(super) canvas_opaque: bool,
}

/// `[erase, add]` pipelines that also mix the alpha of the scene.
struct SeeThrough {
    frost: [wgpu::RenderPipeline; 2],
    glass: [wgpu::RenderPipeline; 2],
}

pub(super) struct BackdropPass {
    down_pipeline: wgpu::RenderPipeline,
    gauss_pipeline: wgpu::RenderPipeline,
    frost_pipeline: wgpu::RenderPipeline,
    glass_pipeline: wgpu::RenderPipeline,
    /// Used while the canvas lets the desktop through; built by the first such frame.
    see_through: Option<SeeThrough>,
    canvas_opaque: bool,
    layout: wgpu::PipelineLayout,
    blur_shader: wgpu::ShaderModule,
    glass_shader: wgpu::ShaderModule,
    uniform_bgl: wgpu::BindGroupLayout,
    blur_uniforms: UniformPool,
    glass_uniforms: UniformPool,
    size: (u32, u32),
    /// `(Down, Side)` per level, starting at level 1.
    levels: Vec<(Target, Target)>,
    temp2: Option<Target>,
    steps: Vec<Step>,
    group_steps: Vec<Range<usize>>,
    inline: Vec<Option<InlineDraw>>,
}

fn pipeline(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    layout: &wgpu::PipelineLayout,
    module: &wgpu::ShaderModule,
    (vs, fs): (&str, &str),
    blend: Option<wgpu::BlendState>,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(fs),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module,
            entry_point: Some(vs),
            buffers: &[],
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module,
            entry_point: Some(fs),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend,
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: Default::default(),
        }),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    })
}

impl BackdropPass {
    pub(super) fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        globals_bgl: &wgpu::BindGroupLayout,
        tex_bgl: &wgpu::BindGroupLayout,
    ) -> Self {
        let uniform_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("eayui_backdrop_uniform_bgl"),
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
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("eayui_backdrop_layout"),
            bind_group_layouts: &[Some(globals_bgl), Some(tex_bgl), Some(&uniform_bgl)],
            immediate_size: 0,
        });
        let blur = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("eayui_blur_shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../blur_shader.wgsl").into()),
        });
        let glass = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("eayui_glass_shader"),
            source: wgpu::ShaderSource::Wgsl(GLASS_SHADER.into()),
        });
        let alpha = Some(wgpu::BlendState::ALPHA_BLENDING);
        let make = |module: &wgpu::ShaderModule, vs: &str, fs: &str, blend| {
            pipeline(device, format, &layout, module, (vs, fs), blend)
        };
        Self {
            down_pipeline: make(&blur, "vs_blit", "fs_down", None),
            gauss_pipeline: make(&blur, "vs_blit", "fs_gauss", None),
            frost_pipeline: make(&blur, "vs_frost", "fs_frost", alpha),
            glass_pipeline: make(&glass, "vs_glass", "fs_glass", alpha),
            see_through: None,
            canvas_opaque: true,
            layout,
            blur_shader: blur,
            glass_shader: glass,
            uniform_bgl,
            blur_uniforms: UniformPool::new(size_of::<BlurUniform>() as u64),
            glass_uniforms: UniformPool::new(size_of::<GlassUniform>() as u64),
            size: (0, 0),
            levels: Vec::new(),
            temp2: None,
            steps: Vec::new(),
            group_steps: Vec::new(),
            inline: Vec::new(),
        }
    }

    fn see_through_pipelines(&self, gpu: &BackdropGpu<'_>) -> SeeThrough {
        use wgpu::BlendFactor::{One, OneMinusSrcAlpha, Zero};
        let make = |module, vs, fs, src_factor, dst_factor| {
            let both = wgpu::BlendComponent {
                src_factor,
                dst_factor,
                operation: wgpu::BlendOperation::Add,
            };
            let blend = Some(wgpu::BlendState {
                color: both,
                alpha: both,
            });
            pipeline(
                gpu.device,
                gpu.format,
                &self.layout,
                module,
                (vs, fs),
                blend,
            )
        };
        let (blur, glass) = (&self.blur_shader, &self.glass_shader);
        SeeThrough {
            frost: [
                make(blur, "vs_frost", "fs_frost_erase", Zero, OneMinusSrcAlpha),
                make(blur, "vs_frost", "fs_frost_add", One, One),
            ],
            glass: [
                make(glass, "vs_glass", "fs_glass_erase", Zero, OneMinusSrcAlpha),
                make(glass, "vs_glass", "fs_glass_add", One, One),
            ],
        }
    }

    /// Forgets the previous frame's plan (a frame without backdrops draws none).
    pub(super) fn clear(&mut self) {
        self.steps.clear();
        self.group_steps.clear();
        self.inline.clear();
        self.blur_uniforms.used = 0;
        self.glass_uniforms.used = 0;
    }

    fn level_size(&self, level: u32) -> (u32, u32) {
        let (mut w, mut h) = self.size;
        for _ in 0..level {
            (w, h) = (w.div_ceil(2).max(1), h.div_ceil(2).max(1));
        }
        (w, h)
    }

    fn ensure_levels(&mut self, gpu: &BackdropGpu<'_>, upto: u32) {
        while (self.levels.len() as u32) < upto {
            let (w, h) = self.level_size(self.levels.len() as u32 + 1);
            let make = || Target::new(gpu.device, gpu.format, gpu.tex_bgl, gpu.sampler, w, h);
            self.levels.push((make(), make()));
        }
    }

    fn blur_step(
        &mut self,
        gpu: &BackdropGpu<'_>,
        step: (bool, Tex, Tex),
        area: [u32; 4],
        u: BlurUniform,
    ) {
        let area = scissor(area);
        if area[2] == 0 || area[3] == 0 {
            return;
        }
        let uniform =
            self.blur_uniforms
                .push(gpu.device, gpu.queue, &self.uniform_bgl, bytes_of(&u));
        self.steps.push(Step::Pass {
            gauss: step.0,
            src: step.1,
            dst: step.2,
            scissor: area,
            uniform,
        });
    }

    /// Plans one group's snapshot; returns the texture its members read and
    /// that texture's uv per physical screen pixel.
    fn plan_group(
        &mut self,
        gpu: &BackdropGpu<'_>,
        region: [f32; 4],
        sigma: f32,
        scale: f32,
    ) -> (Tex, [f32; 2]) {
        let (fw, fh) = self.size;
        let full = [1.0 / fw as f32, 1.0 / fh as f32];
        let pass = |dir: [f32; 2], sigma: f32, source: [f32; 2]| BlurUniform {
            kernel: [dir[0], dir[1], sigma, 0.0],
            source: [source[0], source[1], 0.0, 0.0],
            ..BlurUniform::zeroed()
        };
        if sigma < MIN_SIGMA {
            let area = scissor(physical(region, scale, 2, fw, fh));
            if area[2] > 0 && area[3] > 0 {
                self.steps.push(Step::Copy(area));
            }
            return (Tex::Temp, full);
        }
        let (level, sigma) = blur_level(sigma);
        let d = 1u32 << level;
        // What the members read, and what the two blur passes read around it.
        let inner = physical(region, scale, d + 2, fw, fh);
        let outer = grow(inner, KERNEL_REACH * d, fw, fh);
        if level == 0 {
            if self.temp2.is_none() {
                self.temp2 = Some(Target::new(
                    gpu.device,
                    gpu.format,
                    gpu.tex_bgl,
                    gpu.sampler,
                    fw,
                    fh,
                ));
            }
            let rows = [inner[0], outer[1], inner[2], outer[3]];
            self.blur_step(
                gpu,
                (true, Tex::Scene, Tex::Temp),
                rows,
                pass([1.0, 0.0], sigma, full),
            );
            self.blur_step(
                gpu,
                (true, Tex::Temp, Tex::Temp2),
                inner,
                pass([0.0, 1.0], sigma, full),
            );
            return (Tex::Temp2, full);
        }
        self.ensure_levels(gpu, level);
        let (lw, lh) = self.level_size(level);
        let (inner, outer) = (
            at_level(inner, level, lw, lh),
            at_level(outer, level, lw, lh),
        );
        // Each finer level is scaled down over exactly twice the box of the
        // level after it, so no step reads texels the step before left stale.
        let mut boxes = vec![outer];
        for k in (1..level).rev() {
            let (w, h) = self.level_size(k);
            let b = boxes[0];
            boxes.insert(
                0,
                [b[0] * 2, b[1] * 2, (b[2] * 2).min(w), (b[3] * 2).min(h)],
            );
        }
        for k in 1..=level {
            let (sw, sh) = self.level_size(k - 1);
            let src = if k == 1 { Tex::Scene } else { Tex::Down(k - 1) };
            let half = pass([0.0; 2], 0.0, [2.0 / sw as f32, 2.0 / sh as f32]);
            self.blur_step(gpu, (false, src, Tex::Down(k)), boxes[k as usize - 1], half);
        }
        let texel = [1.0 / lw as f32, 1.0 / lh as f32];
        let rows = [inner[0], outer[1], inner[2], outer[3]];
        let (down, side) = (Tex::Down(level), Tex::Side(level));
        self.blur_step(
            gpu,
            (true, down, side),
            rows,
            pass([1.0, 0.0], sigma, texel),
        );
        self.blur_step(
            gpu,
            (true, side, down),
            inner,
            pass([0.0, 1.0], sigma, texel),
        );
        (down, [texel[0] / d as f32, texel[1] / d as f32])
    }

    /// Lays out this frame's snapshot passes and uploads every uniform.
    pub(super) fn prepare(
        &mut self,
        gpu: &BackdropGpu<'_>,
        plan: &BackdropPlan,
        list: &FrameDrawList,
        scale: f32,
        fb: (u32, u32),
    ) {
        self.clear();
        self.canvas_opaque = gpu.canvas_opaque;
        if !gpu.canvas_opaque && self.see_through.is_none() {
            self.see_through = Some(self.see_through_pipelines(gpu));
        }
        if self.size != fb {
            self.size = fb;
            self.levels.clear();
            self.temp2 = None;
        }
        let sources: Vec<(Tex, [f32; 2])> = plan
            .groups
            .iter()
            .map(|g| {
                let first = self.steps.len();
                let src = self.plan_group(gpu, g.region, blur_sigma(g.blur_radius, scale), scale);
                self.group_steps.push(first..self.steps.len());
                src
            })
            .collect();
        self.inline.resize_with(list.commands.len(), || None);
        for (idx, cmd) in list.commands.iter().enumerate() {
            let (DrawCmd::BackdropBlur(b), Some(group)) = (cmd, plan.group_of[idx]) else {
                continue;
            };
            let (src, uv) = sources[group as usize];
            let clip = match b.clip_rect {
                Some(rect) => rect.to_physical_scissor(scale, fb.0, fb.1),
                None => [0, 0, fb.0, fb.1],
            };
            if clip[2] == 0 || clip[3] == 0 {
                continue;
            }
            let uniform = match &b.glass {
                Some(glass) => {
                    let u = GlassUniform::new(b, glass, scale, [uv[0], uv[1], b.press, 0.0]);
                    self.glass_uniforms
                        .push(gpu.device, gpu.queue, &self.uniform_bgl, bytes_of(&u))
                }
                None => {
                    let u = BlurUniform {
                        rect: b.rect,
                        radii: b.radii,
                        kernel: [0.0; 4],
                        source: [uv[0], uv[1], 0.0, 0.0],
                        clip_rect: b.rounded_clip_rect,
                        clip_radii: b.rounded_clip_radii,
                        transform: b.transform,
                    };
                    self.blur_uniforms
                        .push(gpu.device, gpu.queue, &self.uniform_bgl, bytes_of(&u))
                }
            };
            self.inline[idx] = Some(InlineDraw {
                glass: b.glass.is_some(),
                src,
                uniform,
                scissor: clip,
            });
        }
    }

    fn target<'a>(
        &'a self,
        targets: &'a OffscreenTargets,
        tex: Tex,
    ) -> Option<(&'a wgpu::TextureView, &'a wgpu::BindGroup)> {
        let level = |l: u32| self.levels.get(l as usize - 1);
        match tex {
            Tex::Scene => Some((&targets.scene_view, &targets.scene_bg)),
            Tex::Temp => Some((&targets.temp_view, &targets.temp_bg)),
            Tex::Temp2 => self.temp2.as_ref().map(|t| (&t.view, &t.bind_group)),
            Tex::Down(l) => level(l).map(|t| (&t.0.view, &t.0.bind_group)),
            Tex::Side(l) => level(l).map(|t| (&t.1.view, &t.1.bind_group)),
        }
    }

    /// Records the snapshot passes of `group` (between two main-pass slices).
    pub(super) fn snapshot(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        globals_bg: &wgpu::BindGroup,
        targets: &OffscreenTargets,
        group: usize,
    ) {
        for step in &self.steps[self.group_steps[group].clone()] {
            match *step {
                Step::Copy([x, y, width, height]) => {
                    let origin = wgpu::Origin3d { x, y, z: 0 };
                    let at = |texture| wgpu::TexelCopyTextureInfo {
                        texture,
                        mip_level: 0,
                        origin,
                        aspect: wgpu::TextureAspect::All,
                    };
                    encoder.copy_texture_to_texture(
                        at(&targets.scene_tex),
                        at(&targets.temp_tex),
                        wgpu::Extent3d {
                            width,
                            height,
                            depth_or_array_layers: 1,
                        },
                    );
                }
                Step::Pass {
                    gauss,
                    src,
                    dst,
                    scissor: [x, y, w, h],
                    uniform,
                } => {
                    let (Some((view, _)), Some((_, src_bg))) =
                        (self.target(targets, dst), self.target(targets, src))
                    else {
                        continue;
                    };
                    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: Some("eayui_backdrop_pass"),
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view,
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
                    pass.set_pipeline(if gauss {
                        &self.gauss_pipeline
                    } else {
                        &self.down_pipeline
                    });
                    pass.set_bind_group(0, globals_bg, &[]);
                    pass.set_bind_group(1, src_bg, &[]);
                    pass.set_bind_group(2, self.blur_uniforms.bind_group(uniform), &[]);
                    pass.set_scissor_rect(x, y, w, h);
                    pass.draw(0..6, 0..1);
                }
            }
        }
    }

    /// Draws the surface of command `idx` into the main pass from its
    /// snapshot. Returns `false` when the command draws nothing this frame.
    pub(super) fn draw(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        globals_bg: &wgpu::BindGroup,
        targets: &OffscreenTargets,
        idx: usize,
    ) -> bool {
        let Some(Some(draw)) = self.inline.get(idx) else {
            return false;
        };
        let Some((_, src_bg)) = self.target(targets, draw.src) else {
            return false;
        };
        let pool = if draw.glass {
            &self.glass_uniforms
        } else {
            &self.blur_uniforms
        };
        let pipelines = match (&self.see_through, draw.glass) {
            (Some(two), true) if !self.canvas_opaque => two.glass.as_slice(),
            (Some(two), false) if !self.canvas_opaque => two.frost.as_slice(),
            (_, true) => std::slice::from_ref(&self.glass_pipeline),
            (_, false) => std::slice::from_ref(&self.frost_pipeline),
        };
        let [x, y, w, h] = draw.scissor;
        pass.set_bind_group(0, globals_bg, &[]);
        pass.set_bind_group(1, src_bg, &[]);
        pass.set_bind_group(2, pool.bind_group(draw.uniform), &[]);
        pass.set_scissor_rect(x, y, w, h);
        for pipeline in pipelines {
            pass.set_pipeline(pipeline);
            pass.draw(0..6, 0..1);
        }
        true
    }
}
