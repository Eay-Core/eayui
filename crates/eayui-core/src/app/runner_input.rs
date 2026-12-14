use super::EayApp;
use super::runner::EayWindowRunner;
use crate::element::CursorStyle;
use winit::event::MouseScrollDelta;
use winit::keyboard::NamedKey;
use winit::window::CursorIcon;

/// Maps an [`CursorStyle`] to its platform `winit::window::CursorIcon`.
pub(super) fn cursor_style_to_winit(style: CursorStyle) -> CursorIcon {
    match style {
        CursorStyle::Default => CursorIcon::Default,
        CursorStyle::Pointer => CursorIcon::Pointer,
        CursorStyle::Text => CursorIcon::Text,
        CursorStyle::Grab => CursorIcon::Grab,
        CursorStyle::Grabbing => CursorIcon::Grabbing,
        CursorStyle::ColResize => CursorIcon::ColResize,
        CursorStyle::RowResize => CursorIcon::RowResize,
        CursorStyle::Crosshair => CursorIcon::Crosshair,
        CursorStyle::NotAllowed => CursorIcon::NotAllowed,
    }
}

/// Writes `text` to the browser or OS clipboard when available.
pub(super) fn write_system_clipboard(text: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        wasm_clip::write_clipboard(text);
    }
    #[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
    {
        use std::io::Write;
        use std::process::{Command, Stdio};
        if let Ok(mut child) = Command::new("pbcopy").stdin(Stdio::piped()).spawn() {
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(text.as_bytes());
            }
            let _ = child.wait();
        }
    }
    #[cfg(all(not(target_arch = "wasm32"), not(target_os = "macos")))]
    let _ = text;
}

#[cfg(target_arch = "wasm32")]
mod wasm_clip {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(inline_js = r#"
export function eayui_core_write_clipboard(text) {
  try {
    if (navigator && navigator.clipboard && typeof navigator.clipboard.writeText === 'function') {
      navigator.clipboard.writeText(text).catch(() => {});
    }
  } catch (_) {}
}
export function eayui_core_paste_text(ev) {
  try {
    if (ev && ev.clipboardData && typeof ev.clipboardData.getData === 'function') {
      return ev.clipboardData.getData('text/plain') || '';
    }
  } catch (_) {}
  return '';
}
"#)]
    extern "C" {
        #[wasm_bindgen(js_name = eayui_core_write_clipboard)]
        pub(super) fn write_clipboard(text: &str);
        #[wasm_bindgen(js_name = eayui_core_paste_text)]
        pub(super) fn extract_paste_text(ev: &JsValue) -> String;
    }
}

#[cfg(target_arch = "wasm32")]
pub(super) fn extract_wasm_paste_text(ev: &wasm_bindgen::JsValue) -> String {
    wasm_clip::extract_paste_text(ev)
}

impl<A: EayApp> EayWindowRunner<A> {
    /// Updates the OS/browser mouse cursor icon if the hovered node's [`CursorStyle`] changed.
    pub(super) fn sync_cursor(&mut self) {
        let is_dragging = self.drag_target.is_some() || self.scrollbar_drag.is_some();
        let next = self
            .arena
            .hit_test_cursor(self.cursor_pos.0, self.cursor_pos.1, is_dragging);
        if next != self.last_cursor {
            self.last_cursor = next;
            if let Some(win) = &self.window {
                win.set_cursor(cursor_style_to_winit(next));
            }
        }
    }

    /// Handles 2D mouse wheel / trackpad scroll including `Shift + Wheel` horizontal fallback.
    pub(super) fn handle_wheel(&mut self, delta: MouseScrollDelta) -> bool {
        let scale = self.scale_factor.max(0.1);
        let (mut dx, mut dy) = match delta {
            MouseScrollDelta::LineDelta(x, y) => (x * 42.0, y * 42.0),
            MouseScrollDelta::PixelDelta(pos) => (pos.x as f32 / scale, pos.y as f32 / scale),
        };
        if self.modifiers.shift_key() && dx.abs() < 0.1 && dy.abs() > 0.01 {
            dx = dy;
            dy = 0.0;
        }
        let mut changed = false;
        if dx.abs() > 0.01 {
            changed |= self
                .arena
                .scroll_by_x(self.cursor_pos.0, self.cursor_pos.1, dx);
        }
        if dy.abs() > 0.01 {
            changed |= self
                .arena
                .scroll_page(self.cursor_pos.0, self.cursor_pos.1, dy);
        }
        changed
    }

    /// Handles `Cmd/Ctrl` keyboard shortcuts (`A`, `C`, `X`, `V`, `K`).
    pub(super) fn handle_shortcut(&mut self, ch: &str) {
        if ch.eq_ignore_ascii_case("k") {
            self.app.on_key_named(NamedKey::F1, self.modifiers);
        } else if ch.eq_ignore_ascii_case("a") {
            self.app.on_select_all();
        } else if ch.eq_ignore_ascii_case("c") {
            if let Some(copied) = self.app.on_copy() {
                self.clipboard_text = copied.clone();
                write_system_clipboard(&copied);
            }
        } else if ch.eq_ignore_ascii_case("x") {
            if let Some(cut) = self.app.on_cut() {
                self.clipboard_text = cut.clone();
                write_system_clipboard(&cut);
            }
        } else if ch.eq_ignore_ascii_case("v") {
            #[cfg(not(target_arch = "wasm32"))]
            {
                if !self.clipboard_text.is_empty() {
                    let pasted = self.clipboard_text.clone();
                    self.app.on_paste(&pasted);
                }
            }
            #[cfg(target_arch = "wasm32")]
            {
                // On WASM the browser also fires a `paste` event with system clipboard text;
                // if we have cached in-app text and the browser doesn't trigger paste immediately,
                // wait for the browser `paste` event or fall back if no paste event arrives.
                if !self.wasm_paste_listener_ready && !self.clipboard_text.is_empty() {
                    let pasted = self.clipboard_text.clone();
                    self.app.on_paste(&pasted);
                }
            }
        }
    }
}
