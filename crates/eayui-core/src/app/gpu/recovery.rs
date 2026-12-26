//! Swapchain error classification and GPU device-loss / out-of-memory tracking (#181).

use super::GpuContext;
use crate::element::ImageRegistry;
use crate::renderer::{FrameDrawList, GlobalsUniform};
use crate::text::GlyphAtlas;
use bytemuck::bytes_of;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

/// Callback invoked when the active GPU device is unexpectedly lost.
pub(crate) type DeviceLostNotify = Box<dyn Fn() + Send + 'static>;

/// Result of attempting to render and present one frame to a window surface (#181).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RenderOutcome {
    /// Frame was rendered and presented to the swapchain.
    Presented,
    /// Swapchain was `Lost` or `Outdated` and has been reconfigured; retry immediately.
    RetryNow,
    /// Swapchain acquisition timed out or the GPU is behind; retry after a short backoff
    /// without busy-looping.
    RetryLater,
    /// GPU device was lost; rebuild [`super::GpuContext`] and re-upload all GPU state.
    DeviceLost,
    /// GPU reported out of memory; surface [`crate::EayError::GpuOutOfMemory`] to the app.
    OutOfMemory,
    /// No surface or zero-sized framebuffer (for example while minimized).
    Skipped,
}

/// The frames that the GPU has not finished yet.
///
/// Each one keeps its memory, and on macOS `get_current_texture` goes on handing out textures while
/// the GPU stands still (#321).
#[derive(Default)]
pub(super) struct UnfinishedFrames(Arc<AtomicUsize>);

impl UnfinishedFrames {
    const MAX: usize = 3;

    /// Counts a frame until the returned callback runs.
    fn add(&self) -> impl FnOnce() + Send + 'static {
        self.0.fetch_add(1, Ordering::AcqRel);
        let count = self.0.clone();
        move || {
            count.fetch_sub(1, Ordering::AcqRel);
        }
    }

    /// Whether the next frame has to wait. `poll` runs the callbacks of finished frames.
    fn is_full(&self, poll: impl FnOnce()) -> bool {
        let full = || self.0.load(Ordering::Acquire) >= Self::MAX;
        full() && {
            poll();
            full()
        }
    }
}

/// What to do when `surface` gave no texture to draw on.
///
/// wgpu reports a surface that ran out of memory to the callback of [`attach_device_callbacks`], and
/// here as `Validation`. The next frame finds the flag.
#[must_use]
pub(crate) const fn classify_surface_error(
    surface: &wgpu::CurrentSurfaceTexture,
    device_lost: bool,
) -> RenderOutcome {
    use wgpu::CurrentSurfaceTexture::{Lost, Outdated};
    if device_lost {
        RenderOutcome::DeviceLost
    } else if matches!(surface, Lost | Outdated) {
        RenderOutcome::RetryNow
    } else {
        RenderOutcome::RetryLater
    }
}

/// Installs uncaptured-error and device-lost callbacks on `device`.
///
/// `DeviceLostReason::Destroyed` (normal teardown) is ignored; unexpected driver/context
/// losses flip `device_lost` and invoke `on_lost` so the runner schedules a rebuild.
pub(crate) fn attach_device_callbacks(
    device: &wgpu::Device,
    device_lost: Arc<AtomicBool>,
    out_of_memory: Arc<AtomicBool>,
    on_lost: Option<DeviceLostNotify>,
) {
    device.on_uncaptured_error(Arc::new(move |err| {
        if matches!(err, wgpu::Error::OutOfMemory { .. }) {
            out_of_memory.store(true, Ordering::Release);
        }
        let msg = format!("eayui wgpu uncaptured error: {err}");
        #[cfg(target_arch = "wasm32")]
        web_sys::console::error_1(&msg.into());
        #[cfg(not(target_arch = "wasm32"))]
        eprintln!("{msg}");
    }));

    device.set_device_lost_callback(move |reason, message| {
        if reason == wgpu::DeviceLostReason::Destroyed {
            return;
        }
        device_lost.store(true, Ordering::Release);
        let msg = format!("eayui wgpu device lost ({reason:?}): {message}");
        #[cfg(target_arch = "wasm32")]
        web_sys::console::error_1(&msg.into());
        #[cfg(not(target_arch = "wasm32"))]
        eprintln!("{msg}");
        if let Some(notify) = &on_lost {
            notify();
        }
    });
}

