//! Formatting, parsing, clamping, and style helpers for [`super::NumberInput`].

use eayui_core::{EayTheme, Rgba};

/// Decimal and grouping separators used by [`super::NumberInput`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NumberSeparators {
    /// Decimal point character (default `'.'`).
    pub decimal: char,
    /// Thousands grouping character (default `','`).
    pub grouping: char,
}

impl Default for NumberSeparators {
    fn default() -> Self {
        Self {
            decimal: '.',
            grouping: ',',
        }
    }
}

/// Per-instance style overrides for [`super::NumberInput`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct NumberInputStyle {
    /// Override field background.
    pub bg: Option<Rgba>,
    /// Override text colour.
    pub fg: Option<Rgba>,
}

/// Resolved colours for [`super::NumberInput`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedNumberInputStyle {
    /// Field background.
    pub bg: Rgba,
    /// Value colour.
    pub fg: Rgba,
    /// Border colour.
    pub border: Rgba,
}

/// Resolves [`super::NumberInput`] colours from `theme`.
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
    format_number_with(value, decimals, grouping, NumberSeparators::default())
}

/// Formats `value` with configurable decimal and grouping separators.
#[must_use]
pub fn format_number_with(
    value: f64,
    decimals: u8,
    grouping: bool,
    sep: NumberSeparators,
) -> String {
    if !value.is_finite() {
        return "0".into();
    }
    let decimals = decimals.min(8);
    let scale = 10f64.powi(i32::from(decimals));
    let rounded = (value.abs() * scale).round() / scale;
    let neg = value.is_sign_negative() && rounded > 0.0;
    let mut int_part = rounded.trunc() as u64;
    let mut frac_i = if decimals == 0 {
        0
    } else {
        ((rounded - int_part as f64) * scale).round() as u64
    };
    if decimals > 0 && frac_i >= scale as u64 {
        int_part += 1;
        frac_i = 0;
    }
    let int_s = if grouping {
        group_digits(&int_part.to_string(), sep.grouping)
    } else {
        int_part.to_string()
    };
    let body = if decimals == 0 {
        int_s
    } else {
        format!(
            "{int_s}{}{frac_i:0width$}",
            sep.decimal,
            width = decimals as usize
        )
    };
    if neg { format!("-{body}") } else { body }
}

fn group_digits(digits: &str, grouping: char) -> String {
    let mut out = String::new();
    for (i, ch) in digits.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(grouping);
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

/// Parses a numeric string, ignoring grouping commas and currency symbols.
#[must_use]
pub fn parse_number(text: &str) -> Option<f64> {
    parse_number_with(text, NumberSeparators::default())
}

/// Parses a numeric string using custom decimal and grouping separators.
#[must_use]
pub fn parse_number_with(text: &str, sep: NumberSeparators) -> Option<f64> {
    let mut cleaned = String::with_capacity(text.len());
    let mut saw_digit = false;
    for ch in text.chars() {
        if ch == sep.grouping && ch != sep.decimal {
            continue;
        }
        if ch == sep.decimal {
            cleaned.push('.');
        } else if ch.is_ascii_digit() {
            saw_digit = true;
            cleaned.push(ch);
        } else if ch == '-' && !saw_digit && cleaned.is_empty() {
            cleaned.push('-');
        }
    }
    if !saw_digit {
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
