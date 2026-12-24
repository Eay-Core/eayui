//! Windows that float above others, let clicks through or have no taskbar entry (#275).

use super::EayApp;
use super::drag_pointer::pointer_in_window;
use super::runner::EayWindowRunner;
use super::window_config::{ClickThrough, WindowConfig};
use super::window_state::WindowState;
use std::time::{Duration, Instant};
use winit::event_loop::{ActiveEventLoop, ControlFlow};
use winit::window::Window;

/// How often to look for the pointer while it is over a [`ClickThrough::WhereEmpty`] window.
const INSIDE: Duration = Duration::from_millis(16);
/// The same while it is elsewhere.
const OUTSIDE: Duration = Duration::from_millis(100);

/// Shows a new window, with the settings that winit cannot apply to a hidden one or does not know.
#[cfg_attr(any(target_os = "ios", target_os = "android"), allow(unused_variables))]
pub(super) fn show(window: &Window, config: &WindowConfig) {
    #[cfg(target_os = "macos")]
    prepare_macos(window, config);
    #[cfg(target_os = "linux")]
    if !config.taskbar {
        let _ = skip_x11_taskbar(window);
    }
    window.set_visible(true);
    // winit asks the X11 window manager while the window is hidden, when it does not listen.
    #[cfg(target_os = "linux")]
    if config.level != super::WindowLevel::Normal {
        window.set_window_level(winit::window::WindowLevel::AlwaysOnTop);
    }
    // winit removes the taskbar entry while the window is hidden and has none yet.
    #[cfg(target_os = "windows")]
    if !config.taskbar {
        winit::platform::windows::WindowExtWindows::set_skip_taskbar(window, true);
    }
}

/// Removes the app's Dock icon and menu bar. `resumed` calls it before the first window shows.
#[cfg(target_os = "macos")]
pub(super) fn hide_dock_icon() {
    use objc2::rc::Retained;
    use objc2::runtime::NSObject;
    use objc2::{class, msg_send, msg_send_id};
    const ACCESSORY: isize = 1;
    // SAFETY: winit has created the shared application, and this is the main thread.
    unsafe {
        let app: Retained<NSObject> = msg_send_id![class!(NSApplication), sharedApplication];
        let _: bool = msg_send![&app, setActivationPolicy: ACCESSORY];
    }
}

#[cfg(target_os = "macos")]
fn prepare_macos(window: &Window, config: &WindowConfig) {
    use objc2::msg_send;
    use objc2_foundation::{NSOperatingSystemVersion, NSProcessInfo};
    const STATUS_LEVEL: isize = 25;
    const CAN_JOIN_ALL_SPACES: usize = 1 << 0;
    const FULL_SCREEN_AUXILIARY: usize = 1 << 8;
    const CAN_JOIN_ALL_APPLICATIONS: usize = 1 << 18;
    let Some(ns_window) = super::drag_pointer::ns_window(window) else {
        return;
    };
    // SAFETY: the window is live, and winit creates windows on the main thread.
    unsafe {
        if config.all_spaces {
            let macos_13 = NSOperatingSystemVersion {
                majorVersion: 13,
                minorVersion: 0,
                patchVersion: 0,
            };
            let mut bits: usize = msg_send![&ns_window, collectionBehavior];
            bits |= CAN_JOIN_ALL_SPACES | FULL_SCREEN_AUXILIARY;
            if NSProcessInfo::processInfo().isOperatingSystemAtLeastVersion(macos_13) {
                bits |= CAN_JOIN_ALL_APPLICATIONS;
            }
            let () = msg_send![&ns_window, setCollectionBehavior: bits];
        }
        if config.level == super::WindowLevel::AboveMenuBar {
            let () = msg_send![&ns_window, setLevel: STATUS_LEVEL];
        }
    }
}

/// Asks the window manager for no taskbar entry. It reads this when the window appears, so the
/// server must have it before then.
#[cfg(target_os = "linux")]
fn skip_x11_taskbar(window: &Window) -> Option<()> {
    use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _, PropMode};
    use x11rb::wrapper::ConnectionExt as _;
    let id = super::drag_pointer::x11_id(window)?;
    super::drag_pointer::with_x11(|x11| {
        let atom = |name: &[u8]| Some(x11.intern_atom(false, name).ok()?.reply().ok()?.atom);
        let state = atom(b"_NET_WM_STATE")?;
        let skip = atom(b"_NET_WM_STATE_SKIP_TASKBAR")?;
        x11.change_property32(PropMode::APPEND, id, state, AtomEnum::ATOM, &[skip])
            .ok()?
            .check()
            .ok()
    })
}

