use crate::BORDER_W;
use eayui_core::{
    AccessRole, Accessible, Action, ActionId, CursorStyle, EayTheme, NodeId, Rgba, UiArena, div,
    text, text_medium, text_mono, text_semibold,
};
use std::borrow::Cow;

/// International dialing country metadata for [`PhoneInput`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhoneCountry {
    /// Two-letter ISO code (e.g. `"ID"`).
    pub code: &'static str,
    /// International dialing prefix (e.g. `"+62"`).
    pub dial: &'static str,
    /// Display country name.
    pub name: &'static str,
    /// Placeholder example.
    pub sample: &'static str,
    /// Minimum national digits for validity.
    pub min_digits: usize,
    /// Maximum national digits allowed.
    pub max_digits: usize,
}

/// Built-in international dialing presets for [`PhoneInput`].
pub const PHONE_COUNTRIES: &[PhoneCountry] = &[
    PhoneCountry {
        code: "ID",
        dial: "+62",
        name: "Indonesia",
        sample: "812-3456-7890",
        min_digits: 9,
        max_digits: 13,
    },
    PhoneCountry {
        code: "US",
        dial: "+1",
        name: "United States",
        sample: "(415) 555-0192",
        min_digits: 10,
        max_digits: 10,
    },
    PhoneCountry {
        code: "SG",
        dial: "+65",
        name: "Singapore",
        sample: "9123 4567",
        min_digits: 8,
        max_digits: 8,
    },
    PhoneCountry {
        code: "UK",
        dial: "+44",
        name: "United Kingdom",
        sample: "7700 900123",
        min_digits: 10,
        max_digits: 10,
    },
    PhoneCountry {
        code: "JP",
        dial: "+81",
        name: "Japan",
        sample: "90-1234-5678",
        min_digits: 10,
        max_digits: 11,
    },
    PhoneCountry {
        code: "DE",
        dial: "+49",
        name: "Germany",
        sample: "151 2345 6789",
        min_digits: 10,
        max_digits: 12,
    },
    PhoneCountry {
        code: "AU",
        dial: "+61",
        name: "Australia",
        sample: "412 345 678",
        min_digits: 9,
        max_digits: 9,
    },
];

/// Formats raw ASCII digits according to the selected country dialing convention.
#[must_use]
pub fn format_phone_digits(raw: &str, country_idx: usize) -> String {
    let spec = PHONE_COUNTRIES[country_idx % PHONE_COUNTRIES.len()];
    let digits: String = raw
        .chars()
        .filter(char::is_ascii_digit)
        .take(spec.max_digits)
        .collect();
    if digits.is_empty() {
        return String::new();
    }
    match spec.code {
        "US" => {
            let mut out = String::new();
            for (i, ch) in digits.chars().enumerate() {
                if i == 0 {
                    out.push('(');
                }
                if i == 3 {
                    out.push_str(") ");
                } else if i == 6 {
                    out.push('-');
                }
                out.push(ch);
            }
            out
        }
        "SG" => {
            let mut out = String::new();
            for (i, ch) in digits.chars().enumerate() {
                if i == 4 {
                    out.push(' ');
                }
                out.push(ch);
            }
            out
        }
        _ => {
            let mut out = String::new();
            for (i, ch) in digits.chars().enumerate() {
                if i == 3 || i == 7 {
                    out.push('-');
                }
                out.push(ch);
            }
            out
        }
    }
}

/// Returns `true` when `raw` contains a valid digit count for `country_idx`.
#[must_use]
pub fn is_valid_phone(raw: &str, country_idx: usize) -> bool {
    let spec = PHONE_COUNTRIES[country_idx % PHONE_COUNTRIES.len()];
    let n = raw.chars().filter(char::is_ascii_digit).count();
    n >= spec.min_digits && n <= spec.max_digits
}

/// Visual overrides for [`PhoneInput`].
#[derive(Debug, Clone, Copy, Default)]
pub struct PhoneInputStyle {
    /// Background override.
    pub bg: Option<Rgba>,
    /// Border colour override.
    pub border: Option<Rgba>,
    /// Corner radius override.
    pub radius: Option<f32>,
}

/// Resolved visual tokens for [`PhoneInput`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedPhoneInputStyle {
    /// Surface background.
    pub bg: Rgba,
    /// Border colour.
    pub border: Rgba,
    /// Corner radius.
    pub radius: f32,
}

/// Resolves theme tokens for [`PhoneInput`].
#[must_use]
pub fn resolve_phone_input_style(
    theme: &EayTheme,
    style: PhoneInputStyle,
) -> ResolvedPhoneInputStyle {
    ResolvedPhoneInputStyle {
        bg: style.bg.unwrap_or(theme.colors.surface),
        border: style.border.unwrap_or(theme.colors.border),
        radius: style.radius.unwrap_or(theme.radius.md),
    }
}

