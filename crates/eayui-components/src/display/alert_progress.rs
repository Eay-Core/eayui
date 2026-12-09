use std::borrow::Cow;

use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div, text};

use crate::{
    BORDER_W, BadgeTone, PROGRESS_HEIGHT, PROGRESS_MIN_FILL, TINT_BANNER, TINT_BANNER_BORDER,
};


/// Per-instance style overrides for [`AlertBanner`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AlertBannerStyle {
    /// Override background tint colour.
    pub bg: Option<Rgba>,
    /// Override border colour.
    pub border: Option<Rgba>,
    /// Override title accent colour.
    pub accent: Option<Rgba>,
    /// Override border thickness in logical pixels.
    pub border_width: Option<f32>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
    /// Override inner padding in logical pixels.
    pub padding: Option<f32>,
}

/// Resolved visual properties for [`AlertBanner`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedAlertBannerStyle {
    /// Background tint colour.
    pub bg: Rgba,
    /// Border colour.
    pub border: Rgba,
    /// Title accent colour.
    pub accent: Rgba,
    /// Border thickness in logical pixels.
    pub border_width: f32,
    /// Corner radius in logical pixels.
    pub radius: f32,
    /// Inner padding in logical pixels.
    pub padding: f32,
}

/// Resolves an [`AlertBanner`]'s visual properties from `theme`, `tone`, and `overrides`.
#[must_use]
pub fn resolve_alert_banner_style(
    theme: &EayTheme,
    tone: BadgeTone,
    overrides: AlertBannerStyle,
) -> ResolvedAlertBannerStyle {
    let c = &theme.colors;
    let base_accent = match tone {
        BadgeTone::Accent | BadgeTone::Neutral => c.accent,
        BadgeTone::Success => c.success,
        BadgeTone::Warning => c.warning,
        BadgeTone::Danger => c.danger,
    };
    let accent = overrides.accent.unwrap_or(base_accent);

    ResolvedAlertBannerStyle {
        bg: overrides
            .bg
            .unwrap_or_else(|| accent.with_alpha(TINT_BANNER)),
        border: overrides
            .border
            .unwrap_or_else(|| accent.with_alpha(TINT_BANNER_BORDER)),
        accent,
        border_width: overrides.border_width.unwrap_or(BORDER_W),
        radius: overrides.radius.unwrap_or(theme.radius.md),
        padding: overrides.padding.unwrap_or(theme.space.md),
    }
}

/// A tinted full-width message with a title line and body text.
#[derive(Debug, Clone)]
pub struct AlertBanner<'a> {
    title: Cow<'a, str>,
    message: Cow<'a, str>,
    tone: BadgeTone,
    style: AlertBannerStyle,
}

impl<'a> AlertBanner<'a> {
    /// Creates a new neutral [`AlertBanner`].
    #[must_use]
    pub fn new(title: impl Into<Cow<'a, str>>, message: impl Into<Cow<'a, str>>) -> Self {
        Self {
            title: title.into(),
            message: message.into(),
            tone: BadgeTone::Neutral,
            style: AlertBannerStyle::default(),
        }
    }

    /// Sets the semantic tone.
    #[must_use]
    pub fn tone(mut self, tone: BadgeTone) -> Self {
        self.tone = tone;
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: AlertBannerStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the alert banner into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_alert_banner_style(theme, self.tone, self.style);
        let t_node = text(arena, self.title, s.accent, theme.type_scale.body);
        let m_node = text(
            arena,
            self.message,
            theme.colors.text_secondary,
            theme.type_scale.small,
        );

        div()
            .col()
            .gap(theme.space.xs)
            .p(s.padding)
            .bg(s.bg)
            .border(s.border_width, s.border)
            .rounded(s.radius)
            .child(t_node)
            .child(m_node)
            .build(arena)
    }
}

// ---------------------------------------------------------------------------
// ProgressBar
// ---------------------------------------------------------------------------

/// Per-instance style overrides for [`ProgressBar`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ProgressBarStyle {
    /// Override track background colour.
    pub track_bg: Option<Rgba>,
    /// Override fill colour.
    pub fill_bg: Option<Rgba>,
    /// Override bar height in logical pixels.
    pub height: Option<f32>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
}

/// Resolved visual properties for [`ProgressBar`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedProgressBarStyle {
    /// Track background colour.
    pub track_bg: Rgba,
    /// Fill colour.
    pub fill_bg: Rgba,
    /// Bar height in logical pixels.
    pub height: f32,
    /// Corner radius in logical pixels.
    pub radius: f32,
}

/// Resolves a [`ProgressBar`]'s visual properties from `theme` and `overrides`.
#[must_use]
pub fn resolve_progress_bar_style(
    theme: &EayTheme,
    overrides: ProgressBarStyle,
) -> ResolvedProgressBarStyle {
    ResolvedProgressBarStyle {
        track_bg: overrides.track_bg.unwrap_or(theme.colors.elevated),
        fill_bg: overrides.fill_bg.unwrap_or(theme.colors.accent),
        height: overrides.height.unwrap_or(PROGRESS_HEIGHT),
        radius: overrides.radius.unwrap_or(theme.radius.sm),
    }
}

/// A horizontal bar showing `ratio` (`0.0..=1.0`) of `width` filled.
#[derive(Debug, Clone, Copy)]
pub struct ProgressBar {
    width: f32,
    ratio: f32,
    style: ProgressBarStyle,
}

impl ProgressBar {
    /// Creates a new [`ProgressBar`] with `width` (logical px) and `ratio` (`0.0..=1.0`).
    #[must_use]
    pub fn new(width: f32, ratio: f32) -> Self {
        Self {
            width,
            ratio,
            style: ProgressBarStyle::default(),
        }
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: ProgressBarStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the progress bar into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_progress_bar_style(theme, self.style);
        let fill_w = (self.width * self.ratio.clamp(0.0, 1.0)).max(PROGRESS_MIN_FILL);

        let fill = div()
            .h(s.height)
            .w(fill_w)
            .bg(s.fill_bg)
            .rounded(s.radius)
            .build(arena);

        div()
            .row()
            .w(self.width)
            .h(s.height)
            .bg(s.track_bg)
            .rounded(s.radius)
            .child(fill)
            .build(arena)
    }
}

