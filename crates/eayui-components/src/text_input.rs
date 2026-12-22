//! Customizable single-line text input with focus ring, caret indicator, and validation state.

use crate::{BORDER_W, ControlSize, ControlState, FOCUS_RING_W};
use eayui_core::{
    Action, ActionId, BoxDecoration, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium,
};
use std::borrow::Cow;

/// Caret bar width in logical pixels.
const CARET_W: f32 = 2.0;

/// Binds an uncontrolled field's text node so clicks place the caret and the
/// focused caret / selection render on it.
pub(crate) fn bind_text(arena: &mut UiArena, theme: &EayTheme, key: u64, node: NodeId) {
    let c = &theme.colors;
    arena.bind_auto_field_text(key, node, c.focus_ring, c.accent.with_alpha(0.32));
}

/// Uncontrolled fallback shared by the text components: with no app click action the
/// arena owns the text and focus (see `UiArena::auto_field`), so the field still types.
/// Keyed by `seed` (label / placeholder / initial value) plus occurrence order.
pub(crate) fn auto_text<'a>(
    arena: &mut UiArena,
    on_click: &mut Option<ActionId>,
    value: &mut Cow<'a, str>,
    focused: &mut bool,
    seed: [Option<&str>; 2],
    accept: Option<fn(char) -> bool>,
) -> Option<u64> {
    field_text(arena, None, on_click, value, focused, seed, accept)
}

/// [`auto_text`], or a controlled built-in field when the app gave a `field_id`
/// (see `UiArena::text_field`): the arena edits it and reports changes to the app.
pub(crate) fn field_text<'a>(
    arena: &mut UiArena,
    field_id: Option<u64>,
    on_click: &mut Option<ActionId>,
    value: &mut Cow<'a, str>,
    focused: &mut bool,
    seed: [Option<&str>; 2],
    accept: Option<fn(char) -> bool>,
) -> Option<u64> {
    use std::hash::{Hash, Hasher};
    let (key, (text, has_focus)) = if let Some(id) = field_id {
        let key = eayui_core::auto_field_of(eayui_core::auto_field_action(id)).unwrap_or(id);
        // The app's own click action still runs when the field gains focus.
        let app_click = on_click.filter(|&a| a != eayui_core::AUTO_ACTION);
        if app_click.is_some() && !*focused {
            // The app tracks focus and moved it away (e.g. combobox closed on pick):
            // blur so the next click refocuses and re-runs the app action.
            arena.blur_auto_field(key);
        }
        let shown = arena.text_field(id, value, accept);
        arena.set_auto_field_focus_action(key, app_click);
        (key, shown)
    } else {
        if on_click.is_some() {
            return None;
        }
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (seed, &**value).hash(&mut h);
        let key = arena.auto_field_key(h.finish());
        (key, arena.auto_field(key, value, accept))
    };
    *value = Cow::Owned(text);
    *focused |= has_focus;
    *on_click = Some(eayui_core::auto_field_action(key));
    Some(key)
}

/// Per-instance style overrides for [`TextInput`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TextInputStyle {
    /// Override background fill colour.
    pub bg: Option<Rgba>,
    /// Override hover background fill colour.
    pub hover_bg: Option<Rgba>,
    /// Override text colour.
    pub fg: Option<Rgba>,
    /// Override border / focus ring colour.
    pub border: Option<Rgba>,
    /// Override border / focus ring thickness.
    pub border_width: Option<f32>,
    /// Override corner radius.
    pub radius: Option<f32>,
    /// Override horizontal inner padding.
    pub pad_x: Option<f32>,
    /// Override vertical inner padding.
    pub pad_y: Option<f32>,
    /// Override text font size.
    pub font_size: Option<f32>,
}

/// Fully resolved visual properties for [`TextInput`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedTextInputStyle {
    /// Background fill colour.
    pub bg: Rgba,
    /// Hover background fill colour, if interactive.
    pub hover_bg: Option<Rgba>,
    /// Foreground text colour.
    pub fg: Rgba,
    /// Border / focus ring colour.
    pub border: Rgba,
    /// Border / focus ring width in logical pixels.
    pub border_width: f32,
    /// Corner radius in logical pixels.
    pub radius: f32,
    /// Horizontal inner padding in logical pixels.
    pub pad_x: f32,
    /// Vertical inner padding in logical pixels.
    pub pad_y: f32,
    /// Font size in logical pixels.
    pub font_size: f32,
    /// Minimum control height in logical pixels (`30/36/42`) matching [`crate::Button`].
    pub min_h: f32,
}