/// International phone number input with country code selector, auto-masking, and E.164 validation.
pub struct PhoneInput<'a> {
    field: crate::field_state::FieldState,
    digits: Cow<'a, str>,
    country_idx: usize,
    label: Cow<'a, str>,
    focused: bool,
    dropdown_open: bool,
    on_focus: Option<ActionId>,
    field_id: Option<u64>,
    auto_key: Option<u64>,
    on_toggle_dropdown: Option<ActionId>,
    on_select_country_base: Option<ActionId>,
    on_clear: Option<ActionId>,
    style: PhoneInputStyle,
}

impl<'a> PhoneInput<'a> {
    /// Creates a new [`PhoneInput`] bound to raw digit string `digits`.
    pub fn new(digits: &'a str, country_idx: usize) -> Self {
        Self {
            field: crate::field_state::FieldState::default(),
            digits: Cow::Borrowed(digits),
            country_idx: country_idx % PHONE_COUNTRIES.len(),
            label: Cow::Borrowed("Phone Number"),
            focused: false,
            dropdown_open: false,
            on_focus: None,
            field_id: None,
            auto_key: None,
            on_toggle_dropdown: None,
            on_select_country_base: None,
            on_clear: None,
            style: PhoneInputStyle::default(),
        }
    }

    /// Sets field label.
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = label.into();
        self
    }

    /// Marks input as focused (captures typing).
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// Toggles the country dropdown list.
    pub fn dropdown_open(mut self, open: bool) -> Self {
        self.dropdown_open = open;
        self
    }

    /// Action dispatched when clicking the number input.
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

    /// Action dispatched when clicking the country dial prefix button.
    pub fn on_toggle_dropdown(mut self, action: impl Into<Action>) -> Self {
        self.on_toggle_dropdown = Some(action.into().id());
        self
    }

    /// Base [`ActionId`] for selecting country `i` (`base + i`).
    pub fn on_select_country<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_select_country_base = Some(eayui_core::indexed(make));
        self
    }

    /// Action dispatched when clearing the number.
    pub fn on_clear(mut self, action: impl Into<Action>) -> Self {
        self.on_clear = Some(action.into().id());
        self
    }

    /// Applies style overrides.
    pub fn style(mut self, style: PhoneInputStyle) -> Self {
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
                &mut self.digits,
                &mut self.focused,
                [Some(&self.label), None],
                Some(|c: char| c.is_ascii_digit()),
            );
        }
        let a11y =
            eayui_core::Accessible::new(eayui_core::AccessRole::TextInput, self.label.as_ref())
                .value(self.digits.as_ref())
                .disabled(self.field.disabled);
        let field = self.field.clone();
        let root = self.build_inner(arena, theme);
        arena.set_accessible(root, a11y);
        field.finish(arena, theme, root)
    }

    /// Builds the phone input into `arena`.
    fn build_inner(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        // Focused built-in field: the core paints caret + selection on the raw text.
        let bound = self
            .auto_key
            .filter(|_| self.focused && !self.digits.is_empty());
        let c = &theme.colors;
        let s = resolve_phone_input_style(theme, self.style);
        if self.focused {
            arena.set_text_capture(true);
        }
        let country = PHONE_COUNTRIES[self.country_idx];
        let formatted = format_phone_digits(&self.digits, self.country_idx);
        let valid = is_valid_phone(&self.digits, self.country_idx);
        let digit_count = self.digits.chars().filter(char::is_ascii_digit).count();

        let mut country_btn = div()
            .row()
            .items_center()
            .gap(6.0)
            .px(10.0)
            .h(36.0)
            .rounded(theme.radius.sm)
            .bg(c.canvas)
            .hover_bg(c.hover)
            .border(BORDER_W, s.border)
            .child(text_semibold(arena, country.code, c.accent, 11.0))
            .child(text_mono(arena, country.dial, c.text, 12.0))
            .child(text_mono(
                arena,
                if self.dropdown_open { "^" } else { "v" },
                c.text_muted,
                9.5,
            ));
        if let Some(act) = self.on_toggle_dropdown {
            country_btn = country_btn.on_click(Action::from_id(act)).accessible(
                Accessible::new(
                    AccessRole::ComboBox,
                    format!("Country code: {} ({})", country.name, country.dial),
                )
                .expanded(self.dropdown_open),
            );
        }

        let shown = if formatted.is_empty() {
            if self.focused {
                "|".to_string()
            } else {
                country.sample.to_string()
            }
        } else if bound.is_some() {
            self.digits.to_string()
        } else if self.focused {
            format!("{formatted}|")
        } else {
            formatted
        };

        let txt = text_mono(
            arena,
            shown,
            if self.digits.is_empty() && !self.focused {
                c.text_muted
            } else {
                c.text
            },
            13.0,
        );
        arena.nodes[txt].style.no_wrap = true;
        if let Some(k) = bound {
            crate::text_input::bind_text(arena, theme, k, txt);
        }
        let mut num_field = div()
            .row()
            .grow(1.0)
            .min_w(0.0)
            .h(36.0)
            .px(10.0)
            .clip()
            .items_center()
            .cursor(CursorStyle::Text)
            .child(txt);
        if let Some(act) = self.on_focus {
            num_field = num_field.on_click(Action::from_id(act)).accessible(
                Accessible::new(AccessRole::TextInput, self.label.as_ref())
                    .value(self.digits.as_ref())
                    .disabled(self.field.disabled)
                    .invalid(self.field.invalid),
            );
        }

        let mut shell_kids = vec![country_btn.build(arena), num_field.build(arena)];
        if !self.digits.is_empty()
            && let Some(act) = self.on_clear
        {
            shell_kids.push(
                div()
                    .px(8.0)
                    .py(4.0)
                    .rounded(theme.radius.sm)
                    .hover_bg(c.hover)
                    .on_click(Action::from_id(act))
                    .accessible(Accessible::new(AccessRole::Button, "Clear phone number"))
                    .child(text_mono(arena, "x", c.text_muted, 11.0))
                    .build(arena),
            );
        }

        let shell = div()
            .row()
            .w_full()
            .items_center()
            .gap(4.0)
            .px(4.0)
            .py(3.0)
            .rounded(s.radius)
            .bg(s.bg)
            .border(
                if self.focused { 1.5 } else { BORDER_W },
                self.field.border(theme, self.focused, s.border),
            )
            .children(shell_kids)
            .build(arena);

        let clean_digits: String = self.digits.chars().filter(char::is_ascii_digit).collect();
        let e164 = if clean_digits.is_empty() {
            format!("{} ...", country.dial)
        } else {
            format!("{}{}", country.dial, clean_digits)
        };
        let status_lbl = if clean_digits.is_empty() {
            format!("Enter {}-{} digits", country.min_digits, country.max_digits)
        } else if valid {
            format!("Valid E.164 · {e164}")
        } else {
            format!("{digit_count}/{} digits · incomplete", country.min_digits)
        };
        let status_col = if clean_digits.is_empty() {
            c.text_muted
        } else if valid {
            c.success
        } else {
            c.warning
        };

        let mut kids = vec![
            div()
                .row()
                .w_full()
                .justify_between()
                .child(text_semibold(arena, self.label.as_ref(), c.text, 12.0))
                .child(text(arena, country.name, c.text_muted, 11.0))
                .build(arena),
            shell,
            text_mono(arena, status_lbl, status_col, 10.5),
        ];

        if self.dropdown_open {
            let mut items = Vec::new();
            for (idx, item) in PHONE_COUNTRIES.iter().enumerate() {
                let sel = idx == self.country_idx;
                let mut row = div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .px(10.0)
                    .py(6.0)
                    .rounded(theme.radius.sm)
                    .bg(if sel {
                        c.accent.with_alpha(0.14)
                    } else {
                        Rgba::rgba8(0, 0, 0, 0)
                    })
                    .hover_bg(c.hover)
                    .child(
                        div()
                            .row()
                            .items_center()
                            .gap(8.0)
                            .child(text_semibold(
                                arena,
                                item.code,
                                if sel { c.accent } else { c.text_muted },
                                11.0,
                            ))
                            .child(text_medium(arena, item.name, c.text, 12.0))
                            .build(arena),
                    )
                    .child(text_mono(arena, item.dial, c.text_muted, 11.5));
                if let Some(base) = self.on_select_country_base {
                    row = row
                        .on_click(Action::from_id(base + idx as ActionId))
                        .accessible(
                            Accessible::new(
                                AccessRole::ListBoxOption,
                                format!("{} ({})", item.name, item.dial),
                            )
                            .selected(sel),
                        );
                }
                items.push(row.build(arena));
            }
            kids.push(
                div()
                    .col()
                    .w_full()
                    .p(4.0)
                    .gap(2.0)
                    .rounded(s.radius)
                    .bg(c.surface)
                    .border(BORDER_W, s.border)
                    .box_shadow(theme.shadow.md)
                    .blocks_pointer()
                    .children(items)
                    .build(arena),
            );
        }

        div().col().w_full().gap(6.0).children(kids).build(arena)
    }
}
