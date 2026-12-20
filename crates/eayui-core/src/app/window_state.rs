use super::frame_pacer::FramePacer;
use super::gpu::GpuContext;
use crate::element::{ActionId, CursorStyle, Rect, ScrollId, UiArena};
use crate::renderer::FrameDrawList;
use crate::theme::EayTheme;
use std::sync::Arc;
use winit::window::Window;

/// Everything the runner keeps for one OS window: its surface, UI tree, input,
/// and animation state. The runner stores these in a map keyed by `WindowId`.
pub(super) struct WindowState {
    pub(super) window: Arc<Window>,
    /// `None` on web until the asynchronous GPU setup finishes.
    pub(super) gpu: Option<GpuContext>,
    pub(super) arena: UiArena,
    pub(super) draw_list: FrameDrawList,
    pub(super) cursor_pos: (f32, f32),
    pub(super) scale_factor: f32,
    pub(super) drag_target: Option<(ActionId, Rect)>,
    /// Auto text field being drag-selected with the pointer.
    pub(super) auto_field_drag: Option<u64>,
    /// `(scroll_id, track, thumb_h, max_scroll_y, grab_offset_y)`.
    pub(super) scrollbar_drag: Option<(ScrollId, Rect, f32, f32, f32)>,
    pub(super) touch_scroll: Option<(u64, f32)>,
    pub(super) last_cursor: CursorStyle,
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) last_frame: std::time::Instant,
    #[cfg(target_arch = "wasm32")]
    pub(super) last_frame_ms: Option<f64>,
    pub(super) pacer: FramePacer,
    pub(super) theme_from: Option<EayTheme>,
    pub(super) theme_target: Option<EayTheme>,
    pub(super) theme_visual: Option<EayTheme>,
    pub(super) theme_gen: u64,
}

impl WindowState {
    /// Creates the state for a freshly created window with its default input and animation state.
    pub(super) fn new(
        window: Arc<Window>,
        gpu: Option<GpuContext>,
        scale_factor: f32,
        arena: UiArena,
    ) -> Self {
        Self {
            window,
            gpu,
            arena,
            draw_list: FrameDrawList::default(),
            cursor_pos: (0.0, 0.0),
            scale_factor,
            drag_target: None,
            auto_field_drag: None,
            scrollbar_drag: None,
            touch_scroll: None,
            last_cursor: CursorStyle::Default,
            #[cfg(not(target_arch = "wasm32"))]
            last_frame: std::time::Instant::now(),
            #[cfg(target_arch = "wasm32")]
            last_frame_ms: None,
            pacer: FramePacer::new(),
            theme_from: None,
            theme_target: None,
            theme_visual: None,
            theme_gen: 0,
        }
    }

    /// Asks the OS to redraw this window.
    pub(super) fn request_redraw(&self) {
        self.window.request_redraw();
    }
}
