//! Headless offscreen GPU renderer and pixel-diff utilities for regression tests (#121).
//!
//! Renders an `eayui` scene through the real `GpuContext` WGSL pipelines (SDF shapes,
//! text, images, backdrop blur, liquid glass) into an offscreen `Rgba8Unorm` texture
//! and reads back tightly-packed RGBA8 bytes. Native-only (`#[cfg(not(target_arch = "wasm32"))]`).

use crate::app::gpu::GpuContext;
use crate::element::{NodeId, UiArena};
use crate::error::Result;
use crate::layout::compute_layout;
use crate::renderer::{FrameDrawList, collect_instances};
use crate::text::TextEngine;
use crate::theme::Rgba;
use std::path::Path;

/// Offscreen GPU renderer that shares the exact same pipelines as windowed `eayui` apps.
pub struct HeadlessRenderer {
    gpu: GpuContext,
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    width: u32,
    height: u32,
    scale_factor: f32,
}

impl HeadlessRenderer {
    /// Creates a headless renderer targeting an offscreen `width × height` physical
    /// pixel texture at `scale_factor`.
    ///
    /// Set `EAYUI_FORCE_FALLBACK_ADAPTER=1` to force a software adapter (lavapipe / WARP).
    ///
    /// # Errors
    /// Returns an error if no GPU or software adapter is available.
    pub fn new(width: u32, height: u32, scale_factor: f32) -> Result<Self> {
        let gpu = GpuContext::new_headless(width, height, scale_factor)?;
        let width = gpu.config.width;
        let height = gpu.config.height;
        let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("eayui_headless_target"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        Ok(Self {
            gpu,
            texture,
            view,
            width,
            height,
            scale_factor: scale_factor.max(0.1),
        })
    }

    /// Physical width of the offscreen target in pixels.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// Physical height of the offscreen target in pixels.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// Lays out `root`, emits its draw list, renders it to the offscreen texture, and
    /// reads back tightly-packed `width * height * 4` RGBA8 bytes.
    ///
    /// # Errors
    /// Returns an error if layout fails or the GPU readback buffer cannot be mapped.
    pub fn render_scene(
        &mut self,
        arena: &mut UiArena,
        text_engine: &mut TextEngine,
        root: NodeId,
        clear: Rgba,
    ) -> Result<Vec<u8>> {
        let logical_w = self.width as f32 / self.scale_factor;
        let logical_h = self.height as f32 / self.scale_factor;
        arena.scale_factor = self.scale_factor;
        arena.viewport_width = logical_w;
        arena.viewport_height = logical_h;
        text_engine.set_max_atlas_size(self.gpu.max_texture_dimension_2d());
        compute_layout(arena, root, logical_w, logical_h, text_engine)?;
        let mut draw_list = FrameDrawList::default();
        collect_instances(arena, root, self.scale_factor, text_engine, &mut draw_list);
        let clear_color = wgpu::Color {
            r: f64::from(clear.r),
            g: f64::from(clear.g),
            b: f64::from(clear.b),
            a: f64::from(clear.a),
        };
        self.gpu.render_into_view(
            &self.view,
            self.width,
            self.height,
            clear_color,
            &draw_list,
            &text_engine.atlas,
            &text_engine.colour_atlas,
            &arena.images,
        );
        Ok(self.readback_rgba())
    }

    fn readback_rgba(&self) -> Vec<u8> {
        let unpadded_bpr = self.width * 4;
        let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let padded_bpr = unpadded_bpr.div_ceil(align) * align;
        let buf_size = u64::from(padded_bpr) * u64::from(self.height);
        let staging = self.gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("eayui_headless_readback"),
            size: buf_size,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self
            .gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("eayui_headless_copy"),
            });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &staging,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_bpr),
                    rows_per_image: Some(self.height),
                },
            },
            wgpu::Extent3d {
                width: self.width,
                height: self.height,
                depth_or_array_layers: 1,
            },
        );
        self.gpu.queue.submit(Some(encoder.finish()));

        let slice = staging.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |res| {
            let _ = tx.send(res);
        });
        self.gpu
            .device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("readback poll failed");
        rx.recv()
            .expect("readback channel closed")
            .expect("readback map_async failed");

        let mapped = slice.get_mapped_range();
        let mut out = Vec::with_capacity((unpadded_bpr * self.height) as usize);
        for row in 0..self.height as usize {
            let start = row * padded_bpr as usize;
            out.extend_from_slice(&mapped[start..start + unpadded_bpr as usize]);
        }
        drop(mapped);
        staging.unmap();
        out
    }
}

