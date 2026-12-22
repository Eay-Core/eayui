//! Style and configuration types for [`super::Calendar`].

#[cfg(doc)]
use super::Calendar;
use eayui_core::{EayTheme, Rgba};

/// Layout text direction for [`Calendar`] and [`crate::DatePicker`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CalendarDirection {
    /// Standard left-to-right calendar layout.
    #[default]
    Ltr,
    /// Right-to-left mirrored header, weekdays, and day cells.
    Rtl,
}

/// Calendar system rendered by [`Calendar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CalendarSystem {
    /// Standard Gregorian calendar (`January..December`, `Su..Sa`).
    #[default]
    Gregorian,
    /// Persian / Jalali solar calendar (`Farvardin..Esfand`, Saturday-first week).
    Persian,
}

/// Per-instance style overrides for [`Calendar`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CalendarStyle {
    /// Override card surface colour.
    pub bg: Option<Rgba>,
    /// Override border colour.
    pub border: Option<Rgba>,
    /// Override selected day pill fill colour.
    pub selected_bg: Option<Rgba>,
    /// Override selected day text colour.
    pub selected_fg: Option<Rgba>,
    /// Override corner radius.
    pub radius: Option<f32>,
}

/// Fully resolved visual properties for [`Calendar`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedCalendarStyle {
    /// Card surface colour.
    pub bg: Rgba,
    /// Border colour.
    pub border: Rgba,
    /// Selected day fill colour.
    pub selected_bg: Rgba,
    /// Selected day text colour.
    pub selected_fg: Rgba,
    /// Corner radius in logical pixels.
    pub radius: f32,
}

/// Pure style-resolution function for [`Calendar`].
#[must_use]
pub fn resolve_calendar_style(theme: &EayTheme, overrides: CalendarStyle) -> ResolvedCalendarStyle {
    let c = &theme.colors;
    ResolvedCalendarStyle {
        bg: overrides.bg.unwrap_or(c.surface),
        border: overrides.border.unwrap_or(c.border),
        selected_bg: overrides.selected_bg.unwrap_or(c.accent),
        selected_fg: overrides.selected_fg.unwrap_or(c.on_accent),
        radius: overrides.radius.unwrap_or(theme.radius.lg),
    }
}
