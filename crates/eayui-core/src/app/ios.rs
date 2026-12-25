//! iOS glue: the soft keyboard, the safe area and the clipboard.
//!
//! winit's own view opens the keyboard but has no composition, so Japanese or Chinese text
//! cannot be typed through it. Like the web's hidden `<textarea>`, an invisible `UITextField`
//! takes the input and forwards it. It stays empty except while text is being composed.

use super::EayApp;
use super::UserEvent;
use super::runner::EayWindowRunner;
use super::window_state::WindowState;
use crate::element::EdgeInsets;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject, Sel};
use objc2::{ClassType, DeclaredClass, declare_class, msg_send, msg_send_id, mutability, sel};
use objc2_foundation::{
    CGPoint, CGRect, CGSize, MainThreadMarker, NSNotification, NSNotificationCenter,
    NSObjectProtocol, NSString, NSValue,
};
use objc2_ui_kit::{
    NSValueUIGeometryExtensions, UIControlEvents, UICoordinateSpace, UIKeyboardFrameEndUserInfoKey,
    UIKeyboardWillChangeFrameNotification, UIPasteboard, UITextAutocapitalizationType,
    UITextAutocorrectionType, UITextField, UITextFieldDelegate, UITextInput,
    UITextSpellCheckingType, UIView,
};
use winit::event::Ime;
use winit::event_loop::EventLoopProxy;
use winit::keyboard::NamedKey;
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;

/// What the hidden field reports back to the event loop.
pub(super) enum KeyboardEvent {
    Ime(Ime),
    Key(NamedKey),
    /// Height of the part of the window the keyboard covers, in logical pixels.
    Height(f32),
}

declare_class!(
    struct KeyboardField;

    unsafe impl ClassType for KeyboardField {
        type Super = UITextField;
        type Mutability = mutability::MainThreadOnly;
        const NAME: &'static str = "EayuiKeyboardField";
    }

    impl DeclaredClass for KeyboardField {
        type Ivars = EventLoopProxy<UserEvent>;
    }

    unsafe impl KeyboardField {
        // Always true: iOS repeats a held backspace only while there is text to delete.
        #[method(hasText)]
        fn has_text(&self) -> bool {
            true
        }

        #[method(deleteBackward)]
        fn delete_backward(&self) {
            if self.marked_text().is_some() {
                let _: () = unsafe { msg_send![super(self), deleteBackward] };
            } else {
                self.send(KeyboardEvent::Key(NamedKey::Backspace));
            }
        }

        #[method(edited:)]
        fn edited(&self, _sender: &AnyObject) {
            if let Some(text) = self.marked_text() {
                let end = text.len();
                self.send(KeyboardEvent::Ime(Ime::Preedit(text, Some((end, end)))));
                return;
            }
            let text = unsafe { self.text() }.map_or_else(String::new, |t| t.to_string());
            if text.is_empty() {
                self.send(KeyboardEvent::Ime(Ime::Preedit(text, None)));
            } else {
                unsafe { self.setText(None) };
                self.send(KeyboardEvent::Ime(Ime::Commit(text)));
            }
        }

        #[method(keyboardFrameChanged:)]
        fn keyboard_frame_changed(&self, note: &NSNotification) {
            if let Some(height) = self.covered_height(note) {
                self.send(KeyboardEvent::Height(height));
            }
        }
    }

    unsafe impl NSObjectProtocol for KeyboardField {}

    unsafe impl UITextFieldDelegate for KeyboardField {
        #[method(textFieldShouldReturn:)]
        fn should_return(&self, _field: &UITextField) -> bool {
            self.send(KeyboardEvent::Key(NamedKey::Enter));
            false
        }
    }
);

impl KeyboardField {
    fn send(&self, event: KeyboardEvent) {
        let _ = self.ivars().send_event(UserEvent::Keyboard(event));
    }

