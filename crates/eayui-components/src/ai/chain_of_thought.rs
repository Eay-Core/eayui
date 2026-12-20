//! [`ChainOfThought`]: a summary row that expands into the steps an agent took.

use std::borrow::Cow;
use std::f32::consts::TAU;

use eayui_core::{Action, ActionId, Easing, EayTheme, NodeId, Rgba, UiArena, div, text};

use crate::{Badge, BadgeTone, Icon, IconKind, Spinner};

const RAIL_W: f32 = 16.0;
const LINE_W: f32 = 1.0;

/// Status of one [`ChainStep`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChainStepStatus {
    /// Finished successfully.
    #[default]
    Done,
    /// Still running.
    Running,
    /// Failed.
    Error,
    /// Not started.
    Pending,
}

/// One line inside an open [`ChainOfThought`].
#[derive(Debug, Clone)]
pub struct ChainStep<'a> {
    label: Cow<'a, str>,
    status: ChainStepStatus,
    open: bool,
    on_toggle: Option<ActionId>,
    content: Option<NodeId>,
    badges: Vec<Cow<'a, str>>,
}

impl<'a> ChainStep<'a> {
    /// Creates a completed step titled `label`.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            label: label.into(),
            status: ChainStepStatus::Done,
            open: false,
            on_toggle: None,
            content: None,
            badges: Vec::new(),
        }
    }

    /// Sets the step status.
    #[must_use]
    pub fn status(mut self, status: ChainStepStatus) -> Self {
        self.status = status;
        self
    }

    /// Whether nested `content` is visible.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Dispatched when the step row is clicked (only when it has detail).
    #[must_use]
    pub fn on_toggle(mut self, action: impl Into<Action>) -> Self {
        self.on_toggle = Some(action.into().id());
        self
    }

    /// Nested detail under the step (code, prose).
    #[must_use]
    pub fn content(mut self, node: NodeId) -> Self {
        self.content = Some(node);
        self
    }

    /// Adds a search-result hostname badge under the step.
    #[must_use]
    pub fn badge(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.badges.push(label.into());
        self
    }
}

/// Colour overrides for [`ChainOfThought`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ChainOfThoughtStyle {
    /// Summary label colour.
    pub summary_fg: Option<Rgba>,
    /// Step label colour.
    pub step_fg: Option<Rgba>,
    /// Icon colour.
    pub icon: Option<Rgba>,
    /// Vertical connector colour.
    pub rail: Option<Rgba>,
}

/// Concrete colours for [`ChainOfThought`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedChainOfThoughtStyle {
    /// Summary label colour.
    pub summary_fg: Rgba,
    /// Step label colour.
    pub step_fg: Rgba,
    /// Icon colour.
    pub icon: Rgba,
    /// Vertical connector colour.
    pub rail: Rgba,
}

/// Resolves [`ChainOfThoughtStyle`] against `theme`.
#[must_use]
pub fn resolve_chain_of_thought_style(
    theme: &EayTheme,
    overrides: ChainOfThoughtStyle,
) -> ResolvedChainOfThoughtStyle {
    let c = &theme.colors;
    ResolvedChainOfThoughtStyle {
        summary_fg: overrides.summary_fg.unwrap_or(c.text),
        step_fg: overrides.step_fg.unwrap_or(c.text_secondary),
        icon: overrides.icon.unwrap_or(c.text_muted),
        rail: overrides.rail.unwrap_or(c.border),
    }
}

/// A collapsible research summary and its steps.
#[derive(Debug, Clone)]
pub struct ChainOfThought<'a> {
    summary: Cow<'a, str>,
    status: Option<ChainStepStatus>,
    open: bool,
    anim_id: Option<u64>,
    on_toggle: Option<ActionId>,
    steps: Vec<ChainStep<'a>>,
    style: ChainOfThoughtStyle,
}

impl<'a> ChainOfThought<'a> {
    /// Creates a chain whose summary reads `summary` (for example "Researched in 3 steps").
    #[must_use]
    pub fn new(summary: impl Into<Cow<'a, str>>) -> Self {
        Self {
            summary: summary.into(),
            status: None,
            open: true,
            anim_id: None,
            on_toggle: None,
            steps: Vec::new(),
            style: ChainOfThoughtStyle::default(),
        }
    }

