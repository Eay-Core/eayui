#[cfg(not(target_arch = "wasm32"))]
use super::EayApp;
use super::frame_pacer::FramePacer;
use super::gpu::GpuContext;
#[cfg(not(target_arch = "wasm32"))]
use super::runner::EayWindowRunner;
#[cfg(not(target_arch = "wasm32"))]
use super::window_change::WindowChange;
#[cfg(not(target_arch = "wasm32"))]
use super::window_config::WindowConfig;
use crate::element::{ActionId, CursorStyle, Rect, ScrollId, UiArena};
use crate::renderer::FrameDrawList;
use crate::theme::EayTheme;
use std::cell::Cell;
use std::sync::Arc;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::atomic::{AtomicU64, Ordering};
#[cfg(not(target_arch = "wasm32"))]
use winit::event_loop::ActiveEventLoop;
use winit::window::Window;
#[cfg(not(target_arch = "wasm32"))]
use winit::window::WindowId;

/// Opaque identifier for an application window.
///
/// [`WindowKey::MAIN`] identifies the primary window opened at startup.
/// Additional native windows opened via [`super::AppHandle::open_window`] each
/// receive a unique key, passed to [`super::EayApp::view_for_window`] and
/// [`super::EayApp::on_window_closed`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WindowKey(u64);

impl WindowKey {
    /// Key of the primary window created when the application starts.
    pub const MAIN: Self = Self(0);

    /// Returns `true` if this key refers to the primary window.
    #[must_use]
    pub const fn is_main(self) -> bool {
        self.0 == Self::MAIN.0
    }

    /// Allocates a fresh unique key for a secondary window.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn next() -> Self {
        static NEXT_ID: AtomicU64 = AtomicU64::new(1);
        Self(NEXT_ID.fetch_add(1, Ordering::Relaxed))
    }

    /// Creates a window key from a raw id (used by [`super::TestHarness`]).
    pub(super) const fn from_raw(id: u64) -> Self {
        Self(id)
    }
}

