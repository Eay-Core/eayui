use crate::BORDER_W;
use eayui_core::{
    AccessRole, Accessible, Action, ActionId, CursorStyle, EayTheme, NodeId, Rgba, UiArena, div,
    text, text_medium, text_mono, text_semibold,
};
use std::borrow::Cow;

/// Qualitative strength tier computed for a password.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PasswordStrength {
    /// Empty password.
    Empty,
    /// Weak password (score 1).
    Weak,
    /// Fair password (score 2).
    Fair,
    /// Good password (score 3).
    Good,
    /// Strong password (score 4).
    Strong,
}

/// Pure-Rust password policy and entropy analysis result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PasswordAnalysis {
    /// Segment score from `0` to `4`.
    pub score: u8,
    /// Qualitative tier.
    pub strength: PasswordStrength,
    /// Whether length is at least 8 characters.
    pub has_len_8: bool,
    /// Whether at least one ASCII uppercase letter is present.
    pub has_upper: bool,
    /// Whether at least one ASCII digit is present.
    pub has_digit: bool,
    /// Whether at least one punctuation/symbol is present.
    pub has_symbol: bool,
    /// Estimated Shannon charset entropy in bits.
    pub entropy_bits: u32,
}

/// Evaluates password strength, policy rules, and estimated bit entropy.
#[must_use]
pub fn analyze_password(pw: &str) -> PasswordAnalysis {
    if pw.is_empty() {
        return PasswordAnalysis {
            score: 0,
            strength: PasswordStrength::Empty,
            has_len_8: false,
            has_upper: false,
            has_digit: false,
            has_symbol: false,
            entropy_bits: 0,
        };
    }
    let len = pw.chars().count();
    let has_len_8 = len >= 8;
    let has_lower = pw.chars().any(|c| c.is_ascii_lowercase());
    let has_upper = pw.chars().any(|c| c.is_ascii_uppercase());
    let has_digit = pw.chars().any(|c| c.is_ascii_digit());
    let has_symbol = pw.chars().any(|c| !c.is_ascii_alphanumeric());

    let mut pool = 0u32;
    if has_lower {
        pool += 26;
    }
    if has_upper {
        pool += 26;
    }
    if has_digit {
        pool += 10;
    }
    if has_symbol {
        pool += 32;
    }
    let entropy_bits = if pool > 1 {
        ((len as f32) * (pool as f32).log2()).round() as u32
    } else {
        0
    };

    let checks =
        u8::from(has_len_8) + u8::from(has_upper) + u8::from(has_digit) + u8::from(has_symbol);
    let score = if len < 6 || checks <= 1 {
        1
    } else if checks == 2 {
        2
    } else if checks == 3 || len < 12 {
        3
    } else {
        4
    };
    let strength = match score {
        0 => PasswordStrength::Empty,
        1 => PasswordStrength::Weak,
        2 => PasswordStrength::Fair,
        3 => PasswordStrength::Good,
        _ => PasswordStrength::Strong,
    };
    PasswordAnalysis {
        score,
        strength,
        has_len_8,
        has_upper,
        has_digit,
        has_symbol,
        entropy_bits,
    }
}

/// Deterministically generates a strong 16-character password from `seed`.
#[must_use]
pub fn generate_strong_password(seed: u64) -> String {
    const UPPER: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ";
    const LOWER: &[u8] = b"abcdefghijkmnopqrstuvwxyz";
    const DIGIT: &[u8] = b"23456789";
    const SYM: &[u8] = b"!@#$%^&*-_+=";
    const ALL: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789!@#$%^&*-_+=";
    let mut state = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    let mut next = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        (state >> 33) as usize
    };
    let mut out = Vec::with_capacity(16);
    out.push(UPPER[next() % UPPER.len()] as char);
    out.push(LOWER[next() % LOWER.len()] as char);
    out.push(DIGIT[next() % DIGIT.len()] as char);
    out.push(SYM[next() % SYM.len()] as char);
    for _ in 0..12 {
        out.push(ALL[next() % ALL.len()] as char);
    }
    out.into_iter().collect()
}

/// Visual overrides for [`PasswordInput`].
#[derive(Debug, Clone, Copy, Default)]
pub struct PasswordInputStyle {
    /// Input surface background override.
    pub bg: Option<Rgba>,
    /// Border colour override.
    pub border: Option<Rgba>,
    /// Corner radius override.
    pub radius: Option<f32>,
}

/// Resolved visual tokens for [`PasswordInput`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedPasswordInputStyle {
    /// Input surface background.
    pub bg: Rgba,
    /// Border colour.
    pub border: Rgba,
    /// Corner radius.
    pub radius: f32,
}

