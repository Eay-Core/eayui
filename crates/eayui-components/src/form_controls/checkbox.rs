use std::borrow::Cow;

use eayui_core::{ActionId, EayTheme, NodeId, Rgba, UiArena, div, text};

use crate::{BORDER_W, ControlSize, ControlState, FOCUS_RING_W};

/// Checkbox box dimensions per [`ControlSize`].
pub(super) const CHECKBOX_SIZE_SM: f32 = 14.0;
const CHECKBOX_SIZE_MD: f32 = 18.0;
const CHECKBOX_SIZE_LG: f32 = 22.0;
/// Indeterminate horizontal bar height in logical pixels.
const INDETERMINATE_BAR_H: f32 = 2.0;

/// Tri-state value of a [`Checkbox`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CheckboxState {
    /// Not selected.
    #[default]
    Unchecked,
    /// Selected (displays an active fill and check indicator).
    Checked,
    /// Partially selected (displays an active fill and horizontal dash).
    Indeterminate,
}

impl CheckboxState {
    /// Returns `true` when the checkbox is [`CheckboxState::Checked`] or
    /// [`CheckboxState::Indeterminate`].
    #[must_use]
    pub const fn is_active(self) -> bool {
        matches!(self, Self::Checked | Self::Indeterminate)
    }
}

/// Per-instance style overrides for [`Checkbox`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CheckboxStyle {
    /// Override box fill colour.
    pub box_bg: Option<Rgba>,
    /// Override box hover fill colour.
    pub hover_bg: Option<Rgba>,
    /// Override indicator (checkmark/dash) colour.
    pub indicator_fg: Option<Rgba>,
    /// Override border or focus ring colour.
    pub border: Option<Rgba>,
    /// Override border or focus ring thickness in logical pixels.
    pub border_width: Option<f32>,
    /// Override label text colour.
    pub fg: Option<Rgba>,
    /// Override box corner radius in logical pixels.
    pub radius: Option<f32>,
    /// Override box side length in logical pixels.
    pub box_size: Option<f32>,
    /// Override label font size in logical pixels.
    pub font_size: Option<f32>,
}

/// Fully resolved visual properties for [`Checkbox`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedCheckboxStyle {
    /// Box fill colour.
    pub box_bg: Rgba,
    /// Box hover fill colour, if interactive.
    pub hover_bg: Option<Rgba>,
    /// Indicator (checkmark or indeterminate dash) colour.
    pub indicator_fg: Rgba,
    /// Border or focus ring colour.
    pub border: Rgba,
    /// Border or focus ring thickness in logical pixels.
    pub border_width: f32,
    /// Label text colour.
    pub fg: Rgba,
    /// Box corner radius in logical pixels.
    pub radius: f32,
    /// Box side length in logical pixels.
    pub box_size: f32,
    /// Label font size in logical pixels.
    pub font_size: f32,
}

/// Pure style-resolution function for [`Checkbox`].
#[must_use]
pub fn resolve_checkbox_style(
    theme: &EayTheme,
    checked: CheckboxState,
    size: ControlSize,
    state: ControlState,
    overrides: CheckboxStyle,
) -> ResolvedCheckboxStyle {
    let c = &theme.colors;
    let (default_box_size, default_font) = match size {
        ControlSize::Sm => (CHECKBOX_SIZE_SM, theme.type_scale.small),
        ControlSize::Md => (CHECKBOX_SIZE_MD, theme.type_scale.body),
        ControlSize::Lg => (CHECKBOX_SIZE_LG, theme.type_scale.label),
    };

    let active = checked.is_active();
    let (default_bg, default_hover, default_indicator, default_fg) = if state.disabled {
        (c.surface, None, c.text_muted, c.text_muted)
    } else if active {
        (c.accent, Some(c.accent_hover), c.on_accent, c.text)
    } else {
        (c.elevated, Some(c.hover), c.on_accent, c.text)
    };

    let (default_border, default_border_w) = if state.focused && !state.disabled {
        (c.focus_ring, FOCUS_RING_W)
    } else if active && !state.disabled {
        (c.accent, BORDER_W)
    } else {
        (c.border_strong, BORDER_W)
    };

    ResolvedCheckboxStyle {
        box_bg: overrides.box_bg.unwrap_or(default_bg),
        hover_bg: overrides.hover_bg.or(default_hover),
        indicator_fg: overrides.indicator_fg.unwrap_or(default_indicator),
        border: overrides.border.unwrap_or(default_border),
        border_width: overrides.border_width.unwrap_or(default_border_w),
        fg: overrides.fg.unwrap_or(default_fg),
        radius: overrides.radius.unwrap_or(theme.radius.sm),
        box_size: overrides.box_size.unwrap_or(default_box_size),
        font_size: overrides.font_size.unwrap_or(default_font),
    }
}

