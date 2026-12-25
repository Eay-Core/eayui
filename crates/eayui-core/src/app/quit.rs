//! Asks the app before macOS ends it (#307).
//!
//! Cmd+Q, "Quit" in the Dock and logging out all send `terminate:`. winit reports it only when it
//! can no longer be refused, so its application delegate gets the method that AppKit asks first.

use super::drag_pointer::ns_window;
use objc2::ffi::class_addMethod;
use objc2::rc::Retained;
use objc2::runtime::{NSObject, Sel};
use objc2::{class, msg_send, msg_send_id, sel};
use std::cell::{Cell, RefCell};
use std::sync::{Arc, Weak};
use winit::window::Window;

/// `NSTerminateCancel`
const CANCEL: usize = 0;
/// `NSTerminateNow`
const NOW: usize = 1;

thread_local! {
    static MAIN: RefCell<Weak<Window>> = const { RefCell::new(Weak::new()) };
    static ALLOWED: Cell<bool> = const { Cell::new(false) };
}

/// From now on, quitting asks the same as the close button of `main`.
pub(super) fn ask_first(main: &Arc<Window>) {
    MAIN.set(Arc::downgrade(main));
    // SAFETY: this is the main thread, the delegate is winit's, and the types are those of
    // `applicationShouldTerminate:`. A class that has the method already keeps its own.
    unsafe {
        let app: Retained<NSObject> = msg_send_id![class!(NSApplication), sharedApplication];
        let delegate: Option<Retained<NSObject>> = msg_send_id![&app, delegate];
        if let Some(delegate) = delegate {
            let class = std::ptr::from_ref(delegate.class()).cast_mut().cast();
            let method: extern "C" fn(&NSObject, Sel, *const NSObject) -> usize = should_terminate;
            let method = std::mem::transmute::<*const (), unsafe extern "C" fn()>(method as _);
            let name = sel!(applicationShouldTerminate:).as_ptr();
            class_addMethod(class, name, Some(method), c"Q@:@".as_ptr());
        }
    }
}

/// The app agreed to end, or ends itself.
pub(super) fn allow() {
    ALLOWED.set(true);
}

extern "C" fn should_terminate(_: &NSObject, _: Sel, _: *const NSObject) -> usize {
    let Some(window) = MAIN.with_borrow(Weak::upgrade) else {
        return NOW;
    };
    if !ALLOWED.get()
        && let Some(window) = ns_window(&window)
    {
        // SAFETY: winit's window delegate answers this one by handing the event loop a
        // `CloseRequested`, which calls `allow` before it returns if the app agrees.
        unsafe {
            let delegate: Option<Retained<NSObject>> = msg_send_id![&window, delegate];
            if let Some(delegate) = delegate {
                let _: bool = msg_send![&delegate, windowShouldClose: &*window];
            }
        }
    }
    if ALLOWED.get() { NOW } else { CANCEL }
}
