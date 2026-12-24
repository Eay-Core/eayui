#[cfg(any(target_arch = "wasm32", test))]
mod access_dom;
#[cfg(not(target_arch = "wasm32"))]
mod access_runner;
mod access_tree;
mod access_tree_edit;
#[cfg(target_os = "android")]
mod android;
mod clipboard;
#[cfg(not(any(target_arch = "wasm32", target_os = "ios", target_os = "android")))]
mod clipboard_desktop;
#[cfg(target_os = "linux")]
mod clipboard_linux;
#[cfg(target_arch = "wasm32")]
mod clipboard_web;
mod deliver;
#[cfg(feature = "dev-state")]
mod dev_state;
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
mod drag_out;
#[cfg(not(target_arch = "wasm32"))]
mod drag_pointer;
mod file_dialog;
mod file_drop;
mod frame_pacer;
pub(crate) mod gpu;
mod gpu_backdrop;
mod gpu_backdrop_parts;
mod gpu_effects;
mod gpu_glass;
mod handle;
mod harness;
mod input_state;
mod input_state_keys;
#[cfg(target_os = "ios")]
mod ios;
#[cfg(any(target_os = "android", test))]
mod keyboard_view;
mod late_font;
mod monitor;
#[cfg(not(target_arch = "wasm32"))]
mod overlay;
mod runner;
mod runner_adjust;
#[cfg(feature = "devtools")]
mod runner_devtools;
mod runner_ime;
mod runner_input;
mod runner_render;
mod runner_touch;
#[cfg(target_arch = "wasm32")]
mod runner_wasm;
#[cfg(not(target_arch = "wasm32"))]
mod system_glass;
#[cfg(not(target_arch = "wasm32"))]
mod system_motion;
mod test_host;
#[cfg(test)]
mod tests;
#[cfg(target_arch = "wasm32")]
mod web_access;
#[cfg(target_arch = "wasm32")]
mod web_ime;
mod window_config;
mod window_state;

/// Soft keyboard, safe area and clipboard of the phone this build is for.
#[cfg(target_os = "android")]
use android as mobile;
#[cfg(target_os = "ios")]
use ios as mobile;

#[cfg(target_os = "android")]
pub use android::run_android_app;
pub use clipboard::{ClipboardContent, ClipboardData, ClipboardError, ClipboardFormat};
pub use file_dialog::{FileDialogKind, FileDialogRequest, FileDialogResult, FileFilter};
pub use file_drop::DroppedFile;
#[cfg(target_arch = "wasm32")]
pub use handle::spawn_local;
pub use handle::{AppHandle, spawn};
pub use harness::TestHarness;
pub use input_state::{InputEvent, InputOutcome, PointerButton, TouchPhaseKind};
pub use monitor::Monitor;
pub use window_config::{
    ClickThrough, DEFAULT_WINDOW_HEIGHT, DEFAULT_WINDOW_WIDTH, WindowConfig, WindowIcon,
    WindowLevel,
};
pub use window_state::WindowKey;

use crate::element::{DragOutcome, DropEvent, Message, NodeId, UiArena};
#[cfg(doc)]
use crate::error::EayError;
use crate::error::Result;
use crate::text::{FontRegistry, TextEngine};
use crate::theme::EayTheme;
#[cfg(target_arch = "wasm32")]
use gpu::GpuContext;
use runner::EayWindowRunner;
use std::collections::HashMap;
#[cfg(target_arch = "wasm32")]
use std::sync::Arc;
use winit::event_loop::{ControlFlow, EventLoop};
use winit::keyboard::{ModifiersState, NamedKey};
#[cfg(target_arch = "wasm32")]
use winit::window::Window;

#[cfg(test)]
pub(super) use runner::{logical_viewport_size, physical_to_logical};

