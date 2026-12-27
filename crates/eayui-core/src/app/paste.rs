//! Cmd/Ctrl+V: files and images go to [`EayApp::on_paste_files`], text to the focused field or
//! [`EayApp::on_paste`].

use super::clipboard::{ClipboardData, png};
use super::runner::EayWindowRunner;
use super::window_state::WindowState;
use super::{DroppedFile, EayApp};

#[cfg(not(any(target_os = "ios", target_os = "android")))]
use super::UserEvent;

/// `data` as files: a picture becomes `image.png`, and text gives none.
pub(super) fn clipboard_files(data: ClipboardData) -> Vec<DroppedFile> {
    match data {
        ClipboardData::Files(paths) => paths.into_iter().map(DroppedFile::from_path_raw).collect(),
        ClipboardData::Image {
            width,
            height,
            rgba,
        } => png(width, height, &rgba)
            .map(|bytes| vec![DroppedFile::from_bytes_raw("image.png", bytes)])
            .unwrap_or_default(),
        ClipboardData::Text(_) => Vec::new(),
    }
}

impl<A: EayApp> EayWindowRunner<A> {
    /// Pastes the OS clipboard, falling back to the in-app one when there is none. Files come
    /// first, because file managers put their names beside them as text. An image comes last,
    /// because Office apps put a picture beside copied text.
    #[cfg(not(any(target_arch = "wasm32", target_os = "ios", target_os = "android")))]
    pub(super) fn paste_system_clipboard(&mut self, win: &mut WindowState) {
        use super::clipboard_desktop::{read, read_files, read_text};
        if self.paste_files(win, clipboard_files(ClipboardData::Files(read_files()))) {
            return;
        }
        let text = read_text();
        if text.as_deref() == Some("") {
            // A large picture takes a while to read and compress, so the window does not wait.
            let (proxy, window) = (self.access_proxy.clone(), win.window.id());
            super::clipboard::run(move || {
                let Ok(content) = read(&[super::ClipboardFormat::Image]) else {
                    return;
                };
                let files = clipboard_files(content.data);
                let text = String::new();
                let _ = proxy.send_event(UserEvent::Pasted(window, files, text));
            });
        }
        self.paste_text(win, text.unwrap_or_else(|| self.clipboard_text.clone()));
    }

    /// Pastes the text on the clipboard of the phone.
    #[cfg(any(target_os = "ios", target_os = "android"))]
    pub(super) fn paste_system_clipboard(&mut self, win: &mut WindowState) {
        let text = super::mobile::read_clipboard();
        self.paste_text(win, text.unwrap_or_else(|| self.clipboard_text.clone()));
    }

    /// Asks the browser for the text on the clipboard. winit prevents the keydown default, so
    /// the `paste` event fires only while the input helper has focus.
    #[cfg(target_arch = "wasm32")]
    pub(super) fn paste_system_clipboard(&mut self, win: &mut WindowState) {
        let Some(proxy) = self.proxy.clone() else {
            let cached = self.clipboard_text.clone();
            self.paste_text(win, cached);
            return;
        };
        let cb = wasm_bindgen::closure::Closure::once_into_js(move |text: Option<String>| {
            let _ = proxy.send_event(UserEvent::ClipboardRead(text));
        });
        super::runner_input::read_web_clipboard(&cb);
    }

    /// The answer to [`Self::paste_system_clipboard`], `None` when the browser refused.
    #[cfg(target_arch = "wasm32")]
    pub(super) fn apply_clipboard_read(&mut self, win: &mut WindowState, text: Option<String>) {
        if text.as_deref() == Some("")
            && let Some(proxy) = self.proxy.clone()
        {
            let window = win.window.id();
            super::clipboard_web::read_png(move |bytes| {
                let files = vec![DroppedFile::from_bytes_raw("image.png", bytes)];
                let _ = proxy.send_event(UserEvent::Pasted(window, files, String::new()));
            });
        }
        self.paste_text(win, text.unwrap_or_else(|| self.clipboard_text.clone()));
    }

    /// Handles [`UserEvent::Pasted`]: `text` is for an app that does not take the files.
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    pub(super) fn apply_paste(
        &mut self,
        window: winit::window::WindowId,
        files: Vec<DroppedFile>,
        text: String,
    ) {
        self.with_window(window, |s, win| {
            if !s.paste_files(win, files) {
                #[cfg(target_arch = "wasm32")]
                if !text.is_empty() {
                    s.clipboard_text.clone_from(&text);
                }
                s.paste_text(win, text);
            }
            win.request_redraw();
        });
    }

    /// Offers `files` to the app. Returns whether it took them.
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    fn paste_files(&mut self, win: &mut WindowState, files: Vec<DroppedFile>) -> bool {
        if files.is_empty() {
            return false;
        }
        let taken = self.app.on_paste_files(files);
        self.mark_app_mutated();
        win.request_redraw();
        taken
    }

    /// Inserts `text` into the focused uncontrolled field, or hands it to [`EayApp::on_paste`].
    fn paste_text(&mut self, win: &mut WindowState, text: String) {
        if text.is_empty() {
            return;
        }
        if win.arena.auto_field_insert(&text) {
            self.flush_auto_field_events(win);
            self.reveal_auto_field_caret(win);
        } else {
            self.app.on_paste(&text);
            self.mark_app_mutated();
        }
    }
}

/// Tells the app what the browser's `paste` event brought.
#[cfg(target_arch = "wasm32")]
pub(super) fn install_web_listener(
    proxy: winit::event_loop::EventLoopProxy<UserEvent>,
    window: winit::window::WindowId,
) {
    use wasm_bindgen::closure::Closure;

    let on_paste = Closure::<dyn FnMut(String, js_sys::Array)>::new(
        move |text: String, files: js_sys::Array| {
            let files = files
                .iter()
                .map(|file| {
                    let file = js_sys::Array::from(&file);
                    let name = file.get(0).as_string().unwrap_or_default();
                    let bytes = js_sys::Uint8Array::new(&file.get(1)).to_vec();
                    DroppedFile::from_bytes_raw(name, bytes)
                })
                .collect();
            let _ = proxy.send_event(UserEvent::Pasted(window, files, text));
        },
    );
    web::install_paste(on_paste.as_ref());
    on_paste.forget();
}

#[cfg(target_arch = "wasm32")]
mod web {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(inline_js = r#"
export function eayui_core_install_paste(onPaste) {
  window.addEventListener('paste', (ev) => {
    const data = ev.clipboardData;
    if (!data) return;
    const text = data.getData('text/plain') || '';
    const files = Array.from(data.files || []);
    // Office apps add a picture of the copied text. Only they add HTML as well.
    if (!files.length || (text && Array.from(data.types).includes('text/html'))) {
      onPaste(text, []);
      return;
    }
    // A folder cannot be read, so it is left out.
    Promise.all(files.map((file) => file.arrayBuffer().then(
      (buf) => [file.name, new Uint8Array(buf)],
      () => null
    ))).then((read) => onPaste(text, read.filter(Boolean)));
  });
}
"#)]
    extern "C" {
        #[wasm_bindgen(js_name = eayui_core_install_paste)]
        pub(super) fn install_paste(on_paste: &JsValue);
    }
}
