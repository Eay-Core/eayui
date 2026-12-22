//! Length limit, character counter, clear button, and auto-grow setters for
//! [`super::InputGroupInput`] and [`super::InputGroupTextarea`] (#216).

use std::borrow::Cow;

use eayui_core::{AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, UiArena, div, text};

use super::{InputGroupInput, bind_auto};

impl<'a> InputGroupInput<'a> {
    /// Limits typing, paste, and IME input to `max` visible characters (grapheme clusters) (#216).
    #[must_use]
    pub const fn max_length(mut self, max: usize) -> Self {
        self.extras.max_length = Some(max);
        self
    }

    /// Shows a grapheme-aware character counter inside the input row (#216).
    #[must_use]
    pub const fn show_counter(mut self, show: bool) -> Self {
        self.extras.show_counter = show;
        self
    }

    /// Shows a 24×24 px clear button when non-empty that clears the field and returns focus (#216).
    #[must_use]
    pub const fn clearable(mut self, clearable: bool) -> Self {
        self.extras.clearable = clearable;
        self
    }

    /// Shows a 24×24 px clear button wired to a custom `action` when non-empty (#216).
    #[must_use]
    pub fn on_clear(mut self, action: impl Into<Action>) -> Self {
        self.extras.clearable = true;
        self.extras.on_clear = Some(action.into().id());
        self
    }
}

impl<'a> InputGroupTextarea<'a> {
    /// Limits typing, paste, and IME input to `max` visible characters (grapheme clusters) (#216).
    #[must_use]
    pub const fn max_length(mut self, max: usize) -> Self {
        self.extras.max_length = Some(max);
        self
    }

    /// Shows a grapheme-aware character counter at the bottom of the textarea (#216).
    #[must_use]
    pub const fn show_counter(mut self, show: bool) -> Self {
        self.extras.show_counter = show;
        self
    }

    /// Shows a 24×24 px clear button when non-empty that clears the field and returns focus (#216).
    #[must_use]
    pub const fn clearable(mut self, clearable: bool) -> Self {
        self.extras.clearable = clearable;
        self
    }

    /// Shows a 24×24 px clear button wired to a custom `action` when non-empty (#216).
    #[must_use]
    pub fn on_clear(mut self, action: impl Into<Action>) -> Self {
        self.extras.clearable = true;
        self.extras.on_clear = Some(action.into().id());
        self
    }

    /// Grows the textarea vertically with its line count up to `max_rows` (then scrolls) (#216).
    #[must_use]
    pub const fn auto_grow(mut self, auto_grow: bool) -> Self {
        self.auto_grow = auto_grow;
        self
    }

    /// Caps the auto-grown row count when `auto_grow(true)` is enabled (#216).
    #[must_use]
    pub fn max_rows(mut self, rows: usize) -> Self {
        self.max_rows = Some(rows.max(1));
        self
    }
}

/// Seamless borderless multi-line textarea designed for use inside [`crate::InputGroup`].
#[derive(Debug, Clone)]
pub struct InputGroupTextarea<'a> {
    value: Cow<'a, str>,
    placeholder: Cow<'a, str>,
    min_height: f32,
    focused: bool,
    disabled: bool,
    rtl: bool,
    on_click: Option<ActionId>,
    field_id: Option<u64>,
    submit_on_enter: bool,
    pub(super) auto_grow: bool,
    pub(super) max_rows: Option<usize>,
    pub(super) extras: crate::text_field_extras::TextFieldExtras,
}

impl<'a> InputGroupTextarea<'a> {
    /// Creates a new [`InputGroupTextarea`] displaying `value`.
    #[must_use]
    pub fn new(value: impl Into<Cow<'a, str>>) -> Self {
        Self {
            value: value.into(),
            placeholder: Cow::Borrowed(""),
            min_height: 76.0,
            focused: false,
            disabled: false,
            rtl: false,
            on_click: None,
            field_id: None,
            submit_on_enter: false,
            auto_grow: false,
            max_rows: None,
            extras: crate::text_field_extras::TextFieldExtras::default(),
        }
    }

    /// Placeholder text rendered when `value` is empty.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<Cow<'a, str>>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Sets the minimum vertical height in logical pixels (default `76.0`).
    #[must_use]
    pub fn min_height(mut self, height: f32) -> Self {
        self.min_height = height.max(44.0);
        self
    }

    /// Shows active focus caret styling.
    #[must_use]
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// Renders muted non-interactive textarea text.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Right-aligns content for RTL layouts.
    #[must_use]
    pub fn rtl(mut self, rtl: bool) -> Self {
        self.rtl = rtl;
        self
    }

