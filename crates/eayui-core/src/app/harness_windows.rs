//! The windows of a [`TestHarness`]: opening, closing, and what happens to them.

use super::input_state::WindowInput;
use super::{AppPhase, EayApp, TestHarness, WindowChange, WindowKey};
use crate::element::UiArena;

impl<A: EayApp> TestHarness<A> {
    /// Does to window `key` what `change` says, tells the app, and draws the main window and this
    /// one again: gives them another size, sets [`UiArena::window_focused`], or takes a window away
    /// that could not open. Changes one window only, so tell the other one that it lost the focus.
    pub fn change_window(&mut self, key: WindowKey, change: WindowChange) {
        let Some(win) = self.windows.iter_mut().find(|win| win.key == key) else {
            return;
        };
        match change {
            WindowChange::Focused(focused) => win.arena.window_focused = focused,
            WindowChange::Resized { width, height } => {
                win.arena.viewport_width = width;
                win.arena.viewport_height = height;
            }
            _ => {}
        }
        let failed = matches!(change, WindowChange::OpenFailed(_));
        self.app.on_window_change(key, change);
        if failed {
            self.close_window(key);
        }
        self.run_messages();
        self.render();
        if !key.is_main() {
            self.render_window(key);
        }
    }

    /// Opens a secondary window, renders it once, and returns its [`WindowKey`]. The app hears
    /// [`WindowChange::Opened`], which it does not for the main window.
    pub fn open_window(&mut self) -> WindowKey {
        let id = self.next_window_id;
        self.next_window_id += 1;
        let key = WindowKey::from_raw(id);
        let arena = UiArena {
            viewport_width: self.width,
            viewport_height: self.height,
            ..UiArena::default()
        };
        self.windows.push(WindowInput::new(key, arena));
        self.app.on_window_change(key, WindowChange::Opened);
        self.render_window(key);
        key
    }

    /// Asks to close window `key`, as its close button does, or the quit command for
    /// [`WindowKey::MAIN`]. Returns whether [`EayApp::on_close_requested`] agreed; the window is
    /// closed then, see [`Self::close_window`].
    pub fn request_close(&mut self, key: WindowKey) -> bool {
        if self.exited || !self.windows.iter().any(|w| w.key == key) {
            return false;
        }
        let agreed = self.app.on_close_requested(key);
        if agreed {
            self.close_window(key);
        }
        for win in &mut self.windows {
            win.dirty = true;
        }
        self.run_messages();
        self.render();
        agreed
    }

    /// Tells the app that the user turned to it or away from it, see
    /// [`EayApp::on_phase_changed`].
    pub fn set_phase(&mut self, phase: AppPhase) {
        self.app.on_phase_changed(phase);
        self.run_messages();
        self.render();
    }

    /// Tells the app that memory is short, see [`EayApp::on_low_memory`].
    pub fn low_memory(&mut self) {
        self.app.on_low_memory();
        self.run_messages();
        self.render();
    }

    /// Whether the main window was closed and [`EayApp::on_exit`] has run.
    #[must_use]
    pub fn exited(&self) -> bool {
        self.exited
    }

    /// Closes a secondary window and notifies [`EayApp::on_window_closed`], without asking.
    /// Closing [`WindowKey::MAIN`] ends the app with [`EayApp::on_exit`]; its last frame stays
    /// readable.
    pub fn close_window(&mut self, key: WindowKey) {
        if key.is_main() {
            if !std::mem::replace(&mut self.exited, true) {
                for win in &mut self.windows {
                    super::deliver::parts(&mut self.app, win.arena.close_parts());
                }
                self.app.on_exit();
            }
            return;
        }
        if let Some(pos) = self.windows.iter().position(|w| w.key == key) {
            let mut win = self.windows.remove(pos);
            super::deliver::parts(&mut self.app, win.arena.close_parts());
            self.app.on_window_closed(key);
            self.run_messages();
        }
    }

    /// Returns `true` if window `key` has been marked dirty since its last render.
    #[must_use]
    pub fn window_dirty(&self, key: WindowKey) -> bool {
        self.windows
            .iter()
            .find(|w| w.key == key)
            .is_some_and(|w| w.dirty)
    }
}