/// Pure style resolution for [`TextInput`].
pub fn resolve_text_input_style(
    theme: &EayTheme,
    size: ControlSize,
    state: ControlState,
    invalid: bool,
    is_empty: bool,
    overrides: TextInputStyle,
) -> ResolvedTextInputStyle {
    let c = &theme.colors;
    let (pad_x, pad_y, font_size, min_h) = match size {
        ControlSize::Sm => (10.0, 5.0, theme.type_scale.small, 30.0),
        ControlSize::Md => (12.0, 7.0, theme.type_scale.body, 36.0),
        ControlSize::Lg => (14.0, 9.0, theme.type_scale.label, 42.0),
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
        (c.border, BORDER_W)
    };

    ResolvedTextInputStyle {
        bg: overrides.bg.unwrap_or(bg),
        hover_bg: overrides.hover_bg.or(hover_bg),
        fg: overrides.fg.unwrap_or(fg),
        border: overrides.border.unwrap_or(border),
        border_width: overrides.border_width.unwrap_or(border_width),
        radius: overrides.radius.unwrap_or(theme.radius.md),
        pad_x: overrides.pad_x.unwrap_or(pad_x),
        pad_y: overrides.pad_y.unwrap_or(pad_y),
        font_size: overrides.font_size.unwrap_or(font_size),
        min_h,
    }
}

/// Builder for a customizable single-line text input.
pub struct TextInput<'a> {
    value: Cow<'a, str>,
    placeholder: Cow<'a, str>,
    label: Option<Cow<'a, str>>,
    hint: Option<Cow<'a, str>>,
    width: Option<f32>,
    size: ControlSize,
    state: ControlState,
    invalid: bool,
    password: bool,
    read_only: bool,
    style: TextInputStyle,
    decoration: Option<BoxDecoration>,
    on_click: Option<ActionId>,
    field_id: Option<u64>,
}

impl<'a> TextInput<'a> {
    /// Create a new text input displaying `value` (or `placeholder` when empty).
    pub fn new(value: impl Into<Cow<'a, str>>) -> Self {
        Self {
            value: value.into(),
            placeholder: Cow::Borrowed(""),
            label: None,
            hint: None,
            width: None,
            size: ControlSize::Md,
            state: ControlState::default(),
            invalid: false,
            password: false,
            read_only: false,
            style: TextInputStyle::default(),
            decoration: None,
            on_click: None,
            field_id: None,
        }
    }

