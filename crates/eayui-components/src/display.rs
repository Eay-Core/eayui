//! Display components: [`Badge`], [`Card`], [`StatTile`], [`AlertBanner`], and [`ProgressBar`].
//!
//! Each component follows the builder + `Style` override pattern so callers
//! get monochrome theme defaults while being able to override colours, spacing,
//! radii, and sizes per instance.

use std::borrow::Cow;

use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div, text, text_bold, text_semibold};

use crate::{
    BORDER_W, BadgeTone, PROGRESS_HEIGHT, PROGRESS_MIN_FILL, TINT_BADGE, TINT_BANNER,
    TINT_BANNER_BORDER,
};

// ---------------------------------------------------------------------------
// Badge
// ---------------------------------------------------------------------------

/// Per-instance style overrides for [`Badge`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct BadgeStyle {
    /// Override background fill colour.
    pub bg: Option<Rgba>,
    /// Override label foreground colour.
    pub fg: Option<Rgba>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
    /// Override horizontal padding in logical pixels.
    pub pad_x: Option<f32>,
    /// Override vertical padding in logical pixels.
    pub pad_y: Option<f32>,
    /// Override label font size in logical pixels.
    pub font_size: Option<f32>,
}

/// Resolved visual properties for [`Badge`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedBadgeStyle {
    /// Background fill colour.
    pub bg: Rgba,
    /// Label foreground colour.
    pub fg: Rgba,
    /// Corner radius in logical pixels.
    pub radius: f32,
    /// Horizontal padding in logical pixels.
    pub pad_x: f32,
    /// Vertical padding in logical pixels.
    pub pad_y: f32,
    /// Label font size in logical pixels.
    pub font_size: f32,
}

/// Resolves a [`Badge`]'s visual properties from `theme`, `tone`, and `overrides`.
#[must_use]
pub fn resolve_badge_style(
    theme: &EayTheme,
    tone: BadgeTone,
    overrides: BadgeStyle,
) -> ResolvedBadgeStyle {
    let c = &theme.colors;
    let (default_bg, default_fg) = match tone {
        BadgeTone::Neutral => (c.elevated, c.text_secondary),
        BadgeTone::Accent => (c.accent_subtle, c.accent),
        BadgeTone::Success => (c.success.with_alpha(TINT_BADGE), c.success),
        BadgeTone::Warning => (c.warning.with_alpha(TINT_BADGE), c.warning),
        BadgeTone::Danger => (c.danger.with_alpha(TINT_BADGE), c.danger),
    };

    ResolvedBadgeStyle {
        bg: overrides.bg.unwrap_or(default_bg),
        fg: overrides.fg.unwrap_or(default_fg),
        radius: overrides.radius.unwrap_or(theme.radius.sm),
        pad_x: overrides.pad_x.unwrap_or(theme.space.sm),
        pad_y: overrides.pad_y.unwrap_or(theme.space.xs),
        font_size: overrides.font_size.unwrap_or(theme.type_scale.caption),
    }
}

/// A small non-interactive status label.
#[derive(Debug, Clone)]
pub struct Badge<'a> {
    label: Cow<'a, str>,
    tone: BadgeTone,
    style: BadgeStyle,
}

impl<'a> Badge<'a> {
    /// Creates a new neutral [`Badge`].
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            label: label.into(),
            tone: BadgeTone::Neutral,
            style: BadgeStyle::default(),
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
    pub fn style(mut self, style: BadgeStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the badge into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_badge_style(theme, self.tone, self.style);
        let txt = text(arena, self.label, s.fg, s.font_size);
        div()
            .row()
            .items_center()
            .justify_center()
            .px(s.pad_x)
            .py(s.pad_y)
            .bg(s.bg)
            .rounded(s.radius)
            .child(txt)
            .build(arena)
    }
}

// ---------------------------------------------------------------------------
// Card
// ---------------------------------------------------------------------------

/// Per-instance style overrides for [`Card`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CardStyle {
    /// Override surface background colour.
    pub bg: Option<Rgba>,
    /// Override border colour.
    pub border: Option<Rgba>,
    /// Override border thickness in logical pixels.
    pub border_width: Option<f32>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
    /// Override inner padding in logical pixels.
    pub padding: Option<f32>,
    /// Override vertical gap between children in logical pixels.
    pub gap: Option<f32>,
}

