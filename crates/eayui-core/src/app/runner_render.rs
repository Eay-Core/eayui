//! Frame rendering, swapchain/device recovery (#181), and multi-window dirty wakeups (#180).

use super::EayApp;
use super::UserEvent;
#[cfg(not(target_arch = "wasm32"))]
use super::gpu::GpuContext;
use super::gpu::{DeviceLostNotify, RenderOutcome};
use super::runner::{EayWindowRunner, logical_viewport_size};
use super::window_state::{WindowState, surface_size};
use crate::element::NodeId;
use crate::error::EayError;
use crate::layout::{compute_layout, reemit_retained_layout};
use crate::renderer::collect_instances;
use crate::theme::EayTheme;
#[cfg(not(target_arch = "wasm32"))]
use std::time::Duration;
use winit::event_loop::ActiveEventLoop;
#[cfg(not(target_arch = "wasm32"))]
use winit::window::WindowId;

/// Minimum spacing of redraws requested only by [`crate::UiArena::wants_continuous_frame`]
/// (~60 fps). Kept just under one 60 Hz refresh so every refresh gets a frame.
#[cfg(not(target_arch = "wasm32"))]
const AMBIENT_FRAME_INTERVAL: Duration = Duration::from_millis(16);

/// Backoff delay after `SurfaceError::Timeout` so retries never busy-loop (#181).
#[cfg(not(target_arch = "wasm32"))]
const SURFACE_TIMEOUT_RETRY: Duration = Duration::from_millis(16);

/// Cap on consecutive GPU device rebuilds before surfacing a fatal error (#181).
const MAX_DEVICE_RECOVERY_ATTEMPTS: u8 = 3;

/// Cap on consecutive `Lost`/`Outdated` retries before backing off to a timer (#181).
const MAX_IMMEDIATE_SURFACE_RETRIES: u8 = 3;

#[cfg(target_arch = "wasm32")]
mod wasm_timer {
    use super::UserEvent;
    use std::cell::RefCell;
    use wasm_bindgen::prelude::*;
    use winit::event_loop::EventLoopProxy;

    thread_local! {
        static DEVICE_LOST_PROXY: RefCell<Option<EventLoopProxy<UserEvent>>> =
            const { RefCell::new(None) };
    }

    pub(super) fn set_proxy(proxy: EventLoopProxy<UserEvent>) {
        DEVICE_LOST_PROXY.with(|cell| {
            *cell.borrow_mut() = Some(proxy);
        });
    }

    pub(super) fn notify_device_lost() {
        DEVICE_LOST_PROXY.with(|cell| {
            if let Some(proxy) = cell.borrow().as_ref() {
                let _ = proxy.send_event(UserEvent::GpuDeviceLost);
            }
        });
    }

    #[wasm_bindgen(inline_js = r#"
export function eayui_core_schedule_timeout(ms, cb) {
  try {
    setTimeout(() => cb(), ms);
  } catch (_) {}
}
"#)]
    extern "C" {
        #[wasm_bindgen(js_name = eayui_core_schedule_timeout)]
        pub(super) fn schedule_timeout(ms: u32, cb: &JsValue);
    }
}

impl<A: EayApp> EayWindowRunner<A> {
    /// Records that an `&mut self` callback ran on the app during the current window event,
    /// so every other open window will be redrawn when the event finishes (#180).
    pub(super) fn mark_app_mutated(&mut self) {
        self.other_windows_dirty = true;
    }

    /// Requests a full redraw on every window currently in `self.windows`.
    /// Inside `with_window`, `self.windows` contains all sibling windows (#180).
    pub(super) fn request_redraw_other_windows(&self) {
        for other in self.windows.values() {
            other.request_redraw();
        }
    }

    /// Builds a device-lost notification closure for `window_id` (#181).
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn device_lost_notify(&self, window_id: WindowId) -> DeviceLostNotify {
        let proxy = self.access_proxy.clone();
        Box::new(move || {
            let _ = proxy.send_event(UserEvent::DeviceLost(window_id));
        })
    }

