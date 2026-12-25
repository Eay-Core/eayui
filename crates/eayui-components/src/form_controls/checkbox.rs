use std::borrow::Cow;

use eayui_core::{Action, ActionId, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium};

use crate::{BORDER_W, ControlSize, ControlState, FOCUS_RING_W, Icon, IconKind};

/// Checkbox box dimensions per [`ControlSize`].
pub(super) const CHECKBOX_SIZE_SM: f32 = 14.0;
const CHECKBOX_SIZE_MD: f32 = 18.0;
const CHECKBOX_SIZE_LG: f32 = 22.0;
/// Indeterminate horizontal bar height in logical pixels.
const INDETERMINATE_BAR_H: f32 = 2.0;
/// Hash prefix isolating [`Checkbox`] spring animation keys in [`UiArena`].
const CHECKBOX_ANIM_SALT: u64 = 0x4348_4B42_0000_0000;

/// Reading and layout direction for [`Checkbox`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CheckboxDirection {
    /// Left-to-right: box on the left, label and description on the right.
    #[default]
    Ltr,
    /// Right-to-left: box on the right, label and description aligned right.
    Rtl,
}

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

    /// Creates a [`CheckboxState`] from a boolean (`true` -> `Checked`, `false` -> `Unchecked`).
    #[must_use]
    pub const fn from_bool(checked: bool) -> Self {
        if checked {
            Self::Checked
        } else {
            Self::Unchecked
        }
    }

    /// Computes a select-all header [`CheckboxState`] from an iterator of row selection flags.
    #[must_use]
    pub fn from_selection_slice(selected: &[bool]) -> Self {
        if selected.is_empty() {
            return Self::Unchecked;
        }
        let count = selected.iter().filter(|&&v| v).count();
        if count == 0 {
            Self::Unchecked
        } else if count == selected.len() {
            Self::Checked
        } else {
            Self::Indeterminate
        }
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
    resolve_checkbox_style_ex(theme, checked, size, state, false, overrides)
}

