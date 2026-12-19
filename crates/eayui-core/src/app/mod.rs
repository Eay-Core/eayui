mod deliver;
mod frame_pacer;
mod gpu;
mod gpu_backdrop;
mod gpu_backdrop_parts;
mod gpu_effects;
mod gpu_glass;
mod runner;
mod runner_input;
#[cfg(target_arch = "wasm32")]
mod runner_wasm;
#[cfg(test)]
mod tests;

use crate::element::{ActionId, CursorStyle, DropEvent, Message, NodeId, UiArena};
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
    ClipboardPaste(String),
    /// Result of an explicit `navigator.clipboard.readText()` on Cmd/Ctrl+V ("" on failure).
    ClipboardRead(String),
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

    /// The message type this app receives from its nodes. Use `()` for an app
    /// that attaches no messages.
    type Msg: Message;

    /// Dispatched when a node carrying a message (see [`UiArena::message`]) is
    /// activated by click, keyboard, or right-click.
    fn update(&mut self, _msg: Self::Msg) {}

    /// Dispatched when a clickable node with a plain numeric [`ActionId`] is
    /// activated. Nodes carrying a message go to [`Self::update`] instead.
    fn on_action(&mut self, _action_id: ActionId) {}

    /// [`Self::on_drag`] for a dragged node that carries a message.
    fn on_drag_msg(&mut self, _msg: Self::Msg, _ratio_x: f32, _ratio_y: f32) {}

    /// [`Self::on_drag_end`] for a dragged node that carries a message.
    fn on_drag_end_msg(&mut self, _msg: Self::Msg) {}

    /// [`Self::on_drop`] for a dragged node that carries a message; the drop
    /// target's message is resolved too.
    fn on_drop_msg(&mut self, _drop: DropEvent<Self::Msg>) {}

    /// Dispatched on pointer press and drag over a node with [`crate::DivBuilder::on_drag`].
    ///
    /// `ratio_x` and `ratio_y` are normalized `[0.0, 1.0]` positions within the target node's bounds.
    fn on_drag(&mut self, _action_id: ActionId, _ratio_x: f32, _ratio_y: f32) {}

    /// Dispatched when the pointer button is released after dragging a node with [`crate::DivBuilder::on_drag`].
    fn on_drag_end(&mut self, _action_id: ActionId) {}

    /// Dispatched on release after a drag, just before [`Self::on_drag_end`].
    ///
    /// `drop.target` is the [`crate::DivBuilder::drop_target`] under the pointer,
    /// and [`crate::DragSession::is_dragging`] tells a real drag from a click.
    fn on_drop(&mut self, _drop: crate::DragSession) {}

    /// Dispatched when text characters are typed into the focused window.
    fn on_text_input(&mut self, _text: &str) {}

    /// Dispatched on named key presses (arrows, Enter, Escape, shortcuts).
    fn on_key_named(&mut self, _key: NamedKey, _modifiers: ModifiersState) {}

    /// Dispatched on `Cmd/Ctrl + A` to select all text in the active input/editor.
    fn on_select_all(&mut self) {}

    /// Dispatched on `Cmd/Ctrl + C`; return `Some(text)` to copy to the clipboard.
    fn on_copy(&mut self) -> Option<String> {
        None
    }

    /// Dispatched on `Cmd/Ctrl + X`; return `Some(text)` to cut to the clipboard.
    fn on_cut(&mut self) -> Option<String> {
        None
    }

    /// Dispatched on `Cmd/Ctrl + V` or browser `paste` event with the pasted text.
    fn on_paste(&mut self, _text: &str) {}

    /// Dispatched on `Cmd/Ctrl + Z` (`redo = false`) and `Cmd/Ctrl + Shift + Z` /
    /// `Ctrl + Y` (`redo = true`) when no uncontrolled text field is focused.
    fn on_undo(&mut self, _redo: bool) {}

    /// Dispatched when the user edits a built-in text field; `field` is the id given
    /// to `UiArena::text_field` (or the field's internal key when uncontrolled).
    fn on_field_change(&mut self, _field: u64, _text: &str) {}

    /// Dispatched when Enter submits a built-in text field (single-line fields, or
    /// multi-line ones set to submit on Enter).
    fn on_field_submit(&mut self, _field: u64) {}

    /// Dispatched when a built-in text field gains (`true`) or loses keyboard focus.
    fn on_field_focus(&mut self, _field: u64, _focused: bool) {}

    /// Dispatched with the OS / browser colour scheme (`true` = dark) when the
    /// window opens and whenever the user switches it. Use it to follow the system theme.
    fn on_system_theme(&mut self, _dark: bool) {}

    /// Duration in seconds for automatic theme transitions (`0.0` = instant).
    fn theme_transition_secs(&self) -> f32 {
        0.26
    }

    /// Called right before [`Self::view`] each frame with the smoothly interpolated
    /// theme (when the app switches palettes or radius presets).
    fn on_frame(&mut self, _arena: &mut UiArena, _animated_theme: &EayTheme) {}

    /// Builds the declarative UI tree for the current frame and returns the root [`NodeId`].
    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId;
}

/// A fresh arena that knows which message type `A` receives.
fn arena_for<A: EayApp>() -> UiArena {
    let mut arena = UiArena::default();
    arena.expect_message_type::<A::Msg>();
    arena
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
            arena: arena_for::<A>(),
            text_engine: TextEngine::new(),
            draw_list: FrameDrawList::default(),
            cursor_pos: (0.0, 0.0),
            scale_factor: 1.0,
            modifiers: ModifiersState::default(),
            drag_target: None,
            scrollbar_drag: None,
            auto_field_drag: None,
            touch_scroll: None,
            last_cursor: CursorStyle::Default,
            clipboard_text: String::new(),
            #[cfg(not(target_arch = "wasm32"))]
            last_frame: std::time::Instant::now(),
            pacer: frame_pacer::FramePacer::new(),
            theme_from: None,
            theme_target: None,
            theme_visual: None,
            theme_gen: 0,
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
            arena: arena_for::<A>(),
            text_engine: TextEngine::new(),
            draw_list: FrameDrawList::default(),
            cursor_pos: (0.0, 0.0),
            scale_factor: 1.0,
            modifiers: ModifiersState::default(),
            drag_target: None,
            scrollbar_drag: None,
            auto_field_drag: None,
            touch_scroll: None,
            last_cursor: CursorStyle::Default,
            clipboard_text: String::new(),
            #[cfg(not(target_arch = "wasm32"))]
            last_frame: std::time::Instant::now(),
            #[cfg(target_arch = "wasm32")]
            last_frame_ms: None,
            pacer: frame_pacer::FramePacer::new(),
            theme_from: None,
            theme_target: None,
            theme_visual: None,
            theme_gen: 0,
            startup_error: None,
        };
        event_loop.spawn_app(runner);
        Ok(())
    }
}
