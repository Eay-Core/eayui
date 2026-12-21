//! Interactive multi-step [`SpotlightTour`] onboarding walkthrough and coachmark card.

use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, CursorStyle, EayTheme, NodeId, Rgba, UiArena, div,
    text, text_medium, text_semibold,
};
use eayui_icons::{Icon, IconKind};

/// Single step displayed inside [`SpotlightTour`].
#[derive(Debug, Clone)]
pub struct TourStep<'a> {
    /// Step title heading.
    pub title: Cow<'a, str>,
    /// Concise guidance paragraph.
    pub body: Cow<'a, str>,
    /// Optional UI target anchor label highlighted by this step.
    pub target_label: Option<Cow<'a, str>>,
    /// Optional leading icon for the step.
    pub icon: Option<IconKind>,
    /// Optional short tag badge (e.g. `"New"`, `"Tip"`).
    pub badge: Option<Cow<'a, str>>,
}

impl<'a> TourStep<'a> {
    /// Creates a new onboarding tour step.
    #[must_use]
    pub fn new(title: impl Into<Cow<'a, str>>, body: impl Into<Cow<'a, str>>) -> Self {
        Self {
            title: title.into(),
            body: body.into(),
            target_label: None,
            icon: None,
            badge: None,
        }
    }

    /// Annotates which target element this step points to.
    #[must_use]
    pub fn target_label(mut self, target: impl Into<Cow<'a, str>>) -> Self {
        self.target_label = Some(target.into());
        self
    }

    /// Sets an optional leading icon.
    #[must_use]
    pub fn icon(mut self, icon: IconKind) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets an optional badge label.
    #[must_use]
    pub fn badge(mut self, badge: impl Into<Cow<'a, str>>) -> Self {
        self.badge = Some(badge.into());
        self
    }
}

/// Optional style overrides for [`SpotlightTour`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SpotlightTourStyle {
    /// Override card background colour.
    pub bg: Option<Rgba>,
    /// Override border colour.
    pub border: Option<Rgba>,
    /// Override accent progress/CTA colour.
    pub accent: Option<Rgba>,
    /// Override corner radius.
    pub radius: Option<f32>,
}

/// Resolved colours and geometry for [`SpotlightTour`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedSpotlightTourStyle {
    /// Card surface background.
    pub bg: Rgba,
    /// Subtle nested pill background.
    pub subtle_bg: Rgba,
    /// Card border colour.
    pub border: Rgba,
    /// Primary accent fill.
    pub accent: Rgba,
    /// Foreground on accent fill.
    pub on_accent: Rgba,
    /// Success completion accent.
    pub success: Rgba,
    /// Primary text colour.
    pub text: Rgba,
    /// Muted body text colour.
    pub text_muted: Rgba,
    /// Card corner radius.
    pub radius: f32,
}

/// Pure style resolution for [`SpotlightTour`] using [`EayTheme`] tokens.
#[must_use]
pub fn resolve_spotlight_tour_style(
    theme: &EayTheme,
    overrides: SpotlightTourStyle,
) -> ResolvedSpotlightTourStyle {
    ResolvedSpotlightTourStyle {
        bg: overrides.bg.unwrap_or(theme.colors.elevated),
        subtle_bg: theme.colors.surface,
        border: overrides.border.unwrap_or(theme.colors.border),
        accent: overrides.accent.unwrap_or(theme.colors.accent),
        on_accent: theme.colors.on_accent,
        success: theme.colors.success,
        text: theme.colors.text,
        text_muted: theme.colors.text_muted,
        radius: overrides.radius.unwrap_or(theme.radius.lg),
    }
}

/// Multi-step onboarding coachmark card with progress indicator, target callout, and step navigation.
pub struct SpotlightTour<'a> {
    steps: &'a [TourStep<'a>],
    current: usize,
    width: f32,
    show_progress_bar: bool,
    completed: bool,
    on_prev: Option<ActionId>,
    on_next: Option<ActionId>,
    on_skip: Option<ActionId>,
    on_step_base: Option<ActionId>,
    on_restart: Option<ActionId>,
    style: SpotlightTourStyle,
}

