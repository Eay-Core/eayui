use crate::BORDER_W;
use eayui_core::{
    AccessRole, Accessible, Action, ActionId, CursorStyle, EayTheme, NodeId, Rgba, UiArena, div,
    text, text_mono, text_semibold,
};
use std::borrow::Cow;

/// Currency formatting specification for [`CurrencyInput`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CurrencySpec {
    /// ISO 4217 code (`"USD"`, `"IDR"`).
    pub code: &'static str,
    /// Prefix symbol (`"$"`, `"Rp"`).
    pub symbol: &'static str,
    /// Human-readable currency name.
    pub name: &'static str,
    /// Decimal precision (`2` for USD, `0` for IDR/JPY).
    pub decimals: u8,
    /// Thousands grouping separator.
    pub thousands_sep: char,
    /// Decimal radix separator.
    pub decimal_sep: char,
}

/// Built-in currency definitions for [`CurrencyInput`].
pub const CURRENCIES: &[CurrencySpec] = &[
    CurrencySpec {
        code: "USD",
        symbol: "$",
        name: "US Dollar",
        decimals: 2,
        thousands_sep: ',',
        decimal_sep: '.',
    },
    CurrencySpec {
        code: "IDR",
        symbol: "Rp",
        name: "Indonesian Rupiah",
        decimals: 0,
        thousands_sep: '.',
        decimal_sep: ',',
    },
    CurrencySpec {
        code: "EUR",
        symbol: "€",
        name: "Euro",
        decimals: 2,
        thousands_sep: '.',
        decimal_sep: ',',
    },
    CurrencySpec {
        code: "JPY",
        symbol: "¥",
        name: "Japanese Yen",
        decimals: 0,
        thousands_sep: ',',
        decimal_sep: '.',
    },
    CurrencySpec {
        code: "GBP",
        symbol: "£",
        name: "British Pound",
        decimals: 2,
        thousands_sep: ',',
        decimal_sep: '.',
    },
    CurrencySpec {
        code: "SGD",
        symbol: "S$",
        name: "Singapore Dollar",
        decimals: 2,
        thousands_sep: ',',
        decimal_sep: '.',
    },
];

/// Formats a raw numeric string with thousands grouping for `currency_idx`.
#[must_use]
pub fn format_currency_amount(raw: &str, currency_idx: usize) -> String {
    let spec = CURRENCIES[currency_idx % CURRENCIES.len()];
    let clean: String = raw
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    if clean.is_empty() {
        return String::new();
    }
    let (int_part, frac_part) = match clean.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (clean.as_str(), None),
    };
    let int_trimmed = int_part.trim_start_matches('0');
    let int_digits = if int_trimmed.is_empty() {
        "0"
    } else {
        int_trimmed
    };
    let mut grouped = String::with_capacity(int_digits.len() + int_digits.len() / 3);
    for (idx, ch) in int_digits.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            grouped.push(spec.thousands_sep);
        }
        grouped.push(ch);
    }
    let mut out: String = grouped.chars().rev().collect();
    if spec.decimals > 0
        && let Some(frac) = frac_part
    {
        out.push(spec.decimal_sep);
        for ch in frac
            .chars()
            .filter(char::is_ascii_digit)
            .take(usize::from(spec.decimals))
        {
            out.push(ch);
        }
    }
    out
}

/// Visual overrides for [`CurrencyInput`].
#[derive(Debug, Clone, Copy, Default)]
pub struct CurrencyInputStyle {
    /// Input surface background override.
    pub bg: Option<Rgba>,
    /// Border colour override.
    pub border: Option<Rgba>,
    /// Corner radius override.
    pub radius: Option<f32>,
}

/// Resolved visual tokens for [`CurrencyInput`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedCurrencyInputStyle {
    /// Input surface background.
    pub bg: Rgba,
    /// Border colour.
    pub border: Rgba,
    /// Corner radius.
    pub radius: f32,
}

/// Resolves theme tokens for [`CurrencyInput`].
#[must_use]
pub fn resolve_currency_input_style(
    theme: &EayTheme,
    style: CurrencyInputStyle,
) -> ResolvedCurrencyInputStyle {
    ResolvedCurrencyInputStyle {
        bg: style.bg.unwrap_or(theme.colors.surface),
        border: style.border.unwrap_or(theme.colors.border),
        radius: style.radius.unwrap_or(theme.radius.md),
    }
}

