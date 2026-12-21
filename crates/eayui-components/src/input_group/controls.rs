//! Sub-controls for [`crate::InputGroup`]: [`InputGroupText`],
//! [`InputGroupButton`], [`InputGroupInput`], and [`InputGroupTextarea`].

use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, Rgba, UiArena, div, text,
    text_medium, text_mono, text_no_wrap,
};

use crate::{Button, ButtonSize, ButtonVariant, Icon, IconKind};

use super::InputGroupButtonSize;

/// Text label primitive designed to sit inside an [`crate::InputGroupAddon`].
#[derive(Debug, Clone)]
pub struct InputGroupText<'a> {
    content: Cow<'a, str>,
    mono: bool,
    icon: Option<IconKind>,
    color: Option<Rgba>,
}

impl<'a> InputGroupText<'a> {
    /// Creates a new muted [`InputGroupText`] addon label.
    #[must_use]
    pub fn new(content: impl Into<Cow<'a, str>>) -> Self {
        Self {
            content: content.into(),
            mono: false,
            icon: None,
            color: None,
        }
    }

    /// Uses the monospace font family (ideal for URLs, currencies, or key hints).
    #[must_use]
    pub fn mono(mut self, mono: bool) -> Self {
        self.mono = mono;
        self
    }

    /// Prepends a crisp GPU [`IconKind`] alongside the text.
    #[must_use]
    pub fn icon(mut self, icon: IconKind) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Overrides text colour (defaults to `theme.colors.text_muted`).
    #[must_use]
    pub fn color(mut self, color: Rgba) -> Self {
        self.color = Some(color);
        self
    }

    /// Emits the text node into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let fg = self.color.unwrap_or(theme.colors.text_muted);
        let raw = if self.mono {
            text_mono(arena, self.content, fg, theme.type_scale.small)
        } else {
            text_medium(arena, self.content, fg, theme.type_scale.small)
        };
        let label = text_no_wrap(arena, raw);
        if let Some(ic) = self.icon {
            let icon_node = Icon::new(ic).size(13.0).color(fg).build(arena, theme);
            div()
                .row()
                .shrink_0()
                .items_center()
                .gap(5.0)
                .children([icon_node, label])
                .build(arena)
        } else {
            label
        }
    }
}

/// Compact button tailored for embedding inside an [`crate::InputGroupAddon`].
#[derive(Debug, Clone)]
pub struct InputGroupButton<'a> {
    label: Cow<'a, str>,
    size: InputGroupButtonSize,
    variant: ButtonVariant,
    leading_icon: Option<IconKind>,
    trailing_icon: Option<IconKind>,
    rounded_full: bool,
    disabled: bool,
    on_click: Option<ActionId>,
    a11y_label: Option<Cow<'a, str>>,
}

impl<'a> InputGroupButton<'a> {
    /// Creates a new [`InputGroupButton`] with default `Xs` size and `Ghost` variant.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            label: label.into(),
            size: InputGroupButtonSize::Xs,
            variant: ButtonVariant::Ghost,
            leading_icon: None,
            trailing_icon: None,
            rounded_full: false,
            disabled: false,
            on_click: None,
            a11y_label: None,
        }
    }

    /// Creates a square icon-only [`InputGroupButton`] (`IconXs`, `Ghost`).
    #[must_use]
    pub fn icon_only(icon: IconKind) -> Self {
        Self {
            label: Cow::Borrowed(""),
            size: InputGroupButtonSize::IconXs,
            variant: ButtonVariant::Ghost,
            leading_icon: Some(icon),
            trailing_icon: None,
            rounded_full: false,
            disabled: false,
            on_click: None,
            a11y_label: None,
        }
    }

    /// Sets an explicit accessible label (recommended for icon-only buttons).
    #[must_use]
    pub fn a11y_label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.a11y_label = Some(label.into());
        self
    }

    /// Sets button size (`Xs`, `IconXs`, `Sm`, `IconSm`).
    #[must_use]
    pub fn size(mut self, size: InputGroupButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Sets visual variant (defaults to `ButtonVariant::Ghost`).
    #[must_use]
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Adds a leading GPU [`IconKind`].
    #[must_use]
    pub fn leading_icon(mut self, icon: IconKind) -> Self {
        self.leading_icon = Some(icon);
        self
    }

    /// Adds a trailing GPU [`IconKind`].
    #[must_use]
    pub fn trailing_icon(mut self, icon: IconKind) -> Self {
        self.trailing_icon = Some(icon);
        self
    }

    /// Applies full pill / circular corners (`rounded-full`).
    #[must_use]
    pub fn rounded_full(mut self, rounded_full: bool) -> Self {
        self.rounded_full = rounded_full;
        self
    }

    /// Marks this button disabled.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Dispatches `action` on click.
    #[must_use]
    pub fn on_click(mut self, action: impl Into<Action>) -> Self {
        self.on_click = Some(action.into().id());
        self
    }

    /// Emits the button node into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let btn_size = match self.size {
            InputGroupButtonSize::Xs => ButtonSize::Xs,
            InputGroupButtonSize::IconXs => ButtonSize::IconXs,
            InputGroupButtonSize::Sm => ButtonSize::Sm,
            InputGroupButtonSize::IconSm => ButtonSize::IconSm,
        };
        let fallback_a11y = if self.label.is_empty() && self.a11y_label.is_none() {
            self.leading_icon
                .or(self.trailing_icon)
                .map(|ic| format!("{ic:?}"))
        } else {
            None
        };
        let mut btn = Button::new(self.label)
            .variant(self.variant)
            .size(btn_size)
            .rounded_full(self.rounded_full)
            .disabled(self.disabled);
        if let Some(lbl) = self.a11y_label {
            btn = btn.a11y_label(lbl);
        } else if let Some(lbl) = fallback_a11y {
            btn = btn.a11y_label(lbl);
        }
        if let Some(ic) = self.leading_icon {
            btn = btn.leading_icon(ic);
        }
        if let Some(ic) = self.trailing_icon {
            btn = btn.trailing_icon(ic);
        }
        if let Some(act) = self.on_click {
            btn = btn.on_click(Action::from_id(act));
        }
        btn.build(arena, theme)
    }
}

