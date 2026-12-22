//! Hidden DOM `<textarea>` helper for browser IME composition (#96).
//!
//! Follows the four rules in `docs/ARCHITECTURE.md` section 6 ("Web DOM Scope"):
//! 1. Never visible and never part of layout, painting, or hit-testing.
//! 2. Created and owned by the `eayui-core` WASM runner; no public API exposes it.
//! 3. Minimal inline styling only to stay invisible and sit at the caret.
//! 4. Gated behind `#[cfg(target_arch = "wasm32")]`.

use super::UserEvent;
use std::cell::Cell;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{CompositionEvent, HtmlElement, HtmlTextAreaElement, InputEvent, KeyboardEvent};
use winit::event::Ime;
use winit::event_loop::EventLoopProxy;
use winit::keyboard::{ModifiersState, NamedKey};

const HELPER_STYLE: &str = "\
position:fixed;left:0px;top:0px;width:1px;height:1px;opacity:0;\
border:0;padding:0;margin:0;outline:none;pointer-events:none;\
resize:none;overflow:hidden;z-index:-1;";

/// Runner-owned hidden `<textarea>` that captures browser IME composition events
/// while an `eayui` text field holds focus.
pub(super) struct WebImeHelper {
    el: HtmlTextAreaElement,
    focused: bool,
    /// Field last written by [`Self::describe`].
    described: Option<super::access_dom::Element>,
}

impl WebImeHelper {
    /// Creates the hidden `<textarea>`, appends it to `document.body`, and attaches
    /// composition, input, and keydown listeners that forward to `proxy`.
    pub(super) fn install(proxy: EventLoopProxy<UserEvent>) -> Option<Self> {
        let doc = web_sys::window()?.document()?;
        let body = doc.body()?;
        let el: HtmlTextAreaElement = doc.create_element("textarea").ok()?.dyn_into().ok()?;
        let _ = el.set_attribute("aria-hidden", "true");
        let _ = el.set_attribute("tabindex", "-1");
        let _ = el.set_attribute("autocomplete", "off");
        let _ = el.set_attribute("autocorrect", "off");
        let _ = el.set_attribute("autocapitalize", "off");
        let _ = el.set_attribute("spellcheck", "false");
        let _ = el.set_attribute("style", HELPER_STYLE);
        body.append_child(&el).ok()?;

        let composing = Rc::new(Cell::new(false));
        attach_composition_listeners(&el, &proxy, &composing);
        attach_input_and_key_listeners(&el, &proxy, &composing);

        Some(Self {
            el,
            focused: false,
            described: None,
        })
    }

    /// Focuses the helper while an `eayui` text field is focused, or blurs it and
    /// returns focus to `#eayui-canvas` otherwise.
    pub(super) fn set_focused(&mut self, focused: bool) {
        if focused == self.focused {
            return;
        }
        self.focused = focused;
        self.el.set_value("");
        if focused {
            let _ = self.el.focus();
        } else {
            let _ = self.el.blur();
            refocus_canvas();
        }
    }

    /// Lets a screen reader present the helper as the text field it types into. The typed text
    /// is drawn on the canvas and the helper is always empty, so the current value goes into
    /// the description.
    pub(super) fn describe(&mut self, field: Option<&super::access_dom::Element>) {
        let field = field.filter(|_| self.focused);
        if field == self.described.as_ref() {
            return;
        }
        self.described = field.cloned();
        let Some(field) = field else {
            let _ = self.el.set_attribute("aria-hidden", "true");
            return;
        };
        let _ = self.el.remove_attribute("aria-hidden");
        for name in ["aria-label", "aria-invalid", "aria-multiline"] {
            match field.attrs.get(name) {
                Some(value) => self.el.set_attribute(name, value),
                None => self.el.remove_attribute(name),
            }
            .unwrap_or_default();
        }
        let _ = self.el.set_attribute("aria-description", &field.text);
    }

    /// Positions the hidden element at the logical CSS caret rect so the browser's
    /// IME candidate window opens next to the caret.
    pub(super) fn set_caret_rect(&self, x: f64, y: f64, height: f64) {
        let style = self.el.style();
        let _ = style.set_property("left", &format!("{x:.1}px"));
        let _ = style.set_property("top", &format!("{y:.1}px"));
        let _ = style.set_property("height", &format!("{:.1}px", height.max(1.0)));
    }
}

fn refocus_canvas() {
    if let Some(canvas) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id("eayui-canvas"))
        .and_then(|el| el.dyn_into::<HtmlElement>().ok())
    {
        let _ = canvas.focus();
    }
}