/// Summary of comparing two RGBA8 images of equal dimensions.
#[derive(Debug, Clone)]
pub struct PixelDiff {
    /// Total number of pixels compared (`width * height`).
    pub total_pixels: usize,
    /// Number of pixels where at least one RGBA channel exceeded `channel_tol`.
    pub differing_pixels: usize,
    /// Maximum single-channel absolute difference across the entire image.
    pub max_channel_delta: u8,
    /// Whether `differing_pixels / total_pixels <= max_diff_ratio`.
    pub passed: bool,
    /// RGBA8 visualization: matching pixels dimmed, differing pixels highlighted magenta.
    pub diff_rgba: Vec<u8>,
}

/// Compares `expected` and `actual` tightly-packed RGBA8 buffers (`width * height * 4`).
///
/// A pixel is counted as differing when any channel differs by more than `channel_tol`.
/// The comparison passes when the fraction of differing pixels is at most `max_diff_ratio`.
#[must_use]
pub fn compare_rgba(
    expected: &[u8],
    actual: &[u8],
    width: u32,
    height: u32,
    channel_tol: u8,
    max_diff_ratio: f64,
) -> PixelDiff {
    let total_pixels = (width as usize) * (height as usize);
    let mut differing_pixels = 0usize;
    let mut max_channel_delta = 0u8;
    let mut diff_rgba = vec![0u8; total_pixels * 4];

    for i in 0..total_pixels {
        let off = i * 4;
        let mut px_delta = 0u8;
        for c in 0..4 {
            let d = expected[off + c].abs_diff(actual[off + c]);
            px_delta = px_delta.max(d);
        }
        max_channel_delta = max_channel_delta.max(px_delta);
        if px_delta > channel_tol {
            differing_pixels += 1;
            diff_rgba[off] = 255;
            diff_rgba[off + 1] = 0;
            diff_rgba[off + 2] = 200;
            diff_rgba[off + 3] = 255;
        } else {
            diff_rgba[off] = actual[off] / 3;
            diff_rgba[off + 1] = actual[off + 1] / 3;
            diff_rgba[off + 2] = actual[off + 2] / 3;
            diff_rgba[off + 3] = 255;
        }
    }

    let ratio = differing_pixels as f64 / total_pixels.max(1) as f64;
    PixelDiff {
        total_pixels,
        differing_pixels,
        max_channel_delta,
        passed: ratio <= max_diff_ratio,
        diff_rgba,
    }
}

/// Writes a tightly-packed RGBA8 buffer to a PNG file, creating parent directories if needed.
///
/// # Errors
/// Returns an error if the parent directory cannot be created or encoding fails.
pub fn save_png(path: &Path, width: u32, height: u32, rgba: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    image::save_buffer_with_format(
        path,
        rgba,
        width,
        height,
        image::ColorType::Rgba8,
        image::ImageFormat::Png,
    )
    .map_err(std::io::Error::other)
}

/// Loads a PNG file into `(width, height, rgba8_bytes)`.
///
/// # Errors
/// Returns an error if the file cannot be read or decoded as PNG.
pub fn load_png(path: &Path) -> std::io::Result<(u32, u32, Vec<u8>)> {
    let img = image::open(path).map_err(std::io::Error::other)?;
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    Ok((w, h, rgba.into_raw()))
}