enum UserEvent {
    Redraw,
    Message(Box<dyn std::any::Any + Send>),
    LoadFont(&'static str, Vec<u8>),
    #[cfg(not(target_arch = "wasm32"))]
    OpenWindow {
        key: WindowKey,
        config: WindowConfig,
    },
    #[cfg(not(target_arch = "wasm32"))]
    OpenFileDialog {
        req: FileDialogRequest,
        done: Box<dyn FnOnce(FileDialogResult) + Send>,
    },
    #[cfg(not(target_arch = "wasm32"))]
    CloseWindow(WindowKey),
    #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
    DragOutEnded(DragOutcome),
    #[cfg(not(target_arch = "wasm32"))]
    SetClickThrough(WindowKey, ClickThrough),
    #[cfg(not(target_arch = "wasm32"))]
    RefreshMonitors,
    #[cfg(not(target_arch = "wasm32"))]
    Access(accesskit_winit::Event),
    #[cfg(not(target_arch = "wasm32"))]
    DeviceLost(winit::window::WindowId),
    #[cfg(any(target_os = "ios", target_os = "android"))]
    Keyboard(mobile::KeyboardEvent),
    #[cfg(target_arch = "wasm32")]
    FileHover(Option<(f32, f32)>),
    #[cfg(target_arch = "wasm32")]
    FilesLanded(u32, (f32, f32)),
    #[cfg(target_arch = "wasm32")]
    FileDropped(u32, DroppedFile, (f32, f32)),
    #[cfg(target_arch = "wasm32")]
    GpuReady(Result<(Arc<Window>, GpuContext)>),
    #[cfg(target_arch = "wasm32")]
    WebContextLost,
    #[cfg(target_arch = "wasm32")]
    WebContextRestored,
    #[cfg(target_arch = "wasm32")]
    GpuDeviceLost,
    #[cfg(target_arch = "wasm32")]
    ViewportResized(f64, f64),
    #[cfg(target_arch = "wasm32")]
    ClipboardPaste(String),
    /// Result of an explicit `navigator.clipboard.readText()` on Cmd/Ctrl+V (`None` on failure).
    #[cfg(target_arch = "wasm32")]
    ClipboardRead(Option<String>),
    /// A screen reader activated or focused a mirrored control.
    #[cfg(target_arch = "wasm32")]
    WebAccess(accesskit::NodeId, crate::AccessRequest),
    #[cfg(target_arch = "wasm32")]
    WebIme(winit::event::Ime),
    #[cfg(target_arch = "wasm32")]
    WebTextInput(String),
    #[cfg(target_arch = "wasm32")]
    WebNamedKey(winit::keyboard::NamedKey, winit::keyboard::ModifiersState),
    #[cfg(target_arch = "wasm32")]
    WebShortcut(char, winit::keyboard::ModifiersState),
}

#[cfg(not(target_arch = "wasm32"))]
impl From<accesskit_winit::Event> for UserEvent {
    fn from(event: accesskit_winit::Event) -> Self {
        Self::Access(event)
    }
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

    /// Initial window configuration (size, constraints, decorations, transparency, icon).
    ///
    /// Defaults to a `1120 × 740` resizable window with OS decorations and the
    /// title returned by [`Self::title`]. Desktop-only fields are ignored on WASM.
    fn window(&self) -> WindowConfig {
        WindowConfig::default()
    }

    /// The connected monitors: once before the first call of [`Self::window`], and after
    /// [`AppHandle::refresh_monitors`]. Not called on the web.
    fn on_monitors(&mut self, _monitors: &[Monitor]) {}

    /// Active design theme used to style the frame.
    fn theme(&self) -> &EayTheme;

    /// The message type this app receives from its nodes. Use `()` for an app
    /// that attaches no messages.
    type Msg: Message;

    /// Called once when the event loop starts, with a cloneable, thread-safe
    /// [`AppHandle`] for waking the UI or dispatching messages from background work.
    fn on_start(&mut self, _handle: AppHandle) {}

    /// The state to keep when the app restarts during development, as text of your choice.
    ///
    /// Used only with the `dev-state` feature, by `cargo xtask dev` and by page reloads on the
    /// web. Called after each frame, so keep it cheap. `None` saves nothing.
    fn save_state(&self) -> Option<String> {
        None
    }

    /// Restores what [`Self::save_state`] returned, once, before [`Self::on_start`].
    ///
    /// The text may come from an older version of the code: ignore what cannot be read.
    fn restore_state(&mut self, _state: &str) {}