    /// Builds a device-lost notification closure on WebAssembly (#181).
    #[cfg(target_arch = "wasm32")]
    pub(super) fn wasm_device_lost_notify(&self) -> Option<DeviceLostNotify> {
        let proxy = self.proxy.clone()?;
        wasm_timer::set_proxy(proxy);
        Some(Box::new(wasm_timer::notify_device_lost))
    }

    /// Schedules a backoff redraw after `SurfaceError::Timeout` without busy-looping (#181).
    fn schedule_timeout_retry(&self, event_loop: &ActiveEventLoop) {
        #[cfg(not(target_arch = "wasm32"))]
        event_loop.set_control_flow(winit::event_loop::ControlFlow::WaitUntil(
            std::time::Instant::now() + SURFACE_TIMEOUT_RETRY,
        ));
        #[cfg(target_arch = "wasm32")]
        {
            let _ = event_loop;
            if let Some(proxy) = self.proxy.clone() {
                let cb = wasm_bindgen::closure::Closure::once_into_js(move || {
                    let _ = proxy.send_event(UserEvent::Redraw);
                });
                wasm_timer::schedule_timeout(32, &cb);
            }
        }
    }

    /// Rebuilds the window's [`GpuContext`] after device loss so atlases and images are
    /// re-uploaded on the next frame (#181).
    pub(super) fn recover_lost_device(
        &mut self,
        win: &mut WindowState,
        event_loop: &ActiveEventLoop,
    ) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            win.gpu = None;
            win.needs_view_rebuild.set(true);
            if win.device_recovery_attempts >= MAX_DEVICE_RECOVERY_ATTEMPTS {
                self.startup_error = Some(EayError::NoGpuAdapter);
                event_loop.exit();
                return;
            }
            win.device_recovery_attempts = win.device_recovery_attempts.saturating_add(1);
            let notify = self.device_lost_notify(win.window.id());
            match GpuContext::new(win.window.clone(), win.gpu_options, Some(notify)) {
                Ok(mut gpu) => {
                    let scale = (win.window.scale_factor() as f32).max(0.1);
                    win.scale_factor = scale;
                    gpu.set_scale_factor(scale);
                    self.text_engine
                        .set_max_atlas_size(gpu.max_texture_dimension_2d());
                    win.gpu = Some(gpu);
                    win.request_redraw();
                }
                Err(err) => {
                    self.startup_error = Some(err);
                    event_loop.exit();
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = event_loop;
            self.spawn_wasm_gpu_recovery(win);
        }
    }

    /// Spawns asynchronous GPU recreation on WebAssembly after device or WebGL context loss (#181).
    #[cfg(target_arch = "wasm32")]
    pub(super) fn spawn_wasm_gpu_recovery(&mut self, win: &mut WindowState) {
        if win.context_lost || win.gpu_rebuilding {
            return;
        }
        win.gpu = None;
        win.needs_view_rebuild.set(true);
        if win.device_recovery_attempts >= MAX_DEVICE_RECOVERY_ATTEMPTS {
            return;
        }
        win.device_recovery_attempts = win.device_recovery_attempts.saturating_add(1);
        win.gpu_rebuilding = true;
        let Some(proxy) = self.proxy.clone() else {
            win.gpu_rebuilding = false;
            return;
        };
        let notify = self.wasm_device_lost_notify();
        let (window, options) = (win.window.clone(), win.gpu_options);
        wasm_bindgen_futures::spawn_local(async move {
            let res = super::gpu::GpuContext::new_async(window.clone(), options, notify)
                .await
                .map(|gpu| (window, gpu));
            let _ = proxy.send_event(UserEvent::GpuReady(res));
        });
    }

    fn build_view(&mut self, win: &mut WindowState, theme: &EayTheme) -> NodeId {
        #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
        if let Some(inspected) = win.inspects {
            return self.panel_window_view(win, inspected);
        }
        self.app.on_frame(&mut win.arena, theme);
        self.app.view_for_window(win.key, &mut win.arena, theme)
    }

