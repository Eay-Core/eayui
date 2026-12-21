//! Numeric [`NumberInput`] with prefix/suffix, grouping, and step buttons.
//! [`NumberInput::currency`] is the currency preset (`$`, 2 decimals, grouping).

use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, Rgba, UiArena, div, text, text_mono,
};

use crate::{BORDER_W, Icon, IconKind};

/// Per-instance style overrides for [`NumberInput`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct NumberInputStyle {
    /// Override field background.
    pub bg: Option<Rgba>,
    /// Override text colour.
    pub fg: Option<Rgba>,
}

/// Resolved colours for [`NumberInput`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedNumberInputStyle {
    /// Field background.
    pub bg: Rgba,
    /// Value colour.
    pub fg: Rgba,
    /// Border colour.
    pub border: Rgba,
}

/// Resolves [`NumberInput`] colours from `theme`.
#[must_use]
pub fn resolve_number_input_style(
    theme: &EayTheme,
    overrides: NumberInputStyle,
) -> ResolvedNumberInputStyle {
    let c = &theme.colors;
    ResolvedNumberInputStyle {
        bg: overrides.bg.unwrap_or(c.elevated),
        fg: overrides.fg.unwrap_or(c.text),
        border: c.border,
    }
}

/// Formats `value` with optional thousands separators and fixed decimals.
#[must_use]
pub fn format_number(value: f64, decimals: u8, grouping: bool) -> String {
    if !value.is_finite() {
        return "0".into();
    }
    let decimals = decimals.min(8);
    let neg = value.is_sign_negative();
    let scale = 10f64.powi(i32::from(decimals));
    let rounded = (value.abs() * scale).round() / scale;
    let int_part = rounded.trunc() as u64;
    let int_s = if grouping {
        group_digits(&int_part.to_string())
    } else {
        int_part.to_string()
    };
    let frac = if decimals == 0 {
        String::new()
    } else {
        let frac_i = ((rounded - int_part as f64) * scale).round() as u64;
        format!("{frac_i:0width$}", width = decimals as usize)
    };
    let body = if decimals == 0 {
        int_s
    } else {
        format!("{int_s}.{frac}")
    };
    if neg { format!("-{body}") } else { body }
}

fn group_digits(digits: &str) -> String {
    let mut out = String::new();
    for (i, ch) in digits.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

/// Parses a numeric string, ignoring grouping commas and currency symbols.
#[must_use]
pub fn parse_number(text: &str) -> Option<f64> {
    let cleaned: String = text
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.' || *c == '-')
        .collect();
    if cleaned.is_empty() || cleaned == "-" || cleaned == "." {
        return None;
    }
    cleaned.parse().ok()
}

/// Snaps `value` to `step` and clamps to `[min, max]`.
#[must_use]
pub fn clamp_number(value: f64, min: f64, max: f64, step: f64) -> f64 {
    if !value.is_finite() {
        return min;
    }
    let stepped = if step.is_finite() && step > 0.0 {
        let steps = ((value - min) / step).round();
        min + steps * step
    } else {
        value
    };
    stepped.clamp(min.min(max), max.max(min))
}

/// Numeric field with optional prefix/suffix and integrated step buttons.
#[derive(Debug, Clone)]
pub struct NumberInput<'a> {
    field: crate::field_state::FieldState,
    value: f64,
    min: f64,
    max: f64,
    step: f64,
    decimals: u8,
    grouping: bool,
    prefix: Option<Cow<'a, str>>,
    suffix: Option<Cow<'a, str>>,
    on_decrement: Option<ActionId>,
    on_increment: Option<ActionId>,
    on_click: Option<ActionId>,
    style: NumberInputStyle,
}

impl<'a> NumberInput<'a> {
    /// Creates an input showing `value` (default range `0..=1_000_000`, step `1`).
    #[must_use]
    pub fn new(value: f64) -> Self {
        Self {
            field: crate::field_state::FieldState::default(),
            value,
            min: 0.0,
            max: 1_000_000.0,
            step: 1.0,
            decimals: 0,
            grouping: false,
            prefix: None,
            suffix: None,
            on_decrement: None,
            on_increment: None,
            on_click: None,
            style: NumberInputStyle::default(),
        }
    }

    /// Currency preset: `$` prefix, 2 decimals, thousands grouping.
    #[must_use]
    pub fn currency(value: f64) -> Self {
        Self::new(value).prefix("$").decimals(2).grouping(true)
    }

    /// Sets the inclusive range.
    #[must_use]
    pub fn range(mut self, min: f64, max: f64) -> Self {
        self.min = min;
        self.max = max;
        self
    }

    /// Sets the step used by [`clamp_number`] (buttons dispatch actions; the app applies the step).
    #[must_use]
    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    /// Fixed fractional digits.
    #[must_use]
    pub fn decimals(mut self, decimals: u8) -> Self {
        self.decimals = decimals;
        self
    }

    /// Inserts thousands separators.
    #[must_use]
    pub fn grouping(mut self, grouping: bool) -> Self {
        self.grouping = grouping;
        self
    }

