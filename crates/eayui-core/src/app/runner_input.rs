use super::EayApp;
use super::runner::EayWindowRunner;
use super::window_state::WindowState;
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
///
/// On native, a failure is silent: the caller already keeps the text in the
/// in-app clipboard, which paste falls back to.
pub(super) fn write_system_clipboard(text: &str) {
    #[cfg(target_arch = "wasm32")]
    wasm_clip::write_clipboard(text);
    #[cfg(any(target_os = "ios", target_os = "android"))]
    super::mobile::write_clipboard(text);
    #[cfg(not(any(target_arch = "wasm32", target_os = "ios", target_os = "android")))]
    let _ = native_clip::write(text);
}

/// Reads plain text from the OS clipboard (native only; the web reads asynchronously).
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn read_system_clipboard() -> Option<String> {
    #[cfg(any(target_os = "ios", target_os = "android"))]
    return super::mobile::read_clipboard();
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    native_clip::read()
}

/// Desktop clipboard through `arboard`: no child process per operation.
#[cfg(not(any(target_arch = "wasm32", target_os = "ios", target_os = "android")))]
mod native_clip {
    use std::cell::RefCell;

    thread_local! {
        // Kept alive on the UI thread: X11 drops copied text once the last handle is gone.
        static CLIPBOARD: RefCell<Option<arboard::Clipboard>> = const { RefCell::new(None) };
    }

    /// Runs `op` on the shared handle, opening it on first use. A failed call drops the
    /// handle so the next call reopens it (for example after the display server restarts).
    fn with<T>(op: impl FnOnce(&mut arboard::Clipboard) -> Result<T, arboard::Error>) -> Option<T> {
        CLIPBOARD.with(|cell| {
            let mut slot = cell.borrow_mut();
            if slot.is_none() {
                *slot = arboard::Clipboard::new().ok();
            }
            let result = op(slot.as_mut()?);
            if result.is_err() {
                *slot = None;
            }
            result.ok()
        })
    }

    pub(super) fn write(text: &str) -> bool {
        with(|cb| cb.set_text(text)).is_some()
    }

    pub(super) fn read() -> Option<String> {
        with(|cb| cb.get_text()).filter(|text| !text.is_empty())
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
    /// Hands a dispatched message to `update`. Returns `false` if its type does not match.
    pub(super) fn deliver_dispatched_message(
        &mut self,
        boxed: Box<dyn std::any::Any + Send>,
    ) -> bool {
        match boxed.downcast::<A::Msg>() {
            Ok(msg) => {
                self.app.update(*msg);
                true
            }
            Err(_) => {
                debug_assert!(
                    false,
                    "AppHandle::dispatch received a message whose type does not match EayApp::Msg"
                );
                false
            }
        }
    }

    /// Updates the OS/browser mouse cursor icon if the hovered node's [`CursorStyle`] changed.
    pub(super) fn sync_cursor(&mut self, win: &mut WindowState) {
        let is_dragging = win.drag_target.is_some() || win.scrollbar_drag.is_some();
        let next = win
            .arena
            .hit_test_cursor(win.cursor_pos.0, win.cursor_pos.1, is_dragging);
        if next != win.last_cursor {
            win.last_cursor = next;
            win.window.set_cursor(cursor_style_to_winit(next));
        }
    }

    /// Handles 2D mouse wheel / trackpad scroll including `Shift + Wheel` horizontal fallback.
    pub(super) fn handle_wheel(&mut self, win: &mut WindowState, delta: MouseScrollDelta) -> bool {
        let scale = win.scale_factor.max(0.1);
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
            changed |= win
                .arena
                .scroll_by_x(win.cursor_pos.0, win.cursor_pos.1, dx);
        }
        if dy.abs() > 0.01 {
            changed |= win
                .arena
                .scroll_page(win.cursor_pos.0, win.cursor_pos.1, dy);
        }
        changed
    }