/// Pure style-resolution function for [`Checkbox`] supporting `invalid` (`aria-invalid`) state.
#[must_use]
pub fn resolve_checkbox_style_ex(
    theme: &EayTheme,
    checked: CheckboxState,
    size: ControlSize,
    state: ControlState,
    invalid: bool,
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
        if invalid {
            (
                c.danger,
                Some(c.danger.with_alpha(0.88)),
                c.on_accent,
                c.danger,
            )
        } else {
            (c.accent, Some(c.accent_hover), c.on_accent, c.text)
        }
    } else if invalid {
        (
            c.elevated,
            Some(c.danger.with_alpha(0.10)),
            c.on_accent,
            c.danger,
        )
    } else {
        (c.elevated, Some(c.hover), c.on_accent, c.text)
    };

    let (default_border, default_border_w) = if invalid && !state.disabled {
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
    } else if active && !state.disabled {
        (c.accent, BORDER_W)
    } else {
        (c.input_border, BORDER_W)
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

/// Tri-state checkbox (`Unchecked`, `Checked`, `Indeterminate`) with GPU spring
/// micro-animations, optional label, helper description, invalid state, card mode,
/// and RTL support.
#[derive(Debug, Clone)]
pub struct Checkbox<'a> {
    checked: CheckboxState,
    label: Option<Cow<'a, str>>,
    description: Option<Cow<'a, str>>,
    error: Option<Cow<'a, str>>,
    size: ControlSize,
    state: ControlState,
    invalid: bool,
    card: bool,
    full_width: bool,
    direction: CheckboxDirection,
    anim_id: Option<u64>,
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
            description: None,
            error: None,
            size: ControlSize::Md,
            state: ControlState::default(),
            invalid: false,
            card: false,
            full_width: false,
            direction: CheckboxDirection::Ltr,
            anim_id: None,
            on_click: None,
            style: CheckboxStyle::default(),
        }
    }

    /// Creates a new [`Checkbox`] from a boolean (`true` -> `Checked`, `false` -> `Unchecked`).
    #[must_use]
    pub fn from_bool(checked: bool) -> Self {
        Self::new(CheckboxState::from_bool(checked))
    }

    /// Attaches an optional label next to the checkbox box.
    #[must_use]
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Attaches optional muted helper copy below the label (`FieldDescription` pattern).
    #[must_use]
    pub fn description(mut self, description: impl Into<Cow<'a, str>>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Attaches optional validation error text and activates invalid styling.
    #[must_use]
    pub fn error(mut self, error: impl Into<Cow<'a, str>>) -> Self {
        self.error = Some(error.into());
        self.invalid = true;
        self
    }

    /// Marks the checkbox as invalid (`aria-invalid` destructive border and label tint).
    #[must_use]
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Wraps the checkbox in an interactive bordered card that highlights smoothly when checked.
    #[must_use]
    pub fn card(mut self, card: bool) -> Self {
        self.card = card;
        self
    }

    /// Expands the checkbox container to fill its parent width.
    #[must_use]
    pub fn full_width(mut self, full_width: bool) -> Self {
        self.full_width = full_width;
        self
    }

    /// Sets reading direction (`Ltr` or `Rtl`).
    #[must_use]
    pub fn direction(mut self, direction: CheckboxDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Sets an explicit animation key for spring interpolation (defaults to `on_click`).
    #[must_use]
    pub fn anim_id(mut self, id: u64) -> Self {
        self.anim_id = Some(id);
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
    pub fn on_click(mut self, action: impl Into<Action>) -> Self {
        self.on_click = Some(action.into().id());
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: CheckboxStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the spring-animated checkbox node tree into `arena`.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let a11y_label = self
            .label
            .as_deref()
            .filter(|s| !s.is_empty())
            .unwrap_or("Checkbox")
            .to_owned();
        if !self.state.disabled && crate::auto::is_auto(self.on_click) {
            let initial = self.checked != CheckboxState::Unchecked;
            let mut on = initial;
            let seed = ("checkbox", self.label.as_deref());
            crate::auto::bool_opt(arena, &mut self.on_click, &mut on, seed);
            // Indeterminate stays until the first click changes the value.
            if on != initial {
                self.checked = if on {
                    CheckboxState::Checked
                } else {
                    CheckboxState::Unchecked
                };
            }
        }
        let is_invalid = self.invalid || self.error.is_some();
        let s = resolve_checkbox_style_ex(
            theme,
            self.checked,
            self.size,
            self.state,
            is_invalid,
            self.style,
        );
        let s_off = resolve_checkbox_style_ex(
            theme,
            CheckboxState::Unchecked,
            self.size,
            self.state,
            is_invalid,
            self.style,
        );
        let s_on = resolve_checkbox_style_ex(
            theme,
            CheckboxState::Checked,
            self.size,
            self.state,
            is_invalid,
            self.style,
        );

        let target_t = if self.checked.is_active() { 1.0 } else { 0.0 };
        let spring_t = if let Some(key) = self.anim_id.or(self.on_click) {
            arena.animate_spring(CHECKBOX_ANIM_SALT ^ key, target_t)
        } else {
            target_t
        };
        let t = spring_t.clamp(0.0, 1.0);
        let anim_bg = s_off.box_bg.lerp(s_on.box_bg, t);
        let anim_border = s_off.border.lerp(s_on.border, t);

        let mut box_builder = div()
            .row()
            .items_center()
            .justify_center()
            .shrink_0()
            .w(s.box_size)
            .h(s.box_size)
            .bg(anim_bg)
            .border(s.border_width, anim_border)
            .rounded(s.radius);

        if let Some(hbg) = s.hover_bg {
            box_builder = box_builder.hover_bg(hbg);
        }
        if let Some(action) = self.on_click.filter(|_| !self.state.disabled) {
            box_builder = box_builder.press_effect(Action::from_id(action));
        }

        match self.checked {
            CheckboxState::Indeterminate => {
                let pad_x = (s.box_size * 0.22).max(3.0);
                let full_w = (s.box_size - pad_x * 2.0).max(4.0);
                let bar_w = (full_w * (0.45 + 0.55 * t)).max(3.0);
                let dash = div()
                    .w(bar_w)
                    .h(INDETERMINATE_BAR_H)
                    .bg(s.indicator_fg)
                    .rounded(1.0)
                    .opacity(t)
                    .translate(0.0, (1.0 - t) * 1.5)
                    .build(arena);
                box_builder = box_builder.child(dash);
            }
            CheckboxState::Checked => {
                let icon_sz = (s.box_size * (0.50 + 0.24 * t)).max(8.0);
                let check = Icon::new(IconKind::Check)
                    .size(icon_sz)
                    .color(s.indicator_fg)
                    .build(arena, theme);
                let mark = div()
                    .row()
                    .items_center()
                    .justify_center()
                    .opacity(t)
                    .translate(0.0, (1.0 - t) * 2.5)
                    .child(check)
                    .build(arena);
                box_builder = box_builder.child(mark);
            }
            CheckboxState::Unchecked if t > 0.03 => {
                let icon_sz = (s.box_size * (0.50 + 0.24 * t)).max(8.0);
                let check = Icon::new(IconKind::Check)
                    .size(icon_sz)
                    .color(s.indicator_fg)
                    .build(arena, theme);
                let mark = div()
                    .row()
                    .items_center()
                    .justify_center()
                    .opacity(t)
                    .translate(0.0, (1.0 - t) * 2.5)
                    .child(check)
                    .build(arena);
                box_builder = box_builder.child(mark);
            }
            CheckboxState::Unchecked => {}
        }

        let box_node = box_builder.build(arena);
        let has_copy_stack = self.description.is_some() || self.error.is_some();
        let box_slot = if has_copy_stack {
            div().col().py(2.0).shrink_0().child(box_node).build(arena)
        } else {
            box_node
        };

        let c = &theme.colors;
        let rtl = self.direction == CheckboxDirection::Rtl;
        let text_node = if self.label.is_some() || has_copy_stack {
            let mut copy_items = Vec::with_capacity(3);
            if let Some(lbl) = self.label {
                let node = if has_copy_stack || self.card {
                    text_medium(arena, lbl, s.fg, s.font_size)
                } else {
                    text(arena, lbl, s.fg, s.font_size)
                };
                copy_items.push(node);
            }
            if let Some(desc) = self.description {
                let desc_fg = if self.state.disabled {
                    c.text_muted.with_alpha(0.75)
                } else {
                    c.text_muted
                };
                copy_items.push(text(arena, desc, desc_fg, theme.type_scale.small));
            }
            if let Some(err) = self.error {
                copy_items.push(text(arena, err, c.danger, theme.type_scale.caption));
            }
            let mut col = div().col().gap(3.0).children(copy_items);
            if rtl {
                col = col.items_end();
            }
            if self.card || self.full_width {
                col = col.grow(1.0);
            }
            Some(col.build(arena))
        } else {
            None
        };

        let mut root = div().row().gap(theme.space.sm);
        root = if has_copy_stack {
            root.items_start()
        } else {
            root.items_center()
        };
        if rtl {
            root = root.justify_end();
        }
        if self.full_width {
            root = root.w_full();
        }

        if self.card {
            let rest_bg = c.surface;
            let active_tint = if is_invalid {
                c.danger.with_alpha(0.07)
            } else {
                c.accent.with_alpha(0.07)
            };
            let rest_border = if is_invalid { c.danger } else { c.border };
            let active_border = if is_invalid {
                c.danger
            } else {
                c.accent.with_alpha(0.6)
            };
            let card_bg = rest_bg.lerp(active_tint, t);
            let card_border = rest_border.lerp(active_border, t);
            root = root
                .p(theme.space.md)
                .bg(card_bg)
                .border(BORDER_W, card_border)
                .rounded(theme.radius.md);
            if !self.state.disabled {
                root = root.hover_bg(c.hover.with_alpha(0.45));
            }
        } else {
            root = root.py(theme.space.xs);
        }

        match (rtl, text_node) {
            (true, Some(txt)) => {
                root = root.children([txt, box_slot]);
            }
            (false, Some(txt)) => {
                root = root.children([box_slot, txt]);
            }
            (_, None) => {
                root = root
                    .min_w(24.0)
                    .min_h(24.0)
                    .justify_center()
                    .items_center()
                    .child(box_slot);
            }
        }

        if !self.state.disabled
            && let Some(action) = self.on_click
        {
            root = root.on_click(Action::from_id(action));
        }

        root = root.accessible(
            eayui_core::Accessible::new(eayui_core::AccessRole::CheckBox, a11y_label)
                .checked(self.checked == CheckboxState::Checked)
                .disabled(self.state.disabled)
                .invalid(self.invalid),
        );
        root.build(arena)
    }
}
