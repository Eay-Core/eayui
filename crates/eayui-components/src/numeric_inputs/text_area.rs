//! Multi-line [`TextArea`] input container.

use crate::{BORDER_W, ControlSize, ControlState, FOCUS_RING_W};
use eayui_core::{Action, ActionId, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium};
use std::borrow::Cow;

const TEXTAREA_CARET_W: f32 = 2.0;
const TEXTAREA_LINE_HEIGHT_FACTOR: f32 = 1.45;

// ---------------------------------------------------------------------------
// TextArea
// ---------------------------------------------------------------------------

/// Computes the minimum logical height of a [`TextArea`] from `min_rows`,
/// `font_size`, and vertical padding.
#[must_use]
pub fn compute_text_area_height(min_rows: usize, font_size: f32, pad_y: f32) -> f32 {
    let rows = min_rows.max(1) as f32;
    let line_h = (font_size * TEXTAREA_LINE_HEIGHT_FACTOR).max(font_size);
    rows * line_h + pad_y * 2.0
}

/// Per-instance style overrides for [`TextArea`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TextAreaStyle {
    /// Override background fill colour.
    pub bg: Option<Rgba>,
    /// Override hover background colour.
    pub hover_bg: Option<Rgba>,
    /// Override text colour.
    pub fg: Option<Rgba>,
    /// Override border / focus ring colour.
    pub border: Option<Rgba>,
    /// Override border / focus ring thickness in logical pixels.
    pub border_width: Option<f32>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
    /// Override horizontal inner padding in logical pixels.
    pub pad_x: Option<f32>,
    /// Override vertical inner padding in logical pixels.
    pub pad_y: Option<f32>,
    /// Override text font size in logical pixels.
    pub font_size: Option<f32>,
    /// Override explicit container height in logical pixels.
    pub height: Option<f32>,
}

/// Fully resolved visual properties for [`TextArea`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedTextAreaStyle {
    /// Background fill colour.
    pub bg: Rgba,
    /// Hover background colour, if interactive.
    pub hover_bg: Option<Rgba>,
    /// Text foreground colour.
    pub fg: Rgba,
    /// Border or focus ring colour.
    pub border: Rgba,
    /// Border or focus ring thickness in logical pixels.
    pub border_width: f32,
    /// Corner radius in logical pixels.
    pub radius: f32,
    /// Horizontal inner padding in logical pixels.
    pub pad_x: f32,
    /// Vertical inner padding in logical pixels.
    pub pad_y: f32,
    /// Text font size in logical pixels.
    pub font_size: f32,
    /// Container height in logical pixels.
    pub height: f32,
}

/// Pure style-resolution function for [`TextArea`].
#[must_use]
pub fn resolve_text_area_style(
    theme: &EayTheme,
    size: ControlSize,
    state: ControlState,
    invalid: bool,
    is_empty: bool,
    min_rows: usize,
    overrides: TextAreaStyle,
) -> ResolvedTextAreaStyle {
    let c = &theme.colors;
    let (default_px, default_py, default_font) = match size {
        ControlSize::Sm => (theme.space.sm, theme.space.xs, theme.type_scale.small),
        ControlSize::Md => (theme.space.md, theme.space.sm, theme.type_scale.body),
        ControlSize::Lg => (theme.space.lg, theme.space.md, theme.type_scale.label),
    };

    let bg = if state.disabled {
        c.surface
    } else {
        c.elevated
    };
    let hover_bg = if state.disabled { None } else { Some(c.hover) };
    let fg = if state.disabled || is_empty {
        c.text_muted
    } else {
        c.text
    };

    let (border, border_width) = if invalid {
        (
            c.danger,
            if state.focused {
                FOCUS_RING_W
            } else {
                BORDER_W
            },
        )
    } else if state.focused && !state.disabled {
        (c.focus_ring, FOCUS_RING_W)
    } else {
        (c.input_border, BORDER_W)
    };

    let pad_y = overrides.pad_y.unwrap_or(default_py);
    let font_size = overrides.font_size.unwrap_or(default_font);
    let default_height = compute_text_area_height(min_rows, font_size, pad_y);

    ResolvedTextAreaStyle {
        bg: overrides.bg.unwrap_or(bg),
        hover_bg: overrides.hover_bg.or(hover_bg),
        fg: overrides.fg.unwrap_or(fg),
        border: overrides.border.unwrap_or(border),
        border_width: overrides.border_width.unwrap_or(border_width),
        radius: overrides.radius.unwrap_or(theme.radius.md),
        pad_x: overrides.pad_x.unwrap_or(default_px),
        pad_y,
        font_size,
        height: overrides.height.unwrap_or(default_height),
    }
}