/// Multi-currency formatted amount input with live thousands grouping and quick adjustment chips.
pub struct CurrencyInput<'a> {
    field: crate::field_state::FieldState,
    raw_amount: Cow<'a, str>,
    currency_idx: usize,
    label: Cow<'a, str>,
    focused: bool,
    on_focus: Option<ActionId>,
    field_id: Option<u64>,
    auto_key: Option<u64>,
    on_currency_base: Option<ActionId>,
    on_quick_base: Option<ActionId>,
    style: CurrencyInputStyle,
}

impl<'a> CurrencyInput<'a> {
    /// Creates a new [`CurrencyInput`] bound to `raw_amount` and `currency_idx`.
    pub fn new(raw_amount: &'a str, currency_idx: usize) -> Self {
        Self {
            field: crate::field_state::FieldState::default(),
            raw_amount: Cow::Borrowed(raw_amount),
            currency_idx: currency_idx % CURRENCIES.len(),
            label: Cow::Borrowed("Transfer Amount"),
            focused: false,
            on_focus: None,
            field_id: None,
            auto_key: None,
            on_currency_base: None,
            on_quick_base: None,
            style: CurrencyInputStyle::default(),
        }
    }

    /// Sets the field label.
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = label.into();
        self
    }

    /// Marks the input as focused (captures numeric typing).
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// Action dispatched when clicking the amount box.
    pub fn on_focus(mut self, action: impl Into<Action>) -> Self {
        self.on_focus = Some(action.into().id());
        self
    }

    /// Makes this a controlled built-in field with app-chosen `id` (low 48 bits): it
    /// edits like any built-in input (caret, selection, undo, clipboard) while the app
    /// owns the value via `EayApp::on_field_change`. [`Self::on_focus`] still runs
    /// when the field gains focus.
    #[must_use]
    pub fn field_id(mut self, id: u64) -> Self {
        self.field_id = Some(id);
        self
    }

    /// Base [`ActionId`] for currency selector pills (`base + 0..6`).
    pub fn on_currency<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_currency_base = Some(eayui_core::indexed(make));
        self
    }

    /// Base [`ActionId`] for quick chips (`0 = +100`, `1 = +1K`, `2 = x2`, `3 = Clear`).
    pub fn on_quick<M: eayui_core::Message>(mut self, make: impl Fn(usize) -> M + 'static) -> Self {
        self.on_quick_base = Some(eayui_core::indexed(make));
        self
    }

    /// Applies style overrides.
    pub fn style(mut self, style: CurrencyInputStyle) -> Self {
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
        self.focused &= !self.field.disabled;
        if !self.field.disabled {
            self.auto_key = crate::text_input::field_text(
                arena,
                self.field_id,
                &mut self.on_focus,
                &mut self.raw_amount,
                &mut self.focused,
                [Some(&self.label), None],
                Some(|c: char| c.is_ascii_digit() || c == '.'),
            );
        }
        let a11y =
            eayui_core::Accessible::new(eayui_core::AccessRole::TextInput, self.label.as_ref())
                .value(self.raw_amount.as_ref())
                .disabled(self.field.disabled);
        let field = self.field.clone();
        let root = self.build_inner(arena, theme);
        arena.set_accessible(root, a11y);
        field.finish(arena, theme, root)
    }

    /// Builds the currency input into `arena`.
    fn build_inner(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        // Focused built-in field: the core paints caret + selection on the raw text.
        let bound = self
            .auto_key
            .filter(|_| self.focused && !self.raw_amount.is_empty());
        let c = &theme.colors;
        let s = resolve_currency_input_style(theme, self.style);
        if self.focused {
            arena.set_text_capture(true);
        }
        let spec = CURRENCIES[self.currency_idx];
        let formatted = format_currency_amount(&self.raw_amount, self.currency_idx);

        // Currency pills
        let mut curr_pills = Vec::new();
        for (idx, curr) in CURRENCIES.iter().enumerate() {
            let sel = idx == self.currency_idx;
            let mut p = div()
                .px(8.0)
                .py(4.0)
                .rounded(theme.radius.sm)
                .bg(if sel { c.accent } else { c.canvas })
                .hover_bg(if sel { c.accent } else { c.hover })
                .border(BORDER_W, if sel { c.accent } else { s.border })
                .child(text_mono(
                    arena,
                    format!("{} {}", curr.code, curr.symbol),
                    if sel { c.on_accent } else { c.text_muted },
                    10.5,
                ));
            if let Some(base) = self.on_currency_base {
                p = p
                    .on_click(Action::from_id(base + idx as ActionId))
                    .accessible(
                        Accessible::new(
                            AccessRole::Button,
                            format!("{} ({})", curr.name, curr.code),
                        )
                        .selected(sel),
                    );
            }
            curr_pills.push(p.build(arena));
        }

        let display = if formatted.is_empty() {
            if self.focused {
                "|".to_string()
            } else {
                "0".to_string()
            }
        } else if bound.is_some() {
            self.raw_amount.to_string()
        } else if self.focused {
            format!("{formatted}|")
        } else {
            formatted.clone()
        };

        let txt = text_mono(
            arena,
            display,
            if formatted.is_empty() && !self.focused {
                c.text_muted
            } else {
                c.text
            },
            16.0,
        );
        if let Some(k) = bound {
            crate::text_input::bind_text(arena, theme, k, txt);
        }
        arena.nodes[txt].style.no_wrap = true;
        let mut field = div()
            .row()
            .grow(1.0)
            .min_w(0.0)
            .h(40.0)
            .px(10.0)
            .clip()
            .items_center()
            .justify_end()
            .cursor(CursorStyle::Text)
            .child(txt);
        if let Some(act) = self.on_focus {
            field = field.on_click(Action::from_id(act)).accessible(
                Accessible::new(AccessRole::TextInput, self.label.as_ref())
                    .value(self.raw_amount.as_ref())
                    .disabled(self.field.disabled)
                    .invalid(self.field.invalid),
            );
        }

        let input_shell = div()
            .row()
            .w_full()
            .items_center()
            .gap(6.0)
            .px(6.0)
            .py(3.0)
            .rounded(s.radius)
            .bg(s.bg)
            .border(
                if self.focused { 1.5 } else { BORDER_W },
                self.field.border(theme, self.focused, s.border),
            )
            .child(
                div()
                    .px(10.0)
                    .h(32.0)
                    .row()
                    .items_center()
                    .justify_center()
                    .rounded(theme.radius.sm)
                    .bg(c.accent.with_alpha(0.14))
                    .child(text_semibold(arena, spec.symbol, c.accent, 14.0))
                    .build(arena),
            )
            .child(field.build(arena))
            .child(
                div()
                    .px(8.0)
                    .py(4.0)
                    .rounded(theme.radius.sm)
                    .bg(c.canvas)
                    .child(text_mono(arena, spec.code, c.text_muted, 11.0))
                    .build(arena),
            )
            .build(arena);

        let mut quick_chips = Vec::new();
        if let Some(base) = self.on_quick_base {
            for (idx, lbl) in ["+100", "+1,000", "x2", "Clear"].iter().enumerate() {
                quick_chips.push(
                    div()
                        .px(8.0)
                        .py(4.0)
                        .rounded(theme.radius.sm)
                        .bg(c.canvas)
                        .hover_bg(c.hover)
                        .border(BORDER_W, s.border)
                        .on_click(Action::from_id(base + idx as ActionId))
                        .accessible(Accessible::new(AccessRole::Button, *lbl))
                        .child(text_mono(arena, *lbl, c.text_muted, 10.5))
                        .build(arena),
                );
            }
        }

        let mut kids = vec![
            div()
                .row()
                .w_full()
                .justify_between()
                .child(text_semibold(arena, self.label.as_ref(), c.text, 12.0))
                .child(text(arena, spec.name, c.text_muted, 11.0))
                .build(arena),
            div()
                .row()
                .wrap()
                .gap(5.0)
                .children(curr_pills)
                .build(arena),
            input_shell,
        ];
        if !quick_chips.is_empty() {
            kids.push(
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .child(div().row().gap(5.0).children(quick_chips).build(arena))
                    .child(text_mono(
                        arena,
                        format!(
                            "{} {}",
                            spec.symbol,
                            if formatted.is_empty() {
                                "0"
                            } else {
                                &formatted
                            }
                        ),
                        c.text_muted,
                        10.5,
                    ))
                    .build(arena),
            );
        }

        div().col().w_full().gap(8.0).children(kids).build(arena)
    }
}