impl<'a> SpotlightTour<'a> {
    /// Creates a [`SpotlightTour`] over `steps`.
    #[must_use]
    pub fn new(steps: &'a [TourStep<'a>]) -> Self {
        Self {
            steps,
            current: 0,
            width: 390.0,
            show_progress_bar: true,
            completed: false,
            on_prev: None,
            on_next: None,
            on_skip: None,
            on_step_base: None,
            on_restart: None,
            style: SpotlightTourStyle::default(),
        }
    }

    /// Sets the active 0-based step index.
    #[must_use]
    pub fn current(mut self, index: usize) -> Self {
        self.current = index;
        self
    }

    /// Sets the coachmark card width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(260.0);
        self
    }

    /// Shows or hides the top linear progress bar.
    #[must_use]
    pub fn show_progress_bar(mut self, show: bool) -> Self {
        self.show_progress_bar = show;
        self
    }

    /// Renders the completed walkthrough summary card with a restart action.
    #[must_use]
    pub fn completed(mut self, completed: bool) -> Self {
        self.completed = completed;
        self
    }

    /// Wires Back, Next/Finish, and Skip buttons.
    #[must_use]
    pub fn on_nav(
        mut self,
        prev: impl Into<Action>,
        next: impl Into<Action>,
        skip: impl Into<Action>,
    ) -> Self {
        self.on_prev = Some(prev.into().id());
        self.on_next = Some(next.into().id());
        self.on_skip = Some(skip.into().id());
        self
    }

    /// Dispatches `base + idx` when a progress dot is clicked.
    #[must_use]
    pub fn on_step<M: eayui_core::Message>(mut self, make: impl Fn(usize) -> M + 'static) -> Self {
        self.on_step_base = Some(eayui_core::indexed(make));
        self
    }

    /// Action dispatched by the `"Restart tour"` button in completed state.
    #[must_use]
    pub fn on_restart(mut self, action: impl Into<Action>) -> Self {
        self.on_restart = Some(action.into().id());
        self
    }

    /// Applies style overrides.
    #[must_use]
    pub fn style(mut self, style: SpotlightTourStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the tour coachmark card into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_spotlight_tour_style(theme, self.style);
        let total = self.steps.len();
        if total == 0 || self.completed {
            return self.build_completed(arena, theme, &s);
        }

        let idx = self.current.min(total - 1);
        let step = &self.steps[idx];
        let progress = (idx + 1) as f32 / total as f32;
        let is_first = idx == 0;
        let is_last = idx + 1 == total;

        let mut card_kids = Vec::new();

        if self.show_progress_bar {
            let fill = div()
                .w(self.width * progress)
                .h(3.0)
                .bg(s.accent)
                .build(arena);
            card_kids.push(
                div()
                    .row()
                    .w_full()
                    .h(3.0)
                    .bg(s.border)
                    .child(fill)
                    .build(arena),
            );
        }

        let step_pill = div()
            .row()
            .px(theme.space.xs + 2.0)
            .py(2.0)
            .rounded(theme.radius.full)
            .bg(s.accent.with_alpha(0.14))
            .child(text_medium(
                arena,
                format!("Step {} of {total}", idx + 1),
                s.accent,
                theme.type_scale.caption,
            ))
            .build(arena);

        let mut top_right = Vec::new();
        if let Some(badge) = &step.badge {
            top_right.push(
                div()
                    .row()
                    .px(theme.space.xs + 2.0)
                    .py(2.0)
                    .rounded(theme.radius.sm)
                    .bg(s.subtle_bg)
                    .border(1.0, s.border)
                    .child(text_medium(
                        arena,
                        badge.as_ref(),
                        s.text_muted,
                        theme.type_scale.caption,
                    ))
                    .build(arena),
            );
        }
        if let Some(target) = &step.target_label {
            let focus_icon = Icon::new(IconKind::Focus)
                .size(12.0)
                .color(s.accent)
                .build(arena, theme);
            top_right.push(
                div()
                    .row()
                    .items_center()
                    .gap(4.0)
                    .px(theme.space.xs + 2.0)
                    .py(2.0)
                    .rounded(theme.radius.sm)
                    .bg(s.subtle_bg)
                    .border(1.0, s.border)
                    .children([
                        focus_icon,
                        text_medium(arena, target.as_ref(), s.text, theme.type_scale.caption),
                    ])
                    .build(arena),
            );
        }

        let top_bar = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(theme.space.xs)
            .children([
                step_pill,
                div()
                    .row()
                    .items_center()
                    .gap(theme.space.xs)
                    .children(top_right)
                    .build(arena),
            ])
            .build(arena);

        let mut title_row_kids = Vec::new();
        if let Some(kind) = step.icon {
            let icon_box = div()
                .row()
                .w(28.0)
                .h(28.0)
                .items_center()
                .justify_center()
                .rounded(theme.radius.sm)
                .bg(s.accent.with_alpha(0.14))
                .child(
                    Icon::new(kind)
                        .size(15.0)
                        .color(s.accent)
                        .build(arena, theme),
                )
                .build(arena);
            title_row_kids.push(icon_box);
        }
        title_row_kids.push(text_semibold(
            arena,
            step.title.as_ref(),
            s.text,
            theme.type_scale.body,
        ));
        let title_row = div()
            .row()
            .items_center()
            .gap(theme.space.xs)
            .children(title_row_kids)
            .build(arena);

        let body_text = text(
            arena,
            step.body.as_ref(),
            s.text_muted,
            theme.type_scale.small,
        );

        let mut dots = Vec::with_capacity(total);
        for i in 0..total {
            let active = i == idx;
            let dot_bg = match i.cmp(&idx) {
                std::cmp::Ordering::Equal => s.accent,
                std::cmp::Ordering::Less => s.accent.with_alpha(0.45),
                std::cmp::Ordering::Greater => s.border,
            };
            let mut dot = div()
                .w(if active { 18.0 } else { 7.0 })
                .h(7.0)
                .rounded(3.5)
                .bg(dot_bg);
            if let Some(base) = self.on_step_base {
                let acc =
                    Accessible::new(AccessRole::Button, format!("Step {}", i + 1)).current(active);
                dot = dot
                    .accessible(acc)
                    .on_click(Action::from_id(base + i as ActionId))
                    .cursor(CursorStyle::Pointer);
            }
            dots.push(dot.build(arena));
        }
        let dots_row = div()
            .row()
            .items_center()
            .gap(5.0)
            .children(dots)
            .build(arena);

        let skip_lbl = text_medium(arena, "Skip tour", s.text_muted, theme.type_scale.caption);
        let mut skip_btn = div()
            .row()
            .px(theme.space.xs)
            .py(4.0)
            .rounded(theme.radius.sm)
            .hover_bg(s.subtle_bg)
            .cursor(CursorStyle::Pointer)
            .accessible(Accessible::new(AccessRole::Button, "Skip tour"))
            .child(skip_lbl);
        if let Some(act) = self.on_skip {
            skip_btn = skip_btn.on_click(Action::from_id(act));
            arena.set_modal_dismiss(Action::from_id(act));
        }

        let mut nav_right = Vec::new();
        if !is_first {
            let mut back = div()
                .row()
                .items_center()
                .px(theme.space.sm)
                .py(6.0)
                .rounded(theme.radius.sm)
                .bg(s.subtle_bg)
                .border(1.0, s.border)
                .hover_bg(s.border.with_alpha(0.4))
                .cursor(CursorStyle::Pointer)
                .accessible(Accessible::new(AccessRole::Button, "Back"))
                .child(text_medium(arena, "Back", s.text, theme.type_scale.caption));
            if let Some(act) = self.on_prev {
                back = back.on_click(Action::from_id(act));
            }
            nav_right.push(back.build(arena));
        }

        let next_label = if is_last { "Finish" } else { "Next" };
        let mut next = div()
            .row()
            .items_center()
            .gap(4.0)
            .px(theme.space.sm + 2.0)
            .py(6.0)
            .rounded(theme.radius.sm)
            .bg(s.accent)
            .hover_bg(s.accent.with_alpha(0.88))
            .cursor(CursorStyle::Pointer)
            .accessible(Accessible::new(AccessRole::Button, next_label))
            .child(text_semibold(
                arena,
                next_label,
                s.on_accent,
                theme.type_scale.caption,
            ));
        if let Some(act) = self.on_next {
            next = next.on_click(Action::from_id(act));
        }
        nav_right.push(next.build(arena));

        let footer = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .pt(theme.space.xs)
            .children([
                skip_btn.build(arena),
                div()
                    .row()
                    .items_center()
                    .gap(theme.space.xs)
                    .children(nav_right)
                    .build(arena),
            ])
            .build(arena);

        let content = div()
            .col()
            .w_full()
            .p(theme.space.md)
            .gap(theme.space.sm)
            .children([top_bar, title_row, body_text, dots_row, footer])
            .build(arena);
        card_kids.push(content);

        div()
            .col()
            .w(self.width)
            .bg(s.bg)
            .border(1.0, s.border)
            .rounded(s.radius)
            .clip()
            .accessible(Accessible::new(AccessRole::Dialog, step.title.as_ref()).modal(true))
            .children(card_kids)
            .build(arena)
    }

    fn build_completed(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        s: &ResolvedSpotlightTourStyle,
    ) -> NodeId {
        let icon = Icon::new(IconKind::BadgeCheck)
            .size(18.0)
            .color(s.success)
            .build(arena, theme);
        let mut restart = div()
            .row()
            .items_center()
            .gap(4.0)
            .px(theme.space.sm)
            .py(6.0)
            .rounded(theme.radius.sm)
            .bg(s.subtle_bg)
            .border(1.0, s.border)
            .hover_bg(s.accent.with_alpha(0.14))
            .cursor(CursorStyle::Pointer)
            .accessible(Accessible::new(AccessRole::Button, "Restart tour"))
            .children([
                Icon::new(IconKind::RefreshCw)
                    .size(12.0)
                    .color(s.text)
                    .build(arena, theme),
                text_medium(arena, "Restart tour", s.text, theme.type_scale.caption),
            ]);
        if let Some(act) = self.on_restart {
            restart = restart.on_click(Action::from_id(act));
        }

        div()
            .row()
            .w(self.width)
            .items_center()
            .justify_between()
            .p(theme.space.md)
            .gap(theme.space.sm)
            .bg(s.bg)
            .border(1.0, s.border)
            .rounded(s.radius)
            .accessible(Accessible::new(AccessRole::Dialog, "Walkthrough complete").modal(true))
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(theme.space.sm)
                    .children([
                        icon,
                        div()
                            .col()
                            .gap(2.0)
                            .children([
                                text_semibold(
                                    arena,
                                    "Walkthrough complete",
                                    s.text,
                                    theme.type_scale.small,
                                ),
                                text(
                                    arena,
                                    "You are ready to explore the workspace.",
                                    s.text_muted,
                                    theme.type_scale.caption,
                                ),
                            ])
                            .build(arena),
                    ])
                    .build(arena),
                restart.build(arena),
            ])
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, PartialEq, Eq, Hash, Debug)]
    struct TestPick(usize);
    impl eayui_core::Message for TestPick {}

    #[test]
    fn resolve_spotlight_tour_style_uses_theme_tokens() {
        let theme = EayTheme::dark();
        let s = resolve_spotlight_tour_style(&theme, SpotlightTourStyle::default());
        assert_eq!(s.accent, theme.colors.accent);
        assert_eq!(s.bg, theme.colors.elevated);
    }

    #[test]
    fn spotlight_tour_builds_active_and_completed_states() {
        let theme = EayTheme::dark();
        let mut arena = UiArena::default();
        let steps = [
            TourStep::new("Welcome", "Start with the theme switcher.")
                .target_label("Header")
                .icon(IconKind::Sparkles)
                .badge("New"),
            TourStep::new("Keyboard", "Press Cmd+K anywhere."),
        ];
        let active = SpotlightTour::new(&steps)
            .current(0)
            .on_nav(Action::from_id(1), Action::from_id(2), Action::from_id(3))
            .on_step(TestPick)
            .build(&mut arena, &theme);
        let done = SpotlightTour::new(&steps)
            .completed(true)
            .on_restart(Action::from_id(4))
            .build(&mut arena, &theme);
        assert_eq!(arena.nodes[active].children.len(), 2);
        assert_eq!(arena.nodes[done].children.len(), 2);
    }
}