/// Multi-line text input container with configurable `min_rows`, caret, focus ring, and invalid state.
#[derive(Debug, Clone)]
pub struct TextArea<'a> {
    value: Cow<'a, str>,
    placeholder: Cow<'a, str>,
    label: Option<Cow<'a, str>>,
    hint: Option<Cow<'a, str>>,
    min_rows: usize,
    max_rows: Option<usize>,
    auto_grow: bool,
    width: Option<f32>,
    size: ControlSize,
    state: ControlState,
    invalid: bool,
    on_click: Option<ActionId>,
    field_id: Option<u64>,
    submit_on_enter: bool,
    style: TextAreaStyle,
    extras: crate::text_field_extras::TextFieldExtras,
}

impl<'a> TextArea<'a> {
    /// Creates a new [`TextArea`] displaying `value` (or `placeholder` when empty).
    #[must_use]
    pub fn new(value: impl Into<Cow<'a, str>>) -> Self {
        Self {
            value: value.into(),
            placeholder: Cow::Borrowed(""),
            label: None,
            hint: None,
            min_rows: 3,
            max_rows: None,
            auto_grow: false,
            width: None,
            size: ControlSize::Md,
            state: ControlState::default(),
            invalid: false,
            on_click: None,
            field_id: None,
            submit_on_enter: false,
            style: TextAreaStyle::default(),
            extras: crate::text_field_extras::TextFieldExtras::default(),
        }
    }

    /// Grows the text area vertically with its line count up to `max_rows` (then scrolls) (#216).
    #[must_use]
    pub const fn auto_grow(mut self, auto_grow: bool) -> Self {
        self.auto_grow = auto_grow;
        self
    }

    /// Caps the auto-grown row count (default unlimited when `auto_grow` is `true`, #216).
    #[must_use]
    pub fn max_rows(mut self, rows: usize) -> Self {
        self.max_rows = Some(rows.max(1));
        self
    }

    /// Limits typing, paste, and IME input to `max` visible characters (grapheme clusters) (#216).
    #[must_use]
    pub const fn max_length(mut self, max: usize) -> Self {
        self.extras.max_length = Some(max);
        self
    }

    /// Shows a grapheme-aware character counter below the text area (#216).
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

    /// Sets the placeholder text shown when `value` is empty.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<Cow<'a, str>>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Sets an optional label rendered above the text area.
    #[must_use]
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets an optional helper or validation message rendered below the text area.
    #[must_use]
    pub fn hint(mut self, hint: impl Into<Cow<'a, str>>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// Sets the minimum visible row count (default `3`).
    #[must_use]
    pub fn min_rows(mut self, rows: usize) -> Self {
        self.min_rows = rows.max(1);
        self
    }

    /// Sets an explicit width in logical pixels (defaults to `flex_grow = 1.0`).
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Sets the control size tier (`Sm`, `Md`, `Lg`).
    #[must_use]
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the interactive [`ControlState`] (`focused`, `disabled`).
    #[must_use]
    pub fn state(mut self, state: ControlState) -> Self {
        self.state = state;
        self
    }

    /// Marks the text area as keyboard-focused (2px `focus_ring` + caret).
    #[must_use]
    pub fn focused(mut self, focused: bool) -> Self {
        self.state.focused = focused;
        self
    }

    /// Marks the text area as disabled (muted and non-interactive).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.state.disabled = disabled;
        self
    }

    /// Marks the text area as invalid (`danger` border and hint colour).
    #[must_use]
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Attaches a click action ID to focus the text area.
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

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: TextAreaStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the text area node tree into `arena`.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let auto_key = if self.state.disabled {
            None
        } else {
            crate::text_input::field_text(
                arena,
                self.field_id,
                &mut self.on_click,
                &mut self.value,
                &mut self.state.focused,
                [self.label.as_deref(), Some(&self.placeholder)],
                Some(|_| true),
            )
        };
        if let Some(k) = auto_key {
            arena.set_auto_field_submit(k, self.submit_on_enter, None);
        }
        let a11y_label = self
            .label
            .as_deref()
            .filter(|s| !s.is_empty())
            .or_else(|| (!self.placeholder.is_empty()).then_some(self.placeholder.as_ref()))
            .unwrap_or("Text area")
            .to_owned();
        let a11y_val = self.value.to_string();
        let is_empty = self.value.is_empty();
        let clear_action =
            self.extras
                .apply_and_clear_action(arena, auto_key, is_empty, self.state.disabled);
        let effective_rows = if self.auto_grow {
            let lines = a11y_val.split('\n').count().max(self.min_rows);
            match self.max_rows {
                Some(m) => lines.min(m.max(self.min_rows)),
                None => lines,
            }
        } else {
            self.min_rows
        };
        let s = resolve_text_area_style(
            theme,
            self.size,
            self.state,
            self.invalid,
            is_empty,
            effective_rows,
            self.style,
        );

