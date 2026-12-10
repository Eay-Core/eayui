//! Base-Nova compatible [`Label`] and composable [`Field`] primitives
//! ([`Field`], [`FieldLabel`], [`FieldDescription`], [`FieldError`]).

use crate::{Icon, IconKind};
use eayui_core::{
    ActionId, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium, text_no_wrap,
};
use std::borrow::Cow;

// ---------------------------------------------------------------------------
// LabelDirection & LabelStyle
// ---------------------------------------------------------------------------

/// Reading direction for [`Label`] and [`Field`] composition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LabelDirection {
    /// Left-to-right layout (default).
    #[default]
    Ltr,
    /// Right-to-left layout (aligns to inline-start on the right and mirrors icons/indicators).
    Rtl,
}

/// Per-instance style overrides for [`Label`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LabelStyle {
    /// Override label text colour.
    pub fg: Option<Rgba>,
    /// Override required asterisk colour.
    pub required_fg: Option<Rgba>,
    /// Override label font size in logical pixels.
    pub font_size: Option<f32>,
    /// Override optional hint text colour.
    pub optional_fg: Option<Rgba>,
    /// Override horizontal gap between label parts in logical pixels.
    pub gap: Option<f32>,
}

/// Fully resolved visual properties for [`Label`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedLabelStyle {
    /// Label text colour.
    pub fg: Rgba,
    /// Required asterisk colour.
    pub required_fg: Rgba,
    /// Optional hint text colour.
    pub optional_fg: Rgba,
    /// Label font size in logical pixels.
    pub font_size: f32,
    /// Horizontal gap between icon, text, and indicators.
    pub gap: f32,
}

/// Pure style-resolution function for [`Label`].
#[must_use]
pub fn resolve_label_style(
    theme: &EayTheme,
    disabled: bool,
    overrides: LabelStyle,
) -> ResolvedLabelStyle {
    resolve_label_style_ex(theme, disabled, false, overrides)
}

/// Pure style-resolution function for [`Label`] including invalid (`aria-invalid`) state.
#[must_use]
pub fn resolve_label_style_ex(
    theme: &EayTheme,
    disabled: bool,
    invalid: bool,
    overrides: LabelStyle,
) -> ResolvedLabelStyle {
    let c = &theme.colors;
    let default_fg = if disabled {
        c.text_muted
    } else if invalid {
        c.danger
    } else {
        c.text
    };
    ResolvedLabelStyle {
        fg: overrides.fg.unwrap_or(default_fg),
        required_fg: overrides.required_fg.unwrap_or(c.danger),
        optional_fg: overrides.optional_fg.unwrap_or(c.text_muted),
        font_size: overrides.font_size.unwrap_or(theme.type_scale.small),
        gap: overrides.gap.unwrap_or(4.0),
    }
}

// ---------------------------------------------------------------------------
// Label
// ---------------------------------------------------------------------------

/// Accessible label associated with form controls (`htmlFor` / `on_click` target activation,
/// required/optional indicators, disabled/invalid states, icon slot, and RTL support).
#[derive(Debug, Clone)]
pub struct Label<'a> {
    text: Cow<'a, str>,
    required: bool,
    optional: bool,
    disabled: bool,
    invalid: bool,
    no_wrap: bool,
    leading_icon: Option<IconKind>,
    on_click: Option<ActionId>,
    direction: LabelDirection,
    style: LabelStyle,
}

impl<'a> Label<'a> {
    /// Creates a new [`Label`].
    #[must_use]
    pub fn new(text: impl Into<Cow<'a, str>>) -> Self {
        Self {
            text: text.into(),
            required: false,
            optional: false,
            disabled: false,
            invalid: false,
            no_wrap: false,
            leading_icon: None,
            on_click: None,
            direction: LabelDirection::Ltr,
            style: LabelStyle::default(),
        }
    }

    /// Associates this label with a target control's focus or toggle [`ActionId`]
    /// (the Rust/GPU equivalent of HTML `<label htmlFor="...">`).
    #[must_use]
    pub fn html_for(mut self, action: ActionId) -> Self {
        self.on_click = Some(action);
        self
    }

    /// Alias for [`Self::html_for`] to dispatch `action` when the label is clicked.
    #[must_use]
    pub fn on_click(mut self, action: ActionId) -> Self {
        self.on_click = Some(action);
        self
    }

    /// Appends a semantic required (`*`) indicator.
    #[must_use]
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Appends a subtle muted `(optional)` hint next to the label text.
    #[must_use]
    pub fn optional(mut self, optional: bool) -> Self {
        self.optional = optional;
        self
    }

    /// Mutes the label and suppresses pointer click forwarding when its control is disabled.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Marks the label invalid (`aria-invalid` danger tint).
    #[must_use]
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Prevents the label text from wrapping onto multiple lines.
    #[must_use]
    pub fn no_wrap(mut self, no_wrap: bool) -> Self {
        self.no_wrap = no_wrap;
        self
    }

    /// Attaches a leading GPU [`IconKind`] glyph (mirrored to inline-start in RTL).
    #[must_use]
    pub fn leading_icon(mut self, icon: IconKind) -> Self {
        self.leading_icon = Some(icon);
        self
    }

