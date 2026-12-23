//! The connected monitors, to place a window on them (#275).

/// A connected monitor, in the logical pixels that [`WindowConfig::position`] uses.
///
/// A panel around the camera housing, from [`EayApp::on_monitors`](super::EayApp::on_monitors):
///
/// ```
/// use eayui_core::{Monitor, WindowConfig, WindowLevel};
///
/// fn notch_window(monitors: &[Monitor]) -> WindowConfig {
///     let config = WindowConfig::new()
///         .size(400.0, 120.0)
///         .decorations(false)
///         .transparent(true)
///         .level(WindowLevel::AboveMenuBar);
///     let around = monitors.iter().find_map(|m| Some((m.camera?, m.position.1)));
///     match around {
///         Some(((left, width), top)) => config.position(left + (width - 400.0) / 2.0, top),
///         None => config,
///     }
/// }
/// # let mut monitor = Monitor::default();
/// # monitor.camera = Some((660.0, 200.0));
/// # assert_eq!(notch_window(&[monitor]).position, Some((560.0, 0.0)));
/// ```
///
/// [`WindowConfig::position`]: super::WindowConfig::position
#[derive(Debug, Clone, Copy, Default, PartialEq)]
#[non_exhaustive]
pub struct Monitor {
    /// Top left corner `(x, y)` on the desktop.
    pub position: (f64, f64),
    /// Whole `(width, height)`, including the menu bar and the taskbar.
    pub size: (f64, f64),
    /// Physical pixels per logical pixel.
    pub scale_factor: f64,
    /// Whether this is the primary monitor. `false` for all of them on Wayland.
    pub primary: bool,
    /// Height that the camera housing covers at the top, `0.0` without one. macOS 12 and later.
    pub safe_area_top: f64,
    /// Left edge on the desktop and width of the camera housing, if there is one. macOS 12 and
    /// later.
    pub camera: Option<(f64, f64)>,
}

#[cfg(not(target_arch = "wasm32"))]
impl<A: super::EayApp> super::runner::EayWindowRunner<A> {
    /// Tells the app about the monitors connected now.
    pub(super) fn tell_monitors(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        let primary = event_loop.primary_monitor();
        let monitors: Vec<Monitor> = event_loop
            .available_monitors()
            .map(|handle| {
                let scale = handle.scale_factor();
                let position = handle.position().to_logical::<f64>(scale);
                let size = handle.size().to_logical::<f64>(scale);
                #[cfg_attr(not(target_os = "macos"), allow(unused_mut))]
                let mut monitor = Monitor {
                    position: (position.x, position.y),
                    size: (size.width, size.height),
                    scale_factor: scale,
                    primary: primary.as_ref() == Some(&handle),
                    ..Monitor::default()
                };
                #[cfg(target_os = "macos")]
                add_camera(&mut monitor, &handle);
                monitor
            })
            .collect();
        self.app.on_monitors(&monitors);
        self.request_redraw_other_windows();
    }
}

#[cfg(target_os = "macos")]
fn add_camera(monitor: &mut Monitor, handle: &winit::monitor::MonitorHandle) {
    use objc2::rc::Retained;
    use objc2::runtime::NSObject;
    use objc2::{msg_send, sel};
    use objc2_foundation::{NSEdgeInsets, NSObjectProtocol, NSRect};
    use winit::platform::macos::MonitorHandleExtMacOS;
    // SAFETY: the pointer is a live `NSScreen`, this is the main thread, and all three
    // properties came with the same macOS version.
    unsafe {
        let screen = handle.ns_screen().map(|screen| screen.cast::<NSObject>());
        let Some(screen) = screen.and_then(|screen| Retained::retain(screen)) else {
            return;
        };
        if !screen.respondsToSelector(sel!(safeAreaInsets)) {
            return;
        }
        let insets: NSEdgeInsets = msg_send![&screen, safeAreaInsets];
        if insets.top <= 0.0 {
            return;
        }
        monitor.safe_area_top = insets.top;
        let left: NSRect = msg_send![&screen, auxiliaryTopLeftArea];
        let right: NSRect = msg_send![&screen, auxiliaryTopRightArea];
        let width = monitor.size.0 - left.size.width - right.size.width;
        monitor.camera = Some((monitor.position.0 + left.size.width, width));
    }
}