/// Resolves theme tokens for [`PasswordInput`].
#[must_use]
pub fn resolve_password_input_style(
    theme: &EayTheme,
    style: PasswordInputStyle,
) -> ResolvedPasswordInputStyle {
    ResolvedPasswordInputStyle {
        bg: style.bg.unwrap_or(theme.colors.surface),
        border: style.border.unwrap_or(theme.colors.border),
        radius: style.radius.unwrap_or(theme.radius.md),
    }
}

/// Password field with visibility toggle, live strength/entropy meter, rule checklist, and generator.
pub struct PasswordInput<'a> {
    field: crate::field_state::FieldState,
    value: Cow<'a, str>,
    label: Cow<'a, str>,
    placeholder: Cow<'a, str>,
    revealed: bool,
    focused: bool,
    show_rules: bool,
    on_focus: Option<ActionId>,
    field_id: Option<u64>,
    auto_key: Option<u64>,
    on_toggle_reveal: Option<ActionId>,
    on_generate: Option<ActionId>,
    style: PasswordInputStyle,
}

impl<'a> PasswordInput<'a> {
    /// Creates a new [`PasswordInput`] bound to `value`.
    pub fn new(value: &'a str) -> Self {
        Self {
            field: crate::field_state::FieldState::default(),
            value: Cow::Borrowed(value),
            label: Cow::Borrowed("Password"),
            placeholder: Cow::Borrowed("Enter a strong password..."),
            revealed: false,
            focused: false,
            show_rules: true,
            on_focus: None,
            field_id: None,
            auto_key: None,
            on_toggle_reveal: None,
            on_generate: None,
            style: PasswordInputStyle::default(),
        }
    }

