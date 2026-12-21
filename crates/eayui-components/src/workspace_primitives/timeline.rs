use std::borrow::Cow;

use eayui_core::{
    Action, ActionId, CursorStyle, EayTheme, NodeId, Rgba, UiArena, div, text, text_mono,
    text_semibold,
};

use crate::{Badge, IconKind};

use super::timeline_parts::{
    build_horizontal_connector, build_marker, build_vertical_connector, status_colors,
};

/// Semantic status of a [`TimelineItem`] event marker.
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

/// Layout axis for a [`Timeline`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TimelineOrientation {
    /// Stacked vertical spine (default).
    #[default]
    Vertical,
    /// Horizontal milestone axis.
    Horizontal,
}

/// Visual treatment for connector rails between [`TimelineItem`] markers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TimelineRailStyle {
    /// Crisp 2px solid line (default).
    #[default]
    Solid,
    /// Segmented dashed connector.
    Dashed,
    /// Series of rounded dots along the axis.
    Dotted,
    /// Bold 4px progress rail.
    Thick,
    /// Smooth multi-stop gradient spine.
    Gradient,
}

/// Marker geometry displayed at each [`TimelineItem`] node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TimelineMarker {
    /// Compact filled semantic dot (default).
    #[default]
    Dot,
    /// Sequential 1-based numbered badge.
    Numbered,
    /// Circular emblem rendering each item's [`IconKind`].
    Icon,
    /// Hollow outlined ring with subtle inner glow when active.
    Ring,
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
    /// Optional GPU icon rendered when using [`TimelineMarker::Icon`].
    pub icon: Option<IconKind>,
    /// Optional action dispatched when the timeline item is clicked.
    pub on_click: Option<ActionId>,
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
            icon: None,
            on_click: None,
        }
    }

    /// Sets an optional description line.
    #[must_use]
    pub fn description(mut self, description: impl Into<Cow<'a, str>>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets the semantic marker status.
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

    /// Sets an optional [`IconKind`] for [`TimelineMarker::Icon`] markers.
    #[must_use]
    pub fn icon(mut self, icon: IconKind) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Makes this timeline item clickable, dispatching `action`.
    #[must_use]
    pub fn on_click(mut self, action: impl Into<Action>) -> Self {
        self.on_click = Some(action.into().id());
        self
    }
}

/// Per-instance style overrides for [`Timeline`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TimelineStyle {
    /// Override connector line colour.
    pub line_color: Option<Rgba>,
    /// Override spacing between events.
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

/// Vertical or horizontal activity & milestone [`Timeline`] with configurable rails,
/// markers, active-step spring focus, and interactive item selection.
#[derive(Debug, Clone)]
pub struct Timeline<'a> {
    items: Vec<TimelineItem<'a>>,
    orientation: TimelineOrientation,
    rail_style: TimelineRailStyle,
    marker: TimelineMarker,
    active_index: Option<usize>,
    compact: bool,
    animated: bool,
    anim_id: u64,
    style: TimelineStyle,
}