/// Everything the runner keeps for one OS window: its surface, UI tree, input,
/// and animation state. The runner stores these in a map keyed by `WindowId`.
pub(super) struct WindowState {
    pub(super) key: WindowKey,
    pub(super) window: Arc<Window>,
    /// `None` on web until the asynchronous GPU setup finishes.
    pub(super) gpu: Option<GpuContext>,
    /// Needed again when the GPU context is rebuilt.
    pub(super) gpu_options: super::window_config::GpuOptions,
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) click_through: super::ClickThrough,
    /// Whether the OS sends the window no mouse events now.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) ignores_mouse: bool,
    #[cfg(not(any(target_arch = "wasm32", target_os = "windows")))]
    pub(super) glass: super::system_glass::GlassState,
    pub(super) arena: UiArena,
    pub(super) draw_list: FrameDrawList,
    #[cfg(feature = "devtools")]
    pub(super) recorder: crate::devtools::FrameRecorder,
    #[cfg(feature = "devtools")]
    pub(super) overlay: crate::devtools::Overlay,
    /// The window whose tree this one shows; `None` for the app's own windows.
    #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
    pub(super) inspects: Option<WindowKey>,
    pub(super) cursor_pos: (f32, f32),
    pub(super) scale_factor: f32,
    pub(super) drag_target: Option<(ActionId, Rect)>,
    /// Auto text field being drag-selected with the pointer.
    pub(super) auto_field_drag: Option<u64>,
    /// `(scroll_id, track, thumb_h, max_scroll_y, grab_offset_y)`.
    pub(super) scrollbar_drag: Option<(ScrollId, Rect, f32, f32, f32)>,
    pub(super) touch: Option<super::runner_touch::TouchState>,
    /// Context-menu action hit on right-mouse press, checked on release (#172).
    pub(super) right_press_action: Option<ActionId>,
    pub(super) last_cursor: CursorStyle,
    /// AccessKit adapter for this window (native only).
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) access: Option<accesskit_winit::Adapter>,
    /// When it was drawn last, on [`super::timer::now`].
    pub(super) last_frame: std::time::Duration,
    pub(super) pacer: FramePacer,
    pub(super) theme_from: Option<EayTheme>,
    pub(super) theme_target: Option<EayTheme>,
    pub(super) theme_visual: Option<EayTheme>,
    pub(super) theme_gen: u64,
    #[cfg(any(target_os = "ios", target_os = "android"))]
    pub(super) keyboard: Option<super::mobile::SoftKeyboard>,
    /// Scroll to the focused field after the next layout, because the keyboard just opened.
    #[cfg(any(target_os = "ios", target_os = "android"))]
    pub(super) reveal_field: bool,
    /// Nobody can see the window: minimised, covered, or in the background.
    pub(super) hidden: bool,
    /// Between `applicationDidBecomeActive` and `applicationWillResignActive`.
    #[cfg(target_os = "ios")]
    pub(super) in_use: bool,
    /// Whether the input method is enabled for this window.
    pub(super) ime_allowed: bool,
    /// Set whenever input, actions, resize, or theme changes require a full `view()` rebuild.
    pub(super) needs_view_rebuild: Cell<bool>,
    /// Consecutive GPU device rebuild attempts after device loss (#181).
    pub(super) device_recovery_attempts: u8,
    /// Consecutive swapchain `Lost`/`Outdated` retries (#181).
    pub(super) surface_retry_count: u8,
    /// True while a WebGL canvas context is lost and waiting for `webglcontextrestored` (#181).
    #[cfg(target_arch = "wasm32")]
    pub(super) context_lost: bool,
    /// True while an asynchronous Web GPU rebuild is already in flight (#181).
    #[cfg(target_arch = "wasm32")]
    pub(super) gpu_rebuilding: bool,
}

/// Size of the drawable in physical pixels. On iOS `inner_size` leaves out the safe area.
pub(super) fn surface_size(window: &Window) -> winit::dpi::PhysicalSize<u32> {
    if cfg!(target_os = "ios") {
        window.outer_size()
    } else {
        window.inner_size()
    }
}

