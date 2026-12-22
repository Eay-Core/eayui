//! Numeric `-` / `+` [`Stepper`] with min/max clamping.

use crate::{BORDER_W, ControlSize, ControlState, FOCUS_RING_W, Icon, IconKind};
use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, Rgba, UiArena, div, text_medium,
    text_mono,
};
use std::borrow::Cow;

// ---------------------------------------------------------------------------
// Stepper
// ---------------------------------------------------------------------------

/// Clamps `value` to `[min, max]` (swapping if `min > max`).
#[must_use]
pub fn clamp_stepper_value(value: i64, min: i64, max: i64) -> i64 {
    let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
    value.clamp(lo, hi)
}

/// Per-instance style overrides for [`Stepper`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct StepperStyle {
    /// Override outer container background colour.
    pub bg: Option<Rgba>,
    /// Override button surface colour.
    pub button_bg: Option<Rgba>,
    /// Override button hover colour.
    pub button_hover_bg: Option<Rgba>,
    /// Override border / focus ring colour.
    pub border: Option<Rgba>,
    /// Override border / focus ring width in logical pixels.
    pub border_width: Option<f32>,
    /// Override value and button text colour.
    pub fg: Option<Rgba>,
    /// Override muted text colour for disabled bounds.
    pub disabled_fg: Option<Rgba>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
    /// Override button square size in logical pixels.
    pub button_size: Option<f32>,
    /// Override readout font size in logical pixels.
    pub font_size: Option<f32>,
}

/// Fully resolved visual properties for [`Stepper`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedStepperStyle {
    /// Outer container background colour.
    pub bg: Rgba,
    /// Step button background colour.
    pub button_bg: Rgba,
    /// Step button hover colour, if interactive.
    pub button_hover_bg: Option<Rgba>,
    /// Outer border / focus ring colour.
    pub border: Rgba,
    /// Outer border / focus ring width in logical pixels.
    pub border_width: f32,
    /// Active foreground colour.
    pub fg: Rgba,
    /// Disabled foreground colour.
    pub disabled_fg: Rgba,
    /// Outer corner radius in logical pixels.
    pub radius: f32,
    /// Step button side length in logical pixels.
    pub button_size: f32,
    /// Value readout font size in logical pixels.
    pub font_size: f32,
}

/// Pure style-resolution function for [`Stepper`].
#[must_use]
pub fn resolve_stepper_style(
    theme: &EayTheme,
    size: ControlSize,
    state: ControlState,
    overrides: StepperStyle,
) -> ResolvedStepperStyle {
    let c = &theme.colors;
    let (default_btn_size, default_font) = match size {
        ControlSize::Sm => (24.0, theme.type_scale.small),
        ControlSize::Md => (30.0, theme.type_scale.body),
        ControlSize::Lg => (36.0, theme.type_scale.label),
    };

    let (default_bg, default_btn_bg, default_hover, default_fg) = if state.disabled {
        (c.surface, c.surface, None, c.text_muted)
    } else {
        (c.surface, c.elevated, Some(c.hover), c.text)
    };

    let (default_border, default_border_w) = if state.focused && !state.disabled {
        (c.focus_ring, FOCUS_RING_W)
    } else {
        (c.border, BORDER_W)
    };

    ResolvedStepperStyle {
        bg: overrides.bg.unwrap_or(default_bg),
        button_bg: overrides.button_bg.unwrap_or(default_btn_bg),
        button_hover_bg: overrides.button_hover_bg.or(default_hover),
        border: overrides.border.unwrap_or(default_border),
        border_width: overrides.border_width.unwrap_or(default_border_w),
        fg: overrides.fg.unwrap_or(default_fg),
        disabled_fg: overrides.disabled_fg.unwrap_or(c.text_muted),
        radius: overrides.radius.unwrap_or(theme.radius.md),
        button_size: overrides.button_size.unwrap_or(default_btn_size),
        font_size: overrides.font_size.unwrap_or(default_font),
    }
}

/// Numeric `-` / `+` stepper with min/max clamping and automatic disabled bounds.
#[derive(Debug, Clone)]
pub struct Stepper<'a> {
    value: i64,
    min: i64,
    max: i64,
    label: Option<Cow<'a, str>>,
    size: ControlSize,
    state: ControlState,
    on_decrement: Option<ActionId>,
    on_increment: Option<ActionId>,
    style: StepperStyle,
}

impl<'a> Stepper<'a> {
    /// Creates a new [`Stepper`] with `value` clamped to `[min, max]`.
    #[must_use]
    pub fn new(value: i64, min: i64, max: i64) -> Self {
        Self {
            value,
            min,
            max,
            label: None,
            size: ControlSize::Md,
            state: ControlState::default(),
            on_decrement: None,
            on_increment: None,
            style: StepperStyle::default(),
        }
    }

    /// Attaches an optional label beside the stepper.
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

    /// Marks the stepper as keyboard-focused.
    #[must_use]
    pub fn focused(mut self, focused: bool) -> Self {
        self.state.focused = focused;
        self
    }

