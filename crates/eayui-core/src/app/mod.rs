mod gpu;
mod gpu_effects;
mod runner;
#[cfg(target_arch = "wasm32")]
mod runner_wasm;
#[cfg(test)]
mod tests;

use crate::element::{ActionId, NodeId, UiArena};
#[cfg(doc)]
use crate::error::EayError;
use crate::error::Result;
use crate::renderer::FrameDrawList;
use crate::text::TextEngine;
use crate::theme::EayTheme;
#[cfg(target_arch = "wasm32")]
use gpu::GpuContext;
use runner::EayWindowRunner;
#[cfg(target_arch = "wasm32")]
use std::sync::Arc;
use winit::event_loop::{ControlFlow, EventLoop};
use winit::keyboard::{ModifiersState, NamedKey};
#[cfg(target_arch = "wasm32")]
use winit::window::Window;

#[cfg(test)]
pub(super) use runner::{logical_viewport_size, physical_to_logical};

#[cfg(target_arch = "wasm32")]
enum UserEvent {
    GpuReady(Result<(Arc<Window>, GpuContext)>),
    ViewportResized(f64, f64),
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

    /// Dispatched when the pointer button is released after dragging a node with [`crate::DivBuilder::on_drag`].
    fn on_drag_end(&mut self, _action_id: ActionId) {}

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
