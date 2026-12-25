//! Numeric `-` / `+` [`Stepper`] with min/max clamping.

use crate::{BORDER_W, ControlSize, ControlState, FOCUS_RING_W, Icon, IconKind};
use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, Rgba, SpinBinding, UiArena, div,
    text_medium, text_mono,
};
use std::borrow::Cow;
use std::hash::{DefaultHasher, Hash, Hasher};

fn accept_int_char(ch: char) -> bool {
    ch.is_ascii_digit() || matches!(ch, '-' | ',' | ' ')
}

fn parse_stepper_int(text: &str) -> Option<i64> {
    let mut out = String::with_capacity(text.len());
    let mut saw_digit = false;
    for ch in text.chars() {
        if ch.is_ascii_digit() {
            saw_digit = true;
            out.push(ch);
        } else if ch == '-' && !saw_digit && out.is_empty() {
            out.push('-');
        }
    }
    if !saw_digit {
        return None;
    }
    out.parse().ok()
}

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
    page_step: u8,
    label: Option<Cow<'a, str>>,
    size: ControlSize,
    state: ControlState,
    field_id: Option<u64>,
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
            page_step: 10,
            label: None,
            size: ControlSize::Md,
            state: ControlState::default(),
            field_id: None,
            on_decrement: None,
            on_increment: None,
            style: StepperStyle::default(),
        }
    }

    /// Sets the larger step used by `PageUp` / `PageDown` (defaults to `10`).
    #[must_use]
    pub fn page_step(mut self, step: u8) -> Self {
        self.page_step = step.max(1);
        self
    }

    /// Binds a controlled built-in text field (`UiArena::text_field`) so typed edits reach
    /// `EayApp::on_field_change(id, text)` and Enter reaches `EayApp::on_field_submit(id, text)`.
    #[must_use]
    pub const fn field_id(mut self, id: u64) -> Self {
        self.field_id = Some(id);
        self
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
        let (lo, hi) = (self.min.min(self.max), self.max.max(self.min));
        let mut auto_int_key: Option<u64> = None;
        if !self.state.disabled
            && crate::auto::is_auto(self.on_decrement)
            && crate::auto::is_auto(self.on_increment)
        {
            let seed = ("stepper", self.label.as_deref(), lo, hi);
            let k = crate::auto::int(arena, &mut self.value, lo, hi, seed);
            self.on_decrement = Some(crate::auto::step(k, -1));
            self.on_increment = Some(crate::auto::step(k, 1));
            auto_int_key = Some(k);
        }
        let mut clamped = clamp_stepper_value(self.value, lo, hi);
        let mut display_text = clamped.to_string();
        let mut bound_field_key: Option<u64> = None;
        let mut field_action: Option<ActionId> = None;

        if !self.state.disabled {
            if let Some(id) = self.field_id {
                let key =
                    eayui_core::auto_field_of(eayui_core::auto_field_action(id)).unwrap_or(id);
                let (txt, focused) = arena.text_field(id, &display_text, Some(accept_int_char));
                display_text = txt;
                self.state.focused |= focused;
                bound_field_key = Some(key);
                field_action = Some(eayui_core::auto_field_action(key));
            } else if let Some(k) = auto_int_key {
                let mut h = DefaultHasher::new();
                ("stepper-text", self.label.as_deref(), lo, hi).hash(&mut h);
                let field_key = arena.auto_field_key(h.finish());
                let focus_flag = crate::auto::key(arena, ("stepper-focus", field_key));
                let last_val = crate::auto::key(arena, ("stepper-last", field_key));

                let was_focused = arena.peek_auto_f32(focus_flag).unwrap_or(0.0) > 0.5;
                let focused = arena.is_auto_field_focused(field_key);
                let submitted = arena.take_auto_field_submitted(field_key);
                let just_blurred = was_focused && !focused;
                let (raw_text, _) =
                    arena.auto_field(field_key, &display_text, Some(accept_int_char));
                let prev_v = arena.peek_auto_f32(last_val);

                if submitted || just_blurred {
                    if let Some(parsed) = parse_stepper_int(&raw_text) {
                        clamped = clamp_stepper_value(parsed, lo, hi);
                        self.value = clamped;
                        arena.set_auto_int(k, clamped);
                    }
                    display_text = clamped.to_string();
                    arena.set_auto_field_text(field_key, &display_text);
                } else if !focused || prev_v.is_some_and(|p| (p - clamped as f32).abs() > 0.5) {
                    arena.set_auto_field_text(field_key, &display_text);
                } else {
                    display_text = raw_text;
                }

                arena.set_auto_f32(focus_flag, if focused { 1.0 } else { 0.0 });
                arena.set_auto_f32(last_val, clamped as f32);
                self.state.focused |= focused;
                bound_field_key = Some(field_key);
                field_action = Some(eayui_core::auto_field_action(field_key));
            }
        }

        let s = resolve_stepper_style(theme, self.size, self.state, self.style);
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
                dec_btn = dec_btn
                    .on_click(Action::from_id(act))
                    .press_effect(Action::from_id(act));
            }
        }
        let dec_node = dec_btn
            .accessible(Accessible::new(AccessRole::Button, "Decrement").disabled(!can_dec))
            .build(arena);

        let value_a11y = display_text.clone();
        let val_txt = text_mono(arena, display_text, s.fg, s.font_size);
        if let Some(key) = bound_field_key {
            arena.bind_auto_field_text(
                key,
                val_txt,
                theme.colors.accent,
                theme.colors.accent.with_alpha(0.28),
            );
        }
        let mut val_box_b = div()
            .row()
            .items_center()
            .justify_center()
            .min_w((s.button_size * 1.3).max(36.0))
            .px(theme.space.sm)
            .accessible(
                Accessible::new(
                    AccessRole::TextInput,
                    self.label.as_deref().unwrap_or("Stepper"),
                )
                .value(value_a11y)
                .disabled(self.state.disabled),
            )
            .child(val_txt);
        if let Some(act) = field_action {
            val_box_b = val_box_b.on_click(Action::from_id(act));
        }
        let val_box = val_box_b.build(arena);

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
                inc_btn = inc_btn
                    .on_click(Action::from_id(act))
                    .press_effect(Action::from_id(act));
            }
        }
        let inc_node = inc_btn
            .accessible(Accessible::new(AccessRole::Button, "Increment").disabled(!can_inc))
            .build(arena);

        if let (Some(dec), Some(inc)) = (self.on_decrement, self.on_increment)
            && !self.state.disabled
        {
            arena.bind_repeat(dec);
            arena.bind_repeat(inc);
            let page_steps = self.page_step.max(1);
            let (page_dec, page_inc) = auto_int_key.map_or((None, None), |k| {
                (
                    Some(crate::auto::step(k, -i64::from(page_steps))),
                    Some(crate::auto::step(k, i64::from(page_steps))),
                )
            });
            let binding = SpinBinding {
                decrement: dec,
                increment: inc,
                page_decrement: page_dec,
                page_increment: page_inc,
                page_steps,
            };
            // Assistive technology and keyboard stepping (#185, #210).
            if let Some(act) = field_action {
                arena.bind_spin_page(act, binding);
            }
            arena.bind_spin_page(inc, binding);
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