/// Resolved visual properties for [`Card`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedCardStyle {
    /// Surface background colour.
    pub bg: Rgba,
    /// Border colour.
    pub border: Rgba,
    /// Border thickness in logical pixels.
    pub border_width: f32,
    /// Corner radius in logical pixels.
    pub radius: f32,
    /// Inner padding in logical pixels.
    pub padding: f32,
    /// Vertical gap between children in logical pixels.
    pub gap: f32,
}

/// Resolves a [`Card`]'s visual properties from `theme` and `overrides`.
#[must_use]
pub fn resolve_card_style(theme: &EayTheme, overrides: CardStyle) -> ResolvedCardStyle {
    ResolvedCardStyle {
        bg: overrides.bg.unwrap_or(theme.colors.surface),
        border: overrides.border.unwrap_or(theme.colors.border),
        border_width: overrides.border_width.unwrap_or(BORDER_W),
        radius: overrides.radius.unwrap_or(theme.radius.md),
        padding: overrides.padding.unwrap_or(theme.space.lg),
        gap: overrides.gap.unwrap_or(theme.space.md),
    }
}

/// A bordered surface with a title, optional subtitle, and arbitrary children.
#[derive(Debug, Clone)]
pub struct Card<'a> {
    title: Cow<'a, str>,
    subtitle: Option<Cow<'a, str>>,
    children: Vec<NodeId>,
    style: CardStyle,
}

impl<'a> Card<'a> {
    /// Creates a new [`Card`] with a title.
    #[must_use]
    pub fn new(title: impl Into<Cow<'a, str>>) -> Self {
        Self {
            title: title.into(),
            subtitle: None,
            children: Vec::new(),
            style: CardStyle::default(),
        }
    }

    /// Sets an optional muted subtitle below the title.
    #[must_use]
    pub fn subtitle(mut self, subtitle: impl Into<Cow<'a, str>>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Appends a single child node.
    #[must_use]
    pub fn child(mut self, child: NodeId) -> Self {
        self.children.push(child);
        self
    }

    /// Appends multiple child nodes.
    #[must_use]
    pub fn children(mut self, children: impl IntoIterator<Item = NodeId>) -> Self {
        self.children.extend(children);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: CardStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the card into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_card_style(theme, self.style);
        let c = &theme.colors;
        let mut header_children = vec![text_semibold(
            arena,
            self.title,
            c.text,
            theme.type_scale.label,
        )];
        if let Some(sub) = self.subtitle {
            header_children.push(text(arena, sub, c.text_muted, theme.type_scale.small));
        }

        let header = div()
            .col()
            .gap(theme.space.xs)
            .children(header_children)
            .build(arena);

        div()
            .col()
            .gap(s.gap)
            .p(s.padding)
            .bg(s.bg)
            .border(s.border_width, s.border)
            .rounded(s.radius)
            .child(header)
            .children(self.children)
            .build(arena)
    }
}

// ---------------------------------------------------------------------------
// StatTile
// ---------------------------------------------------------------------------

/// Per-instance style overrides for [`StatTile`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct StatTileStyle {
    /// Override surface background colour.
    pub bg: Option<Rgba>,
    /// Override border colour.
    pub border: Option<Rgba>,
    /// Override border thickness in logical pixels.
    pub border_width: Option<f32>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
    /// Override inner padding in logical pixels.
    pub padding: Option<f32>,
}

/// Resolved visual properties for [`StatTile`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedStatTileStyle {
    /// Surface background colour.
    pub bg: Rgba,
    /// Border colour.
    pub border: Rgba,
    /// Border thickness in logical pixels.
    pub border_width: f32,
    /// Corner radius in logical pixels.
    pub radius: f32,
    /// Inner padding in logical pixels.
    pub padding: f32,
}

