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
    wasm_clip::write_clipboard(text);
    #[cfg(not(target_arch = "wasm32"))]
    for (cmd, args) in native_clip::WRITERS {
        if native_clip::write(cmd, args, text) {
            return;
        }
    }
}

/// Reads plain text from the OS clipboard (native only; the web reads asynchronously).
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn read_system_clipboard() -> Option<String> {
    native_clip::READERS.iter().find_map(|(cmd, args)| {
        let out = std::process::Command::new(cmd).args(*args).output().ok()?;
        out.status
            .success()
            .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
    })
}

// shortcut: shells out to the platform clipboard tools instead of a clipboard crate;
// swap for `arboard` if a target lacks these tools.
#[cfg(not(target_arch = "wasm32"))]
mod native_clip {
    type Tool = (&'static str, &'static [&'static str]);
    #[cfg(target_os = "macos")]
    pub(super) const WRITERS: &[Tool] = &[("pbcopy", &[])];
    #[cfg(target_os = "macos")]
    pub(super) const READERS: &[Tool] = &[("pbpaste", &[])];
    #[cfg(target_os = "windows")]
    pub(super) const WRITERS: &[Tool] = &[(
        "powershell",
        &["-NoProfile", "-Command", "$input | Set-Clipboard"],
    )];
    #[cfg(target_os = "windows")]
    pub(super) const READERS: &[Tool] = &[(
        "powershell",
        &["-NoProfile", "-Command", "Get-Clipboard -Raw"],
    )];
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    pub(super) const WRITERS: &[Tool] = &[
        ("wl-copy", &[]),
        ("xclip", &["-selection", "clipboard"]),
        ("xsel", &["--clipboard", "--input"]),
    ];
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    pub(super) const READERS: &[Tool] = &[
        ("wl-paste", &["--no-newline"]),
        ("xclip", &["-o", "-selection", "clipboard"]),
        ("xsel", &["--clipboard", "--output"]),
    ];

    pub(super) fn write(cmd: &str, args: &[&str], text: &str) -> bool {
        use std::io::Write;
        use std::process::{Command, Stdio};
        let Ok(mut child) = Command::new(cmd).args(args).stdin(Stdio::piped()).spawn() else {
            return false;
        };
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(text.as_bytes());
        }
        child.wait().is_ok_and(|s| s.success())
    }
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
export function eayui_core_read_clipboard(cb) {
  try {
    if (navigator && navigator.clipboard && typeof navigator.clipboard.readText === 'function') {
      navigator.clipboard.readText().then((t) => cb(t || ''), () => cb(''));
      return;
    }
  } catch (_) {}
  cb('');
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
        #[wasm_bindgen(js_name = eayui_core_read_clipboard)]
        pub(super) fn read_clipboard(cb: &JsValue);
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
    /// Applies uncontrolled widget actions in the arena; forwards the rest to the app.
    pub(super) fn dispatch_action(&mut self, action: crate::ActionId) {
        if self.arena.auto_field_wrap_apply(action) {
            self.flush_auto_field_events();
            self.reveal_auto_field_caret();
        } else if !self.arena.auto_state_action(action) {
            self.deliver_action(action);
        }
    }

    /// Hands an activation to the app (see [`super::deliver`]).
    pub(super) fn deliver_action(&mut self, action: crate::ActionId) {
        super::deliver::action(&mut self.app, &self.arena, action);
    }

    /// Named-key routing: auto text fields first, then paging / focus / activation,
    /// then the app's `on_key_named`.
    pub(super) fn handle_named_key(&mut self, named: NamedKey) {
        let m = self.modifiers;
        let word = m.alt_key() || m.control_key();
        let vertical = match named {
            NamedKey::ArrowUp | NamedKey::ArrowDown => {
                self.auto_field_vertical_key(named == NamedKey::ArrowDown)
            }
            NamedKey::Home | NamedKey::End if !m.super_key() && !m.control_key() => {
                self.auto_field_home_end_key(named == NamedKey::End)
            }
            _ => false,
        };
        let mut consumed = vertical
            || self
                .arena
                .auto_field_key_named(named, m.shift_key(), word, m.super_key());
        match named {
            _ if consumed => {}
            NamedKey::PageDown => {
                let step = (self.arena.viewport_height * 0.7).max(240.0);
                let _ = self
                    .arena
                    .scroll_page(self.cursor_pos.0, self.cursor_pos.1, -step);
            }
            NamedKey::PageUp => {
                let step = (self.arena.viewport_height * 0.7).max(240.0);
                let _ = self
                    .arena
                    .scroll_page(self.cursor_pos.0, self.cursor_pos.1, step);
            }
            NamedKey::Tab => {
                // Focus list is from the previous frame; rebuild uses leftover
                // nodes only after view — so cycle using last frame's order via
                // persisted ActionId after a redraw rebuilds nodes.
                if self.modifiers.shift_key() {
                    self.arena.focus_prev();
                } else {
                    self.arena.focus_next();
                }
                consumed = true;
            }
            NamedKey::Enter => {
                if !self.arena.text_capture
                    && self.arena.is_keyboard_focus_visible()
                    && let Some(action) = self.arena.focused_action()
                {
                    self.dispatch_action(action);
                    consumed = true;
                }
            }
            // Space activates keyboard focus unless a text field owns capture.
            NamedKey::Space => {
                // winit reports Space as a named key, not text: a focused
                // field still needs it as a typed character.
                if self.arena.text_capture {
                    self.app.on_text_input(" ");
                    consumed = true;
                } else if self.arena.is_keyboard_focus_visible()
                    && let Some(action) = self.arena.focused_action()
                {
                    self.dispatch_action(action);
                    consumed = true;
                }
            }
            NamedKey::Escape => {
                if let Some(action) = self.arena.modal_dismiss_action {
                    self.dispatch_action(action);
                    consumed = true;
                }
            }
            NamedKey::ArrowUp
            | NamedKey::ArrowDown
            | NamedKey::ArrowLeft
            | NamedKey::ArrowRight
            | NamedKey::Home
            | NamedKey::End => match self.arena.focus_group_key(named) {
                crate::element::FocusGroupStep::Unhandled => {}
                crate::element::FocusGroupStep::Moved(_) => {
                    consumed = true;
                }
                crate::element::FocusGroupStep::MovedAndActivate(action) => {
                    self.dispatch_action(action);
                    consumed = true;
                }
            },
            _ => {}
        }
        if !consumed {
            self.app.on_key_named(named, self.modifiers);
        }
    }

    /// Laid-out caret stops of auto field `key`'s bound text node (same shaping and
    /// wrap width as the renderer), plus the node's origin.
    fn auto_field_stops(&mut self, key: u64) -> Option<(Vec<crate::text::CaretStop>, f32, f32)> {
        let node = self
            .arena
            .auto_field_text_node(key)
            .and_then(|n| self.arena.nodes.get(n))?;
        let crate::element::NodeKind::Text {
            content,
            font_size,
            weight,
            family,
            ..
        } = &node.kind
        else {
            return None;
        };
        let b = node.computed_bounds;
        let max_width = (!node.style.no_wrap && b.width > 0.0).then_some(b.width + 1.0);
        let stops = self
            .text_engine
            .caret_stops(content, *font_size, *weight, *family, max_width);
        Some((stops, b.x, b.y))
    }

    /// Char index in auto field `key` under logical point `(x, y)`, using the same
    /// shaping as the renderer. The text end (`usize::MAX`, clamped by the field) when
    /// no text node is bound (placeholder, or formatted text shown only while unfocused).
    pub(super) fn auto_field_index_at(&mut self, key: u64, x: f32, y: f32) -> usize {
        self.auto_field_stops(key)
            .map_or(usize::MAX, |(stops, bx, by)| {
                crate::text::caret_index_at(&stops, x - bx, y - by)
            })
    }

    /// Forwards built-in text field edits / submits to the app.
    pub(super) fn flush_auto_field_events(&mut self) {
        if let Some((blurred, focused, action)) = self.arena.take_auto_field_focus_change() {
            if let Some(field) = blurred {
                self.app.on_field_focus(field, false);
            }
            if let Some(field) = focused {
                // App focus action first: some toggle focus based on the previous state.
                if let Some(action) = action {
                    self.deliver_action(action);
                }
                self.app.on_field_focus(field, true);
            }
        }
        for (field, text) in self.arena.take_auto_field_changes() {
            self.app.on_field_change(field, &text);
        }
        if let Some((field, action)) = self.arena.take_auto_field_submit() {
            self.app.on_field_submit(field);
            if let Some(action) = action {
                self.dispatch_action(action);
            }
        }
    }

    /// Scrolls the focused auto field's viewport (vertical and / or horizontal) so
    /// its caret stays visible while typing or moving with the keyboard.
    pub(super) fn reveal_auto_field_caret(&mut self) {
        let Some(key) = self.arena.focused_auto_field() else {
            return;
        };
        let (Some(caret), Some(box_id)) = (
            self.arena.auto_field_caret(key),
            self.arena.auto_field_scroll(key),
        ) else {
            return;
        };
        let Some((stops, text_x, text_y)) = self.auto_field_stops(key) else {
            return;
        };
        let (Some(stop), Some(view)) = (stops.get(caret), self.arena.nodes.get(box_id)) else {
            return;
        };
        let (b, pad) = (view.computed_bounds, view.style.padding);
        // How far `[lo, hi]` sticks out of the visible `[start, end]` range.
        let overflow = |lo: f32, hi: f32, start: f32, end: f32| {
            if lo < start {
                lo - start
            } else if hi > end {
                hi - end
            } else {
                0.0
            }
        };
        let y = view.style.scroll_id.map(|sid| {
            let top = text_y + stop.top;
            let d = overflow(
                top,
                top + stop.height,
                b.y + pad.top,
                b.y + b.height - pad.bottom,
            );
            (sid, view.scroll_offset_y + d, d)
        });
        let x = view.style.scroll_x_id.map(|sid| {
            let cx = text_x + stop.x;
            let d = overflow(
                cx - 1.0,
                cx + 2.0,
                b.x + pad.left,
                b.x + b.width - pad.right,
            );
            (sid, view.scroll_offset_x + d, d)
        });
        if let Some((sid, off, d)) = y
            && d != 0.0
        {
            self.arena.set_scroll_offset(sid, off);
        }
        if let Some((sid, off, d)) = x
            && d != 0.0
        {
            self.arena.set_scroll_offset_x(sid, off);
        }
    }

    /// Up / Down in the focused auto field by visual (wrapped) line.
    fn auto_field_vertical_key(&mut self, down: bool) -> bool {
        let Some(key) = self.arena.focused_auto_field() else {
            return false;
        };
        let Some((stops, _, _)) = self.auto_field_stops(key) else {
            return false;
        };
        let m = self.modifiers;
        self.arena
            .auto_field_vertical(&stops, down, m.shift_key(), m.super_key())
    }

    fn auto_field_home_end_key(&mut self, end: bool) -> bool {
        let Some(key) = self.arena.focused_auto_field() else {
            return false;
        };
        let Some((stops, _, _)) = self.auto_field_stops(key) else {
            return false;
        };
        let shift = self.modifiers.shift_key();
        self.arena.auto_field_home_end(&stops, end, shift)
    }

    pub(super) fn handle_shortcut(&mut self, ch: &str) {
        // Select all / copy / cut inside a focused uncontrolled text field.
        let lower = ch.to_ascii_lowercase();
        if lower == "a" && self.arena.auto_field_select_all() {
            return;
        }
        if (lower == "c" || lower == "x")
            && let Some(text) = self.arena.auto_field_copy(lower == "x")
        {
            if !text.is_empty() {
                self.clipboard_text = text.clone();
                write_system_clipboard(&text);
            }
            return;
        }
        if lower == "z" || lower == "y" {
            let redo = lower == "y" || self.modifiers.shift_key();
            if !self.arena.auto_field_undo(redo) {
                self.app.on_undo(redo);
            }
            return;
        }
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
            self.paste_system_clipboard();
        }
    }

    /// Pastes the OS/browser clipboard into the focused field, falling back to
    /// the in-app clipboard when the system one is unavailable.
    fn paste_system_clipboard(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let text = read_system_clipboard().filter(|t| !t.is_empty());
            self.paste_text(text.unwrap_or_else(|| self.clipboard_text.clone()));
        }
        #[cfg(target_arch = "wasm32")]
        {
            // winit prevents the keydown default, so the browser `paste` event never
            // fires for Cmd/Ctrl+V; read the clipboard explicitly instead.
            let Some(proxy) = self.proxy.clone() else {
                let cached = self.clipboard_text.clone();
                self.paste_text(cached);
                return;
            };
            let cb = wasm_bindgen::closure::Closure::once_into_js(move |text: String| {
                let _ = proxy.send_event(super::UserEvent::ClipboardRead(text));
            });
            wasm_clip::read_clipboard(&cb);
        }
    }

    /// Inserts `text` into the focused uncontrolled field, or hands it to [`EayApp::on_paste`].
    pub(super) fn paste_text(&mut self, text: String) {
        if text.is_empty() {
            return;
        }
        if self.arena.auto_field_insert(&text) {
            self.flush_auto_field_events();
            self.reveal_auto_field_caret();
        } else {
            self.app.on_paste(&text);
        }
    }
}