impl WindowState {
    /// Creates the state for a freshly created window with its default input and animation state.
    pub(super) fn new(
        key: WindowKey,
        window: Arc<Window>,
        gpu: Option<GpuContext>,
        scale_factor: f32,
        mut arena: UiArena,
    ) -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        {
            arena.follow_reduced_motion(super::system_motion::prefers_reduced_motion());
            arena.follow_reduced_transparency(super::system_motion::prefers_reduced_transparency());
        }
        // Until `sync_focus` finds it.
        arena.window_focused = false;
        arena.window = key;
        Self {
            key,
            window,
            gpu,
            gpu_options: Default::default(),
            #[cfg(not(target_arch = "wasm32"))]
            click_through: Default::default(),
            #[cfg(not(target_arch = "wasm32"))]
            ignores_mouse: false,
            #[cfg(not(any(target_arch = "wasm32", target_os = "windows")))]
            glass: Default::default(),
            arena,
            draw_list: FrameDrawList::default(),
            #[cfg(feature = "devtools")]
            recorder: Default::default(),
            #[cfg(feature = "devtools")]
            overlay: Default::default(),
            #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
            inspects: None,
            cursor_pos: (0.0, 0.0),
            scale_factor,
            drag_target: None,
            auto_field_drag: None,
            scrollbar_drag: None,
            touch: None,
            right_press_action: None,
            last_cursor: CursorStyle::Default,
            #[cfg(not(target_arch = "wasm32"))]
            access: None,
            last_frame: super::timer::now(),
            pacer: FramePacer::new(),
            theme_from: None,
            theme_target: None,
            theme_visual: None,
            theme_gen: 0,
            #[cfg(any(target_os = "ios", target_os = "android"))]
            keyboard: None,
            #[cfg(any(target_os = "ios", target_os = "android"))]
            reveal_field: false,
            hidden: false,
            // The window is made in `applicationDidBecomeActive`.
            #[cfg(target_os = "ios")]
            in_use: true,
            ime_allowed: false,
            needs_view_rebuild: Cell::new(true),
            device_recovery_attempts: 0,
            surface_retry_count: 0,
            #[cfg(target_arch = "wasm32")]
            context_lost: false,
            #[cfg(target_arch = "wasm32")]
            gpu_rebuilding: false,
        }
    }

    /// Marks the window as needing a full `view()` rebuild and asks the OS to redraw it.
    pub(super) fn request_redraw(&self) {
        self.needs_view_rebuild.set(true);
        self.request_animation_redraw();
    }

    /// Asks the OS for an animation-only redraw without invalidating the retained view tree.
    pub(super) fn request_animation_redraw(&self) {
        #[cfg(target_os = "ios")]
        super::ios::request_redraw(&self.window);
        #[cfg(not(target_os = "ios"))]
        self.window.request_redraw();
    }

    /// The pointer is no longer over the window: ends every hover.
    pub(super) fn pointer_left(&mut self) {
        let had_hover = self.arena.pointer.pos.is_some()
            || self.arena.hovered_node.is_some()
            || self.arena.hovered_action.is_some()
            || self.arena.pointer.was_in_tracked;
        self.arena.pointer.pos = None;
        self.arena.pointer.was_in_tracked = false;
        self.arena.hovered_scrollbar = None;
        self.arena.hovered_node = None;
        self.arena.hovered_action = None;
        if had_hover {
            self.request_redraw();
        }
    }
}

/// Resolves the visual theme for this frame, smoothly blending when `target_theme` changes.
pub(super) fn resolve_frame_theme(
    arena: &mut UiArena,
    theme_from: &mut Option<EayTheme>,
    theme_target: &mut Option<EayTheme>,
    theme_visual: &mut Option<EayTheme>,
    theme_gen: &mut u64,
    target_theme: EayTheme,
    transition_secs: f32,
) -> EayTheme {
    let theme = match (*theme_from, *theme_target) {
        (Some(mut from), Some(prev_target)) => {
            if prev_target != target_theme {
                from = theme_visual.unwrap_or(prev_target);
                *theme_from = Some(from);
                *theme_target = Some(target_theme);
                *theme_gen = theme_gen.wrapping_add(1);
            }
            let blend = if *theme_gen == 0 || transition_secs <= 0.001 {
                1.0
            } else {
                arena.animate_tween_from(
                    0x7468_656D_6500_0000 ^ *theme_gen,
                    0.0,
                    1.0,
                    transition_secs,
                    crate::motion::Easing::EaseOut,
                )
            };
            from.lerp(&target_theme, blend)
        }
        _ => {
            *theme_from = Some(target_theme);
            *theme_target = Some(target_theme);
            target_theme
        }
    };
    *theme_visual = Some(theme);
    theme
}

