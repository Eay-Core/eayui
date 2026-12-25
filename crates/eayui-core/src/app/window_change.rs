//! Tells the app what happens to its windows (#313).

use super::EayApp;
use super::runner::EayWindowRunner;
use super::window_state::{WindowState, surface_size};
#[cfg(doc)]
use super::{AppHandle, WindowConfig, WindowKey};
#[cfg(doc)]
use crate::element::UiArena;
use winit::event::WindowEvent;
use winit::window::WindowId;

/// What happened to a window, see [`EayApp::on_window_change`].
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum WindowChange {
    /// The window is there. Its first frame follows.
    Opened,
    /// A window from [`AppHandle::open_window`] could not be made, and why. Then
    /// [`EayApp::on_window_closed`] follows, as for every window that is gone. If the main window
    /// fails, [`crate::run_app`] returns the error instead.
    OpenFailed(String),
    /// The window got or lost the keyboard focus. Views read it from [`UiArena::window_focused`].
    Focused(bool),
    /// The content of the window has another size, in logical pixels. The first size comes this
    /// way too. A minimised window keeps its size.
    Resized {
        /// Width of the content.
        width: f32,
        /// Height of the content.
        height: f32,
    },
    /// The top left corner of the window, with its title bar, is somewhere else on the desktop, in
    /// the logical pixels of [`WindowConfig::position`]. Only on macOS, Windows and X11, and not
    /// told when the window opens.
    Moved {
        /// From the left edge of the main monitor.
        x: f64,
        /// From its top edge.
        y: f64,
    },
}

impl WindowState {
    /// Whether the app knows this window. The inspector has some of its own.
    fn of_app(&self) -> bool {
        #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
        return self.inspects.is_none();
        #[cfg(not(all(feature = "devtools", not(target_arch = "wasm32"))))]
        return true;
    }

    fn has_keys(&self) -> bool {
        // The canvas loses the focus to a hidden field while the user types, the page does not.
        #[cfg(target_arch = "wasm32")]
        return web_sys::window()
            .and_then(|window| window.document()?.has_focus().ok())
            .unwrap_or(true);
        #[cfg(not(target_arch = "wasm32"))]
        return self.focused();
    }
}

impl<A: EayApp> EayWindowRunner<A> {
    /// Passes on that the window `id` has another size or position.
    pub(super) fn tell_change(&mut self, id: WindowId, event: &WindowEvent) {
        let Some(win) = self.windows.get(&id).filter(|win| win.of_app()) else {
            return;
        };
        let scale = win.window.scale_factor();
        let change = match event {
            WindowEvent::Resized(size) if size.width > 0 && size.height > 0 => {
                let size = surface_size(&win.window).to_logical(scale);
                WindowChange::Resized {
                    width: size.width,
                    height: size.height,
                }
            }
            // Windows puts a minimised window far outside of the desktop.
            WindowEvent::Moved(at) if win.window.is_minimized() != Some(true) => {
                let at = at.to_logical(scale);
                WindowChange::Moved { x: at.x, y: at.y }
            }
            _ => return,
        };
        self.app.on_window_change(win.key, change);
    }

    /// Tells which windows lost the focus, then which one got it.
    pub(super) fn sync_focus(&mut self) {
        let mut any = false;
        for focused in [false, true] {
            for win in self.windows.values_mut() {
                if win.arena.window_focused != focused && win.has_keys() == focused {
                    win.arena.window_focused = focused;
                    any = true;
                    if win.of_app() {
                        self.app
                            .on_window_change(win.key, WindowChange::Focused(focused));
                    }
                }
            }
        }
        if any {
            self.request_redraw_other_windows();
        }
    }
}