/// winit's own call activates the window each time, which takes the focus from the app that the
/// user works in.
#[cfg(target_os = "windows")]
fn set_ignores_mouse(window: &Window, ignore: bool) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GWL_EXSTYLE, GetWindowLongW, LWA_ALPHA, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE,
        SWP_NOSIZE, SWP_NOZORDER, SetLayeredWindowAttributes, SetWindowLongW, SetWindowPos,
        WS_EX_LAYERED, WS_EX_TRANSPARENT,
    };
    let Some(hwnd) = super::drag_pointer::hwnd(window) else {
        return;
    };
    // SAFETY: the handle belongs to a live window of this thread.
    unsafe {
        let before = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        let after = if ignore {
            before | WS_EX_TRANSPARENT | WS_EX_LAYERED
        } else {
            before & !WS_EX_TRANSPARENT
        };
        if after == before {
            return;
        }
        SetWindowLongW(hwnd, GWL_EXSTYLE, after as i32);
        if ignore {
            // A layered window stays invisible until this is called.
            SetLayeredWindowAttributes(hwnd, 0, 255, LWA_ALPHA);
        }
        let keep = SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED;
        SetWindowPos(hwnd, 0, 0, 0, 0, 0, keep);
    }
}

#[cfg(not(target_os = "windows"))]
fn set_ignores_mouse(window: &Window, ignore: bool) {
    // Phones do not support it.
    let _ = window.set_cursor_hittest(!ignore);
    #[cfg(target_os = "linux")]
    {
        // X11: waiting for this reply sends the request. Wayland: it applies with the next frame.
        let _ = window.inner_size();
        window.request_redraw();
    }
}

impl<A: EayApp> EayWindowRunner<A> {
    /// Lets clicks through where windows ask for it. A window that ignores the mouse gets no
    /// pointer events, so this asks the OS where the pointer is and wakes the loop to ask again.
    pub(super) fn follow_pointer(&mut self, event_loop: &ActiveEventLoop) {
        #[cfg(target_os = "linux")]
        let mut delay = self.poll_drag_out();
        #[cfg(not(target_os = "linux"))]
        let mut delay: Option<Duration> = None;
        for win in self.windows.values_mut() {
            let mut at = None;
            let ignore = match win.click_through {
                ClickThrough::Off => false,
                ClickThrough::On => true,
                ClickThrough::WhereEmpty => {
                    let pos = pointer_in_window(&win.window);
                    at = pos.filter(|&pos| win.arena.in_viewport(pos));
                    if pos.is_some() {
                        let next = if at.is_some() { INSIDE } else { OUTSIDE };
                        delay = Some(delay.map_or(next, |other| other.min(next)));
                    }
                    at.is_some_and(|pos| win.is_empty_at(pos))
                }
            };
            win.set_click_target(ignore, at);
        }
        // A frame that is due wakes the loop as well, so leave its deadline alone.
        let flow = event_loop.control_flow();
        if flow == ControlFlow::Wait || Some(flow) == self.follow_at.map(ControlFlow::WaitUntil) {
            self.follow_at = delay.map(|delay| Instant::now() + delay);
            event_loop.set_control_flow(
                self.follow_at
                    .map_or(ControlFlow::Wait, ControlFlow::WaitUntil),
            );
        }
    }
}

impl WindowState {
    /// Whether the desktop shows at `(x, y)` and no press that began in this window is held.
    fn is_empty_at(&self, (x, y): (f32, f32)) -> bool {
        #[cfg(feature = "devtools")]
        if self.overlay.is_open() {
            return false;
        }
        let held = self.arena.active_node.is_some()
            || self.arena.active_action.is_some()
            || self.drag_target.is_some()
            || self.auto_field_drag.is_some()
            || self.scrollbar_drag.is_some()
            || self.right_press_action.is_some();
        let see_through = self.gpu.as_ref().is_some_and(|gpu| gpu.see_through)
            && self
                .theme_visual
                .is_some_and(|theme| theme.colors.canvas.a <= 0.0);
        see_through && !held && !self.arena.drawn_at(x, y)
    }

    /// Makes the window ignore or take the mouse; `at` is where the pointer is, if known.
    fn set_click_target(&mut self, ignore: bool, at: Option<(f32, f32)>) {
        if self.ignores_mouse != ignore {
            self.ignores_mouse = ignore;
            if ignore {
                self.pointer_left();
            } else if let Some(at) = at {
                // A click can come before the next move.
                self.cursor_pos = at;
            }
            set_ignores_mouse(&self.window, ignore);
        } else if cfg!(target_os = "windows") && ignore {
            // winit writes all styles again when one of them changes.
            set_ignores_mouse(&self.window, true);
        }
    }
}