/// Drops a closed window and its `GpuContext`, releasing GPU resources.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn close(state: WindowState) {
    // A file dialog that is still open keeps its parent window alive, so hide it. Not on macOS,
    // where the dialog is attached to the window and would disappear with it.
    if cfg!(not(target_os = "macos")) {
        state.window.set_visible(false);
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl<A: EayApp> EayWindowRunner<A> {
    /// Opens a secondary native window with its own `GpuContext` and `UiArena`.
    pub(super) fn open_secondary_window(
        &mut self,
        event_loop: &ActiveEventLoop,
        key: WindowKey,
        config: WindowConfig,
    ) {
        let options = config.gpu_options();
        let attrs = config
            .to_winit_attributes(self.app.title())
            .with_visible(false);
        let window = match event_loop.create_window(attrs) {
            Ok(win) => Arc::new(win),
            Err(err) => {
                self.open_failed(key, &format!("could not open a window: {err}"));
                return;
            }
        };
        let access = super::access_runner::attach(self, event_loop, &window);
        super::overlay::show(&window, &config);
        let notify = self.device_lost_notify(window.id());
        match GpuContext::new(window.clone(), options, Some(notify)) {
            Ok(gpu) => {
                self.text_engine
                    .set_max_atlas_size(gpu.max_texture_dimension_2d());
                let id = window.id();
                let scale = gpu.scale_factor;
                let arena = super::arena_for::<A>();
                let mut state = WindowState::new(key, window, Some(gpu), scale, arena);
                state.access = Some(access);
                state.gpu_options = options;
                state.click_through = config.click_through;
                state.request_redraw();
                self.windows.insert(id, state);
                self.app.on_window_change(key, WindowChange::Opened);
                self.request_redraw_other_windows();
            }
            Err(err) => {
                self.open_failed(key, &format!("could not draw in a new window: {err}"));
            }
        }
    }

    fn open_failed(&mut self, key: WindowKey, why: &str) {
        eprintln!("eayui: {why}");
        let change = WindowChange::OpenFailed(why.into());
        self.app.on_window_change(key, change);
        self.app.on_window_closed(key);
        self.request_redraw_other_windows();
    }

    /// Shows a file dialog that belongs to the window in use.
    pub(super) fn open_file_dialog(
        &self,
        req: super::FileDialogRequest,
        done: Box<dyn FnOnce(super::FileDialogResult) + Send>,
    ) {
        #[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
        {
            let windows = || self.windows.values();
            let parent = windows()
                .find(|win| win.window.has_focus())
                .or_else(|| windows().find(|win| win.key.is_main()));
            if let Some(win) = parent {
                super::file_dialog::show_native_dialog(req, win.window.clone(), done);
            }
        }
        #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
        {
            let _ = req;
            done(super::FileDialogResult::Error(
                "File dialogs are not supported on this platform".into(),
            ));
        }
    }

    /// Handles a click on the OS close button, and Cmd+Q on macOS: closes the window unless the
    /// app refuses in [`EayApp::on_close_requested`].
    pub(super) fn handle_close_requested(&mut self, event_loop: &ActiveEventLoop, id: WindowId) {
        #[cfg(feature = "devtools")]
        if self.close_panel_of(id) {
            return;
        }
        let Some(key) = self.windows.get(&id).map(|win| win.key) else {
            return;
        };
        if event_loop.exiting() {
            return;
        }
        if self.app.on_close_requested(key) {
            self.close_window_by_key(event_loop, key);
        } else {
            self.request_redraw_other_windows();
        }
    }

    /// Closes a window by its [`WindowKey`]. Closing the main window exits the app;
    /// closing a secondary window drops its `WindowState` (releasing GPU resources).
    pub(super) fn close_window_by_key(&mut self, event_loop: &ActiveEventLoop, key: WindowKey) {
        if key.is_main() {
            #[cfg(target_os = "macos")]
            super::quit::allow();
            event_loop.exit();
            return;
        }
        let target_id = self
            .windows
            .iter()
            .find_map(|(&id, state)| (state.key == key).then_some(id));
        if let Some(id) = target_id {
            if let Some(mut state) = self.windows.remove(&id) {
                super::deliver::parts(&mut self.app, state.arena.close_parts());
                close(state);
            }
            self.app.on_window_closed(key);
            self.request_redraw_other_windows();
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn window_key_main_and_unique_secondary_keys() {
        assert!(WindowKey::MAIN.is_main());
        let a = WindowKey::next();
        let b = WindowKey::next();
        assert!(!a.is_main());
        assert!(!b.is_main());
        assert_ne!(a, b);
        assert_ne!(a, WindowKey::MAIN);
    }
}