    /// Text before the number (`$`, `€`).
    #[must_use]
    pub fn prefix(mut self, prefix: impl Into<Cow<'a, str>>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    /// Text after the number (`%`, `ms`).
    #[must_use]
    pub fn suffix(mut self, suffix: impl Into<Cow<'a, str>>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }

    /// Action for the decrement button (omitted when `value` is already at `min`).
    #[must_use]
    pub fn on_decrement(mut self, action: impl Into<Action>) -> Self {
        self.on_decrement = Some(action.into().id());
        self
    }

    /// Action for the increment button (omitted when `value` is already at `max`).
    #[must_use]
    pub fn on_increment(mut self, action: impl Into<Action>) -> Self {
        self.on_increment = Some(action.into().id());
        self
    }

    /// Action when the value field is clicked (focus the input in app state).
    #[must_use]
    pub fn on_click(mut self, action: impl Into<Action>) -> Self {
        self.on_click = Some(action.into().id());
        self
    }

    /// Applies colour overrides.
    #[must_use]
    pub fn style(mut self, style: NumberInputStyle) -> Self {
        self.style = style;
        self
    }

    /// Disables the field: dimmed, with no clicks, drags, hover, or Tab focus.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.field.disabled = disabled;
        self
    }

    /// Marks the field invalid: `danger` border, and the hint turns `danger`.
    #[must_use]
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.field.invalid = invalid;
        self
    }

    /// Helper or error text shown under the field.
    #[must_use]
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.field.hint = Some(hint.into());
        self
    }

    /// Builds the field into `arena`.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        if !self.field.disabled
            && self.step > 0.0
            && crate::auto::is_auto(self.on_decrement)
            && crate::auto::is_auto(self.on_increment)
        {
            // Stored as a whole number of steps above `min`.
            let (lo, hi) = (self.min.min(self.max), self.max.max(self.min));
            let steps = ((hi - lo) / self.step).floor() as i64;
            let mut n = ((self.value - lo) / self.step).round() as i64;
            let seed = (
                "number-input",
                lo.to_bits(),
                hi.to_bits(),
                self.step.to_bits(),
            );
            let k = crate::auto::int(arena, &mut n, 0, steps, seed);
            if n != ((self.value - lo) / self.step).round() as i64 {
                self.value = lo + n as f64 * self.step;
            }
            self.on_decrement = Some(crate::auto::step(k, -1));
            self.on_increment = Some(crate::auto::step(k, 1));
        }
        let field = self.field.clone();
        let root = self.build_inner(arena, theme);
        field.finish(arena, theme, root)
    }

    /// Emits the stepper field.
    fn build_inner(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_number_input_style(theme, self.style);
        let shown = clamp_number(self.value, self.min, self.max, self.step);
        let text_s = format_number(shown, self.decimals, self.grouping);
        let at_min = shown <= self.min + f64::EPSILON;
        let at_max = shown >= self.max - f64::EPSILON;

        let mut field_kids = Vec::new();
        if let Some(p) = self.prefix {
            field_kids.push(text(
                arena,
                p,
                theme.colors.text_muted,
                theme.type_scale.small,
            ));
        }
        let value_a11y = text_s.clone();
        field_kids.push(text_mono(arena, text_s, s.fg, theme.type_scale.body));
        if let Some(suf) = self.suffix {
            field_kids.push(text(
                arena,
                suf,
                theme.colors.text_muted,
                theme.type_scale.small,
            ));
        }
        let mut field = div()
            .row()
            .grow(1.0)
            .h(32.0)
            .items_center()
            .gap(theme.space.xs)
            .px(theme.space.sm)
            .bg(s.bg)
            .border(BORDER_W, self.field.border(theme, false, s.border))
            .rounded(theme.radius.sm)
            .accessible(
                Accessible::new(AccessRole::SpinButton, "Number input")
                    .value(value_a11y)
                    .numeric_range(shown, self.min, self.max)
                    .disabled(self.field.disabled)
                    .invalid(self.field.invalid),
            )
            .children(field_kids);
        if let Some(act) = self.on_click {
            field = field.on_click(Action::from_id(act));
        }

        let dec = step_btn(
            arena,
            theme,
            IconKind::Minus,
            "Decrement",
            self.on_decrement.filter(|_| !at_min),
        );
        let inc = step_btn(
            arena,
            theme,
            IconKind::Plus,
            "Increment",
            self.on_increment.filter(|_| !at_max),
        );

        div()
            .row()
            .items_center()
            .gap(theme.space.xs)
            .children([dec, field.build(arena), inc])
            .build(arena)
    }
}

fn step_btn(
    arena: &mut UiArena,
    theme: &EayTheme,
    icon: IconKind,
    label: &str,
    action: Option<ActionId>,
) -> NodeId {
    let c = &theme.colors;
    let mut btn = div()
        .row()
        .w(28.0)
        .h(28.0)
        .items_center()
        .justify_center()
        .bg(c.surface)
        .border(BORDER_W, c.border)
        .rounded(theme.radius.sm)
        .accessible(Accessible::new(AccessRole::Button, label).disabled(action.is_none()))
        .child(Icon::new(icon).size(12.0).color(c.text).build(arena, theme));
    if let Some(act) = action {
        btn = btn.on_click(Action::from_id(act));
    }
    btn.build(arena)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_and_parse_should_roundtrip_grouped_currency() {
        assert_eq!(format_number(1250.0, 2, true), "1,250.00");
        assert_eq!(parse_number("$1,250.00"), Some(1250.0));
        assert!((clamp_number(23.0, 0.0, 100.0, 10.0) - 20.0).abs() < 1e-6);
        let t = EayTheme::dark();
        let s = resolve_number_input_style(&t, NumberInputStyle::default());
        assert_eq!(s.fg, t.colors.text);
        let mut arena = UiArena::default();
        let id = NumberInput::currency(0.0)
            .on_decrement(Action::from_id(1))
            .build(&mut arena, &t);
        assert!(arena.nodes[id].children.len() >= 2);
    }
}
