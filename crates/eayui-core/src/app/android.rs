//! Android glue: start and exit, the soft keyboard, the safe area, Back and the clipboard.
//!
//! winit ignores the keyboard's text, the insets and the end of the activity, so the runner
//! reads them itself each time the event loop wakes ([`EayWindowRunner::poll_android`]).

use super::keyboard_view::{KeyboardView, char_index, utf16_index};
use super::runner::EayWindowRunner;
use super::window_state::WindowState;
use super::{EayApp, UserEvent};
use crate::element::EdgeInsets;
use crate::error::EayError;
use jni::objects::{JObject, JString, JValue};
use jni::refs::{Global, LoaderContext};
use jni::{Env, JavaVM, jni_sig, jni_str};
use std::sync::OnceLock;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy};
use winit::keyboard::{Key, ModifiersState, NamedKey};
use winit::platform::android::EventLoopBuilderExtAndroid;
use winit::platform::android::activity::AndroidApp;
use winit::platform::android::activity::input::{ImeOptions, InputType};
use winit::platform::android::activity::ndk::configuration::UiModeNight;
use winit::window::Window;

/// `WindowInsetsCompat.Type`: status, navigation and caption bar, keyboard, display cutout.
const COVERED: i32 = 1 | 2 | 4 | 8 | 128;

/// The running activity. A process has only one, because it ends together with it.
static ANDROID: OnceLock<AndroidApp> = OnceLock::new();

/// Runs `app` on Android and ends the process when its activity ends.
///
/// Call it from `android_main` in a `cdylib` that a `GameActivity` loads:
///
/// ```ignore
/// #[unsafe(no_mangle)]
/// fn android_main(android: winit::platform::android::activity::AndroidApp) {
///     eayui_core::run_android_app(android, MyApp::new())
/// }
/// ```
pub fn run_android_app<A: EayApp + 'static>(android: AndroidApp, app: A) -> ! {
    let _ = ANDROID.set(android.clone());
    let result = EventLoop::<UserEvent>::with_user_event()
        .with_android_app(android)
        .build()
        .map_err(EayError::from)
        .and_then(|event_loop| super::run_native(event_loop, app));
    // Android's log shows stderr.
    if let Err(err) = &result {
        eprintln!("eayui: {err}");
    }
    with_activity(|env, activity| {
        env.call_method(activity, jni_str!("finish"), jni_sig!("()V"), &[])?;
        Ok(())
    });
    // winit allows one event loop per process, so a new activity needs a new process.
    std::process::exit(i32::from(result.is_err()))
}

/// The folder that only this app can read.
pub(super) fn data_folder() -> Option<std::path::PathBuf> {
    ANDROID.get()?.internal_data_path()
}

/// Calls Java with the running activity. Failures are logged, because no caller can act on them.
fn with_activity<T>(call: impl FnOnce(&mut Env, &JObject) -> jni::errors::Result<T>) -> Option<T> {
    let android = ANDROID.get()?;
    let activity = android.activity_as_ptr() as jni::sys::jobject;
    if activity.is_null() {
        return None;
    }
    // SAFETY: the pointer is the VM this process runs in.
    let vm = unsafe { JavaVM::from_raw(android.vm_as_ptr().cast()) };
    vm.attach_current_thread(|env| {
        // SAFETY: a global reference that `android-activity` keeps until the activity is gone.
        let activity = unsafe { env.as_cast_raw::<Global<JObject>>(&activity)? };
        call(env, activity.as_ref())
    })
    .inspect_err(|err| eprintln!("eayui: Android call failed: {err}"))
    .ok()
}

/// What the Java side reports back to the event loop.
pub(super) enum KeyboardEvent {
    /// The keyboard took over the text of a [`SoftKeyboard::send`].
    Ready,
}

/// The soft keyboard, and the copy of the focused field that it edits.
pub(super) struct SoftKeyboard {
    proxy: EventLoopProxy<UserEvent>,
    /// The field the keyboard edits and its copy of the text.
    field: Option<(u64, KeyboardView)>,
    /// Texts sent but not taken over yet. Until then the reported text belongs to an older copy.
    pending: u32,
    /// Open the keyboard with the next text.
    show: bool,
    /// Colour scheme the app was told about last.
    dark: Option<bool>,
}