    /// Sets the reading direction (`Ltr` or `Rtl`).
    #[must_use]
    pub fn direction(mut self, direction: LabelDirection) -> Self {
        self.direction = direction;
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
        let s = resolve_label_style_ex(theme, self.disabled, self.invalid, self.style);
        let raw_main = text_medium(arena, self.text, s.fg, s.font_size);
        let main = if self.no_wrap {
            text_no_wrap(arena, raw_main)
        } else {
            raw_main
        };

        let is_plain = !self.required
            && !self.optional
            && self.leading_icon.is_none()
            && self.on_click.is_none()
            && self.direction == LabelDirection::Ltr;
        if is_plain {
            return main;
        }

        let mut parts = Vec::with_capacity(4);
        if let Some(kind) = self.leading_icon {
            parts.push(Icon::new(kind).size(13.0).color(s.fg).build(arena, theme));
        }
        parts.push(main);
        if self.required {
            let raw_star = text_medium(arena, "*", s.required_fg, s.font_size);
            parts.push(text_no_wrap(arena, raw_star));
        }
        if self.optional {
            let raw_opt = text(
                arena,
                "(optional)",
                s.optional_fg,
                (s.font_size - 1.5).max(10.0),
            );
            parts.push(text_no_wrap(arena, raw_opt));
        }

        if self.direction == LabelDirection::Rtl {
            parts.reverse();
        }

        let mut row = div()
            .row()
            .items_center()
            .gap(s.gap)
            .children(parts);

        if self.no_wrap {
            row = row.shrink_0();
        }
        if !self.disabled
            && let Some(action) = self.on_click
        {
            row = row
                .px(2.0)
                .py(1.0)
                .rounded(theme.radius.sm)
                .hover_bg(theme.colors.hover.with_alpha(0.35))
                .on_click(action);
        }
        row.build(arena)
    }
}

// ---------------------------------------------------------------------------
// Composable Base-Nova Field Primitives
// ---------------------------------------------------------------------------

/// Composable label primitive for use inside [`Field`] (thin semantic wrapper over [`Label`]).
#[derive(Debug, Clone)]
pub struct FieldLabel<'a>(Label<'a>);

impl<'a> FieldLabel<'a> {
    /// Creates a new [`FieldLabel`].
    #[must_use]
    pub fn new(text: impl Into<Cow<'a, str>>) -> Self {
        Self(Label::new(text))
    }

    /// Associates this field label with a target control [`ActionId`].
    #[must_use]
    pub fn html_for(mut self, action: ActionId) -> Self {
        self.0 = self.0.html_for(action);
        self
    }

    /// Appends a semantic required (`*`) indicator.
    #[must_use]
    pub fn required(mut self, required: bool) -> Self {
        self.0 = self.0.required(required);
        self
    }

    /// Appends a muted `(optional)` hint.
    #[must_use]
    pub fn optional(mut self, optional: bool) -> Self {
        self.0 = self.0.optional(optional);
        self
    }

    /// Marks the label disabled.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.0 = self.0.disabled(disabled);
        self
    }

    /// Marks the label invalid.
    #[must_use]
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.0 = self.0.invalid(invalid);
        self
    }

    /// Sets reading direction (`Ltr` or `Rtl`).
    #[must_use]
    pub fn direction(mut self, direction: LabelDirection) -> Self {
        self.0 = self.0.direction(direction);
        self
    }

    /// Emits the field label node into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        self.0.build(arena, theme)
    }
}

/// Muted helper description rendered inside a [`Field`].
#[derive(Debug, Clone)]
pub struct FieldDescription<'a> {
    text: Cow<'a, str>,
}

impl<'a> FieldDescription<'a> {
    /// Creates a new [`FieldDescription`].
    #[must_use]
    pub fn new(text: impl Into<Cow<'a, str>>) -> Self {
        Self { text: text.into() }
    }

    /// Emits the helper description node into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        text(
            arena,
            self.text,
            theme.colors.text_muted,
            theme.type_scale.caption,
        )
    }
}

/// Semantic validation error message rendered inside a [`Field`].
#[derive(Debug, Clone)]
pub struct FieldError<'a> {
    text: Cow<'a, str>,
}

impl<'a> FieldError<'a> {
    /// Creates a new [`FieldError`].
    #[must_use]
    pub fn new(text: impl Into<Cow<'a, str>>) -> Self {
        Self { text: text.into() }
    }

    /// Emits the validation error node into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        text_medium(
            arena,
            self.text,
            theme.colors.danger,
            theme.type_scale.caption,
        )
    }
}

/// Composable form-field container grouping [`FieldLabel`], input control, [`FieldDescription`],
/// and [`FieldError`] with consistent spacing and optional RTL alignment.
#[derive(Debug, Clone)]
pub struct Field {
    children: Vec<NodeId>,
    direction: LabelDirection,
    gap: Option<f32>,
}

impl Field {
    /// Creates a new [`Field`] container from child nodes.
    #[must_use]
    pub fn new(children: impl IntoIterator<Item = NodeId>) -> Self {
        Self {
            children: children.into_iter().collect(),
            direction: LabelDirection::Ltr,
            gap: None,
        }
    }

    /// Sets reading direction (`Ltr` aligns children to start; `Rtl` aligns inline-start to right).
    #[must_use]
    pub fn direction(mut self, direction: LabelDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Overrides the vertical gap between field slots.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = Some(gap);
        self
    }

    /// Emits the field container into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let mut col = div()
            .col()
            .w_full()
            .gap(self.gap.unwrap_or(theme.space.xs))
            .children(self.children);
        if self.direction == LabelDirection::Rtl {
            col = col.items_end();
        }
        col.build(arena)
    }
}