    /// Sets the field label.
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = label.into();
        self
    }

    /// Sets placeholder copy when empty.
    pub fn placeholder(mut self, placeholder: impl Into<Cow<'a, str>>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Controls whether the password characters are visible or masked.
    pub fn revealed(mut self, revealed: bool) -> Self {
        self.revealed = revealed;
        self
    }

    /// Marks the field as focused (captures text input).
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// Toggles the policy checklist pills below the strength meter.
    pub fn show_rules(mut self, show: bool) -> Self {
        self.show_rules = show;
        self
    }

    /// Action dispatched on clicking the input box.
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

    /// Action dispatched on clicking the Show/Hide toggle.
    pub fn on_toggle_reveal(mut self, action: impl Into<Action>) -> Self {
        self.on_toggle_reveal = Some(action.into().id());
        self
    }

    /// Action dispatched on clicking `Generate`.
    pub fn on_generate(mut self, action: impl Into<Action>) -> Self {
        self.on_generate = Some(action.into().id());
        self
    }

    /// Applies style overrides.
    pub fn style(mut self, style: PasswordInputStyle) -> Self {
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
                &mut self.value,
                &mut self.focused,
                [Some(&self.label), None],
                None,
            );
        }
        let a11y =
            eayui_core::Accessible::new(eayui_core::AccessRole::TextInput, self.label.as_ref())
                .disabled(self.field.disabled);
        let field = self.field.clone();
        let root = self.build_inner(arena, theme);
        arena.set_accessible(root, a11y);
        field.finish(arena, theme, root)
    }

    /// Builds the password input into `arena`.
    fn build_inner(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        // Focused built-in field: the core paints caret + selection on the raw text.
        if let Some(k) = self.auto_key {
            arena.set_auto_field_masked(k, !self.revealed);
        }
        let bound = self
            .auto_key
            .filter(|_| self.focused && !self.value.is_empty());
        let c = &theme.colors;
        let s = resolve_password_input_style(theme, self.style);
        if self.focused {
            arena.set_text_capture(true);
        }
        let analysis = analyze_password(&self.value);
        let (tier_label, tier_col) = match analysis.strength {
            PasswordStrength::Empty => ("Empty", c.text_muted),
            PasswordStrength::Weak => ("Weak", c.danger),
            PasswordStrength::Fair => ("Fair", c.warning),
            PasswordStrength::Good => ("Good", c.accent),
            PasswordStrength::Strong => ("Strong", c.success),
        };

        let masked = if self.value.is_empty() {
            if self.focused {
                "|".to_string()
            } else {
                self.placeholder.to_string()
            }
        } else if self.revealed {
            if self.focused {
                format!("{}|", self.value)
            } else {
                self.value.to_string()
            }
        } else {
            let dots = "•".repeat(self.value.chars().count());
            if self.focused {
                format!("{dots}|")
            } else {
                dots
            }
        };

        let masked = match bound {
            Some(_) => masked
                .strip_suffix('|')
                .map(str::to_owned)
                .unwrap_or(masked),
            None => masked,
        };
        let txt = text_mono(
            arena,
            masked,
            if self.value.is_empty() && !self.focused {
                c.text_muted
            } else {
                c.text
            },
            12.5,
        );
        arena.nodes[txt].style.no_wrap = true;
        if let Some(k) = bound {
            crate::text_input::bind_text(arena, theme, k, txt);
        }
        let mut field = div()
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
            field = field.on_click(Action::from_id(act)).accessible(
                Accessible::new(AccessRole::TextInput, self.label.as_ref())
                    .disabled(self.field.disabled)
                    .invalid(self.field.invalid),
            );
        }

        let mut actions = Vec::new();
        if let Some(act) = self.on_toggle_reveal {
            let reveal_lbl = if self.revealed {
                "Hide password"
            } else {
                "Show password"
            };
            actions.push(
                div()
                    .px(8.0)
                    .py(4.0)
                    .rounded(theme.radius.sm)
                    .bg(c.canvas)
                    .hover_bg(c.hover)
                    .border(BORDER_W, s.border)
                    .on_click(Action::from_id(act))
                    .accessible(
                        Accessible::new(AccessRole::Button, reveal_lbl).checked(self.revealed),
                    )
                    .child(text_medium(
                        arena,
                        if self.revealed { "Hide" } else { "Show" },
                        c.text_muted,
                        10.5,
                    ))
                    .build(arena),
            );
        }
        if let Some(act) = self.on_generate {
            actions.push(
                div()
                    .px(8.0)
                    .py(4.0)
                    .rounded(theme.radius.sm)
                    .bg(c.accent.with_alpha(0.14))
                    .hover_bg(c.accent.with_alpha(0.22))
                    .border(BORDER_W, c.accent.with_alpha(0.35))
                    .on_click(Action::from_id(act))
                    .accessible(Accessible::new(
                        AccessRole::Button,
                        "Generate strong password",
                    ))
                    .child(text_medium(arena, "Generate", c.accent, 10.5))
                    .build(arena),
            );
        }

        let input_shell = div()
            .row()
            .w_full()
            .items_center()
            .gap(6.0)
            .px(4.0)
            .rounded(s.radius)
            .bg(s.bg)
            .border(
                if self.focused { 1.5 } else { BORDER_W },
                self.field.border(theme, self.focused, s.border),
            )
            .child(field.build(arena))
            .children(actions)
            .build(arena);

        let mut segs = Vec::new();
        for i in 1..=4u8 {
            let filled = analysis.score >= i;
            segs.push(
                div()
                    .grow(1.0)
                    .h(4.0)
                    .rounded(2.0)
                    .bg(if filled {
                        tier_col
                    } else {
                        s.border.with_alpha(0.5)
                    })
                    .build(arena),
            );
        }

        let meter = div()
            .col()
            .w_full()
            .gap(5.0)
            .child(div().row().w_full().gap(5.0).children(segs).build(arena))
            .child(
                div()
                    .row()
                    .w_full()
                    .justify_between()
                    .child(text_medium(
                        arena,
                        format!("Strength: {tier_label}"),
                        tier_col,
                        11.0,
                    ))
                    .child(text_mono(
                        arena,
                        format!("~{} bits entropy", analysis.entropy_bits),
                        c.text_muted,
                        10.5,
                    ))
                    .build(arena),
            )
            .build(arena);

        let mut root_kids = vec![
            div()
                .row()
                .w_full()
                .justify_between()
                .child(text_semibold(arena, self.label.as_ref(), c.text, 12.0))
                .child(text(arena, "Click field to type", c.text_muted, 10.5))
                .build(arena),
            input_shell,
            meter,
        ];

        if self.show_rules {
            let rules = [
                ("8+ chars", analysis.has_len_8),
                ("Uppercase", analysis.has_upper),
                ("Number", analysis.has_digit),
                ("Symbol", analysis.has_symbol),
            ];
            let mut pills = Vec::new();
            for (lbl, ok) in rules {
                pills.push(
                    div()
                        .row()
                        .items_center()
                        .gap(4.0)
                        .px(7.0)
                        .py(3.0)
                        .rounded(theme.radius.sm)
                        .bg(if ok {
                            c.success.with_alpha(0.14)
                        } else {
                            c.canvas
                        })
                        .border(
                            BORDER_W,
                            if ok {
                                c.success.with_alpha(0.4)
                            } else {
                                s.border
                            },
                        )
                        .child(if ok {
                            crate::Icon::new(crate::IconKind::Check)
                                .size(10.0)
                                .color(c.success)
                                .build(arena, theme)
                        } else {
                            text_mono(arena, "•", c.text_muted, 10.0)
                        })
                        .child(text(
                            arena,
                            lbl,
                            if ok { c.text } else { c.text_muted },
                            10.5,
                        ))
                        .build(arena),
                );
            }
            root_kids.push(div().row().wrap().gap(6.0).children(pills).build(arena));
        }

        div()
            .col()
            .w_full()
            .gap(8.0)
            .children(root_kids)
            .build(arena)
    }
}