        let display_str = if is_empty {
            self.placeholder.into_owned()
        } else {
            self.value.into_owned()
        };

        let txt_node = text(arena, display_str, s.fg, s.font_size);
        arena.nodes[txt_node].style.min_width = Some(0.0);
        // Uncontrolled + non-empty: the core paints caret & selection on the text itself.
        let bound = auto_key.filter(|_| !is_empty);
        if let Some(k) = bound {
            crate::text_input::bind_text(arena, theme, k, txt_node);
        }
        // Only skip the caret div when the core actually paints the caret.
        let bound = bound.filter(|&k| arena.focused_auto_field() == Some(k));

        let content_node = if self.state.focused && !self.state.disabled && bound.is_none() {
            arena.nodes[txt_node].style.flex_grow = 1.0;
            arena.nodes[txt_node].style.flex_basis = Some(0.0);
            let caret = div()
                .w(TEXTAREA_CARET_W)
                .h(s.font_size + 2.0)
                .shrink_0()
                .bg(theme.colors.focus_ring)
                .rounded(1.0)
                .build(arena);
            if is_empty {
                div()
                    .row()
                    .w_full()
                    .min_w(0.0)
                    .items_center()
                    .gap(2.0)
                    .children([caret, txt_node])
                    .build(arena)
            } else {
                div()
                    .row()
                    .w_full()
                    .min_w(0.0)
                    .items_start()
                    .gap(2.0)
                    .children([txt_node, caret])
                    .build(arena)
            }
        } else {
            txt_node
        };

        let content_node = if let Some(act) = clear_action {
            let btn =
                crate::text_field_extras::build_clear_button(arena, theme, act, "Clear text area");
            div()
                .row()
                .w_full()
                .min_w(0.0)
                .items_start()
                .justify_between()
                .gap(4.0)
                .children([content_node, btn])
                .build(arena)
        } else {
            content_node
        };

        // Fixed height: overflowing text scrolls (wheel / trackpad, and the caret is kept in view).
        let scroll_id = match auto_key {
            Some(k) => k ^ 0x7E47_A2EA_0000_0000,
            None => crate::auto::key(arena, ("text_area_scroll", &self.label)),
        };
        let mut box_builder = div()
            .col()
            .min_w(0.0)
            .h(s.height)
            .px(s.pad_x)
            .py(s.pad_y)
            .bg(s.bg)
            .border(s.border_width, s.border)
            .rounded(s.radius)
            .scroll_y(scroll_id)
            .child(content_node);

        if let Some(w) = self.width {
            box_builder = box_builder.w(w);
        } else {
            box_builder = box_builder.w_full().grow(1.0);
        }
        if let Some(hbg) = s.hover_bg {
            box_builder = box_builder.hover_bg(hbg);
        }
        if !self.state.disabled
            && let Some(action) = self.on_click
        {
            box_builder = box_builder.on_click(Action::from_id(action));
        }

        let field = box_builder
            .accessible(
                eayui_core::Accessible::new(eayui_core::AccessRole::MultilineTextInput, a11y_label)
                    .value(a11y_val.clone())
                    .disabled(self.state.disabled)
                    .invalid(self.invalid),
            )
            .build(arena);
        if let Some(k) = auto_key {
            arena.bind_auto_field_scroll(k, field);
        }
        if self.state.focused && !self.state.disabled {
            arena.set_text_capture(true);
        }

        let footer = crate::text_field_extras::build_footer_row(
            arena,
            theme,
            self.hint.as_deref(),
            self.invalid,
            &a11y_val,
            self.extras,
        );
        if self.label.is_none() && footer.is_none() {
            return field;
        }

        let mut wrapper = div().col().gap(6.0);
        if self.width.is_none() {
            wrapper = wrapper.w_full();
        }
        if let Some(lbl) = self.label {
            wrapper = wrapper.child(text_medium(
                arena,
                lbl,
                theme.colors.text_secondary,
                theme.type_scale.small,
            ));
        }
        wrapper = wrapper.child(field);
        if let Some(f) = footer {
            wrapper = wrapper.child(f);
        }
        wrapper.build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::TextArea;
    use eayui_core::{EayTheme, UiArena};

    #[test]
    fn fixed_height_text_area_scrolls_and_binds_its_viewport() {
        let t = EayTheme::dark();
        let mut arena = UiArena::default();
        let field = TextArea::new("line\n".repeat(40)).build(&mut arena, &t);
        assert!(
            arena.nodes[field].style.scroll_id.is_some(),
            "overflow scrolls"
        );
        let key = eayui_core::auto_field_of(arena.nodes[field].on_click.unwrap()).unwrap();
        assert_eq!(arena.auto_field_scroll(key), Some(field));
    }
}
