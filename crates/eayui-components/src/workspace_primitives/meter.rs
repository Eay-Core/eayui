use std::borrow::Cow;

use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div, text_medium, text_mono};

use crate::BORDER_W;

/// Tone mode for a [`Meter`] fill bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MeterTone {
    /// Automatically maps ratio (`<0.7` Accent, `0.7..0.9` Warning, `>=0.9` Danger).
    #[default]
    Auto,
    /// Neutral monochrome fill.
    Neutral,
    /// Theme accent fill.
    Accent,
    /// Semantic healthy fill (`success`).
    Success,
    /// Semantic caution fill (`warning`).
    Warning,
    /// Semantic critical fill (`danger`).
    Danger,
}

/// Resolves the concrete fill colour of a [`Meter`] for normalized `ratio` (`0.0..=1.0`).
#[must_use]
pub fn resolve_meter_tone(theme: &EayTheme, tone: MeterTone, ratio: f32) -> Rgba {
    let c = &theme.colors;
    let r = ratio.clamp(0.0, 1.0);
    match tone {
        MeterTone::Auto => {
            if r >= 0.90 {
                c.danger
            } else if r >= 0.70 {
                c.warning
            } else {
                c.success
            }
        }
        MeterTone::Neutral => c.text_secondary,
        MeterTone::Accent => c.accent,
        MeterTone::Success => c.success,
        MeterTone::Warning => c.warning,
        MeterTone::Danger => c.danger,
    }
}

/// Per-instance style overrides for [`Meter`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct MeterStyle {
    /// Override track background colour.
    pub track_bg: Option<Rgba>,
    /// Override fill bar colour.
    pub fill_bg: Option<Rgba>,
    /// Override track height in logical pixels.
    pub height: Option<f32>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
}

/// Fully resolved visual properties for [`Meter`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedMeterStyle {
    /// Track background colour.
    pub track_bg: Rgba,
    /// Active fill bar colour.
    pub fill_bg: Rgba,
    /// Track thickness in logical pixels.
    pub height: f32,
    /// Corner radius in logical pixels.
    pub radius: f32,
}

/// Pure style-resolution function for [`Meter`].
#[must_use]
pub fn resolve_meter_style(
    theme: &EayTheme,
    tone: MeterTone,
    ratio: f32,
    overrides: MeterStyle,
) -> ResolvedMeterStyle {
    ResolvedMeterStyle {
        track_bg: overrides.track_bg.unwrap_or(theme.colors.elevated),
        fill_bg: overrides
            .fill_bg
            .unwrap_or_else(|| resolve_meter_tone(theme, tone, ratio)),
        height: overrides.height.unwrap_or(8.0).max(4.0),
        radius: overrides.radius.unwrap_or(theme.radius.full),
    }
}

/// Threshold-aware resource usage [`Meter`] (CPU, VRAM, Storage quota) with
/// label, formatted value readout, and optional discrete segments.
#[derive(Debug, Clone)]
pub struct Meter<'a> {
    label: Cow<'a, str>,
    value: f32,
    max: f32,
    unit: Option<Cow<'a, str>>,
    width: f32,
    segments: Option<usize>,
    tone: MeterTone,
    style: MeterStyle,
}

impl<'a> Meter<'a> {
    /// Creates a new [`Meter`] showing `value` out of `max`.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, value: f32, max: f32) -> Self {
        Self {
            label: label.into(),
            value,
            max: max.max(0.0001),
            unit: None,
            width: 300.0,
            segments: None,
            tone: MeterTone::Auto,
            style: MeterStyle::default(),
        }
    }

    /// Sets an optional unit suffix (e.g. `"GB"`, `"%"`, `"ms"`).
    #[must_use]
    pub fn unit(mut self, unit: impl Into<Cow<'a, str>>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    /// Sets the track width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(120.0);
        self
    }

    /// Renders the track as `segments` discrete cells (e.g. `10` or `12`).
    #[must_use]
    pub fn segments(mut self, segments: usize) -> Self {
        self.segments = Some(segments.clamp(2, 24));
        self
    }

    /// Sets the semantic tone mode (default [`MeterTone::Auto`]).
    #[must_use]
    pub fn tone(mut self, tone: MeterTone) -> Self {
        self.tone = tone;
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: MeterStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the meter into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let ratio = (self.value / self.max).clamp(0.0, 1.0);
        let s = resolve_meter_style(theme, self.tone, ratio, self.style);
        let c = &theme.colors;

        let value_str = match self.unit {
            Some(ref u) => format!("{:.1} / {:.1} {u}", self.value, self.max),
            None => format!("{}%", (ratio * 100.0).round() as u32),
        };
        let header = div()
            .row()
            .w(self.width)
            .items_center()
            .justify_between()
            .children([
                text_medium(arena, self.label, c.text, theme.type_scale.small),
                text_mono(arena, value_str, c.text_muted, theme.type_scale.caption),
            ])
            .build(arena);

        let track = if let Some(seg_count) = self.segments {
            let filled = (ratio * seg_count as f32).round() as usize;
            let gap = 3.0;
            let seg_w = ((self.width - gap * (seg_count.saturating_sub(1)) as f32)
                / seg_count as f32)
                .max(4.0);
            let segs: Vec<NodeId> = (0..seg_count)
                .map(|i| {
                    div()
                        .w(seg_w)
                        .h(s.height)
                        .bg(if i < filled { s.fill_bg } else { s.track_bg })
                        .border(BORDER_W, c.border)
                        .rounded(2.0)
                        .build(arena)
                })
                .collect();
            div()
                .row()
                .w(self.width)
                .gap(gap)
                .children(segs)
                .build(arena)
        } else {
            let fill_w = (self.width * ratio).max(if ratio > 0.0 { 4.0 } else { 0.0 });
            let fill = div()
                .w(fill_w)
                .h(s.height)
                .bg(s.fill_bg)
                .rounded(s.radius)
                .build(arena);
            div()
                .row()
                .w(self.width)
                .h(s.height)
                .bg(s.track_bg)
                .border(BORDER_W, c.border)
                .rounded(s.radius)
                .clip()
                .child(fill)
                .build(arena)
        };

        div()
            .col()
            .gap(theme.space.xs)
            .children([header, track])
            .build(arena)
    }
}