    /// The text being composed, if any.
    fn marked_text(&self) -> Option<String> {
        unsafe {
            let range = self.markedTextRange()?;
            self.textInRange(&range).map(|t| t.to_string())
        }
    }

    fn covered_height(&self, note: &NSNotification) -> Option<f32> {
        let window = self.window()?;
        let info = unsafe { note.userInfo() }?;
        let frame: Option<Retained<NSValue>> =
            unsafe { msg_send_id![&info, objectForKey: UIKeyboardFrameEndUserInfoKey] };
        let screen_frame = unsafe { frame?.CGRectValue() };
        let screen = window.screen();
        let frame = window.convertRect_fromCoordinateSpace(screen_frame, &screen.coordinateSpace());
        let bounds = window.bounds();
        Some((bounds.origin.y + bounds.size.height - frame.origin.y).max(0.0) as f32)
    }
}

/// winit's view, which `window` keeps alive.
fn ui_view(window: &Window) -> Option<&UIView> {
    MainThreadMarker::new()?;
    let RawWindowHandle::UiKit(handle) = window.window_handle().ok()?.as_raw() else {
        return None;
    };
    // SAFETY: winit's handle points to its live `UIView`, and this is the main thread.
    Some(unsafe { handle.ui_view.cast().as_ref() })
}

/// Asks for a frame once the current callback is over. UIKit forgets a `setNeedsDisplay` sent
/// while the view draws, which is when an animation asks for its next frame.
pub(super) fn request_redraw(window: &Window) {
    let Some(view) = ui_view(window) else {
        return;
    };
    let nothing: Option<&AnyObject> = None;
    // SAFETY: `setNeedsDisplay` takes no argument, and the run loop retains the view.
    unsafe {
        let _: () = msg_send![
            view,
            performSelector: sel!(setNeedsDisplay),
            withObject: nothing,
            afterDelay: 0.0_f64
        ];
    }
}

/// The hidden text field that owns the soft keyboard while an `eayui` field has focus.
pub(super) struct SoftKeyboard {
    field: Retained<KeyboardField>,
    /// Logical height the keyboard covers now.
    pub(super) height: f32,
}

impl SoftKeyboard {
    /// Adds the hidden field to the window's view.
    pub(super) fn install(window: &Window, proxy: EventLoopProxy<UserEvent>) -> Option<Self> {
        let mtm = MainThreadMarker::new()?;
        let view = ui_view(window)?;
        let field = mtm.alloc::<KeyboardField>().set_ivars(proxy);
        // SAFETY: plain UIKit setup on the main thread. The field is its own delegate and event
        // target, and neither UIKit nor the notification center retains those.
        let field: Retained<KeyboardField> = unsafe {
            let field: Retained<KeyboardField> =
                msg_send_id![super(field), initWithFrame: caret_frame(0.0, 0.0, 1.0)];
            // Invisible, so touches pass through. Disabling interaction would also refuse focus.
            field.setAlpha(0.0);
            // The field is empty at every key, so iOS would capitalize and correct each letter
            // as if it started a sentence.
            set_trait(
                &field,
                sel!(setAutocapitalizationType:),
                UITextAutocapitalizationType::None.0,
            );
            set_trait(
                &field,
                sel!(setAutocorrectionType:),
                UITextAutocorrectionType::No.0,
            );
            set_trait(
                &field,
                sel!(setSpellCheckingType:),
                UITextSpellCheckingType::No.0,
            );
            field.setDelegate(Some(ProtocolObject::from_ref(&*field)));
            field.addTarget_action_forControlEvents(
                Some(&field),
                sel!(edited:),
                UIControlEvents::UIControlEventEditingChanged,
            );
            NSNotificationCenter::defaultCenter().addObserver_selector_name_object(
                &field,
                sel!(keyboardFrameChanged:),
                Some(UIKeyboardWillChangeFrameNotification),
                None,
            );
            // Not inside winit's view: on resign iOS gives focus to the nearest parent that
            // accepts it, and that view would open the keyboard again.
            view.window()?.addSubview(&field);
            field
        };
        Some(Self { field, height: 0.0 })
    }

