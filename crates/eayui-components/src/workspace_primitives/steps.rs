use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, Rgba, UiArena, div, text,
    text_medium, text_semibold,
};

use crate::{BORDER_W, FOCUS_RING_W, Icon, IconKind};

/// Completion state of a single step inside [`Steps`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StepStatus {
    /// Step has completed successfully.
    Completed,
    /// Step is currently active.
    #[default]
    Current,
    /// Step has not started yet.
    Upcoming,
    /// Step encountered an error.
    Error,
}

/// Layout direction for [`Steps`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StepsOrientation {
    /// Side-by-side horizontal progress stepper (default).
    #[default]
    Horizontal,
    /// Stacked vertical progress stepper.
    Vertical,
}

/// A single stage inside a [`Steps`] indicator.
#[derive(Debug, Clone)]
pub struct StepItem<'a> {
    /// Stage title.
    pub title: Cow<'a, str>,
    /// Optional concise description.
    pub description: Option<Cow<'a, str>>,
    /// Completion status of this stage.
    pub status: StepStatus,
    /// Optional click action to jump to this step.
    pub on_click: Option<ActionId>,
}

impl<'a> StepItem<'a> {
    /// Creates a new [`StepItem`] with `title` and `status`.
    #[must_use]
    pub fn new(title: impl Into<Cow<'a, str>>, status: StepStatus) -> Self {
        Self {
            title: title.into(),
            description: None,
            status,
            on_click: None,
        }
    }

    /// Sets an optional description beneath the step title.
    #[must_use]
    pub fn description(mut self, description: impl Into<Cow<'a, str>>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Attaches a click action ID to navigate to this step.
    #[must_use]
    pub fn on_click(mut self, action: impl Into<Action>) -> Self {
        self.on_click = Some(action.into().id());
        self
    }
}

/// Per-instance style overrides for [`Steps`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct StepsStyle {
    /// Override active/completed circle fill colour.
    pub active_bg: Option<Rgba>,
    /// Override active/completed foreground colour.
    pub active_fg: Option<Rgba>,
    /// Override connector track colour.
    pub track_color: Option<Rgba>,
}

/// Fully resolved visual properties for [`Steps`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedStepsStyle {
    /// Fill colour for active/completed step badges.
    pub active_bg: Rgba,
    /// Foreground colour inside active/completed step badges.
    pub active_fg: Rgba,
    /// Connector track colour.
    pub track_color: Rgba,
}

/// Pure style-resolution function for [`Steps`].
#[must_use]
pub fn resolve_steps_style(theme: &EayTheme, overrides: StepsStyle) -> ResolvedStepsStyle {
    let c = &theme.colors;
    ResolvedStepsStyle {
        active_bg: overrides.active_bg.unwrap_or(c.accent),
        active_fg: overrides.active_fg.unwrap_or(c.on_accent),
        track_color: overrides.track_color.unwrap_or(c.border_strong),
    }
}

/// Multi-step progress tracker (`Horizontal` or `Vertical`) for onboarding flows,
/// release pipelines, and checkout wizards.
#[derive(Debug, Clone)]
pub struct Steps<'a> {
    items: Vec<StepItem<'a>>,
    orientation: StepsOrientation,
    style: StepsStyle,
}

impl<'a> Steps<'a> {
    /// Creates a new horizontal [`Steps`] bar from `items`.
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = StepItem<'a>>) -> Self {
        Self {
            items: items.into_iter().collect(),
            orientation: StepsOrientation::Horizontal,
            style: StepsStyle::default(),
        }
    }

    /// Sets the layout orientation (`Horizontal` or `Vertical`).
    #[must_use]
    pub fn orientation(mut self, orientation: StepsOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: StepsStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the steps indicator into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_steps_style(theme, self.style);
        let c = &theme.colors;
        let count = self.items.len();

        let mut children = Vec::new();
        for (idx, item) in self.items.into_iter().enumerate() {
            let (badge_bg, badge_border, badge_inner) = match item.status {
                StepStatus::Completed => (
                    s.active_bg,
                    s.active_bg,
                    Icon::new(IconKind::Check)
                        .size(12.0)
                        .color(s.active_fg)
                        .build(arena, theme),
                ),
                StepStatus::Current => (
                    c.elevated,
                    s.active_bg,
                    text_semibold(
                        arena,
                        format!("{}", idx + 1),
                        c.text,
                        theme.type_scale.caption,
                    ),
                ),
                StepStatus::Error => (
                    c.danger.with_alpha(0.16),
                    c.danger,
                    text_semibold(arena, "!", c.danger, theme.type_scale.caption),
                ),
                StepStatus::Upcoming => (
                    c.surface,
                    c.border_strong,
                    text_medium(
                        arena,
                        format!("{}", idx + 1),
                        c.text_muted,
                        theme.type_scale.caption,
                    ),
                ),
            };

            let circle = div()
                .row()
                .w(24.0)
                .h(24.0)
                .items_center()
                .justify_center()
                .bg(badge_bg)
                .border(
                    if item.status == StepStatus::Current {
                        FOCUS_RING_W
                    } else {
                        BORDER_W
                    },
                    badge_border,
                )
                .rounded(theme.radius.full)
                .child(badge_inner)
                .build(arena);

            let title_fg = match item.status {
                StepStatus::Upcoming => c.text_muted,
                StepStatus::Error => c.danger,
                StepStatus::Completed | StepStatus::Current => c.text,
            };
            let mut label_col = vec![text_semibold(
                arena,
                item.title.as_ref(),
                title_fg,
                theme.type_scale.small,
            )];
            if let Some(desc) = item.description {
                label_col.push(text(arena, desc, c.text_muted, theme.type_scale.caption));
            }
            let labels = div().col().gap(2.0).children(label_col).build(arena);

            let role = if item.on_click.is_some() {
                AccessRole::Button
            } else {
                AccessRole::Status
            };
            let mut a11y = Accessible::new(role, item.title.as_ref())
                .current(item.status == StepStatus::Current);
            if item.status == StepStatus::Error {
                a11y = a11y.invalid(true);
            }
            let mut step_node = div()
                .row()
                .items_center()
                .gap(theme.space.xs)
                .px(theme.space.xs)
                .py(4.0)
                .rounded(theme.radius.sm)
                .accessible(a11y)
                .children([circle, labels]);
            if let Some(act) = item.on_click {
                step_node = step_node.hover_bg(c.hover).on_click(Action::from_id(act));
            }
            children.push(step_node.build(arena));

            if idx + 1 < count {
                let conn_col = if item.status == StepStatus::Completed {
                    s.active_bg
                } else {
                    s.track_color
                };
                match self.orientation {
                    StepsOrientation::Horizontal => {
                        children.push(
                            div()
                                .grow(1.0)
                                .h(2.0)
                                .bg(conn_col)
                                .rounded(1.0)
                                .build(arena),
                        );
                    }
                    StepsOrientation::Vertical => {
                        children.push(
                            div()
                                .row()
                                .px(15.0)
                                .child(div().w(2.0).h(14.0).bg(conn_col).rounded(1.0).build(arena))
                                .build(arena),
                        );
                    }
                }
            }
        }

        let nav_a11y = Accessible::new(AccessRole::Navigation, "Steps");
        match self.orientation {
            StepsOrientation::Horizontal => div()
                .row()
                .w_full()
                .items_center()
                .gap(theme.space.xs)
                .accessible(nav_a11y)
                .children(children)
                .build(arena),
            StepsOrientation::Vertical => div()
                .col()
                .w_full()
                .gap(2.0)
                .accessible(nav_a11y)
                .children(children)
                .build(arena),
        }
    }
}
