//! Field primitives: [`Label`], [`FormField`], and [`InputOtp`].

use crate::{BORDER_W, ControlSize, ControlState, FOCUS_RING_W};
use eayui_core::{
    ActionId, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium, text_semibold,
};
use std::borrow::Cow;

// ---------------------------------------------------------------------------
// Label
// ---------------------------------------------------------------------------

/// Per-instance style overrides for [`Label`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LabelStyle {
    /// Override label text colour.
    pub fg: Option<Rgba>,
    /// Override required asterisk colour.
    pub required_fg: Option<Rgba>,
    /// Override label font size in logical pixels.
    pub font_size: Option<f32>,
}

/// Fully resolved visual properties for [`Label`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedLabelStyle {
    /// Label text colour.
    pub fg: Rgba,
    /// Required asterisk colour.
    pub required_fg: Rgba,
    /// Label font size in logical pixels.
    pub font_size: f32,
}

/// Pure style-resolution function for [`Label`].
#[must_use]
pub fn resolve_label_style(
    theme: &EayTheme,
    disabled: bool,
    overrides: LabelStyle,
) -> ResolvedLabelStyle {
    let c = &theme.colors;
    ResolvedLabelStyle {
        fg: overrides
            .fg
            .unwrap_or(if disabled { c.text_muted } else { c.text }),
        required_fg: overrides.required_fg.unwrap_or(c.danger),
        font_size: overrides.font_size.unwrap_or(theme.type_scale.small),
    }
}

/// Accessible form field label with optional required indicator.
#[derive(Debug, Clone)]
pub struct Label<'a> {
    text: Cow<'a, str>,
    required: bool,
    disabled: bool,
    style: LabelStyle,
}

impl<'a> Label<'a> {
    /// Creates a new [`Label`].
    #[must_use]
    pub fn new(text: impl Into<Cow<'a, str>>) -> Self {
        Self {
            text: text.into(),
            required: false,
            disabled: false,
            style: LabelStyle::default(),
        }
    }

    /// Appends a semantic required (`*`) indicator.
    #[must_use]
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Mutes the label when its associated control is disabled.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: LabelStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the label node into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_label_style(theme, self.disabled, self.style);
        let main = text_medium(arena, self.text, s.fg, s.font_size);
        if !self.required {
            return main;
        }
        let star = text_medium(arena, "*", s.required_fg, s.font_size);
        div()
            .row()
            .items_center()
            .gap(2.0)
            .children([main, star])
            .build(arena)
    }
}

// ---------------------------------------------------------------------------
// FormField
// ---------------------------------------------------------------------------

/// Per-instance style overrides for [`FormField`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FormFieldStyle {
    /// Override vertical gap between label, control, and message.
    pub gap: Option<f32>,
    /// Override description text colour.
    pub description_fg: Option<Rgba>,
    /// Override error text colour.
    pub error_fg: Option<Rgba>,
}

/// Fully resolved visual properties for [`FormField`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedFormFieldStyle {
    /// Vertical gap in logical pixels.
    pub gap: f32,
    /// Description text colour.
    pub description_fg: Rgba,
    /// Validation error text colour.
    pub error_fg: Rgba,
}

/// Pure style-resolution function for [`FormField`].
#[must_use]
pub fn resolve_form_field_style(
    theme: &EayTheme,
    overrides: FormFieldStyle,
) -> ResolvedFormFieldStyle {
    ResolvedFormFieldStyle {
        gap: overrides.gap.unwrap_or(theme.space.xs),
        description_fg: overrides.description_fg.unwrap_or(theme.colors.text_muted),
        error_fg: overrides.error_fg.unwrap_or(theme.colors.danger),
    }
}

/// Structured form field combining a [`Label`], a control [`NodeId`], description, and error state.
#[derive(Debug, Clone)]
pub struct FormField<'a> {
    label: Cow<'a, str>,
    control: NodeId,
    description: Option<Cow<'a, str>>,
    error: Option<Cow<'a, str>>,
    required: bool,
    style: FormFieldStyle,
}

impl<'a> FormField<'a> {
    /// Creates a new [`FormField`] wrapping `control` with `label`.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, control: NodeId) -> Self {
        Self {
            label: label.into(),
            control,
            description: None,
            error: None,
            required: false,
            style: FormFieldStyle::default(),
        }
    }

    /// Sets an optional muted helper description below the control.
    #[must_use]
    pub fn description(mut self, description: impl Into<Cow<'a, str>>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets an optional validation error message (replaces or highlights below description).
    #[must_use]
    pub fn error(mut self, error: impl Into<Cow<'a, str>>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// Marks the field as required.
    #[must_use]
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: FormFieldStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the form field into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_form_field_style(theme, self.style);
        let lbl = Label::new(self.label)
            .required(self.required)
            .build(arena, theme);
        let mut children = vec![lbl, self.control];
        if let Some(desc) = self.description {
            children.push(text(
                arena,
                desc,
                s.description_fg,
                theme.type_scale.caption,
            ));
        }
        if let Some(err) = self.error {
            children.push(text_medium(
                arena,
                err,
                s.error_fg,
                theme.type_scale.caption,
            ));
        }
        div()
            .col()
            .w_full()
            .gap(s.gap)
            .children(children)
            .build(arena)
    }
}

// ---------------------------------------------------------------------------
// InputOtp
// ---------------------------------------------------------------------------