impl GpuContext {
    pub(crate) fn max_texture_dimension_2d(&self) -> u32 {
        self.device.limits().max_texture_dimension_2d.max(64)
    }

    pub(in crate::app) fn is_device_lost(&self) -> bool {
        self.device_lost.load(Ordering::Acquire)
    }

    fn write_globals(&self) {
        let globals = GlobalsUniform::new(self.config.width, self.config.height, self.scale_factor);
        self.queue
            .write_buffer(&self.globals_buffer, 0, bytes_of(&globals));
    }

    /// Frees the image textures. The next frame uploads the images again.
    #[cfg(not(target_arch = "wasm32"))]
    pub(in crate::app) fn drop_images(&mut self) {
        self.effects.images.clear();
    }

    pub(in crate::app) fn set_scale_factor(&mut self, scale_factor: f32) {
        self.scale_factor = scale_factor.max(0.1);
        self.write_globals();
    }

    pub(in crate::app) fn resize(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            let max_dim = self.device.limits().max_texture_dimension_2d.max(1);
            let next_w = width.clamp(1, max_dim);
            let next_h = height.clamp(1, max_dim);
            if self.config.width == next_w && self.config.height == next_h {
                return;
            }
            self.config.width = next_w;
            self.config.height = next_h;
            if let Some(surface) = &self.surface {
                surface.configure(&self.device, &self.config);
            }
            self.write_globals();
        }
    }

    pub(in crate::app) fn render_frame(
        &mut self,
        clear_color: wgpu::Color,
        draw_list: &FrameDrawList,
        atlas: &GlyphAtlas,
        colour_atlas: &GlyphAtlas,
        image_registry: &ImageRegistry,
    ) -> RenderOutcome {
        if self.out_of_memory.load(Ordering::Acquire) {
            return RenderOutcome::OutOfMemory;
        }
        if self.is_device_lost() {
            return RenderOutcome::DeviceLost;
        }
        let Some(surface) = &self.surface else {
            return RenderOutcome::Skipped;
        };
        // Vulkan waits for earlier frames in `get_current_texture`, and there `poll` panics when the
        // device is lost.
        let poll = || drop(self.device.poll(wgpu::PollType::Poll));
        if self.device.adapter_info().backend != wgpu::Backend::Vulkan
            && self.unfinished.is_full(poll)
        {
            return RenderOutcome::RetryLater;
        }
        let frame = match surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame)
            | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            none => {
                let outcome = classify_surface_error(&none, self.is_device_lost());
                if outcome == RenderOutcome::RetryNow {
                    surface.configure(&self.device, &self.config);
                }
                return outcome;
            }
        };
        let fb_width = frame.texture.width();
        let fb_height = frame.texture.height();
        if fb_width == 0 || fb_height == 0 {
            return RenderOutcome::Skipped;
        }
        let surface_view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let clear_color = super::alpha::canvas_color(clear_color, self.see_through);
        self.render_into_view(
            &surface_view,
            fb_width,
            fb_height,
            clear_color,
            draw_list,
            atlas,
            colour_atlas,
            image_registry,
        );
        frame.present();
        self.queue.on_submitted_work_done(self.unfinished.add());
        if self.out_of_memory.load(Ordering::Acquire) {
            return RenderOutcome::OutOfMemory;
        }
        if self.is_device_lost() {
            return RenderOutcome::DeviceLost;
        }
        RenderOutcome::Presented
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fourth_frame_waits_until_the_gpu_finished_one() {
        let frames = UnfinishedFrames::default();
        let mut done: Vec<_> = (0..3)
            .map(|_| {
                assert!(!frames.is_full(|| panic!("no need to poll")));
                frames.add()
            })
            .collect();
        assert!(frames.is_full(|| {}));
        assert!(!frames.is_full(|| done.pop().expect("a frame")()));
    }

    #[test]
    fn classify_surface_error_handles_every_variant_and_device_loss() {
        use wgpu::CurrentSurfaceTexture::{Lost, Occluded, Outdated, Timeout, Validation};
        for (surface, outcome) in [
            (Lost, RenderOutcome::RetryNow),
            (Outdated, RenderOutcome::RetryNow),
            (Timeout, RenderOutcome::RetryLater),
            (Occluded, RenderOutcome::RetryLater),
            (Validation, RenderOutcome::RetryLater),
        ] {
            assert_eq!(classify_surface_error(&surface, false), outcome);
            let lost = classify_surface_error(&surface, true);
            assert_eq!(lost, RenderOutcome::DeviceLost);
        }
    }
}