fn attach_composition_listeners(
    el: &HtmlTextAreaElement,
    proxy: &EventLoopProxy<UserEvent>,
    composing: &Rc<Cell<bool>>,
) {
    let p = proxy.clone();
    let c = composing.clone();
    let on_start = Closure::<dyn FnMut(CompositionEvent)>::new(move |_ev: CompositionEvent| {
        c.set(true);
        let _ = p.send_event(UserEvent::WebIme(Ime::Enabled));
    });
    let _ =
        el.add_event_listener_with_callback("compositionstart", on_start.as_ref().unchecked_ref());
    on_start.forget();

    let p = proxy.clone();
    let c = composing.clone();
    let on_update = Closure::<dyn FnMut(CompositionEvent)>::new(move |ev: CompositionEvent| {
        c.set(true);
        let data = ev.data().unwrap_or_default();
        let len = data.len();
        let _ = p.send_event(UserEvent::WebIme(Ime::Preedit(data, Some((len, len)))));
    });
    let _ = el
        .add_event_listener_with_callback("compositionupdate", on_update.as_ref().unchecked_ref());
    on_update.forget();

    let p = proxy.clone();
    let c = composing.clone();
    let el_end = el.clone();
    let on_end = Closure::<dyn FnMut(CompositionEvent)>::new(move |ev: CompositionEvent| {
        c.set(false);
        let data = ev.data().unwrap_or_default();
        el_end.set_value("");
        let _ = p.send_event(UserEvent::WebIme(Ime::Commit(data)));
    });
    let _ = el.add_event_listener_with_callback("compositionend", on_end.as_ref().unchecked_ref());
    on_end.forget();

    let p = proxy.clone();
    let c = composing.clone();
    let el_blur = el.clone();
    let on_blur = Closure::<dyn FnMut()>::new(move || {
        if c.replace(false) {
            el_blur.set_value("");
            let _ = p.send_event(UserEvent::WebIme(Ime::Disabled));
        }
    });
    let _ = el.add_event_listener_with_callback("blur", on_blur.as_ref().unchecked_ref());
    on_blur.forget();
}

fn attach_input_and_key_listeners(
    el: &HtmlTextAreaElement,
    proxy: &EventLoopProxy<UserEvent>,
    composing: &Rc<Cell<bool>>,
) {
    let p = proxy.clone();
    let c = composing.clone();
    let el_in = el.clone();
    let on_input = Closure::<dyn FnMut(InputEvent)>::new(move |ev: InputEvent| {
        if c.get() || ev.is_composing() {
            return;
        }
        // `paste` is already handled by the window-level `paste` listener.
        if ev.input_type() == "insertFromPaste" {
            el_in.set_value("");
            return;
        }
        let text = el_in.value();
        el_in.set_value("");
        if !text.is_empty() {
            let _ = p.send_event(UserEvent::WebTextInput(text));
        }
    });
    let _ = el.add_event_listener_with_callback("input", on_input.as_ref().unchecked_ref());
    on_input.forget();

    let p = proxy.clone();
    let c = composing.clone();
    let on_keydown = Closure::<dyn FnMut(KeyboardEvent)>::new(move |ev: KeyboardEvent| {
        if c.get() || ev.is_composing() || ev.key_code() == 229 || ev.key() == "Process" {
            return;
        }
        let mods = modifiers_from_event(&ev);
        let key = ev.key();
        let primary = mods.super_key() || mods.control_key();
        if primary && key.len() == 1 {
            let ch = key.chars().next().unwrap_or_default().to_ascii_lowercase();
            // Let Cmd/Ctrl+V flow through so the browser fires the `paste` event.
            if ch == 'v' {
                return;
            }
            let devtools = cfg!(feature = "devtools") && ch == 'i' && mods.shift_key();
            if devtools || matches!(ch, 'a' | 'c' | 'x' | 'z' | 'y') {
                ev.prevent_default();
                let _ = p.send_event(UserEvent::WebShortcut(ch, mods));
                return;
            }
        }
        if let Some(named) = named_key_from_str(&key) {
            ev.prevent_default();
            let _ = p.send_event(UserEvent::WebNamedKey(named, mods));
        }
    });
    let _ = el.add_event_listener_with_callback("keydown", on_keydown.as_ref().unchecked_ref());
    on_keydown.forget();
}

fn modifiers_from_event(ev: &KeyboardEvent) -> ModifiersState {
    let mut mods = ModifiersState::empty();
    if ev.shift_key() {
        mods |= ModifiersState::SHIFT;
    }
    if ev.ctrl_key() {
        mods |= ModifiersState::CONTROL;
    }
    if ev.alt_key() {
        mods |= ModifiersState::ALT;
    }
    if ev.meta_key() {
        mods |= ModifiersState::SUPER;
    }
    mods
}

fn named_key_from_str(key: &str) -> Option<NamedKey> {
    match key {
        "Backspace" => Some(NamedKey::Backspace),
        "Delete" => Some(NamedKey::Delete),
        "Enter" => Some(NamedKey::Enter),
        "Tab" => Some(NamedKey::Tab),
        "Escape" => Some(NamedKey::Escape),
        "ArrowLeft" => Some(NamedKey::ArrowLeft),
        "ArrowRight" => Some(NamedKey::ArrowRight),
        "ArrowUp" => Some(NamedKey::ArrowUp),
        "ArrowDown" => Some(NamedKey::ArrowDown),
        "Home" => Some(NamedKey::Home),
        "End" => Some(NamedKey::End),
        "PageUp" => Some(NamedKey::PageUp),
        "PageDown" => Some(NamedKey::PageDown),
        #[cfg(feature = "devtools")]
        "F12" => Some(NamedKey::F12),
        _ => None,
    }
}