    /// Handles `Cmd/Ctrl` keyboard shortcuts (`A`, `C`, `X`, `V`, `K`).
    /// Applies uncontrolled widget actions in the arena; forwards the rest to the app.
    pub(super) fn dispatch_action(&mut self, win: &mut WindowState, action: crate::ActionId) {
        let action = win
            .arena
            .shift_alternate(action, self.modifiers.shift_key());
        if win.arena.auto_field_wrap_apply(action) || win.arena.auto_field_clear_apply(action) {
            self.flush_auto_field_events(win);
            self.reveal_auto_field_caret(win);
        } else if !win.arena.auto_state_action(action) {
            self.deliver_action(win, action);
        }
    }

    /// Hands an activation to the app (see [`super::deliver`]) and marks sibling windows dirty.
    pub(super) fn deliver_action(&mut self, win: &mut WindowState, action: crate::ActionId) {
        if super::deliver::action(&mut self.app, &win.arena, action) {
            self.mark_app_mutated();
        }
    }

    /// Named-key routing: auto text fields first, then paging / focus / activation,
    /// then the app's `on_key_named`.
    pub(super) fn handle_named_key(&mut self, win: &mut WindowState, named: NamedKey) {
        #[cfg(feature = "devtools")]
        if win.overlay.key(named) {
            return;
        }
        let m = self.modifiers;
        let word = m.alt_key() || m.control_key();
        let vertical = match named {
            NamedKey::ArrowUp | NamedKey::ArrowDown => {
                self.auto_field_vertical_key(win, named == NamedKey::ArrowDown)
            }
            NamedKey::Home | NamedKey::End if !m.super_key() && !m.control_key() => {
                self.auto_field_home_end_key(win, named == NamedKey::End)
            }
            _ => false,
        };
        let mut consumed = vertical
            || win
                .arena
                .auto_field_key_named(named, m.shift_key(), word, m.super_key())
            || (!m.shift_key() && self.adjust_focused_key(win, named))
            || self.route_focus_group_key(win, named, m.shift_key());
        match named {
            _ if consumed => {}
            NamedKey::PageDown => {
                let step = (win.arena.viewport_height * 0.7).max(240.0);
                let _ = win
                    .arena
                    .scroll_page(win.cursor_pos.0, win.cursor_pos.1, -step);
            }
            NamedKey::PageUp => {
                let step = (win.arena.viewport_height * 0.7).max(240.0);
                let _ = win
                    .arena
                    .scroll_page(win.cursor_pos.0, win.cursor_pos.1, step);
            }
            NamedKey::Tab => {
                // Focus list is from the previous frame; rebuild uses leftover
                // nodes only after view — so cycle using last frame's order via
                // persisted ActionId after a redraw rebuilds nodes.
                if self.modifiers.shift_key() {
                    win.arena.focus_prev();
                } else {
                    win.arena.focus_next();
                }
                consumed = true;
            }
            NamedKey::Enter => {
                if !win.arena.text_capture
                    && win.arena.is_keyboard_focus_visible()
                    && let Some(action) = win.arena.focused_action()
                {
                    self.dispatch_action(win, action);
                    consumed = true;
                }
            }
            // Space activates keyboard focus unless a text field owns capture.
            NamedKey::Space => {
                // winit reports Space as a named key, not text: a focused
                // field still needs it as a typed character.
                if win.arena.text_capture {
                    self.app.on_text_input(" ");
                    self.mark_app_mutated();
                    consumed = true;
                } else if win.arena.is_keyboard_focus_visible()
                    && let Some(action) = win.arena.focused_action()
                {
                    self.dispatch_action(win, action);
                    consumed = true;
                }
            }
            NamedKey::Escape => {
                if let Some(action) = win.arena.modal_dismiss_action {
                    self.dispatch_action(win, action);
                    consumed = true;
                } else if win.arena.has_open_tooltip {
                    win.arena.dismiss_tooltips();
                    consumed = true;
                }
            }
            _ => {}
        }
        if !consumed {
            self.app.on_key_named(named, self.modifiers);
            self.mark_app_mutated();
        }
    }