/// Splits `value` into `slots` individual optional characters for [`InputOtp`].
#[must_use]
pub fn otp_slot_chars(value: &str, slots: usize) -> Vec<Option<char>> {
    let mut chars = value.chars();
    (0..slots.max(1)).map(|_| chars.next()).collect()
}

/// Per-instance style overrides for [`InputOtp`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct InputOtpStyle {
    /// Override slot background colour.
    pub bg: Option<Rgba>,
    /// Override slot border colour.
    pub border: Option<Rgba>,
    /// Override active slot focus ring colour.
    pub focus_border: Option<Rgba>,
    /// Override digit foreground colour.
    pub fg: Option<Rgba>,
    /// Override slot square side length in logical pixels.
    pub slot_size: Option<f32>,
    /// Override slot corner radius in logical pixels.
    pub radius: Option<f32>,
}

/// Fully resolved visual properties for [`InputOtp`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedInputOtpStyle {
    /// Slot background colour.
    pub bg: Rgba,
    /// Resting slot border colour.
    pub border: Rgba,
    /// Active/focused slot border colour.
    pub focus_border: Rgba,
    /// Digit foreground colour.
    pub fg: Rgba,
    /// Slot side length in logical pixels.
    pub slot_size: f32,
    /// Slot corner radius in logical pixels.
    pub radius: f32,
    /// Digit font size in logical pixels.
    pub font_size: f32,
}

/// Pure style-resolution function for [`InputOtp`].
#[must_use]
pub fn resolve_input_otp_style(
    theme: &EayTheme,
    size: ControlSize,
    state: ControlState,
    overrides: InputOtpStyle,
) -> ResolvedInputOtpStyle {
    let c = &theme.colors;
    let (default_size, font_size) = match size {
        ControlSize::Sm => (32.0, theme.type_scale.body),
        ControlSize::Md => (40.0, theme.type_scale.label),
        ControlSize::Lg => (48.0, theme.type_scale.heading),
    };
    ResolvedInputOtpStyle {
        bg: overrides.bg.unwrap_or(if state.disabled {
            c.surface
        } else {
            c.elevated
        }),
        border: overrides.border.unwrap_or(c.border_strong),
        focus_border: overrides.focus_border.unwrap_or(c.focus_ring),
        fg: overrides
            .fg
            .unwrap_or(if state.disabled { c.text_muted } else { c.text }),
        slot_size: overrides.slot_size.unwrap_or(default_size),
        radius: overrides.radius.unwrap_or(theme.radius.md),
        font_size,
    }
}

/// Multi-slot one-time passcode input with optional group separator.
#[derive(Debug, Clone)]
pub struct InputOtp<'a> {
    value: Cow<'a, str>,
    slots: usize,
    separator_after: Option<usize>,
    size: ControlSize,
    state: ControlState,
    on_click: Option<ActionId>,
    style: InputOtpStyle,
}

impl<'a> InputOtp<'a> {
    /// Creates a new [`InputOtp`] with `slots` digit boxes (default `6`).
    #[must_use]
    pub fn new(value: impl Into<Cow<'a, str>>, slots: usize) -> Self {
        Self {
            value: value.into(),
            slots: slots.max(1),
            separator_after: Some(3),
            size: ControlSize::Md,
            state: ControlState::default(),
            on_click: None,
            style: InputOtpStyle::default(),
        }
    }

    /// Inserts a `-` visual separator after `index` slots (or `None` to hide).
    #[must_use]
    pub fn separator_after(mut self, index: Option<usize>) -> Self {
        self.separator_after = index;
        self
    }

    /// Sets the control size tier.
    #[must_use]
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the interactive [`ControlState`].
    #[must_use]
    pub fn state(mut self, state: ControlState) -> Self {
        self.state = state;
        self
    }

    /// Attaches a click action ID to focus the OTP input.
    #[must_use]
    pub fn on_click(mut self, action: ActionId) -> Self {
        self.on_click = Some(action);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: InputOtpStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the OTP input into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_input_otp_style(theme, self.size, self.state, self.style);
        let chars = otp_slot_chars(self.value.as_ref(), self.slots);
        let active_idx = self.value.chars().count().min(self.slots.saturating_sub(1));

        let mut nodes = Vec::with_capacity(self.slots + 1);
        for (idx, ch) in chars.into_iter().enumerate() {
            if self.separator_after == Some(idx) && idx > 0 && idx < self.slots {
                nodes.push(text_medium(
                    arena,
                    "-",
                    theme.colors.text_muted,
                    theme.type_scale.body,
                ));
            }
            let is_active = self.state.focused && !self.state.disabled && idx == active_idx;
            let border_col = if is_active { s.focus_border } else { s.border };
            let border_w = if is_active { FOCUS_RING_W } else { BORDER_W };
            let digit = ch.map(|c| c.to_string()).unwrap_or_else(|| " ".to_string());
            let txt = text_semibold(arena, digit, s.fg, s.font_size);

            let slot = div()
                .row()
                .w(s.slot_size)
                .h(s.slot_size)
                .items_center()
                .justify_center()
                .bg(s.bg)
                .border(border_w, border_col)
                .rounded(s.radius)
                .child(txt)
                .build(arena);
            nodes.push(slot);
        }

        let mut root = div()
            .row()
            .items_center()
            .gap(theme.space.xs)
            .children(nodes);
        if !self.state.disabled
            && let Some(act) = self.on_click
        {
            root = root.on_click(act);
        }
        root.build(arena)
    }
}
