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
mod harness_windows;
mod input_state;
mod input_state_keys;
#[cfg(target_os = "ios")]
mod ios;
mod keep;
#[cfg(any(target_os = "android", test))]
mod keyboard_view;
mod late_font;
mod monitor;
#[cfg(not(target_arch = "wasm32"))]
mod overlay;
mod paste;
mod phase;
#[cfg(target_os = "macos")]
mod quit;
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
mod store;
#[cfg(not(target_arch = "wasm32"))]
mod system_glass;
#[cfg(not(target_arch = "wasm32"))]
mod system_motion;
mod task;
mod test_host;
#[cfg(test)]
mod tests;
pub(crate) mod timer;
#[cfg(target_arch = "wasm32")]
mod web_access;
#[cfg(target_arch = "wasm32")]
mod web_ime;
mod window_change;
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
pub use phase::AppPhase;
pub use task::{Panicked, Task};
pub use window_change::WindowChange;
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
use runner::EayWindowRunner;
use std::collections::HashMap;
use winit::event_loop::{ControlFlow, EventLoop};
use winit::keyboard::{ModifiersState, NamedKey};

#[cfg(test)]
pub(super) use runner::{logical_viewport_size, physical_to_logical};

enum UserEvent {
    Redraw,
    Message(Box<dyn std::any::Any + Send>),
    Timer(timer::Alarm),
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
    GpuReady,
    #[cfg(target_arch = "wasm32")]
    WebContextLost,
    #[cfg(target_arch = "wasm32")]
    WebContextRestored,
    #[cfg(target_arch = "wasm32")]
    GpuDeviceLost,
    #[cfg(target_arch = "wasm32")]
    ViewportResized(f64, f64),
    /// The page got or lost the focus.
    #[cfg(target_arch = "wasm32")]
    PageFocus,
    /// Files or a picture arrived from the clipboard, with the text beside them.
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    Pasted(winit::window::WindowId, Vec<DroppedFile>, String),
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

    /// A name for the state of this app, such as `"com.acme.notes"`, to find it as it was at the
    /// next start. `None` keeps nothing.
    ///
    /// Kept are what [`Self::save_state`] returns, the parts of the view that call
    /// [`UiArena::keep_state`], and on the desktop the size and position of the main window. A
    /// window that cannot be resized keeps its size from [`Self::window`], and one with a position
    /// there keeps that.
    ///
    /// It is saved when the app ends, before [`Self::on_exit`], and when it goes to
    /// [`AppPhase::Background`], after [`Self::on_phase_changed`]. A crash loses what came since.
    ///
    /// | | Place |
    /// |---|---|
    /// | macOS, iOS | `~/Library/Application Support/<id>/state` |
    /// | Windows | `%LOCALAPPDATA%\\<id>\\state` |
    /// | Linux | `$XDG_STATE_HOME/<id>/state`, or in `~/.local/state` |
    /// | Android | the internal storage of the app |
    /// | Web | `localStorage` of the site |
    fn state_id(&self) -> Option<&str> {
        None
    }

    /// What the app itself keeps, as text of your choice, such as the open page. Needs
    /// [`Self::state_id`]. Leave out passwords: the text is stored as it is.
    ///
    /// With the `dev-state` feature it also survives restarts during development, by
    /// `cargo xtask dev` and by page reloads on the web. It is then called after each frame, so
    /// keep it cheap. `None` saves nothing.
    fn save_state(&self) -> Option<String> {
        None
    }

    /// Restores what [`Self::save_state`] returned, once, before [`Self::on_start`].
    ///
    /// The text may come from an older version of the code: ignore what cannot be read. If this
    /// panics, the next start is one without the state.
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

    /// Dispatched on `Cmd/Ctrl + V` when the clipboard holds files or a picture, also while a
    /// text field is focused. Return `true` when the app took them, for example as attachments
    /// of a message. After `false` the text beside them is pasted, such as the names of the files.
    ///
    /// A copied picture, such as a screenshot, arrives as `image.png` without a path, and only
    /// when there is no text beside it. Works on macOS, Windows, Linux and the web, not on phones.
    /// While no text field is focused, browsers give only pictures and ask the user first.
    fn on_paste_files(&mut self, _files: Vec<DroppedFile>) -> bool {
        false
    }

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

    /// The user wants to close `window`. Return `false` to keep it open, for example to ask about
    /// unsaved changes first; [`AppHandle::close_window`] closes it later without asking again.
    ///
    /// ```ignore
    /// fn on_close_requested(&mut self, _window: WindowKey) -> bool {
    ///     self.ask_to_save = self.unsaved; // `view` shows a dialog
    ///     !self.unsaved
    /// }
    /// // in `update`, for the "Discard" button of that dialog:
    /// Msg::Discard => self.handle.close_window(WindowKey::MAIN),
    /// ```
    ///
    /// Closing [`WindowKey::MAIN`] ends the app, whatever other windows are open. On macOS the
    /// quit command (Cmd+Q, the Dock, logging out) asks for it too, and refusing stops a logout.
    ///
    /// Never called on the web, iOS and Android, where nothing can be refused, nor by Windows
    /// and Linux when the user logs out or shuts down.
    fn on_close_requested(&mut self, _window: WindowKey) -> bool {
        true
    }

    /// The app ends: the last call it gets. Do the work here directly, because messages and
    /// background work no longer arrive. Code after [`run_app`] is no replacement, as Cmd+Q on
    /// macOS never returns from there.
    ///
    /// Reliable on Windows, macOS and Linux, except when the system or the user kills the app,
    /// which includes logging out of Windows and Linux. The web calls it when the page is left
    /// for good and iOS and Android when they end the app in an orderly way. None of the three
    /// promises that, so save at [`AppPhase::Background`] there, see [`Self::on_phase_changed`].
    fn on_exit(&mut self) {}

    /// The user turned to the app or away from it. [`AppPhase`] lists what causes each phase on
    /// each system. An app starts as [`AppPhase::Active`], which is not reported.
    ///
    /// Pause what only makes sense while someone watches, and refresh old data when the app is
    /// back. No frames are drawn in [`AppPhase::Background`], so [`Self::view`] and
    /// [`Self::on_frame`] rest too; messages and background work go on.
    ///
    /// iOS and Android may end an app in the background without another word, and stop it as soon
    /// as this returns: save here directly, not on another thread. On the web a page that is left
    /// for good gets only [`Self::on_exit`].
    fn on_phase_changed(&mut self, _phase: AppPhase) {}

    /// iOS or Android is short of memory and may end the app. Drop what can be loaded again.
    /// eayui has emptied its own text and glyph caches, and image textures nobody can see.
    fn on_low_memory(&mut self) {}

    /// A window opened or could not open, got or lost the focus, has another size or was moved.
    ///
    /// The windows are drawn again as after [`Self::update`], with two exceptions. After
    /// [`WindowChange::Resized`] it is only the window itself, and after [`WindowChange::Moved`]
    /// none: call [`AppHandle::request_redraw`] if the view shows the position.
    fn on_window_change(&mut self, _window: WindowKey, _change: WindowChange) {}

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
        let kept = keep::Kept::open(&mut app);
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
            phase: None,
            alarms: Default::default(),
            kept,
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
    let kept = keep::Kept::open(&mut app);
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
        phase: None,
        alarms: Default::default(),
        kept,
        #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
        drag_out: Default::default(),
        #[cfg(feature = "dev-state")]
        dev_state,
        startup_error: None,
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
