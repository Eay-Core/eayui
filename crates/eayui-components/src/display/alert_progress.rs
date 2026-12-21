use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, BoxDecoration, Easing, EayTheme, NodeId, Rgba, Spring, UiArena, div,
    text, text_semibold,
};

use crate::{
    BORDER_W, BadgeTone, Icon, IconKind, PROGRESS_HEIGHT, PROGRESS_MIN_FILL, TINT_BANNER,
    TINT_BANNER_BORDER,
};

const PROGRESS_KEY: u64 = 0x5052_4F47_0000_0000;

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
        BadgeTone::Info => c.info,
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
    decoration: Option<BoxDecoration>,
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
            decoration: None,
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

    /// Applies a CSS/Flutter-style [`BoxDecoration`] on top of the alert banner container.
    #[must_use]
    pub fn decoration(mut self, decoration: BoxDecoration) -> Self {
        self.decoration = Some(decoration);
        self
    }

    /// Emits the alert banner into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_alert_banner_style(theme, self.tone, self.style);
        let icon_kind = match self.tone {
            BadgeTone::Neutral | BadgeTone::Accent | BadgeTone::Info => IconKind::Info,
            BadgeTone::Success => IconKind::Check,
            BadgeTone::Warning | BadgeTone::Danger => IconKind::AlertTriangle,
        };
        let icon_slot = div()
            .py(2.0)
            .shrink_0()
            .child(
                Icon::new(icon_kind)
                    .size(15.0)
                    .color(s.accent)
                    .build(arena, theme),
            )
            .build(arena);

        let alert_label = if self.title.is_empty() {
            self.message.to_string()
        } else {
            self.title.to_string()
        };
        let t_node = text_semibold(arena, self.title, s.accent, theme.type_scale.body);
        let m_node = text(
            arena,
            self.message,
            theme.colors.text_secondary,
            theme.type_scale.small,
        );
        let copy = div()
            .col()
            .grow(1.0)
            .min_w(0.0)
            .gap(theme.space.xs)
            .children([t_node, m_node])
            .build(arena);

        let mut root = div()
            .row()
            .items_start()
            .gap(10.0)
            .p(s.padding)
            .bg(s.bg)
            .border(s.border_width, s.border)
            .rounded(s.radius)
            .accessible(Accessible::new(AccessRole::Alert, alert_label).live(true))
            .children([icon_slot, copy]);
        if let Some(deco) = self.decoration {
            root = root.decoration(deco);
        }
        root.build(arena)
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
        radius: overrides.radius.unwrap_or(theme.radius.full),
    }
}

/// Offset of the indeterminate segment at loop `phase` (`0..1`): it enters from
/// beyond the left edge and leaves past the right one, so the loop has no jump.
#[must_use]
pub fn indeterminate_offset(phase: f32, width: f32, segment: f32) -> f32 {
    -segment + (width + segment) * Easing::EaseInOut.apply(phase)
}

/// A horizontal bar showing `ratio` (`0.0..=1.0`) of `width` filled.
#[derive(Debug, Clone, Copy)]
pub struct ProgressBar {
    width: f32,
    ratio: f32,
    indeterminate: bool,
    anim_key: Option<u64>,
    style: ProgressBarStyle,
}

impl ProgressBar {
    /// Creates a new [`ProgressBar`] with `width` (logical px) and `ratio` (`0.0..=1.0`).
    #[must_use]
    pub fn new(width: f32, ratio: f32) -> Self {
        Self {
            width,
            ratio,
            indeterminate: false,
            anim_key: None,
            style: ProgressBarStyle::default(),
        }
    }

    /// Eases the fill to each new `ratio` instead of jumping; `key` must be
    /// stable and unique to this bar. The first frame shows `ratio` as is.
    #[must_use]
    pub fn animated(mut self, key: u64) -> Self {
        self.anim_key = Some(key);
        self
    }

    /// When `true`, ignores `ratio` and slides a short fill segment via [`UiArena::loop_phase`].
    #[must_use]
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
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

        let mut track = div()
            .row()
            .w(self.width)
            .h(s.height)
            .bg(s.track_bg)
            .rounded(s.radius)
            .clip();

        if self.indeterminate {
            let phase = arena.loop_phase(1.4);
            let seg_w = (self.width * 0.32).max(PROGRESS_MIN_FILL);
            let fill = div()
                .h(s.height)
                .w(seg_w)
                .shrink_0()
                .translate(indeterminate_offset(phase, self.width, seg_w), 0.0)
                .bg(s.fill_bg)
                .rounded(s.radius)
                .build(arena);
            track = track
                .accessible(Accessible::new(AccessRole::Status, "Loading"))
                .child(fill);
        } else {
            let target = self.ratio.clamp(0.0, 1.0);
            let clamped = self.anim_key.map_or(target, |key| {
                arena
                    .animate_spring_with(PROGRESS_KEY ^ key, target, Spring::SMOOTH)
                    .clamp(0.0, 1.0)
            });
            track = track.accessible(
                Accessible::new(AccessRole::Status, "Progress").numeric_range(
                    f64::from(clamped),
                    0.0,
                    1.0,
                ),
            );
            let fill_w = if clamped <= 0.0 {
                0.0
            } else {
                (self.width * clamped).max(PROGRESS_MIN_FILL)
            };
            if fill_w > 0.0 {
                let fill = div()
                    .h(s.height)
                    .w(fill_w)
                    .bg(s.fill_bg)
                    .rounded(s.radius)
                    .build(arena);
                track = track.child(fill);
            }
        }

        track.build(arena)
    }
}