impl<'a> Timeline<'a> {
    /// Creates a new vertical [`Timeline`] from `items`.
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = TimelineItem<'a>>) -> Self {
        Self {
            items: items.into_iter().collect(),
            orientation: TimelineOrientation::Vertical,
            rail_style: TimelineRailStyle::Solid,
            marker: TimelineMarker::Dot,
            active_index: None,
            compact: false,
            animated: true,
            anim_id: 0x5449_4D4C,
            style: TimelineStyle::default(),
        }
    }

    /// Sets vertical or horizontal layout orientation.
    #[must_use]
    pub fn orientation(mut self, orientation: TimelineOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Sets the connector rail treatment (`Solid`, `Dashed`, `Dotted`, `Thick`, `Gradient`).
    #[must_use]
    pub fn rail_style(mut self, rail_style: TimelineRailStyle) -> Self {
        self.rail_style = rail_style;
        self
    }

    /// Sets the marker shape (`Dot`, `Numbered`, `Icon`, `Ring`).
    #[must_use]
    pub fn marker(mut self, marker: TimelineMarker) -> Self {
        self.marker = marker;
        self
    }

    /// Highlights `index` as the active milestone with GPU spring focus.
    #[must_use]
    pub fn active_index(mut self, index: usize) -> Self {
        self.active_index = Some(index);
        self
    }

    /// Enables tighter vertical/horizontal spacing.
    #[must_use]
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// Enables or disables spring entrance and active highlight motion (default `true`).
    #[must_use]
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }

    /// Sets an explicit animation seed key for spring state isolation.
    #[must_use]
    pub fn anim_id(mut self, anim_id: u64) -> Self {
        self.anim_id = anim_id;
        self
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
        match self.orientation {
            TimelineOrientation::Vertical => self.build_vertical(arena, theme, s),
            TimelineOrientation::Horizontal => self.build_horizontal(arena, theme, s),
        }
    }

    fn build_vertical(
        self,
        arena: &mut UiArena,
        theme: &EayTheme,
        s: ResolvedTimelineStyle,
    ) -> NodeId {
        let c = &theme.colors;
        let count = self.items.len();
        let track_w = match self.marker {
            TimelineMarker::Numbered | TimelineMarker::Icon => 28.0,
            TimelineMarker::Dot | TimelineMarker::Ring => 18.0,
        };

        let rows: Vec<NodeId> = self
            .items
            .into_iter()
            .enumerate()
            .map(|(idx, item)| {
                let (dot_col, badge_tone) = status_colors(theme, item.status);
                let is_active =
                    self.active_index == Some(idx) || item.status == TimelineStatus::Active;
                let is_done = self.active_index.is_some_and(|a| idx <= a)
                    || item.status == TimelineStatus::Completed;
                let focus_t = if self.animated {
                    arena
                        .animate_spring(
                            0x5449_4D4C_0000_0000 ^ (self.anim_id << 8) ^ (idx as u64),
                            if is_active { 1.0 } else { 0.0 },
                        )
                        .clamp(0.0, 1.0)
                } else if is_active {
                    1.0
                } else {
                    0.0
                };

                let marker = build_marker(
                    arena,
                    theme,
                    self.marker,
                    idx,
                    dot_col,
                    item.icon,
                    is_active,
                    is_done,
                );
                let mut rail_parts = vec![marker];
                if idx + 1 < count {
                    let rail_col = if is_done { c.accent } else { s.line_color };
                    rail_parts.push(build_vertical_connector(
                        arena,
                        theme,
                        self.rail_style,
                        rail_col,
                        if self.compact { 18.0 } else { 28.0 },
                    ));
                }
                let rail = div()
                    .col()
                    .w(track_w)
                    .shrink_0()
                    .items_center()
                    .gap(4.0)
                    .py(3.0)
                    .children(rail_parts)
                    .build(arena);

                let item_title = item.title.clone();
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
                            if is_active { c.accent } else { c.text_muted },
                            theme.type_scale.caption,
                        ),
                    ])
                    .build(arena);

                let mut body_parts = vec![head];
                if let Some(desc) = item.description {
                    body_parts.push(text(arena, desc, c.text_muted, theme.type_scale.caption));
                }
                let mut body_b = div()
                    .col()
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(3.0)
                    .px(if focus_t > 0.02 || item.on_click.is_some() {
                        8.0
                    } else {
                        0.0
                    })
                    .py(if focus_t > 0.02 || item.on_click.is_some() {
                        5.0
                    } else {
                        0.0
                    })
                    .rounded(theme.radius.sm)
                    .children(body_parts);
                if focus_t > 0.02 {
                    body_b = body_b
                        .bg(c.elevated.with_alpha(0.75 * focus_t))
                        .border(1.0, c.accent.with_alpha(0.35 * focus_t));
                }
                if let Some(act) = item.on_click {
                    body_b = body_b
                        .hover_bg(c.elevated.with_alpha(0.6))
                        .cursor(CursorStyle::Pointer)
                        .on_click(Action::from_id(act))
                        .accessible(
                            eayui_core::Accessible::new(
                                eayui_core::AccessRole::ListItem,
                                item_title.as_ref(),
                            )
                            .current(is_active),
                        );
                }

                div()
                    .row()
                    .w_full()
                    .gap(theme.space.sm)
                    .children([rail, body_b.build(arena)])
                    .build(arena)
            })
            .collect();

        let gap = if self.compact { s.gap * 0.5 } else { s.gap };
        div().col().w_full().gap(gap).children(rows).build(arena)
    }

    fn build_horizontal(
        self,
        arena: &mut UiArena,
        theme: &EayTheme,
        s: ResolvedTimelineStyle,
    ) -> NodeId {
        let c = &theme.colors;
        let count = self.items.len();

        let cols: Vec<NodeId> = self
            .items
            .into_iter()
            .enumerate()
            .map(|(idx, item)| {
                let (dot_col, badge_tone) = status_colors(theme, item.status);
                let is_active =
                    self.active_index == Some(idx) || item.status == TimelineStatus::Active;
                let is_done = self.active_index.is_some_and(|a| idx <= a)
                    || item.status == TimelineStatus::Completed;
                let focus_t = if self.animated {
                    arena
                        .animate_spring(
                            0x5449_4D48_0000_0000 ^ (self.anim_id << 8) ^ (idx as u64),
                            if is_active { 1.0 } else { 0.0 },
                        )
                        .clamp(0.0, 1.0)
                } else if is_active {
                    1.0
                } else {
                    0.0
                };

                let marker = build_marker(
                    arena,
                    theme,
                    self.marker,
                    idx,
                    dot_col,
                    item.icon,
                    is_active,
                    is_done,
                );
                let mut axis_parts = vec![marker];
                if idx + 1 < count {
                    let rail_col = if is_done { c.accent } else { s.line_color };
                    axis_parts.push(build_horizontal_connector(
                        arena,
                        theme,
                        self.rail_style,
                        rail_col,
                    ));
                }
                let axis_row = div()
                    .row()
                    .w_full()
                    .items_center()
                    .gap(6.0)
                    .children(axis_parts)
                    .build(arena);

                let item_title = item.title.clone();
                let mut text_parts = vec![
                    text_mono(
                        arena,
                        item.timestamp,
                        if is_active { c.accent } else { c.text_muted },
                        theme.type_scale.caption,
                    ),
                    text_semibold(arena, item.title, c.text, theme.type_scale.small),
                ];
                if let Some(desc) = item.description {
                    text_parts.push(text(arena, desc, c.text_muted, theme.type_scale.caption));
                }
                if let Some(b) = item.badge {
                    text_parts.push(Badge::new(b).tone(badge_tone).build(arena, theme));
                }

                let mut cell = div()
                    .col()
                    .grow(1.0)
                    .basis_0()
                    .min_w(110.0)
                    .gap(6.0)
                    .p(if self.compact { 6.0 } else { 10.0 })
                    .rounded(theme.radius.md)
                    .children([
                        axis_row,
                        div()
                            .col()
                            .w_full()
                            .gap(3.0)
                            .children(text_parts)
                            .build(arena),
                    ]);
                if focus_t > 0.02 {
                    cell = cell
                        .bg(c.elevated.with_alpha(0.75 * focus_t))
                        .border(1.0, c.accent.with_alpha(0.35 * focus_t));
                }
                if let Some(act) = item.on_click {
                    cell = cell
                        .hover_bg(c.elevated.with_alpha(0.6))
                        .cursor(CursorStyle::Pointer)
                        .on_click(Action::from_id(act))
                        .accessible(
                            eayui_core::Accessible::new(
                                eayui_core::AccessRole::ListItem,
                                item_title.as_ref(),
                            )
                            .current(is_active),
                        );
                }
                cell.build(arena)
            })
            .collect();

        div()
            .row()
            .wrap()
            .w_full()
            .items_start()
            .gap(if self.compact { 4.0 } else { 8.0 })
            .children(cols)
            .build(arena)
    }
}