/// Seamless borderless single-line input designed for use inside [`crate::InputGroup`].
#[derive(Debug, Clone)]
pub struct InputGroupInput<'a> {
    value: Cow<'a, str>,
    placeholder: Cow<'a, str>,
    focused: bool,
    disabled: bool,
    rtl: bool,
    on_click: Option<ActionId>,
    field_id: Option<u64>,
}

impl<'a> InputGroupInput<'a> {
    /// Creates a new [`InputGroupInput`] displaying `value`.
    #[must_use]
    pub fn new(value: impl Into<Cow<'a, str>>) -> Self {
        Self {
            value: value.into(),
            placeholder: Cow::Borrowed(""),
            focused: false,
            disabled: false,
            rtl: false,
            on_click: None,
            field_id: None,
        }
    }

    /// Placeholder text rendered when `value` is empty.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<Cow<'a, str>>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Shows the live blinking caret indicator when focused.
    #[must_use]
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// Renders muted non-interactive input text.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Right-aligns text for RTL input groups.
    #[must_use]
    pub fn rtl(mut self, rtl: bool) -> Self {
        self.rtl = rtl;
        self
    }

    /// Dispatches `action` when clicked to focus this input.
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

    /// Emits the borderless input row into `arena`. Without [`Self::on_click`] the
    /// input is uncontrolled: the arena keeps its text, caret and selection.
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
                [Some(&self.placeholder), Some("input_group")],
                None,
            )
        };
        let c = &theme.colors;
        let a11y_label = if self.placeholder.is_empty() {
            "Text input".to_string()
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
        let txt = text(arena, display, fg, theme.type_scale.body);
        arena.nodes[txt].style.no_wrap = true;
        let painted = bind_auto(arena, theme, auto_key, is_empty, txt);
        let mut kids = vec![txt];
        if self.focused && !self.disabled && !painted {
            let caret = div().w(1.5).h(15.0).bg(c.accent).build(arena);
            if self.rtl {
                kids.insert(0, caret);
            } else {
                kids.push(caret);
            }
        }
        let mut row = div()
            .row()
            .w_full()
            .min_w(0.0)
            .min_h(34.0)
            .clip()
            .items_center()
            .gap(1.0)
            .px(8.0)
            .py(6.0);
        if self.rtl {
            row = row.justify_end();
        }
        if let Some(act) = self.on_click
            && !self.disabled
        {
            row = row.on_click(Action::from_id(act));
        }
        row.accessible(
            Accessible::new(AccessRole::TextInput, a11y_label)
                .value(a11y_val)
                .disabled(self.disabled),
        )
        .children(kids)
        .build(arena)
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
        let mut box_el = div()
            .col()
            .w_full()
            .min_w(0.0)
            .min_h(self.min_height)
            .clip()
            .px(10.0)
            .py(8.0)
            .gap(4.0);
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
        box_el
            .accessible(
                Accessible::new(AccessRole::MultilineTextInput, a11y_label)
                    .value(a11y_val)
                    .disabled(self.disabled),
            )
            .child(body)
            .build(arena)
    }
}

/// Binds an uncontrolled field's text node so the core paints caret + selection;
/// `true` when the core paints the caret (so no fallback caret div is needed).
fn bind_auto(
    arena: &mut UiArena,
    theme: &EayTheme,
    key: Option<u64>,
    is_empty: bool,
    node: NodeId,
) -> bool {
    match key.filter(|_| !is_empty) {
        Some(k) => {
            crate::text_input::bind_text(arena, theme, k, node);
            arena.focused_auto_field() == Some(k)
        }
        None => false,
    }
}