    /// Marks the stepper as disabled.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.state.disabled = disabled;
        self
    }

    /// Attaches the action fired when `-` is clicked (disabled at `min`).
    #[must_use]
    pub fn on_decrement(mut self, action: impl Into<Action>) -> Self {
        self.on_decrement = Some(action.into().id());
        self
    }

    /// Attaches the action fired when `+` is clicked (disabled at `max`).
    #[must_use]
    pub fn on_increment(mut self, action: impl Into<Action>) -> Self {
        self.on_increment = Some(action.into().id());
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: StepperStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the stepper node tree into `arena`.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        if !self.state.disabled
            && crate::auto::is_auto(self.on_decrement)
            && crate::auto::is_auto(self.on_increment)
        {
            let (lo, hi) = (self.min.min(self.max), self.max.max(self.min));
            let seed = ("stepper", self.label.as_deref(), lo, hi);
            let k = crate::auto::int(arena, &mut self.value, lo, hi, seed);
            self.on_decrement = Some(crate::auto::step(k, -1));
            self.on_increment = Some(crate::auto::step(k, 1));
        }
        let s = resolve_stepper_style(theme, self.size, self.state, self.style);
        let (lo, hi) = if self.min <= self.max {
            (self.min, self.max)
        } else {
            (self.max, self.min)
        };
        let clamped = clamp_stepper_value(self.value, lo, hi);
        let can_dec = !self.state.disabled && clamped > lo;
        let can_inc = !self.state.disabled && clamped < hi;

        let pad = 3.0_f32;
        let inner_radius = (s.radius - pad).max(2.0);
        let icon_sz = (s.button_size * 0.48).clamp(11.0, 16.0);

        let dec_icon = Icon::new(IconKind::Minus)
            .size(icon_sz)
            .color(if can_dec { s.fg } else { s.disabled_fg })
            .build(arena, theme);
        let mut dec_btn = div()
            .row()
            .items_center()
            .justify_center()
            .shrink_0()
            .w(s.button_size)
            .h(s.button_size)
            .bg(if can_dec {
                s.button_bg
            } else {
                theme.colors.surface
            })
            .rounded(inner_radius)
            .child(dec_icon);
        if can_dec {
            if let Some(hbg) = s.button_hover_bg {
                dec_btn = dec_btn.hover_bg(hbg);
            }
            if let Some(act) = self.on_decrement {
                dec_btn = dec_btn.on_click(Action::from_id(act));
            }
        }
        let dec_node = dec_btn
            .accessible(Accessible::new(AccessRole::Button, "Decrement").disabled(!can_dec))
            .build(arena);

        let val_txt = text_mono(arena, clamped.to_string(), s.fg, s.font_size);
        let val_box = div()
            .row()
            .items_center()
            .justify_center()
            .min_w((s.button_size * 1.3).max(36.0))
            .px(theme.space.sm)
            .child(val_txt)
            .build(arena);

        let inc_icon = Icon::new(IconKind::Plus)
            .size(icon_sz)
            .color(if can_inc { s.fg } else { s.disabled_fg })
            .build(arena, theme);
        let mut inc_btn = div()
            .row()
            .items_center()
            .justify_center()
            .shrink_0()
            .w(s.button_size)
            .h(s.button_size)
            .bg(if can_inc {
                s.button_bg
            } else {
                theme.colors.surface
            })
            .rounded(inner_radius)
            .child(inc_icon);
        if can_inc {
            if let Some(hbg) = s.button_hover_bg {
                inc_btn = inc_btn.hover_bg(hbg);
            }
            if let Some(act) = self.on_increment {
                inc_btn = inc_btn.on_click(Action::from_id(act));
            }
        }
        let inc_node = inc_btn
            .accessible(Accessible::new(AccessRole::Button, "Increment").disabled(!can_inc))
            .build(arena);

        if let (Some(dec), Some(inc)) = (self.on_decrement, self.on_increment)
            && !self.state.disabled
        {
            // Assistive technology steps the spin button through its two buttons (#185).
            arena.bind_spin(inc, dec, inc);
        }
        let control = div()
            .row()
            .items_center()
            .shrink_0()
            .gap(theme.space.xs)
            .p(pad)
            .bg(s.bg)
            .border(s.border_width, s.border)
            .rounded(s.radius)
            .accessible(
                eayui_core::Accessible::new(
                    eayui_core::AccessRole::SpinButton,
                    self.label.as_deref().unwrap_or("Stepper"),
                )
                .value(self.value.to_string())
                .numeric_range(self.value as f64, self.min as f64, self.max as f64)
                .disabled(self.state.disabled),
            )
            .children([dec_node, val_box, inc_node])
            .build(arena);

        if let Some(lbl) = self.label {
            let lbl_node = text_medium(arena, lbl, s.fg, s.font_size);
            return div()
                .row()
                .items_center()
                .gap(theme.space.md)
                .children([lbl_node, control])
                .build(arena);
        }

        control
    }
}