/// Tri-state checkbox (`Unchecked`, `Checked`, `Indeterminate`) with optional label.
#[derive(Debug, Clone)]
pub struct Checkbox<'a> {
    checked: CheckboxState,
    label: Option<Cow<'a, str>>,
    size: ControlSize,
    state: ControlState,
    on_click: Option<ActionId>,
    style: CheckboxStyle,
}

impl<'a> Checkbox<'a> {
    /// Creates a new [`Checkbox`] with the given [`CheckboxState`].
    #[must_use]
    pub fn new(checked: CheckboxState) -> Self {
        Self {
            checked,
            label: None,
            size: ControlSize::Md,
            state: ControlState::default(),
            on_click: None,
            style: CheckboxStyle::default(),
        }
    }

    /// Creates a new [`Checkbox`] from a boolean (`true` -> `Checked`, `false` -> `Unchecked`).
    #[must_use]
    pub fn from_bool(checked: bool) -> Self {
        Self::new(if checked {
            CheckboxState::Checked
        } else {
            CheckboxState::Unchecked
        })
    }

    /// Attaches an optional trailing label next to the checkbox box.
    #[must_use]
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = Some(label.into());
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

    /// Marks the checkbox as keyboard-focused (2px `focus_ring` border).
    #[must_use]
    pub fn focused(mut self, focused: bool) -> Self {
        self.state.focused = focused;
        self
    }

    /// Marks the checkbox as disabled (muted and non-interactive).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.state.disabled = disabled;
        self
    }

    /// Attaches a click action ID (ignored when disabled).
    #[must_use]
    pub fn on_click(mut self, action: ActionId) -> Self {
        self.on_click = Some(action);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: CheckboxStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the checkbox node tree into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_checkbox_style(theme, self.checked, self.size, self.state, self.style);

        let mut box_builder = div()
            .row()
            .w(s.box_size)
            .h(s.box_size)
            .bg(s.box_bg)
            .border(s.border_width, s.border)
            .rounded(s.radius);

        if let Some(hbg) = s.hover_bg {
            box_builder = box_builder.hover_bg(hbg);
        }

        match self.checked {
            CheckboxState::Unchecked => {}
            CheckboxState::Checked => {
                let inset = (s.box_size * 0.25).max(3.0);
                let mark_size = (s.box_size - inset * 2.0).max(4.0);
                let mark = div()
                    .w(mark_size)
                    .h(mark_size)
                    .bg(s.indicator_fg)
                    .rounded(2.0)
                    .build(arena);
                box_builder = box_builder.p(inset).child(mark);
            }
            CheckboxState::Indeterminate => {
                let pad_x = (s.box_size * 0.22).max(3.0);
                let pad_y = ((s.box_size - INDETERMINATE_BAR_H) * 0.5).max(1.0);
                let bar_w = (s.box_size - pad_x * 2.0).max(4.0);
                let dash = div()
                    .w(bar_w)
                    .h(INDETERMINATE_BAR_H)
                    .bg(s.indicator_fg)
                    .rounded(1.0)
                    .build(arena);
                box_builder = box_builder.px(pad_x).py(pad_y).child(dash);
            }
        }

        let box_node = box_builder.build(arena);

        let mut root = div()
            .row()
            .items_center()
            .gap(theme.space.sm)
            .py(theme.space.xs)
            .child(box_node);

        if let Some(lbl) = self.label {
            let txt = text(arena, lbl, s.fg, s.font_size);
            root = root.child(txt);
        }

        if !self.state.disabled
            && let Some(action) = self.on_click
        {
            root = root.on_click(action);
        }

        root.build(arena)
    }
}