    /// Handles `WindowEvent::RedrawRequested` with full swapchain retry and device-loss recovery.
    pub(super) fn handle_redraw(&mut self, win: &mut WindowState, event_loop: &ActiveEventLoop) {
        self.update_auto_field_drag(win);
        self.sync_ime(win);
        #[cfg(not(target_arch = "wasm32"))]
        self.track_file_hover(win);
        #[cfg(target_arch = "wasm32")]
        if win.context_lost {
            return;
        }
        #[cfg(target_os = "ios")]
        if win.in_background {
            return;
        }
        if win.gpu.is_none() {
            return;
        }
        let size = surface_size(&win.window);
        if size.width == 0 || size.height == 0 {
            return;
        }

        #[cfg(not(target_arch = "wasm32"))]
        let elapsed = {
            let now = std::time::Instant::now();
            let elapsed = now.duration_since(win.last_frame).as_secs_f32();
            win.last_frame = now;
            elapsed
        };
        #[cfg(target_arch = "wasm32")]
        let elapsed = web_sys::window()
            .and_then(|w| w.performance())
            .map(|p| p.now())
            .and_then(|now| win.last_frame_ms.replace(now).map(|prev| now - prev))
            .map_or(f32::NAN, |ms| (ms / 1000.0) as f32);

        let dt = win.pacer.step(elapsed);
        let animating = win.arena.step_animations(dt);
        if let Some(repeat_act) = win.arena.step_repeat(dt) {
            self.dispatch_action(win, repeat_act);
        }
        let target_theme = *self.app.theme();
        let theme_changing =
            win.theme_target != Some(target_theme) || win.theme_visual != Some(target_theme);
        let skip_view = !win.needs_view_rebuild.get()
            && !theme_changing
            && win.arena.can_skip_view(
                self.app.allow_animation_only_frames(),
                self.text_engine.atlas_overflowed,
            );
        win.draw_list.clear();
        self.text_engine.prepare_frame();
        #[cfg(feature = "devtools")]
        win.recorder.begin(elapsed);

        let (root, theme) = if skip_view {
            let root = win.arena.root_node.expect("checked by can_skip_view");
            if let Err(err) = reemit_retained_layout(&mut win.arena, root) {
                self.startup_error = Some(err);
                event_loop.exit();
                return;
            }
            (root, win.theme_visual.unwrap_or(target_theme))
        } else {
            win.needs_view_rebuild.set(false);
            win.arena.clear();
            let (logical_w, logical_h) =
                logical_viewport_size(size.width, size.height, win.scale_factor);
            win.arena.viewport_width = logical_w;
            win.arena.viewport_height = logical_h;
            win.arena.scale_factor = win.scale_factor;
            #[cfg(any(target_os = "ios", target_os = "android"))]
            {
                win.arena.safe_area = super::mobile::safe_area(win);
            }

            let theme = super::window_state::resolve_frame_theme(
                &mut win.arena,
                &mut win.theme_from,
                &mut win.theme_target,
                &mut win.theme_visual,
                &mut win.theme_gen,
                target_theme,
                self.app.theme_transition_secs(),
            );
            self.text_engine.apply_font_tokens(&theme.font);
            win.arena.motion = theme.motion;
            win.arena.solid_surface = theme.colors.elevated;
            let root = self.build_view(win, &theme);
            win.arena.adopt_staged_messages();
            #[cfg(feature = "devtools")]
            win.recorder.view_done();
            #[cfg(feature = "dev-state")]
            self.dev_state.save(&self.app);
            if let Err(err) = compute_layout(
                &mut win.arena,
                root,
                logical_w,
                logical_h,
                &mut self.text_engine,
            ) {
                self.startup_error = Some(err);
                event_loop.exit();
                return;
            }
            #[cfg(any(target_os = "ios", target_os = "android"))]
            if std::mem::take(&mut win.reveal_field) {
                win.arena.reveal_focused_node();
                win.request_redraw();
            }
            win.arena.apply_keyboard_focus_ring(theme.colors.focus_ring);
            #[cfg(target_arch = "wasm32")]
            self.publish_web_access(win);
            (root, theme)
        };
        #[cfg(not(target_arch = "wasm32"))]
        win.update_glass_support(&theme);
        // Also after animation-only frames, because controls move in them.
        #[cfg(not(target_arch = "wasm32"))]
        super::access_runner::publish(&mut win.access, &win.arena, &win.window);
        #[cfg(feature = "devtools")]
        win.recorder.layout_done(skip_view);
        collect_instances(
            &win.arena,
            root,
            win.scale_factor,
            &mut self.text_engine,
            &mut win.draw_list,
        );
        #[cfg(feature = "devtools")]
        self.emit_devtools(win);

        let clear_color = theme.colors.canvas.to_wgpu_color();
        let outcome = {
            let gpu = win.gpu.as_mut().expect("checked above");
            let first = gpu.render_frame(
                clear_color,
                &win.draw_list,
                &self.text_engine.atlas,
                &self.text_engine.colour_atlas,
                &win.arena.images,
            );
            if first == RenderOutcome::RetryNow {
                // Swapchain was reconfigured after Lost/Outdated: retry once right away
                // with the current surface dimensions and already-built draw list (#181).
                let latest = surface_size(&win.window);
                gpu.resize(latest.width, latest.height);
                gpu.render_frame(
                    clear_color,
                    &win.draw_list,
                    &self.text_engine.atlas,
                    &self.text_engine.colour_atlas,
                    &win.arena.images,
                )
            } else {
                first
            }
        };

        #[cfg(feature = "devtools")]
        win.recorder.submitted(&mut win.arena);

        match outcome {
            RenderOutcome::Presented => {
                win.device_recovery_attempts = 0;
                win.surface_retry_count = 0;
            }
            RenderOutcome::RetryNow => {
                win.needs_view_rebuild.set(true);
                if win.surface_retry_count < MAX_IMMEDIATE_SURFACE_RETRIES {
                    win.surface_retry_count += 1;
                    win.request_redraw();
                } else {
                    self.schedule_timeout_retry(event_loop);
                }
                return;
            }
            RenderOutcome::RetryLater => {
                win.needs_view_rebuild.set(true);
                self.schedule_timeout_retry(event_loop);
                return;
            }
            RenderOutcome::DeviceLost => {
                self.recover_lost_device(win, event_loop);
                return;
            }
            RenderOutcome::OutOfMemory => {
                self.startup_error = Some(EayError::GpuOutOfMemory);
                event_loop.exit();
                return;
            }
            RenderOutcome::Skipped => return,
        }

        #[cfg(not(target_arch = "wasm32"))]
        let glass_moves = win.sync_glass(&theme);
        #[cfg(target_arch = "wasm32")]
        let glass_moves = false;
        // `animating` predates `view`, so also ask about targets set this frame.
        let full_rate = animating
            || glass_moves
            || win.arena.has_pending_motion()
            || win.arena.wants_smooth_frame
            || self.text_engine.needs_overflow_retry();
        win.pacer
            .set_idle(!full_rate && !win.arena.wants_continuous_frame);
        if full_rate {
            win.request_animation_redraw();
        } else if win.arena.wants_continuous_frame
            || (win.arena.files_hovering && cfg!(not(target_arch = "wasm32")))
        {
            // Ambient-only motion (spinners, shimmer) is capped at ~60 fps;
            // rebuilding the UI at 120 Hz for a spinner pins a core.
            // Hovering files are followed at the same rate, see `track_file_hover`.
            #[cfg(not(target_arch = "wasm32"))]
            event_loop.set_control_flow(winit::event_loop::ControlFlow::WaitUntil(
                win.last_frame + AMBIENT_FRAME_INTERVAL,
            ));
            #[cfg(target_arch = "wasm32")]
            win.request_redraw();
        }
    }
}
