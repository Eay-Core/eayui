//! Where the pointer is while the OS drags files over a window. winit reports no position with
//! its file events, and no pointer movement during the drag (#272).

#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;

/// Pointer position in logical pixels relative to the window's content, if the platform tells.
#[cfg(target_os = "macos")]
pub(super) fn pointer_in_window(window: &Window) -> Option<(f32, f32)> {
    use objc2::rc::Retained;
    use objc2::runtime::NSObject;
    use objc2::{msg_send, msg_send_id};
    use objc2_foundation::NSPoint;
    let RawWindowHandle::AppKit(handle) = window.window_handle().ok()?.as_raw() else {
        return None;
    };
    // SAFETY: the handle is winit's live `NSView`, and events arrive on the main thread.
    // winit's view is flipped, so `convertPoint` gives a position from its top left corner.
    let point: NSPoint = unsafe {
        let view: &NSObject = handle.ns_view.cast().as_ref();
        let ns_window: Option<Retained<NSObject>> = msg_send_id![view, window];
        let point: NSPoint = msg_send![&ns_window?, mouseLocationOutsideOfEventStream];
        msg_send![view, convertPoint: point, fromView: Option::<&NSObject>::None]
    };
    Some((point.x as f32, point.y as f32))
}

#[cfg(target_os = "windows")]
pub(super) fn pointer_in_window(window: &Window) -> Option<(f32, f32)> {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::Graphics::Gdi::ScreenToClient;
    use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;
    let RawWindowHandle::Win32(handle) = window.window_handle().ok()?.as_raw() else {
        return None;
    };
    let mut point = POINT { x: 0, y: 0 };
    // SAFETY: both calls only write to `point`, and the handle belongs to a live window.
    let ok = unsafe {
        GetCursorPos(&raw mut point) != 0 && ScreenToClient(handle.hwnd.get(), &raw mut point) != 0
    };
    ok.then(|| logical(window, point.x as f32, point.y as f32))
}

/// X11 only: winit reports no file drops on Wayland.
#[cfg(target_os = "linux")]
pub(super) fn pointer_in_window(window: &Window) -> Option<(f32, f32)> {
    use x11rb::protocol::xproto::ConnectionExt;
    use x11rb::rust_connection::RustConnection;
    thread_local! {
        /// winit does not share its connection. Opened with the first drag.
        static CONNECTION: Option<RustConnection> = x11rb::connect(None).ok().map(|(c, _)| c);
    }
    let id = match window.window_handle().ok()?.as_raw() {
        RawWindowHandle::Xlib(handle) => u32::try_from(handle.window).ok()?,
        RawWindowHandle::Xcb(handle) => handle.window.get(),
        _ => return None,
    };
    CONNECTION.with(|connection| {
        let reply = connection.as_ref()?.query_pointer(id).ok()?.reply().ok()?;
        Some(logical(window, reply.win_x.into(), reply.win_y.into()))
    })
}

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
pub(super) fn pointer_in_window(_window: &Window) -> Option<(f32, f32)> {
    None
}

#[cfg(any(target_os = "windows", target_os = "linux"))]
fn logical(window: &Window, x: f32, y: f32) -> (f32, f32) {
    let scale = (window.scale_factor() as f32).max(0.1);
    (x / scale, y / scale)
}