impl SoftKeyboard {
    #[expect(clippy::unnecessary_wraps, reason = "same signature as on iOS")]
    pub(super) fn install(_window: &Window, proxy: EventLoopProxy<UserEvent>) -> Option<Self> {
        Some(Self {
            proxy,
            field: None,
            pending: 0,
            show: false,
            dark: None,
        })
    }

    /// Opens or closes the keyboard. It opens with the text of the focused field, on the next
    /// [`EayWindowRunner::poll_android`].
    pub(super) fn set_open(&mut self, open: bool) {
        self.show = open;
        if !open {
            self.field = None;
            on_java_thread(|| {
                with_activity(|env, activity| {
                    let input = input_connection(env, activity)?;
                    set_active(env, &input, false)
                });
            });
        }
    }

    /// Android keyboards show candidates in their own bar, not at the caret.
    pub(super) fn set_caret(&self, _x: f64, _y: f64, _height: f64) {}

    /// Gives the keyboard the text of field `key`.
    fn send(&mut self, key: u64, view: KeyboardView, masked: bool) {
        let text = view.text.clone();
        let start = utf16_index(&text, view.selection.0) as i32;
        let end = utf16_index(&text, view.selection.1) as i32;
        let show = std::mem::take(&mut self.show);
        // Multi-line for every field: a single-line keyboard reports Enter in a way that winit
        // drops, and cuts text at 5000 chars.
        let mut kind = InputType::TYPE_CLASS_TEXT | InputType::TYPE_TEXT_FLAG_MULTI_LINE;
        if masked {
            kind |= InputType::TYPE_TEXT_VARIATION_PASSWORD;
        }
        self.field = Some((key, view));
        self.pending += 1;
        let proxy = self.proxy.clone();
        // On the Java thread, so that no key press gets between the steps.
        on_java_thread(move || {
            with_activity(|env, activity| {
                give_text(env, activity, &text, (start, end), kind, show)
            });
            let _ = proxy.send_event(UserEvent::Keyboard(KeyboardEvent::Ready));
        });
    }
}

fn on_java_thread(f: impl FnOnce() + Send + 'static) {
    if let Some(android) = ANDROID.get() {
        android.run_on_java_main_thread(Box::new(f));
    }
}

fn surface_view<'local>(
    env: &mut Env<'local>,
    activity: &JObject,
) -> jni::errors::Result<JObject<'local>> {
    env.get_field(
        activity,
        jni_str!("mSurfaceView"),
        jni_sig!("Lcom/google/androidgamesdk/GameActivity$InputEnabledSurfaceView;"),
    )?
    .l()
}

/// `GameActivity`'s connection to the keyboard.
fn input_connection<'local>(
    env: &mut Env<'local>,
    activity: &JObject,
) -> jni::errors::Result<JObject<'local>> {
    let view = surface_view(env, activity)?;
    env.get_field(
        &view,
        jni_str!("mInputConnection"),
        jni_sig!("Lcom/google/androidgamesdk/gametextinput/InputConnection;"),
    )?
    .l()
}

fn set_active(env: &mut Env, input: &JObject, active: bool) -> jni::errors::Result<()> {
    env.call_method(
        input,
        jni_str!("setSoftKeyboardActive"),
        jni_sig!("(ZI)V"),
        &[JValue::Bool(active), JValue::Int(0)],
    )?;
    Ok(())
}