    /// Laid-out caret stops of auto field `key`'s bound text node (same shaping and
    /// wrap width as the renderer), plus the node's origin.
    pub(super) fn auto_field_stops(
        &mut self,
        win: &mut WindowState,
        key: u64,
    ) -> Option<(Vec<crate::text::CaretStop>, f32, f32)> {
        let node = win
            .arena
            .auto_field_text_node(key)
            .and_then(|n| win.arena.nodes.get(n))?;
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
    pub(super) fn auto_field_index_at(
        &mut self,
        win: &mut WindowState,
        key: u64,
        x: f32,
        y: f32,
    ) -> usize {
        self.auto_field_stops(win, key)
            .map_or(usize::MAX, |(stops, bx, by)| {
                crate::text::caret_index_at(&stops, x - bx, y - by)
            })
    }

    /// Extends an in-progress pointer drag-selection in the focused auto field to the
    /// pointer. Dragging past the box edge keeps scrolling (via the pending scroll redraw)
    /// until the caret reaches the text end.
    pub(super) fn update_auto_field_drag(&mut self, win: &mut WindowState) {
        if let Some(key) = win.auto_field_drag {
            let index = self.auto_field_index_at(win, key, win.cursor_pos.0, win.cursor_pos.1);
            win.arena.auto_field_drag(key, index);
            self.reveal_auto_field_caret(win);
        }
    }

    /// Forwards built-in text field edits / submits to the app.
    pub(super) fn flush_auto_field_events(&mut self, win: &mut WindowState) {
        if let Some((blurred, focused, action)) = win.arena.take_auto_field_focus_change() {
            if let Some(field) = blurred {
                self.app.on_field_focus(field, false);
                self.mark_app_mutated();
            }
            if let Some(field) = focused {
                // App focus action first: some toggle focus based on the previous state.
                if let Some(action) = action {
                    self.deliver_action(win, action);
                }
                self.app.on_field_focus(field, true);
                self.mark_app_mutated();
            }
        }
        for (field, text) in win.arena.take_auto_field_changes() {
            self.app.on_field_change(field, &text);
            self.mark_app_mutated();
        }
        if let Some((field, action)) = win.arena.take_auto_field_submit() {
            self.app.on_field_submit(field);
            self.mark_app_mutated();
            if let Some(action) = action {
                self.dispatch_action(win, action);
            }
        }
        self.sync_ime(win);
    }

    /// Scrolls the focused auto field's viewport (vertical and / or horizontal) so
    /// its caret stays visible while typing or moving with the keyboard.
    pub(super) fn reveal_auto_field_caret(&mut self, win: &mut WindowState) {
        let Some(key) = win.arena.focused_auto_field() else {
            return;
        };
        let (Some(caret), Some(box_id)) = (
            win.arena.auto_field_caret(key),
            win.arena.auto_field_scroll(key),
        ) else {
            return;
        };
        let Some((stops, text_x, text_y)) = self.auto_field_stops(win, key) else {
            return;
        };
        let (Some(stop), Some(view)) = (stops.get(caret), win.arena.nodes.get(box_id)) else {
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
            win.arena.set_scroll_offset(sid, off);
        }
        if let Some((sid, off, d)) = x
            && d != 0.0
        {
            win.arena.set_scroll_offset_x(sid, off);
        }
    }

    /// Up / Down in the focused auto field by visual (wrapped) line.
    fn auto_field_vertical_key(&mut self, win: &mut WindowState, down: bool) -> bool {
        let Some(key) = win.arena.focused_auto_field() else {
            return false;
        };
        let Some((stops, _, _)) = self.auto_field_stops(win, key) else {
            return false;
        };
        let m = self.modifiers;
        win.arena
            .auto_field_vertical(&stops, down, m.shift_key(), m.super_key())
    }

    fn auto_field_home_end_key(&mut self, win: &mut WindowState, end: bool) -> bool {
        let Some(key) = win.arena.focused_auto_field() else {
            return false;
        };
        let Some((stops, _, _)) = self.auto_field_stops(win, key) else {
            return false;
        };
        let shift = self.modifiers.shift_key();
        win.arena.auto_field_home_end(&stops, end, shift)
    }

    pub(super) fn handle_shortcut(
        &mut self,
        win: &mut WindowState,
        ch: &str,
        physical: winit::keyboard::PhysicalKey,
    ) {
        let key = crate::shortcut_ascii_key(ch, physical);
        let primary = crate::is_primary_modifier(self.modifiers);
        #[cfg(feature = "devtools")]
        if primary && self.modifiers.shift_key() && key == Some('i') {
            return win.overlay.toggle();
        }

        // 1. Built-in text field shortcuts keep priority while a field is focused.
        if primary && let Some(k) = key {
            if k == 'a' && win.arena.auto_field_select_all() {
                return;
            }
            if (k == 'c' || k == 'x')
                && let Some(text) = win.arena.auto_field_copy(k == 'x')
            {
                if !text.is_empty() {
                    self.clipboard_text = text.clone();
                    write_system_clipboard(&text);
                }
                return;
            }
            if k == 'v' && win.arena.focused_auto_field().is_some() {
                self.paste_system_clipboard(win);
                return;
            }
            if (k == 'z' || k == 'y')
                && win
                    .arena
                    .auto_field_undo(k == 'y' || self.modifiers.shift_key())
            {
                return;
            }
        }

        // 2. App-declared typed shortcuts (`UiArena::on_shortcut`).
        if let Some(k) = key
            && let Some(action) = win.arena.match_shortcut(k, self.modifiers)
        {
            self.dispatch_action(win, action);
            return;
        }
        if self.route_typeahead_char(win, ch) {
            return;
        }

        // 3. Built-in clipboard / undo hooks on `EayApp`.
        if primary && let Some(k) = key {
            match k {
                'a' => {
                    self.app.on_select_all();
                    self.mark_app_mutated();
                    return;
                }
                'c' => {
                    if let Some(copied) = self.app.on_copy() {
                        self.clipboard_text = copied.clone();
                        write_system_clipboard(&copied);
                    }
                    self.mark_app_mutated();
                    return;
                }
                'x' => {
                    if let Some(cut) = self.app.on_cut() {
                        self.clipboard_text = cut.clone();
                        write_system_clipboard(&cut);
                    }
                    self.mark_app_mutated();
                    return;
                }
                'v' => {
                    self.paste_system_clipboard(win);
                    return;
                }
                'z' | 'y' => {
                    let redo = k == 'y' || self.modifiers.shift_key();
                    self.app.on_undo(redo);
                    self.mark_app_mutated();
                    return;
                }
                _ => {}
            }
        }

        // 4. Fall through to the app so no shortcut (`Ctrl+S`, `Ctrl+F`, `Cmd+K`, ...) is swallowed.
        let mut buf = [0u8; 4];
        let eff = key.map_or(ch, |k| k.encode_utf8(&mut buf));
        self.app.on_key_char(eff, self.modifiers);
        self.mark_app_mutated();
    }

    /// Pastes the OS/browser clipboard into the focused field, falling back to
    /// the in-app clipboard when the system one is unavailable.
    fn paste_system_clipboard(&mut self, win: &mut WindowState) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let text = read_system_clipboard().filter(|t| !t.is_empty());
            self.paste_text(win, text.unwrap_or_else(|| self.clipboard_text.clone()));
        }
        #[cfg(target_arch = "wasm32")]
        {
            // winit prevents the keydown default, so the browser `paste` event never
            // fires for Cmd/Ctrl+V; read the clipboard explicitly instead.
            let Some(proxy) = self.proxy.clone() else {
                let cached = self.clipboard_text.clone();
                self.paste_text(win, cached);
                return;
            };
            let cb = wasm_bindgen::closure::Closure::once_into_js(move |text: String| {
                let _ = proxy.send_event(super::UserEvent::ClipboardRead(text));
            });
            wasm_clip::read_clipboard(&cb);
        }
    }

    /// Inserts `text` into the focused uncontrolled field, or hands it to [`EayApp::on_paste`].
    pub(super) fn paste_text(&mut self, win: &mut WindowState, text: String) {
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
