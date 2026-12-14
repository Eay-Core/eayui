//! [`ColorRole`]: names every [`ColorTokens`] field so roles can be set generically.
use super::{ColorTokens, Rgba};

/// Names one field of [`ColorTokens`], so roles can be set generically
/// (builder, theme files) and reported by name in errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ColorRole {
    /// [`ColorTokens::canvas`]
    Canvas,
    /// [`ColorTokens::surface`]
    Surface,
    /// [`ColorTokens::elevated`]
    Elevated,
    /// [`ColorTokens::hover`]
    Hover,
    /// [`ColorTokens::border`]
    Border,
    /// [`ColorTokens::border_strong`]
    BorderStrong,
    /// [`ColorTokens::focus_ring`]
    FocusRing,
    /// [`ColorTokens::text`]
    Text,
    /// [`ColorTokens::text_secondary`]
    TextSecondary,
    /// [`ColorTokens::text_muted`]
    TextMuted,
    /// [`ColorTokens::accent`]
    Accent,
    /// [`ColorTokens::accent_hover`]
    AccentHover,
    /// [`ColorTokens::accent_subtle`]
    AccentSubtle,
    /// [`ColorTokens::on_accent`]
    OnAccent,
    /// [`ColorTokens::success`]
    Success,
    /// [`ColorTokens::warning`]
    Warning,
    /// [`ColorTokens::danger`]
    Danger,
    /// [`ColorTokens::info`]
    Info,
    /// [`ColorTokens::chart`] slot 1 (`--chart-1`)
    Chart1,
    /// [`ColorTokens::chart`] slot 2 (`--chart-2`)
    Chart2,
    /// [`ColorTokens::chart`] slot 3 (`--chart-3`)
    Chart3,
    /// [`ColorTokens::chart`] slot 4 (`--chart-4`)
    Chart4,
    /// [`ColorTokens::chart`] slot 5 (`--chart-5`)
    Chart5,
}

impl ColorRole {
    /// Every role, in declaration order.
    pub const ALL: [Self; 23] = [
        Self::Canvas,
        Self::Surface,
        Self::Elevated,
        Self::Hover,
        Self::Border,
        Self::BorderStrong,
        Self::FocusRing,
        Self::Text,
        Self::TextSecondary,
        Self::TextMuted,
        Self::Accent,
        Self::AccentHover,
        Self::AccentSubtle,
        Self::OnAccent,
        Self::Success,
        Self::Warning,
        Self::Danger,
        Self::Info,
        Self::Chart1,
        Self::Chart2,
        Self::Chart3,
        Self::Chart4,
        Self::Chart5,
    ];

    /// The token name used by builders and theme files, e.g. `"border_strong"` or `"chart_1"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Canvas => "canvas",
            Self::Surface => "surface",
            Self::Elevated => "elevated",
            Self::Hover => "hover",
            Self::Border => "border",
            Self::BorderStrong => "border_strong",
            Self::FocusRing => "focus_ring",
            Self::Text => "text",
            Self::TextSecondary => "text_secondary",
            Self::TextMuted => "text_muted",
            Self::Accent => "accent",
            Self::AccentHover => "accent_hover",
            Self::AccentSubtle => "accent_subtle",
            Self::OnAccent => "on_accent",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Danger => "danger",
            Self::Info => "info",
            Self::Chart1 => "chart_1",
            Self::Chart2 => "chart_2",
            Self::Chart3 => "chart_3",
            Self::Chart4 => "chart_4",
            Self::Chart5 => "chart_5",
        }
    }
}

impl ColorTokens {
    /// Reads the colour for `role`.
    pub fn get(&self, role: ColorRole) -> Rgba {
        match role {
            ColorRole::Canvas => self.canvas,
            ColorRole::Surface => self.surface,
            ColorRole::Elevated => self.elevated,
            ColorRole::Hover => self.hover,
            ColorRole::Border => self.border,
            ColorRole::BorderStrong => self.border_strong,
            ColorRole::FocusRing => self.focus_ring,
            ColorRole::Text => self.text,
            ColorRole::TextSecondary => self.text_secondary,
            ColorRole::TextMuted => self.text_muted,
            ColorRole::Accent => self.accent,
            ColorRole::AccentHover => self.accent_hover,
            ColorRole::AccentSubtle => self.accent_subtle,
            ColorRole::OnAccent => self.on_accent,
            ColorRole::Success => self.success,
            ColorRole::Warning => self.warning,
            ColorRole::Danger => self.danger,
            ColorRole::Info => self.info,
            ColorRole::Chart1 => self.chart[0],
            ColorRole::Chart2 => self.chart[1],
            ColorRole::Chart3 => self.chart[2],
            ColorRole::Chart4 => self.chart[3],
            ColorRole::Chart5 => self.chart[4],
        }
    }

    /// Mutable access to the colour for `role`.
    pub fn get_mut(&mut self, role: ColorRole) -> &mut Rgba {
        match role {
            ColorRole::Canvas => &mut self.canvas,
            ColorRole::Surface => &mut self.surface,
            ColorRole::Elevated => &mut self.elevated,
            ColorRole::Hover => &mut self.hover,
            ColorRole::Border => &mut self.border,
            ColorRole::BorderStrong => &mut self.border_strong,
            ColorRole::FocusRing => &mut self.focus_ring,
            ColorRole::Text => &mut self.text,
            ColorRole::TextSecondary => &mut self.text_secondary,
            ColorRole::TextMuted => &mut self.text_muted,
            ColorRole::Accent => &mut self.accent,
            ColorRole::AccentHover => &mut self.accent_hover,
            ColorRole::AccentSubtle => &mut self.accent_subtle,
            ColorRole::OnAccent => &mut self.on_accent,
            ColorRole::Success => &mut self.success,
            ColorRole::Warning => &mut self.warning,
            ColorRole::Danger => &mut self.danger,
            ColorRole::Info => &mut self.info,
            ColorRole::Chart1 => &mut self.chart[0],
            ColorRole::Chart2 => &mut self.chart[1],
            ColorRole::Chart3 => &mut self.chart[2],
            ColorRole::Chart4 => &mut self.chart[3],
            ColorRole::Chart5 => &mut self.chart[4],
        }
    }
}