    /// Called once before the first frame to register app font files.
    ///
    /// Use [`FontRegistry::register`] with bytes from `include_bytes!` (or a file
    /// read on native), then select the family with [`crate::FontFamily::Named`] or
    /// [`crate::FontTokens::ui_family`]. Returning an error stops the app from starting.
    /// Large fonts can follow later with [`AppHandle::load_font`].
    fn register_fonts(&self, _fonts: &mut FontRegistry<'_>) -> Result<()> {
        Ok(())
    }

    /// Dispatched when a node carrying a message (see [`UiArena::message`]) is
    /// activated by click, keyboard, or right-click.
    fn update(&mut self, _msg: Self::Msg) {}

    /// Dispatched on pointer press and drag over a node carrying a message
    /// (see [`crate::DivBuilder::on_drag`]).
    ///
    /// `ratio_x` and `ratio_y` are normalized `[0.0, 1.0]` positions within the target node's bounds.
    fn on_drag(&mut self, _msg: Self::Msg, _ratio_x: f32, _ratio_y: f32) {}

    /// Dispatched when the pointer button is released after dragging a node
    /// carrying a message, just after [`Self::on_drop`] when there was a drop.
    fn on_drag_end(&mut self, _msg: Self::Msg) {}

    /// Dispatched on release after a drag from a node carrying a message.
    ///
    /// `drop.source` is the dragged node's message and `drop.target` the
    /// message of the [`crate::DivBuilder::drop_target`] under the pointer, if
    /// it has one. [`crate::DragSession::is_dragging`] tells a real drag from a click.
    fn on_drop(&mut self, _drop: DropEvent<Self::Msg>) {}

    /// Dispatched when text characters are typed into the focused window.
    fn on_text_input(&mut self, _text: &str) {}

    /// Dispatched on named key presses (arrows, Enter, Escape, shortcuts).
    fn on_key_named(&mut self, _key: NamedKey, _modifiers: ModifiersState) {}

    /// Dispatched for the Android Back button or gesture. Return `true` after using it, for
    /// example to close a menu or to return to the previous page. On `false`, the default, the
    /// app goes to the background. An open modal closes first, without this call.
    fn on_back(&mut self) -> bool {
        false
    }

    /// Dispatched for character key shortcuts (e.g. `Ctrl+S`, `Cmd+K`, `Ctrl+Shift+P`)
    /// not consumed by a focused text field or [`UiArena::on_shortcut`] (#174).
    /// `key` is the lowercase ASCII key (with physical-key fallback for non-Latin layouts).
    fn on_key_char(&mut self, _key: &str, _modifiers: ModifiersState) {}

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

    /// Dispatched once per file dropped onto the window, from the OS file manager (native)
    /// or the browser (web). `pos` is the pointer position in logical pixels relative to the
    /// window.
    fn on_file_drop(&mut self, _file: DroppedFile, _pos: (f32, f32)) {}

    /// Like [`Self::on_file_drop`], with the drop area that received the file: the
    /// `Dropzone::zone` id (the id of its browse action when none is set), or a name given to
    /// [`UiArena::file_zone`]. `None` means outside every area. Implement this one instead when a window has more than one area.
    fn on_file_drop_in(&mut self, _zone: Option<u64>, file: DroppedFile, pos: (f32, f32)) {
        self.on_file_drop(file, pos);
    }

    /// Dispatched when the user finished dragging a node out of the window, see
    /// [`UiArena::drag_out`]. `source` is the message given there.
    fn on_drag_out(&mut self, _source: Self::Msg, _outcome: DragOutcome) {}

    /// Duration in seconds for automatic theme transitions (`0.0` = instant).
    fn theme_transition_secs(&self) -> f32 {
        0.26
    }

    /// Whether the engine may skip [`Self::view`] on frames triggered only by
    /// animation progress (scroll damping, FLIP layout animations, micro-press,
    /// and node-bound springs) and re-emit from the retained tree.
    ///
    /// Return `false` to opt out if your `view` depends on per-frame values.
    fn allow_animation_only_frames(&self) -> bool {
        true
    }