    /// Explicitly sets the summary status (otherwise derived from its steps).
    #[must_use]
    pub fn status(mut self, status: ChainStepStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Sets a custom animation key (change it to replay step entrance animations).
    #[must_use]
    pub fn id(mut self, id: u64) -> Self {
        self.anim_id = Some(id);
        self
    }

    /// Sets whether the steps are visible.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Dispatched when the summary row is clicked.
    #[must_use]
    pub fn on_toggle(mut self, action: impl Into<Action>) -> Self {
        self.on_toggle = Some(action.into().id());
        self
    }

    /// Appends a step shown while the summary is open.
    #[must_use]
    pub fn step(mut self, step: ChainStep<'a>) -> Self {
        self.steps.push(step);
        self
    }

    /// Applies colour overrides.
    #[must_use]
    pub fn style(mut self, style: ChainOfThoughtStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the summary and spring-animated steps.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_chain_of_thought_style(theme, self.style);
        let anim_key = 0xC07_0000_0000_0000 ^ self.anim_id.unwrap_or(self.on_toggle.unwrap_or(0));
        let summary_status = self.status.unwrap_or_else(|| {
            if self
                .steps
                .iter()
                .any(|st| st.status == ChainStepStatus::Running)
            {
                ChainStepStatus::Running
            } else if self
                .steps
                .iter()
                .any(|st| st.status == ChainStepStatus::Error)
            {
                ChainStepStatus::Error
            } else {
                ChainStepStatus::Done
            }
        });
        let summary = summary_row(
            arena,
            theme,
            &s,
            &self.summary,
            summary_status,
            self.open,
            self.on_toggle,
        );

        let mut rows = vec![summary];
        let steps = self.steps;
        if let Some(body) = arena.collapsible_box(anim_key, self.open, |arena| {
            let last = steps.len().saturating_sub(1);
            let step_nodes: Vec<NodeId> = steps
                .into_iter()
                .enumerate()
                .map(|(i, step)| {
                    step_row(
                        arena,
                        theme,
                        &s,
                        step,
                        i == last,
                        anim_key ^ (i as u64 + 1),
                        anim_key ^ 0x57E9_0000 ^ (i as u64 + 1),
                    )
                })
                .collect();
            div().col().w_full().children(step_nodes).build(arena)
        }) {
            rows.push(body);
        }

        div()
            .col()
            .w_full()
            .gap(theme.space.xs)
            .children(rows)
            .build(arena)
    }
}

fn status_glyph(
    arena: &mut UiArena,
    theme: &EayTheme,
    s: &ResolvedChainOfThoughtStyle,
    status: ChainStepStatus,
    size: f32,
) -> NodeId {
    match status {
        ChainStepStatus::Running => Spinner::new().size(size).build(arena, theme),
        ChainStepStatus::Done => Icon::new(IconKind::Check)
            .size(size)
            .color(s.icon)
            .build(arena, theme),
        ChainStepStatus::Error => Icon::new(IconKind::AlertTriangle)
            .size(size)
            .color(theme.colors.danger)
            .build(arena, theme),
        ChainStepStatus::Pending => Icon::new(IconKind::Minus)
            .size(size)
            .color(theme.colors.text_muted)
            .build(arena, theme),
    }
}

fn running_pulse(arena: &mut UiArena) -> f32 {
    let phase = arena.loop_phase(1.4);
    0.55 + 0.45 * (0.5 + 0.5 * (phase * TAU).sin())
}

fn summary_row(
    arena: &mut UiArena,
    theme: &EayTheme,
    s: &ResolvedChainOfThoughtStyle,
    summary: &str,
    status: ChainStepStatus,
    open: bool,
    on_toggle: Option<ActionId>,
) -> NodeId {
    let chevron = if open {
        IconKind::ChevronDown
    } else {
        IconKind::ChevronRight
    };
    let fg = if status == ChainStepStatus::Running {
        s.summary_fg.with_alpha(running_pulse(arena))
    } else if status == ChainStepStatus::Error {
        theme.colors.danger
    } else {
        s.summary_fg
    };
    let mut row = div()
        .row()
        .w_full()
        .items_center()
        .gap(theme.space.sm)
        .py(theme.space.xs)
        .rounded(theme.radius.md)
        .hover_bg(theme.colors.hover)
        .children([
            status_glyph(arena, theme, s, status, 14.0),
            text(arena, summary, fg, theme.type_scale.small),
            div().grow(1.0).build(arena),
            Icon::new(chevron)
                .size(12.0)
                .color(s.icon)
                .build(arena, theme),
        ]);
    if let Some(action) = on_toggle {
        row = row.on_click(Action::from_id(action));
    }
    row.build(arena)
}

fn step_row(
    arena: &mut UiArena,
    theme: &EayTheme,
    s: &ResolvedChainOfThoughtStyle,
    step: ChainStep<'_>,
    is_last: bool,
    content_key: u64,
    enter_key: u64,
) -> NodeId {
    let has_detail = step.content.is_some() || !step.badges.is_empty();
    let chevron = match (has_detail, step.open) {
        (false, _) => None,
        (true, true) => Some(IconKind::ChevronDown),
        (true, false) => Some(IconKind::ChevronRight),
    };

    let enter = arena.animate_tween_from(enter_key, 0.0, 1.0, 0.24, Easing::EaseOut);
    let label_fg = match step.status {
        ChainStepStatus::Running => s.summary_fg.with_alpha(running_pulse(arena)),
        ChainStepStatus::Error => theme.colors.danger,
        ChainStepStatus::Pending => theme.colors.text_muted,
        ChainStepStatus::Done => s.step_fg,
    };

    let mut title_kids = vec![
        text(arena, step.label, label_fg, theme.type_scale.small),
        div().grow(1.0).build(arena),
    ];
    if let Some(kind) = chevron {
        title_kids.push(Icon::new(kind).size(12.0).color(s.icon).build(arena, theme));
    }
    let mut title = div()
        .row()
        .w_full()
        .items_center()
        .gap(theme.space.sm)
        .py(theme.space.xs)
        .rounded(theme.radius.sm)
        .hover_bg(theme.colors.hover)
        .children(title_kids);
    if has_detail && let Some(action) = step.on_toggle {
        title = title.on_click(Action::from_id(action));
    }
    let title = title.build(arena);

    let open = step.open && has_detail;
    let content = step.content;
    let badges = step.badges;
    let mut body_col = vec![title];
    if let Some(panel) = arena.collapsible_box(content_key, open, |arena| {
        let mut kids = Vec::new();
        if !badges.is_empty() {
            let nodes: Vec<NodeId> = badges
                .into_iter()
                .map(|label| {
                    Badge::new(label)
                        .tone(BadgeTone::Neutral)
                        .build(arena, theme)
                })
                .collect();
            kids.push(
                div()
                    .row()
                    .wrap()
                    .gap(theme.space.xs)
                    .children(nodes)
                    .build(arena),
            );
        }
        if let Some(node) = content {
            kids.push(node);
        }
        div()
            .col()
            .w_full()
            .gap(theme.space.xs)
            .px(theme.space.sm)
            .py(theme.space.xs)
            .children(kids)
            .build(arena)
    }) {
        body_col.push(panel);
    }
    let body = div()
        .col()
        .grow(1.0)
        .min_w(0.0)
        .children(body_col)
        .build(arena);

    let connector = if is_last {
        div().w(LINE_W).h(theme.space.xs).build(arena)
    } else {
        div()
            .w(LINE_W)
            .grow(1.0)
            .min_h(theme.space.lg)
            .bg(s.rail)
            .build(arena)
    };
    let rail = div()
        .col()
        .w(RAIL_W)
        .shrink_0()
        .items_center()
        .children([
            div()
                .w(RAIL_W)
                .h(RAIL_W)
                .items_center()
                .justify_center()
                .child(status_glyph(arena, theme, s, step.status, 12.0))
                .build(arena),
            connector,
        ])
        .build(arena);

    div()
        .row()
        .w_full()
        .items_stretch()
        .gap(theme.space.sm)
        .opacity(enter)
        .translate(0.0, (1.0 - enter) * 6.0)
        .children([rail, body])
        .build(arena)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_should_use_theme_text_without_overrides() {
        let theme = EayTheme::dark();
        let s = resolve_chain_of_thought_style(&theme, ChainOfThoughtStyle::default());
        assert_eq!(s.summary_fg, theme.colors.text);
        assert_eq!(s.step_fg, theme.colors.text_secondary);
    }

    #[test]
    fn closed_chain_should_hide_steps_and_keep_the_summary_click() {
        let mut arena = UiArena::default();
        let theme = EayTheme::dark();
        let open = ChainOfThought::new("Researched in 3 steps")
            .on_toggle(Action::from_id(4))
            .step(ChainStep::new("Read the build log"))
            .step(ChainStep::new("Searched the code").badge("github.com"))
            .build(&mut arena, &theme);
        assert_eq!(arena.nodes[open].children.len(), 2);
        let mut arena = UiArena::default();
        let closed = ChainOfThought::new("Researched in 3 steps")
            .open(false)
            .on_toggle(Action::from_id(5))
            .step(ChainStep::new("Read the build log"))
            .build(&mut arena, &theme);
        assert_eq!(arena.nodes[closed].children.len(), 1);
        let summary = arena.nodes[closed].children[0];
        assert_eq!(arena.nodes[summary].on_click, Some(5));
    }
}