    /// Dispatches `action` when clicked to focus this textarea.
    #[must_use]
    pub fn on_click(mut self, action: impl Into<Action>) -> Self {
        self.on_click = Some(action.into().id());
        self
    }

    /// Makes this a controlled built-in field with app-chosen `id` (low 48 bits): it
    /// edits like any built-in input (caret, selection, newline, undo, clipboard,
    /// scrolling) while the app owns the value via `EayApp::on_field_change`.
    /// Takes precedence over [`Self::on_click`].
    #[must_use]
    pub fn field_id(mut self, id: u64) -> Self {
        self.field_id = Some(id);
        self
    }

    /// Enter submits (`EayApp::on_field_submit`) and Shift+Enter inserts a newline,
    /// like a chat prompt. Default `false`: Enter inserts a newline.
    #[must_use]
    pub fn submit_on_enter(mut self, submit: bool) -> Self {
        self.submit_on_enter = submit;
        self
    }

    /// Emits the borderless textarea box into `arena`. Without [`Self::on_click`]
    /// the textarea is uncontrolled: the arena keeps its text, caret and selection.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let auto_key = if self.disabled {
            None
        } else {
            crate::text_input::field_text(
                arena,
                self.field_id,
                &mut self.on_click,
                &mut self.value,
                &mut self.focused,
                [Some(&self.placeholder), Some("input_group_textarea")],
                Some(|_| true),
            )
        };
        if let Some(k) = auto_key {
            arena.set_auto_field_submit(k, self.submit_on_enter, None);
        }
        let c = &theme.colors;
        let a11y_label = if self.placeholder.is_empty() {
            "Text area".to_string()
        } else {
            self.placeholder.to_string()
        };
        let a11y_val = self.value.to_string();
        let is_empty = self.value.is_empty();
        let display = if is_empty {
            self.placeholder
        } else {
            self.value
        };
        let fg = if self.disabled || is_empty {
            c.text_muted
        } else {
            c.text
        };
        let clear_action =
            self.extras
                .apply_and_clear_action(arena, auto_key, is_empty, self.disabled);
        let line_h = (theme.type_scale.body * 1.45).ceil();
        let mut box_el = div()
            .col()
            .w_full()
            .min_w(0.0)
            .clip()
            .px(10.0)
            .py(8.0)
            .gap(4.0);
        if self.auto_grow {
            let lines = a11y_val.split('\n').count().max(1);
            let rows = match self.max_rows {
                Some(m) => lines.min(m),
                None => lines,
            };
            let h = (rows as f32 * line_h + 16.0).max(self.min_height);
            let scroll_id = auto_key
                .map(|k| k ^ 0x7E47_16A0_0000_0000)
                .unwrap_or_else(|| crate::auto::key(arena, ("ig_textarea_scroll", &a11y_label)));
            box_el = box_el.h(h).scroll_y(scroll_id);
        } else {
            box_el = box_el.min_h(self.min_height);
        }
        if self.rtl {
            box_el = box_el.items_end();
        }
        if let Some(act) = self.on_click
            && !self.disabled
        {
            box_el = box_el.on_click(Action::from_id(act));
        }
        let body = text(arena, display, fg, theme.type_scale.body);
        arena.nodes[body].style.min_width = Some(0.0);
        let painted = bind_auto(arena, theme, auto_key, is_empty, body);
        let body = if self.focused && !self.disabled && !painted {
            arena.nodes[body].style.flex_grow = 1.0;
            arena.nodes[body].style.flex_basis = Some(0.0);
            let caret = div().w(1.5).h(15.0).shrink_0().bg(c.accent).build(arena);
            let kids = if is_empty {
                [caret, body]
            } else {
                [body, caret]
            };
            div()
                .row()
                .w_full()
                .min_w(0.0)
                .items_start()
                .gap(1.0)
                .children(kids)
                .build(arena)
        } else {
            body
        };
        let body = if let Some(act) = clear_action {
            let btn =
                crate::text_field_extras::build_clear_button(arena, theme, act, "Clear text area");
            div()
                .row()
                .w_full()
                .min_w(0.0)
                .items_start()
                .justify_between()
                .gap(4.0)
                .children([body, btn])
                .build(arena)
        } else {
            body
        };
        if self.extras.show_counter {
            box_el = box_el
                .child(body)
                .child(crate::text_field_extras::build_char_counter(
                    arena,
                    theme,
                    &a11y_val,
                    self.extras.max_length,
                ));
        } else {
            box_el = box_el.child(body);
        }
        box_el
            .accessible(
                Accessible::new(AccessRole::MultilineTextInput, a11y_label)
                    .value(a11y_val)
                    .disabled(self.disabled),
            )
            .build(arena)
    }
}
