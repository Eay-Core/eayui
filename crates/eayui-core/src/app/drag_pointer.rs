//! Where the pointer is when winit does not say: while the OS drags files over a window (#272),
//! and over a window that ignores the mouse (#275).

#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;

/// Pointer position in logical pixels relative to the window's content, if the platform tells.
#[cfg(target_os = "macos")]
pub(super) fn pointer_in_window(window: &Window) -> Option<(f32, f32)> {
    use objc2::msg_send;
    use objc2::runtime::NSObject;
    use objc2_foundation::NSPoint;
    let ns_window = ns_window(window)?;
    // SAFETY: as in `ns_window`. winit's view is flipped, so `convertPoint` gives a position from
    // its top left corner.
    let point: NSPoint = unsafe {
        let point: NSPoint = msg_send![&ns_window, mouseLocationOutsideOfEventStream];
        let view = ns_view(window)?;
        msg_send![view.as_ref(), convertPoint: point, fromView: Option::<&NSObject>::None]
    };
    Some((point.x as f32, point.y as f32))
}

#[cfg(target_os = "macos")]
pub(super) fn ns_view(window: &Window) -> Option<std::ptr::NonNull<objc2::runtime::NSObject>> {
    match window.window_handle().ok()?.as_raw() {
        RawWindowHandle::AppKit(handle) => Some(handle.ns_view.cast()),
        _ => None,
    }
}

/// The `NSWindow` of a window.
#[cfg(target_os = "macos")]
pub(super) fn ns_window(window: &Window) -> Option<objc2::rc::Retained<objc2::runtime::NSObject>> {
    // SAFETY: the handle is winit's live `NSView`, and events arrive on the main thread.
    unsafe { objc2::msg_send_id![ns_view(window)?.as_ref(), window] }
}

#[cfg(target_os = "windows")]
pub(super) fn pointer_in_window(window: &Window) -> Option<(f32, f32)> {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::Graphics::Gdi::ScreenToClient;
    use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;
    let hwnd = hwnd(window)?;
    let mut point = POINT { x: 0, y: 0 };
    // SAFETY: both calls only write to `point`, and the handle belongs to a live window.
    let ok =
        unsafe { GetCursorPos(&raw mut point) != 0 && ScreenToClient(hwnd, &raw mut point) != 0 };
    ok.then(|| logical(window, point.x as f32, point.y as f32))
}

/// The Win32 handle of a window.
#[cfg(target_os = "windows")]
pub(super) fn hwnd(window: &Window) -> Option<isize> {
    match window.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(handle) => Some(handle.hwnd.get()),
        _ => None,
    }
}

/// X11 only: Wayland does not tell, and winit reports no file drops there.
#[cfg(target_os = "linux")]
pub(super) fn pointer_in_window(window: &Window) -> Option<(f32, f32)> {
    use x11rb::protocol::xproto::ConnectionExt;
    let id = x11_id(window)?;
    let reply = with_x11(|x11| x11.query_pointer(id).ok()?.reply().ok())?;
    Some(logical(window, reply.win_x.into(), reply.win_y.into()))
}

/// The X11 id of a window, `None` on Wayland.
#[cfg(target_os = "linux")]
pub(super) fn x11_id(window: &Window) -> Option<u32> {
    match window.window_handle().ok()?.as_raw() {
        RawWindowHandle::Xlib(handle) => u32::try_from(handle.window).ok(),
        RawWindowHandle::Xcb(handle) => Some(handle.window.get()),
        _ => None,
    }
}

/// Runs `f` with a connection to the X server.
#[cfg(target_os = "linux")]
pub(super) fn with_x11<R>(
    f: impl FnOnce(&x11rb::rust_connection::RustConnection) -> Option<R>,
) -> Option<R> {
    thread_local! {
        /// winit does not share its connection. Opened when first needed.
        static CONNECTION: Option<x11rb::rust_connection::RustConnection> =
            x11rb::connect(None).ok().map(|(connection, _)| connection);
    }
    CONNECTION.with(|connection| f(connection.as_ref()?))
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