fn give_text(
    env: &mut Env,
    activity: &JObject,
    text: &str,
    (start, end): (i32, i32),
    kind: InputType,
    show: bool,
) -> jni::errors::Result<()> {
    let options = ImeOptions::IME_FLAG_NO_ENTER_ACTION
        | ImeOptions::IME_FLAG_NO_FULLSCREEN
        | ImeOptions::IMG_FLAG_NO_EXTRACT_UI;
    env.call_method(
        activity,
        jni_str!("setImeEditorInfoFields"),
        jni_sig!("(III)V"),
        &[
            JValue::Int(kind.bits() as i32),
            JValue::Int(0),
            JValue::Int(options.bits() as i32),
        ],
    )?;
    let class = LoaderContext::FromObject(activity).load_class(
        env,
        jni_str!("com.google.androidgamesdk.gametextinput.State"),
        true,
    )?;
    let text = env.new_string(text)?;
    let state = env.new_object(
        &class,
        jni_sig!("(Ljava/lang/String;IIII)V"),
        &[
            JValue::Object(&text),
            JValue::Int(start),
            JValue::Int(end),
            JValue::Int(-1),
            JValue::Int(-1),
        ],
    )?;
    let input = input_connection(env, activity)?;
    // The connection listens for key presses and types their letter, even with Ctrl held. Without
    // it, keys reach winit like on a desktop.
    let view = surface_view(env, activity)?;
    env.call_method(
        &view,
        jni_str!("setOnKeyListener"),
        jni_sig!("(Landroid/view/View$OnKeyListener;)V"),
        &[JValue::Object(&JObject::null())],
    )?;
    env.call_method(
        &input,
        jni_str!("setState"),
        jni_sig!("(Lcom/google/androidgamesdk/gametextinput/State;)V"),
        &[JValue::Object(&state)],
    )?;
    // This is what copies the new text to `AndroidApp::text_input_state`.
    env.call_method(&input, jni_str!("endBatchEdit"), jni_sig!("()Z"), &[])?;
    if show {
        set_active(env, &input, true)
    } else {
        // `setState` restarted the keyboard before the selection was in place.
        env.call_method(&input, jni_str!("restartInput"), jni_sig!("()V"), &[])?;
        Ok(())
    }
}

/// Space at each edge that the system bars, a camera cutout or the keyboard covers.
/// `GameActivity` always draws below the bars.
pub(super) fn safe_area(win: &WindowState) -> EdgeInsets {
    let insets = with_activity(|env, activity| {
        let insets = env
            .call_method(
                activity,
                jni_str!("getWindowInsets"),
                jni_sig!("(I)Landroidx/core/graphics/Insets;"),
                &[JValue::Int(COVERED)],
            )?
            .l()?;
        if insets.is_null() {
            return Ok([0; 4]);
        }
        let mut side = |name: &jni::strings::JNIStr| {
            env.get_field(&insets, name, jni_sig!("I"))
                .and_then(jni::JValueOwned::i)
        };
        Ok([
            side(jni_str!("top"))?,
            side(jni_str!("right"))?,
            side(jni_str!("bottom"))?,
            side(jni_str!("left"))?,
        ])
    });
    let [top, right, bottom, left] = insets
        .unwrap_or_default()
        .map(|px| px as f32 / win.scale_factor);
    EdgeInsets {
        top,
        right,
        bottom,
        left,
    }
}

/// `false` when the user chose "Remove animations", or an animator scale of zero.
pub(super) fn animations_enabled() -> bool {
    with_activity(|env, _| {
        env.call_static_method(
            jni_str!("android/animation/ValueAnimator"),
            jni_str!("areAnimatorsEnabled"),
            jni_sig!("()Z"),
            &[],
        )?
        .z()
    })
    .unwrap_or(true)
}

fn clipboard<'local>(
    env: &mut Env<'local>,
    activity: &JObject,
) -> jni::errors::Result<JObject<'local>> {
    let name = env.new_string("clipboard")?;
    env.call_method(
        activity,
        jni_str!("getSystemService"),
        jni_sig!("(Ljava/lang/String;)Ljava/lang/Object;"),
        &[JValue::Object(&name)],
    )?
    .l()
}

pub(super) fn write_clipboard(text: &str) {
    with_activity(|env, activity| {
        let clipboard = clipboard(env, activity)?;
        let label = env.new_string("")?;
        let text = env.new_string(text)?;
        let clip = env
            .call_static_method(
                jni_str!("android/content/ClipData"),
                jni_str!("newPlainText"),
                jni_sig!(
                    "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Landroid/content/ClipData;"
                ),
                &[JValue::Object(&label), JValue::Object(&text)],
            )?
            .l()?;
        env.call_method(
            &clipboard,
            jni_str!("setPrimaryClip"),
            jni_sig!("(Landroid/content/ClipData;)V"),
            &[JValue::Object(&clip)],
        )?;
        Ok(())
    });
}