/// Resolves a [`StatTile`]'s visual properties from `theme` and `overrides`.
#[must_use]
pub fn resolve_stat_tile_style(
    theme: &EayTheme,
    overrides: StatTileStyle,
) -> ResolvedStatTileStyle {
    ResolvedStatTileStyle {
        bg: overrides.bg.unwrap_or(theme.colors.surface),
        border: overrides.border.unwrap_or(theme.colors.border),
        border_width: overrides.border_width.unwrap_or(BORDER_W),
        radius: overrides.radius.unwrap_or(theme.radius.md),
        padding: overrides.padding.unwrap_or(theme.space.lg),
    }
}

/// A labelled metric tile, optionally followed by a [`Badge`].
#[derive(Debug, Clone)]
pub struct StatTile<'a> {
    label: Cow<'a, str>,
    value: Cow<'a, str>,
    tag: Option<(Cow<'a, str>, BadgeTone)>,
    style: StatTileStyle,
}

impl<'a> StatTile<'a> {
    /// Creates a new [`StatTile`] with a label and primary value.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, value: impl Into<Cow<'a, str>>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            tag: None,
            style: StatTileStyle::default(),
        }
    }

    /// Attaches a status badge beside the metric value.
    #[must_use]
    pub fn tag(mut self, label: impl Into<Cow<'a, str>>, tone: BadgeTone) -> Self {
        self.tag = Some((label.into(), tone));
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: StatTileStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the stat tile into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_stat_tile_style(theme, self.style);
        let c = &theme.colors;
        let lbl = text(arena, self.label, c.text_muted, theme.type_scale.caption);
        let val = text_bold(arena, self.value, c.text, theme.type_scale.title);

        let mut row_items = vec![val];
        if let Some((tag_text, tone)) = self.tag {
            row_items.push(Badge::new(tag_text).tone(tone).build(arena, theme));
        }

        let value_row = div()
            .row()
            .items_center()
            .gap(theme.space.sm)
            .children(row_items)
            .build(arena);

        div()
            .col()
            .gap(theme.space.sm)
            .p(s.padding)
            .grow(1.0)
            .bg(s.bg)
            .border(s.border_width, s.border)
            .rounded(s.radius)
            .child(lbl)
            .child(value_row)
            .build(arena)
    }
}

// ---------------------------------------------------------------------------
// AlertBanner
// ---------------------------------------------------------------------------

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn badge_style_should_use_elevated_for_neutral_and_allow_override() {
        let t = EayTheme::dark();
        let neutral = resolve_badge_style(&t, BadgeTone::Neutral, BadgeStyle::default());
        assert_eq!(neutral.bg, t.colors.elevated);
        assert_eq!(neutral.fg, t.colors.text_secondary);

        let custom = Rgba::hex(0x123456);
        let overridden = resolve_badge_style(
            &t,
            BadgeTone::Neutral,
            BadgeStyle {
                bg: Some(custom),
                ..Default::default()
            },
        );
        assert_eq!(overridden.bg, custom);
    }

    #[test]
    fn card_and_stat_tile_should_use_theme_surface_and_space_lg() {
        let t = EayTheme::light();
        let card_s = resolve_card_style(&t, CardStyle::default());
        assert_eq!(card_s.bg, t.colors.surface);
        assert_eq!(card_s.padding, t.space.lg);
        assert_eq!(card_s.gap, t.space.md);

        let tile_s = resolve_stat_tile_style(&t, StatTileStyle::default());
        assert_eq!(tile_s.bg, t.colors.surface);
        assert_eq!(tile_s.padding, t.space.lg);
    }

    #[test]
    fn alert_banner_should_tint_from_tone_and_allow_accent_override() {
        let t = EayTheme::dark();
        let s = resolve_alert_banner_style(&t, BadgeTone::Warning, AlertBannerStyle::default());
        assert_eq!(s.accent, t.colors.warning);
        assert_eq!(s.padding, t.space.md);
    }

    #[test]
    fn progress_bar_should_fill_with_accent_and_allow_overrides() {
        let t = EayTheme::dark();
        let s = resolve_progress_bar_style(&t, ProgressBarStyle::default());
        assert_eq!(s.fill_bg, t.colors.accent);
        assert_eq!(s.track_bg, t.colors.elevated);
    }
}
