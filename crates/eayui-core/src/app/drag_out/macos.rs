//! AppKit's dragging session.

use super::super::drag_pointer::ns_view;
use crate::element::{DragOut, DragOutcome};
use objc2::rc::{Allocated, Retained};
use objc2::runtime::{AnyClass, AnyObject, NSObject};
use objc2::{ClassType, DeclaredClass, declare_class, msg_send, msg_send_id, mutability};
use objc2_foundation::{
    MainThreadMarker, NSArray, NSInteger, NSPoint, NSRect, NSSize, NSString, NSUInteger,
};
use std::cell::{Cell, RefCell};
use winit::window::Window;

type Done = Cell<Option<Box<dyn FnOnce(DragOutcome)>>>;

/// `NSDragOperationCopy`
const COPY: NSUInteger = 1;
/// `NSDraggingFormationPile`
const PILE: NSInteger = 2;
/// Logical size of a file icon under the pointer.
const ICON: f64 = 48.0;

declare_class!(
    struct DragSource;

    unsafe impl ClassType for DragSource {
        type Super = NSObject;
        type Mutability = mutability::MainThreadOnly;
        const NAME: &'static str = "EayuiDragSource";
    }

    impl DeclaredClass for DragSource {
        type Ivars = Done;
    }

    unsafe impl DragSource {
        // Without this Finder moves files on the same disk instead of copying them.
        #[method(draggingSession:sourceOperationMaskForDraggingContext:)]
        fn allowed(&self, _session: &NSObject, _context: NSInteger) -> NSUInteger {
            COPY
        }

        #[method(draggingSession:endedAtPoint:operation:)]
        fn ended(&self, _session: &NSObject, _at: NSPoint, operation: NSUInteger) {
            if let Some(done) = self.ivars().take() {
                done(if operation == 0 {
                    DragOutcome::Cancelled
                } else {
                    DragOutcome::Dropped
                });
            }
        }
    }
);

thread_local! {
    /// AppKit does not promise to keep the source alive until the drag ends.
    static SOURCE: RefCell<Option<Retained<DragSource>>> = const { RefCell::new(None) };
}

/// Starts a drag from the mouse event that AppKit is handing out now.
pub(super) fn start(
    window: &Window,
    content: &DragOut,
    done: impl FnOnce(DragOutcome) + 'static,
) -> bool {
    let (Some(main), Some(view)) = (MainThreadMarker::new(), ns_view(window)) else {
        return false;
    };
    let source = main.alloc::<DragSource>();
    let source = source.set_ivars(Cell::new(Some(Box::new(done) as Box<_>)));
    // SAFETY: `NSObject`'s `init` with the ivars set.
    let source: Retained<DragSource> = unsafe { msg_send_id![super(source), init] };
    // SAFETY: AppKit calls with the documented argument types, on the main thread, with winit's
    // live view.
    let session: Option<Retained<NSObject>> = unsafe {
        let Some(app_class) = AnyClass::get("NSApplication") else {
            return false;
        };
        let app: Retained<NSObject> = msg_send_id![app_class, sharedApplication];
        let event: Option<Retained<NSObject>> = msg_send_id![&app, currentEvent];
        let Some(event) = event else {
            return false;
        };
        let at: NSPoint = msg_send![&event, locationInWindow];
        let at: NSPoint =
            msg_send![view.as_ref(), convertPoint: at, fromView: Option::<&NSObject>::None];
        let Some(items) = dragging_items(content, at) else {
            return false;
        };
        msg_send_id![
            view.as_ref(),
            beginDraggingSessionWithItems: &*items,
            event: &*event,
            source: &*source,
        ]
    };
    let Some(session) = session else {
        return false;
    };
    // SAFETY: a plain setter that takes an `NSInteger` enum.
    let () = unsafe { msg_send![&session, setDraggingFormation: PILE] };
    SOURCE.set(Some(source));
    true
}

