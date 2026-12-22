//! Numeric [`NumberInput`] with prefix/suffix, grouping, keyboard stepping, and typing.
//! [`NumberInput::currency`] is the currency preset (`$`, 2 decimals, grouping).

use std::borrow::Cow;
use std::hash::{DefaultHasher, Hash, Hasher};

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, SpinBinding, UiArena, div, text,
    text_mono,
};

use crate::{BORDER_W, Icon, IconKind};

#[path = "number_input_format.rs"]
mod format;

pub use format::{
    NumberInputStyle, NumberSeparators, ResolvedNumberInputStyle, clamp_number, format_number,
    format_number_with, parse_number, parse_number_with, resolve_number_input_style,
};

fn accept_numeric_char(ch: char) -> bool {
    ch.is_ascii_digit() || matches!(ch, '-' | '.' | ',' | ' ' | '\u{00A0}' | '_' | '\'')
}

/// Numeric field with optional prefix/suffix, integrated step buttons, and direct typing.
#[derive(Debug, Clone)]
pub struct NumberInput<'a> {
    field: crate::field_state::FieldState,
    value: f64,
    min: f64,
    max: f64,
    step: f64,
    page_step: Option<f64>,
    decimals: u8,
    grouping: bool,
    separators: NumberSeparators,
    label: Option<Cow<'a, str>>,
    prefix: Option<Cow<'a, str>>,
    suffix: Option<Cow<'a, str>>,
    field_id: Option<u64>,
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
            page_step: None,
            decimals: 0,
            grouping: false,
            separators: NumberSeparators::default(),
            label: None,
            prefix: None,
            suffix: None,
            field_id: None,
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

    /// Sets the step used by [`clamp_number`] and `Up` / `Down` keys.
    #[must_use]
    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    /// Sets the larger step used by `PageUp` / `PageDown` (defaults to `step * 10`).
    #[must_use]
    pub fn page_step(mut self, page_step: f64) -> Self {
        self.page_step = Some(page_step);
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

    /// Sets custom decimal and grouping separators (e.g. `,` and `.` for European locales).
    #[must_use]
    pub fn separators(mut self, separators: NumberSeparators) -> Self {
        self.separators = separators;
        self
    }

    /// Sets the decimal separator character (default `'.'`).
    #[must_use]
    pub fn decimal_separator(mut self, decimal: char) -> Self {
        self.separators.decimal = decimal;
        self
    }

    /// Sets the thousands grouping separator character (default `','`).
    #[must_use]
    pub fn grouping_separator(mut self, grouping: char) -> Self {
        self.separators.grouping = grouping;
        self
    }

    /// Sets the accessible label (defaults to `"Number input"`).
    #[must_use]
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = Some(label.into());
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

    /// Binds a controlled built-in text field (`UiArena::text_field`) so edits reach
    /// `EayApp::on_field_change(id, text)` and Enter reaches `EayApp::on_field_submit(id, text)`.
    #[must_use]
    pub const fn field_id(mut self, id: u64) -> Self {
        self.field_id = Some(id);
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
        let (lo, hi) = (self.min.min(self.max), self.max.max(self.min));
        let mut auto_int: Option<(u64, i64, i64)> = None;
        if !self.field.disabled
            && self.step > 0.0
            && crate::auto::is_auto(self.on_decrement)
            && crate::auto::is_auto(self.on_increment)
        {
            // Stored as a whole number of steps above `lo`.
            let steps = ((hi - lo) / self.step).floor().max(0.0) as i64;
            let mut n = ((self.value - lo) / self.step).round() as i64;
            let seed = (
                "number-input",
                self.label.as_deref(),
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
            auto_int = Some((k, n, steps));
        }

        let mut bound_field_key: Option<u64> = None;
        let mut is_focused = false;
        let mut display_text = format_number_with(
            clamp_number(self.value, lo, hi, self.step),
            self.decimals,
            self.grouping,
            self.separators,
        );

        if !self.field.disabled {
            if let Some(id) = self.field_id {
                let key =
                    eayui_core::auto_field_of(eayui_core::auto_field_action(id)).unwrap_or(id);
                let (txt, focused) = arena.text_field(id, &display_text, Some(accept_numeric_char));
                arena.set_auto_field_focus_action(key, self.on_click);
                display_text = txt;
                is_focused = focused;
                self.on_click = Some(eayui_core::auto_field_action(key));
                bound_field_key = Some(key);
            } else if let Some((k, mut n, steps)) = auto_int {
                let mut h = DefaultHasher::new();
                (
                    "number-input-text",
                    self.label.as_deref(),
                    lo.to_bits(),
                    hi.to_bits(),
                    self.step.to_bits(),
                )
                    .hash(&mut h);
                let field_key = arena.auto_field_key(h.finish());
                let focus_flag = crate::auto::key(arena, ("number-input-focus", field_key));
                let last_step = crate::auto::key(arena, ("number-input-last", field_key));

                let was_focused = arena.peek_auto_f32(focus_flag).unwrap_or(0.0) > 0.5;
                let focused = arena.is_auto_field_focused(field_key);
                let submitted = arena.take_auto_field_submitted(field_key);
                let just_blurred = was_focused && !focused;
                let (raw_text, _) =
                    arena.auto_field(field_key, &display_text, Some(accept_numeric_char));
                let prev_n = arena.peek_auto_f32(last_step);

                if submitted || just_blurred {
                    if let Some(parsed) = parse_number_with(&raw_text, self.separators) {
                        let clamped = clamp_number(parsed, lo, hi, self.step);
                        let new_n = ((clamped - lo) / self.step)
                            .round()
                            .clamp(0.0, steps as f64) as i64;
                        arena.set_auto_int(k, new_n);
                        n = new_n;
                        self.value = lo + new_n as f64 * self.step;
                    }
                    display_text = format_number_with(
                        clamp_number(self.value, lo, hi, self.step),
                        self.decimals,
                        self.grouping,
                        self.separators,
                    );
                    arena.set_auto_field_text(field_key, &display_text);
                } else if !focused || prev_n.is_some_and(|p| (p - n as f32).abs() > 0.5) {
                    arena.set_auto_field_text(field_key, &display_text);
                } else {
                    display_text = raw_text;
                }

                arena.set_auto_f32(focus_flag, if focused { 1.0 } else { 0.0 });
                arena.set_auto_f32(last_step, n as f32);
                is_focused = focused;
                self.on_click = Some(eayui_core::auto_field_action(field_key));
                bound_field_key = Some(field_key);
            }
        }

        if let (Some(dec), Some(inc)) = (self.on_decrement, self.on_increment)
            && !self.field.disabled
        {
            arena.bind_repeat(dec);
            arena.bind_repeat(inc);
            let page_steps = (self.page_step.unwrap_or(self.step * 10.0)
                / self.step.max(f64::EPSILON))
            .round()
            .clamp(1.0, 255.0) as u8;
            let (page_dec, page_inc) = auto_int.map_or((None, None), |(k, ..)| {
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
            if let Some(click) = self.on_click {
                arena.bind_spin_page(click, binding);
            }
            arena.bind_spin_page(inc, binding);
        }

        let field = self.field.clone();
        let root = self.build_inner(arena, theme, display_text, bound_field_key, is_focused);
        field.finish(arena, theme, root)
    }

    /// Emits the stepper field.
    fn build_inner(
        self,
        arena: &mut UiArena,
        theme: &EayTheme,
        text_s: String,
        bound_field_key: Option<u64>,
        is_focused: bool,
    ) -> NodeId {
        let s = resolve_number_input_style(theme, self.style);
        let shown = clamp_number(self.value, self.min, self.max, self.step);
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
        let val_node = text_mono(arena, text_s, s.fg, theme.type_scale.body);
        if let Some(key) = bound_field_key {
            arena.bind_auto_field_text(
                key,
                val_node,
                theme.colors.accent,
                theme.colors.accent.with_alpha(0.28),
            );
        }
        field_kids.push(val_node);
        if let Some(suf) = self.suffix {
            field_kids.push(text(
                arena,
                suf,
                theme.colors.text_muted,
                theme.type_scale.small,
            ));
        }
        let a11y_label = self.label.as_deref().unwrap_or("Number input").to_owned();
        let mut field = div()
            .row()
            .grow(1.0)
            .h(32.0)
            .items_center()
            .gap(theme.space.xs)
            .px(theme.space.sm)
            .bg(s.bg)
            .border(BORDER_W, self.field.border(theme, is_focused, s.border))
            .rounded(theme.radius.sm)
            .accessible(
                Accessible::new(AccessRole::SpinButton, a11y_label)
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
        let eu = NumberSeparators {
            decimal: ',',
            grouping: '.',
        };
        assert_eq!(format_number_with(1250.5, 2, true, eu), "1.250,50");
        assert_eq!(parse_number_with("€1.250,50", eu), Some(1250.5));
        assert!((clamp_number(23.0, 0.0, 100.0, 10.0) - 20.0).abs() < 1e-6);
        let t = EayTheme::dark();
        let s = resolve_number_input_style(&t, NumberInputStyle::default());
        assert_eq!(s.fg, t.colors.text);
        let mut arena = UiArena::default();
        let id = NumberInput::currency(0.0)
            .label("Unit price")
            .on_decrement(Action::from_id(1))
            .build(&mut arena, &t);
        assert!(arena.nodes[id].children.len() >= 2);
    }
}