    /// Forgets the text being composed. Otherwise iOS would add it to the next field.
    pub(super) fn clear(&self) {
        // SAFETY: called from the event loop, which runs on the main thread.
        unsafe { self.field.setText(None) };
    }

    /// Opens or closes the keyboard.
    pub(super) fn set_open(&self, open: bool) {
        self.clear();
        // SAFETY: called from the event loop, which runs on the main thread.
        unsafe {
            if open {
                self.field.becomeFirstResponder();
            } else {
                self.field.resignFirstResponder();
            }
        }
    }

    /// Moves the field to the caret, where iOS places its candidate list.
    pub(super) fn set_caret(&self, x: f64, y: f64, height: f64) {
        self.field.setFrame(caret_frame(x, y, height));
    }
}

/// Sets a `UITextInputTraits` property. `UITextField` answers these by forwarding, so `objc2`'s
/// check that the class has the method fails and the message must be sent directly.
///
/// # Safety
/// `setter` must take one `NSInteger`.
unsafe fn set_trait(field: &KeyboardField, setter: Sel, value: isize) {
    type Setter = unsafe extern "C" fn(*const KeyboardField, Sel, isize);
    // SAFETY: the signature is the one the caller promises.
    unsafe {
        let send: Setter = std::mem::transmute(objc2::ffi::objc_msgSend as *const ());
        send(field, setter, value);
    }
}

fn caret_frame(x: f64, y: f64, height: f64) -> CGRect {
    CGRect::new(CGPoint::new(x, y), CGSize::new(1.0, height.max(1.0)))
}

/// Space at each edge that the notch, the home indicator or the keyboard covers.
pub(super) fn safe_area(win: &WindowState) -> EdgeInsets {
    let window = &win.window;
    let keyboard_height = win.keyboard.as_ref().map_or(0.0, |k| k.height);
    let scale = window.scale_factor() as f32;
    let (outer, inner) = (window.outer_size(), window.inner_size());
    let (Ok(outer_pos), Ok(inner_pos)) = (window.outer_position(), window.inner_position()) else {
        return EdgeInsets::ZERO;
    };
    let left = (inner_pos.x - outer_pos.x) as f32 / scale;
    let top = (inner_pos.y - outer_pos.y) as f32 / scale;
    EdgeInsets {
        top,
        right: (outer.width as f32 - inner.width as f32) / scale - left,
        bottom: ((outer.height as f32 - inner.height as f32) / scale - top).max(keyboard_height),
        left,
    }
}

pub(super) fn write_clipboard(text: &str) {
    unsafe { UIPasteboard::generalPasteboard().setString(Some(&NSString::from_str(text))) };
}

#[expect(clippy::unnecessary_wraps, reason = "same signature as on Android")]
pub(super) fn read_clipboard() -> Option<String> {
    let text = unsafe { UIPasteboard::generalPasteboard().string() };
    Some(text.map(|text| text.to_string()).unwrap_or_default())
}

/// iOS has no such mark.
pub(super) fn clipboard_is_secret() -> bool {
    false
}

impl<A: EayApp> EayWindowRunner<A> {
    /// Applies what the soft keyboard did to the app's window.
    pub(super) fn handle_keyboard(&mut self, event: KeyboardEvent) {
        self.with_primary(|s, win| {
            match event {
                KeyboardEvent::Ime(ime) => s.handle_ime(win, ime),
                KeyboardEvent::Key(key) => {
                    s.handle_named_key(win, key);
                    s.flush_auto_field_events(win);
                }
                KeyboardEvent::Height(height) => {
                    if let Some(keyboard) = win.keyboard.as_mut() {
                        keyboard.height = height;
                    }
                    // The next frame lays out around the keyboard; then the field is revealed.
                    win.reveal_field = height > 0.0;
                }
            }
            s.reveal_auto_field_caret(win);
            win.request_redraw();
        });
    }
}
