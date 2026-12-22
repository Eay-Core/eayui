use std::borrow::Cow;

use eayui_core::{
    Align, BoxDecoration, EayTheme, GpuShape, NodeId, Rgba, UiArena, div, text_bold, text_medium,
    text_no_wrap,
};

use crate::{BORDER_W, BadgeTone, TINT_BADGE};

/// Fill / outline treatment for [`Badge`] (independent of [`BadgeTone`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BadgeVariant {
    /// Filled surface wash (default / current look).
    #[default]
    Solid,
    /// Soft tone wash on the theme surface.
    Soft,
    /// Transparent fill with tone border and tone label.
    Outline,
}

/// Soft wash alpha for [`BadgeVariant::Soft`].
const TINT_BADGE_SOFT: f32 = 0.08;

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
    /// Border colour.
    pub border: Rgba,
    /// Corner radius in logical pixels.
    pub radius: f32,
    /// Horizontal padding in logical pixels.
    pub pad_x: f32,
    /// Vertical padding in logical pixels.
    pub pad_y: f32,
    /// Label font size in logical pixels.
    pub font_size: f32,
}

fn badge_tone_colors(theme: &EayTheme, tone: BadgeTone) -> (Rgba, Rgba) {
    let c = &theme.colors;
    match tone {
        BadgeTone::Neutral => (c.elevated, c.text_secondary),
        BadgeTone::Accent => (c.accent_subtle, c.accent),
        BadgeTone::Success => (c.success.with_alpha(TINT_BADGE), c.success),
        BadgeTone::Warning => (c.warning.with_alpha(TINT_BADGE), c.warning),
        BadgeTone::Danger => (c.danger.with_alpha(TINT_BADGE), c.danger),
        BadgeTone::Info => (c.info.with_alpha(TINT_BADGE), c.info),
    }
}

/// Resolves a [`Badge`]'s visual properties from `theme`, `tone`, `variant`, and `overrides`.
#[must_use]
pub fn resolve_badge_style(
    theme: &EayTheme,
    tone: BadgeTone,
    variant: BadgeVariant,
    overrides: BadgeStyle,
) -> ResolvedBadgeStyle {
    let c = &theme.colors;
    let (solid_bg, tone_fg) = badge_tone_colors(theme, tone);
    let (default_bg, default_fg, default_border) = match variant {
        BadgeVariant::Solid => {
            let border = match tone {
                BadgeTone::Neutral => c.border,
                _ => tone_fg.with_alpha(0.22),
            };
            (solid_bg, tone_fg, border)
        }
        BadgeVariant::Soft => {
            let bg = match tone {
                BadgeTone::Neutral => c.surface,
                BadgeTone::Accent => c.accent.with_alpha(TINT_BADGE_SOFT),
                BadgeTone::Success => c.success.with_alpha(TINT_BADGE_SOFT),
                BadgeTone::Warning => c.warning.with_alpha(TINT_BADGE_SOFT),
                BadgeTone::Danger => c.danger.with_alpha(TINT_BADGE_SOFT),
                BadgeTone::Info => c.info.with_alpha(TINT_BADGE_SOFT),
            };
            (bg, tone_fg, c.border.with_alpha(0.0))
        }
        BadgeVariant::Outline => (
            c.surface.with_alpha(0.0),
            tone_fg,
            match tone {
                BadgeTone::Neutral => c.border,
                _ => tone_fg,
            },
        ),
    };

    ResolvedBadgeStyle {
        bg: overrides.bg.unwrap_or(default_bg),
        fg: overrides.fg.unwrap_or(default_fg),
        border: default_border,
        radius: overrides.radius.unwrap_or(theme.radius.sm),
        pad_x: overrides.pad_x.unwrap_or(8.0),
        pad_y: overrides.pad_y.unwrap_or(3.0),
        font_size: overrides.font_size.unwrap_or(theme.type_scale.caption),
    }
}

/// A small non-interactive status label.
#[derive(Debug, Clone)]
pub struct Badge<'a> {
    label: Cow<'a, str>,
    tone: BadgeTone,
    variant: BadgeVariant,
    style: BadgeStyle,
    align_self: Option<Align>,
    decoration: Option<BoxDecoration>,
}