    /// Set the placeholder text shown when `value` is empty.
    pub fn placeholder(mut self, placeholder: impl Into<Cow<'a, str>>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Optional field label rendered above the input box.
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Optional helper or validation message rendered below the input box.
    pub fn hint(mut self, hint: impl Into<Cow<'a, str>>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// Explicit width in logical pixels (defaults to filling parent width).
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Set the control size tier (`Sm`, `Md`, `Lg`).
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Mark the input as focused (renders a 2px `focus_ring` border and caret).
    pub fn focused(mut self, focused: bool) -> Self {
        self.state.focused = focused;
        self
    }

    /// Mark the input as disabled (muted colours, no click action).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.state.disabled = disabled;
        self
    }

    /// Mark the input as invalid (renders a `danger` border).
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Mask the displayed value with bullet glyphs (the real string stays in app state).
    #[must_use]
    pub fn password(mut self, password: bool) -> Self {
        self.password = password;
        self
    }

    /// Show the value but block focus and click (muted, no caret).
    #[must_use]
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Apply per-instance style overrides.
    pub fn style(mut self, style: TextInputStyle) -> Self {
        self.style = style;
        self
    }

    /// Applies a CSS/Flutter-style [`BoxDecoration`] to the input field box (for example,
    /// inset shadow, gradient border/surface, focus outline ring, or glass backdrop blur).
    pub fn decoration(mut self, decoration: BoxDecoration) -> Self {
        self.decoration = Some(decoration);
        self
    }

    /// Register the click action used to focus the input.
    pub fn on_click(mut self, action_id: impl Into<Action>) -> Self {
        self.on_click = Some(action_id.into().id());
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

    /// Build the text input node into `arena`.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let locked = self.state.disabled || self.read_only;
        let auto_key = if locked {
            None
        } else {
            crate::text_input::field_text(
                arena,
                self.field_id,
                &mut self.on_click,
                &mut self.value,
                &mut self.state.focused,
                [self.label.as_deref(), Some(&self.placeholder)],
                None,
            )
        };
        let access_label = self
            .label
            .as_deref()
            .filter(|s| !s.is_empty())
            .or_else(|| (!self.placeholder.is_empty()).then_some(self.placeholder.as_ref()))
            .unwrap_or("Text input")
            .to_owned();
        let access_value = (!self.password).then(|| self.value.to_string());
        let is_empty = self.value.is_empty();
        let mut state = self.state;
        if self.read_only {
            state.focused = false;
            state.disabled = true; // muted colours via resolve
        }
        let resolved =
            resolve_text_input_style(theme, self.size, state, self.invalid, is_empty, self.style);

        let display_str = if is_empty {
            self.placeholder.into_owned()
        } else if self.password {
            "•".repeat(self.value.chars().count())
        } else {
            self.value.into_owned()
        };

        let txt_node = text(arena, display_str, resolved.fg, resolved.font_size);
        arena.nodes[txt_node].style.no_wrap = true;
        // Uncontrolled + non-empty: the core paints caret & selection on the text itself.
        let bound = auto_key.filter(|_| !is_empty);
        if let Some(k) = auto_key {
            arena.set_auto_field_masked(k, self.password);
        }
        if let Some(k) = bound {
            bind_text(arena, theme, k, txt_node);
        }
        // Only skip the caret div when the core actually paints the caret.
        let bound = bound.filter(|&k| arena.focused_auto_field() == Some(k));

        let mut field_builder = div()
            .row()
            .items_center()
            .min_w(0.0)
            .min_h(resolved.min_h)
            .clip()
            .gap(theme.space.xs)
            .px(resolved.pad_x)
            .py(resolved.pad_y)
            .bg(resolved.bg)
            .border(resolved.border_width, resolved.border)
            .rounded(resolved.radius);

        if let Some(w) = self.width {
            field_builder = field_builder.w(w);
        } else {
            field_builder = field_builder.w_full().grow(1.0);
        }
        if let Some(hbg) = resolved.hover_bg.filter(|_| !self.read_only) {
            field_builder = field_builder.hover_bg(hbg);
        }
        if !locked {
            field_builder = field_builder.cursor(eayui_core::CursorStyle::Text);
            if let Some(action) = self.on_click {
                field_builder = field_builder.on_click(Action::from_id(action));
            }
        } else if self.state.disabled {
            field_builder = field_builder.cursor(eayui_core::CursorStyle::NotAllowed);
        }

        if self.state.focused && !locked && bound.is_none() {
            let caret = div()
                .w(CARET_W)
                .h(resolved.font_size + 2.0)
                .shrink_0()
                .bg(theme.colors.focus_ring)
                .rounded(1.0)
                .build(arena);
            if is_empty {
                field_builder = field_builder.child(caret).child(txt_node);
            } else {
                field_builder = field_builder.child(txt_node).child(caret);
            }
        } else {
            field_builder = field_builder.child(txt_node);
        }

        if let Some(deco) = self.decoration {
            field_builder = field_builder.decoration(deco);
        }

        // Uncontrolled text longer than the box scrolls sideways, following the caret.
        let scroll_key = auto_key.filter(|_| !is_empty);
        if let Some(k) = scroll_key {
            arena.nodes[txt_node].style.flex_shrink = Some(0.0);
            field_builder = field_builder.scroll_x(k ^ 0x7E47_1A9B_0000_0000);
        }
        let field = field_builder.build(arena);
        arena.set_accessible(
            field,
            eayui_core::Accessible::new(eayui_core::AccessRole::TextInput, access_label)
                .maybe_value(access_value)
                .disabled(locked)
                .invalid(self.invalid),
        );
        if let Some(k) = scroll_key {
            arena.bind_auto_field_scroll(k, field);
        }
        if self.state.focused && !locked {
            arena.set_text_capture(true);
        }

        if self.label.is_none() && self.hint.is_none() {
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
        if let Some(h) = self.hint {
            let hint_color = if self.invalid {
                theme.colors.danger
            } else {
                theme.colors.text_muted
            };
            wrapper = wrapper.child(text(arena, h, hint_color, theme.type_scale.caption));
        }
        wrapper.build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn focused_text_input_should_use_focus_ring_and_2px_border() {
        let t = EayTheme::default();
        let style = resolve_text_input_style(
            &t,
            ControlSize::Md,
            ControlState {
                focused: true,
                disabled: false,
            },
            false,
            false,
            TextInputStyle::default(),
        );
        assert_eq!(style.border, t.colors.focus_ring);
        assert_eq!(style.border_width, FOCUS_RING_W);
    }

    #[test]
    fn invalid_text_input_should_use_danger_border() {
        let t = EayTheme::default();
        let style = resolve_text_input_style(
            &t,
            ControlSize::Md,
            ControlState::default(),
            true,
            false,
            TextInputStyle::default(),
        );
        assert_eq!(style.border, t.colors.danger);
    }

    #[test]
    fn disabled_text_input_should_not_register_click_action() {
        let mut arena = UiArena::default();
        let t = EayTheme::default();
        let id = TextInput::new("locked")
            .disabled(true)
            .on_click(Action::from_id(42))
            .build(&mut arena, &t);
        assert_eq!(arena.nodes[id].on_click, None);
    }

    #[test]
    fn focused_text_input_should_render_caret_node() {
        let mut arena = UiArena::default();
        let t = EayTheme::default();
        let id = TextInput::new("hello")
            .focused(true)
            .on_click(Action::from_id(1))
            .build(&mut arena, &t);
        assert_eq!(arena.nodes[id].children.len(), 2);
        let caret = arena.nodes[id].children[1];
        assert_eq!(arena.nodes[caret].style.width, Some(CARET_W));
    }

    #[test]
    fn password_text_input_should_mask_glyphs() {
        use eayui_core::element::NodeKind;
        let mut arena = UiArena::default();
        let t = EayTheme::default();
        let id = TextInput::new("secret")
            .password(true)
            .build(&mut arena, &t);
        let text_id = arena.nodes[id].children[0];
        match &arena.nodes[text_id].kind {
            NodeKind::Text { content, .. } => assert_eq!(content, "••••••"),
            NodeKind::Container => panic!("expected masked text node"),
        }
    }

    #[test]
    fn read_only_text_input_should_not_register_click_action() {
        let mut arena = UiArena::default();
        let t = EayTheme::default();
        let id = TextInput::new("locked")
            .read_only(true)
            .on_click(Action::from_id(99))
            .build(&mut arena, &t);
        assert_eq!(arena.nodes[id].on_click, None);
    }

    #[test]
    fn text_input_without_action_types_into_arena_buffer() {
        use eayui_core::element::NodeKind;
        let t = EayTheme::dark();
        let mut arena = UiArena::default();
        let id = TextInput::new("hi").build(&mut arena, &t);
        let action = arena.nodes[id].on_click.expect("auto action");
        assert!(arena.auto_field_click(Some(action)));
        assert!(arena.auto_field_insert("!"));
        arena.clear();
        let id = TextInput::new("hi").build(&mut arena, &t);
        assert!(arena.text_capture, "focused auto field captures keys");
        let typed = arena.nodes[id].children.iter().any(
            |&c| matches!(&arena.nodes[c].kind, NodeKind::Text { content, .. } if content == "hi!"),
        );
        assert!(typed);
    }

    #[test]
    fn focused_auto_input_paints_caret_and_selection_on_its_text() {
        let t = EayTheme::dark();
        let mut arena = UiArena::default();
        let id = TextInput::new("hello").build(&mut arena, &t);
        let action = arena.nodes[id].on_click.expect("auto action");
        let key = eayui_core::auto_field_of(action).expect("auto field");
        arena.auto_field_press(key, 1, false);
        arena.auto_field_drag(key, 4);
        arena.clear();
        let id = TextInput::new("hello").build(&mut arena, &t);
        let kids = &arena.nodes[id].children;
        assert_eq!(kids.len(), 1, "no separate caret div");
        let edit = arena.nodes[kids[0]].style.text_edit.expect("caret on text");
        assert_eq!((edit.anchor, edit.caret), (1, 4));
    }
}