pub(super) fn read_clipboard() -> Option<String> {
    with_activity(|env, activity| {
        let clipboard = clipboard(env, activity)?;
        let clip = env
            .call_method(
                &clipboard,
                jni_str!("getPrimaryClip"),
                jni_sig!("()Landroid/content/ClipData;"),
                &[],
            )?
            .l()?;
        if clip.is_null() {
            return Ok(String::new());
        }
        // A clip has at least one item.
        let item = env
            .call_method(
                &clip,
                jni_str!("getItemAt"),
                jni_sig!("(I)Landroid/content/ClipData$Item;"),
                &[JValue::Int(0)],
            )?
            .l()?;
        let text = env
            .call_method(
                &item,
                jni_str!("coerceToText"),
                jni_sig!("(Landroid/content/Context;)Ljava/lang/CharSequence;"),
                &[JValue::Object(activity)],
            )?
            .l()?;
        let text = env
            .call_method(
                &text,
                jni_str!("toString"),
                jni_sig!("()Ljava/lang/String;"),
                &[],
            )?
            .l()?;
        env.cast_local::<JString>(text)?.try_to_string(env)
    })
}

/// Whether the app that copied the content marked it as sensitive.
pub(super) fn clipboard_is_secret() -> bool {
    with_activity(|env, activity| {
        let clipboard = clipboard(env, activity)?;
        let description = env
            .call_method(
                &clipboard,
                jni_str!("getPrimaryClipDescription"),
                jni_sig!("()Landroid/content/ClipDescription;"),
                &[],
            )?
            .l()?;
        if description.is_null() {
            return Ok(false);
        }
        let extras = env
            .call_method(
                &description,
                jni_str!("getExtras"),
                jni_sig!("()Landroid/os/PersistableBundle;"),
                &[],
            )?
            .l()?;
        if extras.is_null() {
            return Ok(false);
        }
        let key = env.new_string("android.content.extra.IS_SENSITIVE")?;
        env.call_method(
            &extras,
            jni_str!("getBoolean"),
            jni_sig!("(Ljava/lang/String;)Z"),
            &[JValue::Object(&key)],
        )?
        .z()
    })
    .unwrap_or(false)
}

/// Whether Android has ended the activity. It then waits for `android_main` to return.
fn activity_ended() -> bool {
    with_activity(|env, activity| {
        env.call_method(activity, jni_str!("isDestroyed"), jni_sig!("()Z"), &[])?
            .z()
    })
    .unwrap_or(true)
}

impl<A: EayApp> EayWindowRunner<A> {
    pub(super) fn handle_keyboard(&mut self, event: KeyboardEvent) {
        let KeyboardEvent::Ready = event;
        self.with_primary(|_, win| {
            if let Some(keyboard) = win.keyboard.as_mut() {
                keyboard.pending = keyboard.pending.saturating_sub(1);
            }
        });
    }

    /// Prepares for a key press: applies text typed before it, names the keys that winit reports
    /// as a character on Android, and keeps track of Ctrl, Shift, Alt and Meta, which it leaves out.
    pub(super) fn before_window_event(&mut self, win: &mut WindowState, event: &mut WindowEvent) {
        match event {
            WindowEvent::KeyboardInput { event, .. } => {
                self.sync_keyboard_text(win);
                if let Key::Character(ch) = &event.logical_key {
                    let named = match ch.as_str() {
                        "\t" => NamedKey::Tab,
                        "\n" | "\r" => NamedKey::Enter,
                        " " => NamedKey::Space,
                        _ => return,
                    };
                    event.logical_key = Key::Named(named);
                }
                let modifier = match event.logical_key {
                    Key::Named(NamedKey::Control) => ModifiersState::CONTROL,
                    Key::Named(NamedKey::Shift) => ModifiersState::SHIFT,
                    Key::Named(NamedKey::Alt) => ModifiersState::ALT,
                    Key::Named(NamedKey::Super) => ModifiersState::SUPER,
                    _ => return,
                };
                self.modifiers.set(modifier, event.state.is_pressed());
            }
            // The release goes to another app.
            WindowEvent::Focused(false) => self.modifiers = ModifiersState::empty(),
            _ => {}
        }
    }