impl<'a> Badge<'a> {
    /// Creates a new neutral [`Badge`].
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            label: label.into(),
            tone: BadgeTone::Neutral,
            variant: BadgeVariant::Solid,
            style: BadgeStyle::default(),
            align_self: None,
            decoration: None,
        }
    }

    /// Sets the semantic tone.
    #[must_use]
    pub fn tone(mut self, tone: BadgeTone) -> Self {
        self.tone = tone;
        self
    }

    /// Sets the fill / outline variant (`Solid`, `Soft`, `Outline`).
    #[must_use]
    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: BadgeStyle) -> Self {
        self.style = style;
        self
    }

    /// Applies a CSS/Flutter-style [`BoxDecoration`] on top of the badge surface.
    #[must_use]
    pub fn decoration(mut self, decoration: BoxDecoration) -> Self {
        self.decoration = Some(decoration);
        self
    }

    /// Overrides cross-axis self-alignment (badges default to content width in columns).
    #[must_use]
    pub const fn align_self(mut self, align: Align) -> Self {
        self.align_self = Some(align);
        self
    }

    /// When `true`, stretches the badge across its parent's cross axis (`Align::Stretch`).
    #[must_use]
    pub const fn stretch(mut self, stretch: bool) -> Self {
        self.align_self = if stretch { Some(Align::Stretch) } else { None };
        self
    }

    /// Emits the badge into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_badge_style(theme, self.tone, self.variant, self.style);
        let raw_txt = text_medium(arena, self.label, s.fg, s.font_size);
        let txt = text_no_wrap(arena, raw_txt);
        let mut root = div()
            .row()
            .no_implicit_stretch()
            .items_center()
            .justify_center()
            .shrink_0()
            .px(s.pad_x)
            .py(s.pad_y)
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(s.radius)
            .child(txt);
        if let Some(align) = self.align_self {
            root = root.align_self(align);
        }
        if let Some(deco) = self.decoration {
            root = root.decoration(deco);
        }
        root.build(arena)
    }
}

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
        radius: overrides.radius.unwrap_or(theme.radius.lg),
        padding: overrides.padding.unwrap_or(theme.space.lg),
    }
}

/// A labelled metric tile, optionally followed by a [`Badge`].
#[derive(Debug, Clone)]
pub struct StatTile<'a> {
    label: Cow<'a, str>,
    value: Cow<'a, str>,
    tag: Option<(Cow<'a, str>, BadgeTone)>,
    sparkline: Vec<f32>,
    style: StatTileStyle,
    decoration: Option<BoxDecoration>,
}

impl<'a> StatTile<'a> {
    /// Creates a new [`StatTile`] with a label and primary value.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, value: impl Into<Cow<'a, str>>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            tag: None,
            sparkline: Vec::new(),
            style: StatTileStyle::default(),
            decoration: None,
        }
    }

    /// Draws a mini trendline under the value (normalized across the series).
    #[must_use]
    pub fn sparkline(mut self, points: impl IntoIterator<Item = f32>) -> Self {
        self.sparkline = points.into_iter().filter(|v| v.is_finite()).collect();
        self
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

    /// Applies a CSS/Flutter-style [`BoxDecoration`] on top of the stat tile surface.
    #[must_use]
    pub fn decoration(mut self, decoration: BoxDecoration) -> Self {
        self.decoration = Some(decoration);
        self
    }

    /// Emits the stat tile into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_stat_tile_style(theme, self.style);
        let c = &theme.colors;
        let lbl = text_medium(arena, self.label, c.text_muted, theme.type_scale.caption);
        let val = text_bold(arena, self.value, c.text, theme.type_scale.title);

        let mut row_items = vec![val];
        if let Some((tag_text, tone)) = self.tag {
            row_items.push(Badge::new(tag_text).tone(tone).build(arena, theme));
        }

        let value_row = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(theme.space.sm)
            .children(row_items)
            .build(arena);

        let mut root = div()
            .col()
            .gap(theme.space.sm)
            .p(s.padding)
            .grow(1.0)
            .bg(s.bg)
            .border(s.border_width, s.border)
            .rounded(s.radius)
            .child(lbl)
            .child(value_row);
        if self.sparkline.len() >= 2 {
            root = root.child(sparkline_node(arena, theme, &self.sparkline));
        }
        if let Some(deco) = self.decoration {
            root = root.decoration(deco);
        }
        root.build(arena)
    }
}

fn sparkline_node(arena: &mut UiArena, theme: &EayTheme, points: &[f32]) -> NodeId {
    let w = 120.0;
    let h = 28.0;
    let min = points.iter().copied().fold(f32::MAX, f32::min);
    let max = points.iter().copied().fold(f32::MIN, f32::max);
    let span = (max - min).max(1e-3);
    let n = (points.len() - 1) as f32;
    let segs: Vec<NodeId> = (0..points.len() - 1)
        .map(|i| {
            let x0 = i as f32 / n;
            let x1 = (i + 1) as f32 / n;
            let y0 = 1.0 - (points[i] - min) / span;
            let y1 = 1.0 - (points[i + 1] - min) / span;
            div()
                .absolute()
                .inset_all(0.0)
                .w(w)
                .h(h)
                .bg(theme.colors.accent)
                .gpu_shape(GpuShape::Line {
                    p0: [x0, y0],
                    p1: [x1, y1],
                    thickness: 1.5,
                    dash: 0.0,
                })
                .build(arena)
        })
        .collect();
    div().w(w).h(h).children(segs).build(arena)
}
