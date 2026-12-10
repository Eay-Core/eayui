use std::borrow::Cow;

use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div, text, text_mono, text_semibold};

use crate::{Badge, BadgeTone};

/// Semantic status of a [`TimelineItem`] event dot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TimelineStatus {
    /// Neutral monochrome event.
    #[default]
    Neutral,
    /// Completed / healthy event (`success`).
    Completed,
    /// Highlighted active event (`accent`).
    Active,
    /// Warning event (`warning`).
    Warning,
    /// Failure / incident event (`danger`).
    Danger,
}

/// A single chronological event inside a [`Timeline`].
#[derive(Debug, Clone)]
pub struct TimelineItem<'a> {
    /// Event title.
    pub title: Cow<'a, str>,
    /// Timestamp or relative time caption (e.g. `"2m ago"`).
    pub timestamp: Cow<'a, str>,
    /// Optional event details.
    pub description: Option<Cow<'a, str>>,
    /// Semantic dot tone.
    pub status: TimelineStatus,
    /// Optional status badge label.
    pub badge: Option<Cow<'a, str>>,
}

impl<'a> TimelineItem<'a> {
    /// Creates a new [`TimelineItem`] with `title` and `timestamp`.
    #[must_use]
    pub fn new(title: impl Into<Cow<'a, str>>, timestamp: impl Into<Cow<'a, str>>) -> Self {
        Self {
            title: title.into(),
            timestamp: timestamp.into(),
            description: None,
            status: TimelineStatus::Neutral,
            badge: None,
        }
    }

    /// Sets an optional description line.
    #[must_use]
    pub fn description(mut self, description: impl Into<Cow<'a, str>>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets the semantic dot status.
    #[must_use]
    pub fn status(mut self, status: TimelineStatus) -> Self {
        self.status = status;
        self
    }

    /// Attaches an optional trailing badge.
    #[must_use]
    pub fn badge(mut self, badge: impl Into<Cow<'a, str>>) -> Self {
        self.badge = Some(badge.into());
        self
    }
}

/// Per-instance style overrides for [`Timeline`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TimelineStyle {
    /// Override vertical connector line colour.
    pub line_color: Option<Rgba>,
    /// Override vertical spacing between events.
    pub gap: Option<f32>,
}

/// Fully resolved visual properties for [`Timeline`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedTimelineStyle {
    /// Connector spine colour.
    pub line_color: Rgba,
    /// Gap between consecutive timeline rows.
    pub gap: f32,
}

/// Pure style-resolution function for [`Timeline`].
#[must_use]
pub fn resolve_timeline_style(theme: &EayTheme, overrides: TimelineStyle) -> ResolvedTimelineStyle {
    ResolvedTimelineStyle {
        line_color: overrides.line_color.unwrap_or(theme.colors.border_strong),
        gap: overrides.gap.unwrap_or(theme.space.sm),
    }
}

/// Vertical activity & audit [`Timeline`] connecting chronological events along a spine.
#[derive(Debug, Clone)]
pub struct Timeline<'a> {
    items: Vec<TimelineItem<'a>>,
    style: TimelineStyle,
}

impl<'a> Timeline<'a> {
    /// Creates a new [`Timeline`] from `items`.
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = TimelineItem<'a>>) -> Self {
        Self {
            items: items.into_iter().collect(),
            style: TimelineStyle::default(),
        }
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: TimelineStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the timeline into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_timeline_style(theme, self.style);
        let c = &theme.colors;
        let count = self.items.len();

        let rows: Vec<NodeId> = self
            .items
            .into_iter()
            .enumerate()
            .map(|(idx, item)| {
                let (dot_col, badge_tone) = match item.status {
                    TimelineStatus::Neutral => (c.text_muted, BadgeTone::Neutral),
                    TimelineStatus::Completed => (c.success, BadgeTone::Success),
                    TimelineStatus::Active => (c.accent, BadgeTone::Accent),
                    TimelineStatus::Warning => (c.warning, BadgeTone::Warning),
                    TimelineStatus::Danger => (c.danger, BadgeTone::Danger),
                };

                let dot = div()
                    .w(10.0)
                    .h(10.0)
                    .bg(dot_col)
                    .rounded(theme.radius.full)
                    .build(arena);
                let mut rail_parts = vec![dot];
                if idx + 1 < count {
                    rail_parts.push(
                        div()
                            .w(2.0)
                            .h(26.0)
                            .bg(s.line_color)
                            .rounded(1.0)
                            .build(arena),
                    );
                }
                let rail = div()
                    .col()
                    .w(16.0)
                    .items_center()
                    .gap(4.0)
                    .py(3.0)
                    .children(rail_parts)
                    .build(arena);

                let mut head_left = vec![text_semibold(
                    arena,
                    item.title,
                    c.text,
                    theme.type_scale.small,
                )];
                if let Some(b) = item.badge {
                    head_left.push(Badge::new(b).tone(badge_tone).build(arena, theme));
                }
                let head = div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(theme.space.sm)
                    .children([
                        div()
                            .row()
                            .items_center()
                            .gap(theme.space.xs)
                            .children(head_left)
                            .build(arena),
                        text_mono(
                            arena,
                            item.timestamp,
                            c.text_muted,
                            theme.type_scale.caption,
                        ),
                    ])
                    .build(arena);

                let mut body_parts = vec![head];
                if let Some(desc) = item.description {
                    body_parts.push(text(arena, desc, c.text_muted, theme.type_scale.caption));
                }
                let body = div()
                    .col()
                    .grow(1.0)
                    .gap(3.0)
                    .children(body_parts)
                    .build(arena);

                div()
                    .row()
                    .w_full()
                    .gap(theme.space.sm)
                    .children([rail, body])
                    .build(arena)
            })
            .collect();

        div().col().w_full().gap(s.gap).children(rows).build(arena)
    }
}