/// One item per file with its icon. AppKit adds the number of files itself.
///
/// # Safety
/// Call it on the main thread.
unsafe fn dragging_items(content: &DragOut, at: NSPoint) -> Option<Retained<NSArray<NSObject>>> {
    let workspace = AnyClass::get("NSWorkspace")?;
    let item_class = AnyClass::get("NSDraggingItem")?;
    let frame = NSRect::new(
        NSPoint::new(at.x - ICON / 2.0, at.y - ICON / 2.0),
        NSSize::new(ICON, ICON),
    );
    let mut items = Vec::new();
    for (index, writer) in pasteboard_items(content).into_iter().enumerate() {
        // SAFETY: documented AppKit calls; `writer` conforms to `NSPasteboardWriting`.
        unsafe {
            let icon: Option<Retained<NSObject>> = match content.files.get(index) {
                Some(path) => {
                    let workspace: Retained<NSObject> = msg_send_id![workspace, sharedWorkspace];
                    let path = NSString::from_str(&path.to_string_lossy());
                    msg_send_id![&workspace, iconForFile: &*path]
                }
                None => {
                    let name = NSString::from_str("doc.plaintext");
                    msg_send_id![
                        AnyClass::get("NSImage")?,
                        imageWithSystemSymbolName: &*name,
                        accessibilityDescription: Option::<&NSString>::None,
                    ]
                }
            };
            let item: Allocated<NSObject> = msg_send_id![item_class, alloc];
            let item: Retained<NSObject> = msg_send_id![item, initWithPasteboardWriter: &*writer];
            let icon = icon.as_deref();
            let () = msg_send![&item, setDraggingFrame: frame, contents: icon];
            items.push(item);
        }
    }
    (!items.is_empty()).then(|| NSArray::from_vec(items))
}

/// The content as `NSPasteboardItem`s: one for each file, the first one with the text as well.
fn pasteboard_items(content: &DragOut) -> Vec<Retained<NSObject>> {
    let Some(class) = AnyClass::get("NSPasteboardItem") else {
        return Vec::new();
    };
    let mut items = Vec::new();
    for index in 0..content.files.len().max(1) {
        // SAFETY: `new`, `fileURLWithPath:` and `setString:forType:` as documented.
        unsafe {
            let item: Retained<NSObject> = msg_send_id![class, new];
            let put = |value: &NSString, kind: &str| {
                let kind = NSString::from_str(kind);
                let _: bool = msg_send![&item, setString: value, forType: &*kind];
            };
            if let Some(path) = content.files.get(index) {
                let path = NSString::from_str(&path.to_string_lossy());
                let url: Option<Retained<AnyObject>> =
                    msg_send_id![objc2::class!(NSURL), fileURLWithPath: &*path];
                let address: Option<Retained<NSString>> =
                    url.and_then(|url| msg_send_id![&url, absoluteString]);
                if let Some(address) = address {
                    put(&address, "public.file-url");
                }
            }
            if let (0, Some(text)) = (index, &content.text) {
                put(&NSString::from_str(text), "public.utf8-plain-text");
            }
            items.push(item);
        }
    }
    items
}

#[cfg(test)]
mod tests {
    use super::*;

    /// winit and many other apps still read the old list of file names.
    #[test]
    fn other_apps_find_every_file_and_the_text() {
        let content = DragOut::files(["/tmp/a b.txt", "/tmp/#1.png"]).text("hello");
        let items = NSArray::from_vec(pasteboard_items(&content));
        // SAFETY: a pasteboard of its own, so the user's clipboard stays as it is.
        unsafe {
            let class = AnyClass::get("NSPasteboard").unwrap();
            let board: Retained<NSObject> = msg_send_id![class, pasteboardWithUniqueName];
            let _: NSInteger = msg_send![&board, clearContents];
            assert!(msg_send![&board, writeObjects: &*items]);
            let kind = NSString::from_str("NSFilenamesPboardType");
            let names: Retained<NSArray<NSString>> =
                msg_send_id![&board, propertyListForType: &*kind];
            let names: Vec<_> = names.iter().map(ToString::to_string).collect();
            let kind = NSString::from_str("public.utf8-plain-text");
            let text: Retained<NSString> = msg_send_id![&board, stringForType: &*kind];
            let () = msg_send![&board, releaseGlobally];
            assert_eq!(names, ["/tmp/a b.txt", "/tmp/#1.png"]);
            assert_eq!(text.to_string(), "hello");
        }
    }
}
