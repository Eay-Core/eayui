//! Whether the user sees and uses the app (#308).

use super::EayApp;
use super::runner::EayWindowRunner;
use super::window_state::WindowState;
#[cfg(doc)]
use super::{AppHandle, WindowKey};
use winit::event::WindowEvent;
use winit::window::WindowId;

/// How present the app is for the user, see [`EayApp::on_phase_changed`].
///
/// | | [`Active`](Self::Active) | [`Inactive`](Self::Inactive) | [`Background`](Self::Background) |
/// |---|---|---|---|
/// | macOS | a window has the focus | another app has it | every window is minimised, hidden or fully covered |
/// | Windows | a window has the focus | another app has it | every window is minimised |
/// | Linux | a window has the focus | another app has it | X11 without a compositor: every window is fully covered. Otherwise never |
/// | iOS | in use | app switcher, a call, Control Center | another app or the home screen is shown |
/// | Android | in use | a system dialog or the notifications are open | another app or the home screen is shown |
/// | Web | the page is visible | never | the tab is hidden, or the canvas is scrolled out of view |
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AppPhase {
    /// The user works with the app.
    Active,
    /// The app can be seen, but the user works with something else.
    Inactive,
    /// Nothing of the app can be seen, and it draws no frames.
    Background,
}

const DESKTOP: bool = cfg!(not(any(
    target_os = "ios",
    target_os = "android",
    target_arch = "wasm32"
)));

/// The phase of an app with these windows, each `(hidden, focused)`.
fn phase_of(windows: impl Iterator<Item = (bool, bool)> + Clone) -> AppPhase {
    let hidden = windows.clone().all(|(hidden, _)| hidden);
    let focused = windows.into_iter().any(|(_, focused)| focused);
    // A desktop that closes one window hands the focus to the next before it uncovers it. A phone
    // takes the app off the screen before the focus.
    if hidden && !(DESKTOP && focused) {
        AppPhase::Background
    } else if focused {
        AppPhase::Active
    } else {
        AppPhase::Inactive
    }
}

impl WindowState {
    /// Stops drawing a window that nobody can see, and catches up when it is seen again.
    fn set_hidden(&mut self, hidden: bool) {
        if std::mem::replace(&mut self.hidden, hidden) && !hidden {
            self.request_redraw();
        }
    }

    pub(super) fn focused(&self) -> bool {
        #[cfg(target_os = "ios")]
        return self.in_use;
        // The web moves the focus to a hidden field while the user types.
        #[cfg(not(target_os = "ios"))]
        return cfg!(target_arch = "wasm32") || self.window.has_focus();
    }
}

impl<A: EayApp> EayWindowRunner<A> {
    /// Takes in what `event` says about the window `id` being seen.
    pub(super) fn track_presence(&mut self, id: WindowId, event: &WindowEvent) {
        if let Some(win) = self.windows.get_mut(&id) {
            match event {
                WindowEvent::Occluded(hidden) => win.set_hidden(*hidden),
                // Windows reports a minimised window only as an empty one.
                WindowEvent::Resized(size) if cfg!(target_os = "windows") => {
                    win.set_hidden(size.width == 0 || size.height == 0);
                }
                _ => {}
            }
            #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
            if matches!(event, WindowEvent::Moved(_) | WindowEvent::Resized(_))
                && win.key.is_main()
                && let Some(kept) = &mut self.kept
            {
                kept.look_at(win);
            }
        }
        // The desktop waits until the loop is idle, because the focus leaves one window before it
        // reaches the next. A phone may stop the app as soon as this returns.
        if !DESKTOP {
            self.sync_phase();
        }
    }

    /// The phone or the browser pauses the app, or lets it go on.
    #[cfg(any(target_os = "ios", target_os = "android", target_arch = "wasm32"))]
    pub(super) fn set_running(&mut self, running: bool) {
        for win in self.windows.values_mut() {
            // Android takes the surface away.
            #[cfg(target_os = "android")]
            if !running {
                win.gpu = None;
            }
            // iOS still shows the app, for example behind Control Center. `Occluded` follows if not.
            #[cfg(target_os = "ios")]
            {
                win.in_use = running;
            }
            #[cfg(not(target_os = "ios"))]
            win.set_hidden(!running);
        }
        self.sync_phase();
    }

    /// Tells the app if its phase is another one than before.
    pub(super) fn sync_phase(&mut self) {
        if self.windows.is_empty() {
            return;
        }
        self.sync_focus();
        let phase = phase_of(self.windows.values().map(|win| (win.hidden, win.focused())));
        // The first window opens before it gets the focus.
        if self.phase == Some(phase) || (self.phase.is_none() && phase == AppPhase::Inactive) {
            return;
        }
        if self.phase.replace(phase).is_some() || phase != AppPhase::Active {
            self.app.on_phase_changed(phase);
            if phase == AppPhase::Background {
                self.keep_state();
            }
            self.request_redraw_other_windows();
        }
    }

    /// Frees what can be made again when the phone runs out of memory.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn free_memory(&mut self) {
        self.text_engine.drop_caches();
        for win in self.windows.values_mut().filter(|win| win.hidden) {
            // A visible window would upload them again at once.
            if let Some(gpu) = &mut win.gpu {
                gpu.drop_images();
            }
        }
        self.app.on_low_memory();
        self.request_redraw_other_windows();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_window_in_sight_or_in_use_should_be_enough() {
        let phase = |windows: &[(bool, bool)]| phase_of(windows.iter().copied());
        assert_eq!(phase(&[(false, true)]), AppPhase::Active);
        assert_eq!(phase(&[(false, false), (false, true)]), AppPhase::Active);
        assert_eq!(phase(&[(true, false), (false, false)]), AppPhase::Inactive);
        assert_eq!(phase(&[(true, false), (true, false)]), AppPhase::Background);
        assert_eq!(phase(&[(true, true)]), AppPhase::Active);
    }
}