    /// Called right before [`Self::view`] each frame with the smoothly interpolated
    /// theme (when the app switches palettes or radius presets).
    fn on_frame(&mut self, _arena: &mut UiArena, _animated_theme: &EayTheme) {}

    /// Builds the declarative UI tree for the current frame and returns the root [`NodeId`].
    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId;

    /// Builds the UI tree for a specific window.
    ///
    /// Single-window apps only need to implement [`Self::view`]; multi-window apps
    /// override this method and branch on `window` ([`WindowKey::MAIN`] vs. keys
    /// returned by [`AppHandle::open_window`]).
    fn view_for_window(&self, _window: WindowKey, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        self.view(arena, theme)
    }

    /// Called when a secondary window is closed by the user or via [`AppHandle::close_window`].
    fn on_window_closed(&mut self, _window: WindowKey) {}
}

/// A fresh arena that knows which message type `A` receives.
fn arena_for<A: EayApp>() -> UiArena {
    let mut arena = UiArena::default();
    arena.expect_message_type::<A::Msg>();
    arena
}

/// Initializes the window, `wgpu` surface, and event loop for `app`.
///
/// Android starts an app differently: use `run_android_app` there.
///
/// # Errors
/// Returns [`EayError`] if the event loop, window, or GPU device cannot be created.
pub fn run_app<A: EayApp + 'static>(app: A) -> Result<()> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        run_native(EventLoop::<UserEvent>::with_user_event().build()?, app)
    }
    #[cfg(target_arch = "wasm32")]
    {
        use winit::platform::web::EventLoopExtWebSys;
        let mut app = app;
        let event_loop = EventLoop::<UserEvent>::with_user_event().build()?;
        event_loop.set_control_flow(ControlFlow::Wait);
        let proxy = event_loop.create_proxy();
        #[cfg(feature = "dev-state")]
        let dev_state = {
            let mut state = dev_state::DevState::open();
            state.restore(&mut app);
            state
        };
        app.on_start(AppHandle::new(proxy.clone()));
        let mut text_engine = TextEngine::new();
        app.register_fonts(&mut FontRegistry::new(&mut text_engine))?;
        let runner = EayWindowRunner {
            app,
            proxy: Some(proxy),
            web_ime: None,
            web_access: None,
            #[cfg(target_arch = "wasm32")]
            landed_zones: Default::default(),
            text_engine,
            windows: HashMap::new(),
            modifiers: ModifiersState::default(),
            clipboard_text: String::new(),
            other_windows_dirty: false,
            #[cfg(feature = "dev-state")]
            dev_state,
            startup_error: None,
        };
        event_loop.spawn_app(runner);
        Ok(())
    }
}

/// Runs `app` on a native event loop until it exits.
#[cfg(not(target_arch = "wasm32"))]
fn run_native<A: EayApp + 'static>(event_loop: EventLoop<UserEvent>, mut app: A) -> Result<()> {
    event_loop.set_control_flow(ControlFlow::Wait);
    #[cfg(feature = "dev-state")]
    let dev_state = {
        let mut state = dev_state::DevState::open();
        state.restore(&mut app);
        state
    };
    let handle = AppHandle::new(event_loop.create_proxy());
    let access_proxy = event_loop.create_proxy();
    app.on_start(handle);
    let mut text_engine = TextEngine::new();
    app.register_fonts(&mut FontRegistry::new(&mut text_engine))?;
    let mut runner = EayWindowRunner {
        app,
        access_proxy,
        text_engine,
        windows: HashMap::new(),
        modifiers: ModifiersState::default(),
        clipboard_text: String::new(),
        other_windows_dirty: false,
        #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
        drag_out: Default::default(),
        #[cfg(feature = "dev-state")]
        dev_state,
        startup_error: None,
        follow_at: None,
    };
    #[cfg(target_os = "linux")]
    clipboard_desktop::release_at_exit();
    let outcome = event_loop.run_app(&mut runner);
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    clipboard::close();
    outcome?;
    if let Some(err) = runner.startup_error {
        return Err(err);
    }
    Ok(())
}