    /// Picks up what winit does not report: the end of the activity, the safe area, the colour
    /// scheme and the keyboard's text.
    pub(super) fn poll_android(&mut self, event_loop: &ActiveEventLoop) {
        if self.windows.values().all(|win| win.gpu.is_none()) {
            if activity_ended() {
                event_loop.exit();
            }
            return;
        }
        self.with_primary(|s, win| {
            let area = safe_area(win);
            if area != win.arena.safe_area {
                // The next frame lays out around the keyboard; then the field is revealed.
                win.reveal_field = area.bottom > win.arena.safe_area.bottom;
                win.request_redraw();
            }
            s.sync_colour_scheme(win);
            s.sync_keyboard_text(win);
        });
    }

    fn sync_colour_scheme(&mut self, win: &mut WindowState) {
        let dark = ANDROID
            .get()
            .is_some_and(|android| android.config().ui_mode_night() == UiModeNight::Yes);
        if let Some(keyboard) = win.keyboard.as_mut()
            && keyboard.dark.replace(dark) != Some(dark)
        {
            self.app.on_system_theme(dark);
            self.mark_app_mutated();
            win.request_redraw();
        }
    }

    /// Applies what the user typed to the focused field, then hands the field back if it differs
    /// from the keyboard's copy: another field, a tap that moved the caret, a refused character.
    fn sync_keyboard_text(&mut self, win: &mut WindowState) {
        let (Some(key), Some(android)) = (win.arena.focused_auto_field(), ANDROID.get()) else {
            return;
        };
        let Some(keyboard) = win.keyboard.as_mut() else {
            return;
        };
        if !win.ime_allowed || keyboard.pending > 0 {
            return;
        }
        if let Some((edited, view)) = keyboard.field.as_mut()
            && *edited == key
        {
            let state = android.text_input_state();
            let selection = (
                char_index(&state.text, state.selection.start),
                char_index(&state.text, state.selection.end),
            );
            if view.text != state.text || view.selection != selection {
                let edit = view.update(state.text, selection);
                let first = view.first;
                let typed_key = edit.as_ref().and_then(|edit| edit.key);
                if let Some(edit) = edit {
                    win.arena
                        .auto_field_replace(key, edit.start, edit.end, &edit.text);
                }
                if let Some(typed_key) = typed_key {
                    self.handle_named_key(win, typed_key);
                } else {
                    win.arena
                        .auto_field_select(key, first + selection.0, first + selection.1);
                }
                self.flush_auto_field_events(win);
                self.reveal_auto_field_caret(win);
                win.request_redraw();
            }
        }
        // The key may have moved the focus. The next poll then sends the other field.
        if win.arena.focused_auto_field() != Some(key) {
            return;
        }
        let Some((text, caret, anchor)) = win.arena.auto_field_state(key) else {
            return;
        };
        let Some(keyboard) = win.keyboard.as_mut() else {
            return;
        };
        let other_field = keyboard.field.as_ref().is_none_or(|(k, _)| *k != key);
        let current = keyboard
            .field
            .as_ref()
            .is_some_and(|(k, view)| *k == key && view.is_current(text, caret, anchor));
        if !current || keyboard.show {
            let masked = win.arena.auto_field_masked(key);
            keyboard.show |= other_field;
            keyboard.send(key, KeyboardView::of(text, caret, anchor), masked);
        }
    }

    /// Back closes an open modal, then asks the app, then puts the app in the background.
    pub(super) fn handle_back(&mut self, win: &mut WindowState) {
        if let Some(action) = win.arena.modal_dismiss_action {
            self.dispatch_action(win, action);
            return;
        }
        let used = self.app.on_back();
        self.mark_app_mutated();
        if !used {
            with_activity(|env, activity| {
                env.call_method(
                    activity,
                    jni_str!("moveTaskToBack"),
                    jni_sig!("(Z)Z"),
                    &[JValue::Bool(true)],
                )?;
                Ok(())
            });
        }
    }
}
