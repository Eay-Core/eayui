//! Reusable `KanbanBoard` GPU productivity component with WIP limits, priority
//! badges, progress bars, assignee chips, and column transition actions.

use crate::{Badge, BadgeTone, Button, ButtonSize, ButtonVariant, ProgressBar, Separator};
use eayui_core::{
    Action, ActionId, EayTheme, NodeId, UiArena, div, text, text_medium, text_semibold,
};

/// Priority level for a [`KanbanCard`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum KanbanPriority {
    /// Low priority task.
    Low,
    /// Standard priority task.
    #[default]
    Medium,
    /// High priority task.
    High,
    /// Urgent blocker task.
    Urgent,
}

impl KanbanPriority {
    /// Display badge text for this priority level.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Low => "Low",
            Self::Medium => "Med",
            Self::High => "High",
            Self::Urgent => "Urgent",
        }
    }

    /// Semantic badge tone for this priority level.
    #[must_use]
    pub const fn tone(self) -> BadgeTone {
        match self {
            Self::Low => BadgeTone::Neutral,
            Self::Medium => BadgeTone::Accent,
            Self::High => BadgeTone::Warning,
            Self::Urgent => BadgeTone::Danger,
        }
    }
}

/// Single task card inside a [`KanbanColumn`].
#[derive(Debug, Clone, Copy)]
pub struct KanbanCard<'a> {
    /// Task headline.
    pub title: &'a str,
    /// Short category or tag label (e.g. `"GPU"`, `"WASM"`).
    pub tag: &'a str,
    /// Assignee display name or initials.
    pub assignee: &'a str,
    /// Priority badge level.
    pub priority: KanbanPriority,
    /// Completion ratio in `[0.0, 1.0]`.
    pub progress: f32,
    /// Optional action to move card to the previous column.
    pub on_move_left: Option<ActionId>,
    /// Optional action to move card to the next column.
    pub on_move_right: Option<ActionId>,
    /// Stable identity for the move animation; defaults to a hash of
    /// title + tag + assignee.
    pub id: Option<u64>,
}

impl<'a> KanbanCard<'a> {
    /// Creates a new [`KanbanCard`].
    #[must_use]
    pub const fn new(title: &'a str, tag: &'a str, assignee: &'a str) -> Self {
        Self {
            title,
            tag,
            assignee,
            priority: KanbanPriority::Medium,
            progress: 0.0,
            on_move_left: None,
            on_move_right: None,
            id: None,
        }
    }

    /// Sets the card's priority badge.
    #[must_use]
    pub const fn priority(mut self, priority: KanbanPriority) -> Self {
        self.priority = priority;
        self
    }

    /// Sets completion progress in `[0.0, 1.0]`.
    #[must_use]
    pub const fn progress(mut self, progress: f32) -> Self {
        self.progress = progress;
        self
    }

    /// Sets a stable id so the card glides to its new slot when moved, even if
    /// another card has the same title, tag and assignee.
    #[must_use]
    pub const fn id(mut self, id: u64) -> Self {
        self.id = Some(id);
        self
    }

    /// Attaches move-left and move-right column transition actions.
    #[must_use]
    pub fn move_actions(
        mut self,
        left: Option<impl Into<eayui_core::Action>>,
        right: Option<impl Into<eayui_core::Action>>,
    ) -> Self {
        self.on_move_left = left.map(|a| a.into().id());
        self.on_move_right = right.map(|a| a.into().id());
        self
    }
}

/// Single column in a [`KanbanBoard`].
#[derive(Debug, Clone)]
pub struct KanbanColumn<'a> {
    /// Column title (e.g. `"Backlog"`, `"In Progress"`, `"Done"`).
    pub title: &'a str,
    /// Optional work-in-progress limit highlighted when exceeded.
    pub wip_limit: Option<usize>,
    /// Optional action to append a new card to this column.
    pub on_add: Option<ActionId>,
    /// Ordered cards belonging to this column.
    pub cards: Vec<KanbanCard<'a>>,
}

impl<'a> KanbanColumn<'a> {
    /// Creates a new [`KanbanColumn`] with `title` and `cards`.
    #[must_use]
    pub fn new(title: &'a str, cards: impl IntoIterator<Item = KanbanCard<'a>>) -> Self {
        Self {
            title,
            wip_limit: None,
            on_add: None,
            cards: cards.into_iter().collect(),
        }
    }

    /// Sets a WIP (Work-In-Progress) soft cap for this column.
    #[must_use]
    pub const fn wip_limit(mut self, limit: usize) -> Self {
        self.wip_limit = Some(limit);
        self
    }

    /// Attaches an `+ Add` button action in this column header.
    #[must_use]
    pub fn on_add(mut self, action: impl Into<Action>) -> Self {
        self.on_add = Some(action.into().id());
        self
    }
}

/// Multi-column reusable GPU Kanban board widget.
#[derive(Debug, Clone)]
pub struct KanbanBoard<'a> {
    columns: Vec<KanbanColumn<'a>>,
    compact: bool,
}

impl<'a> KanbanBoard<'a> {
    /// Creates a new [`KanbanBoard`] from `columns`.
    #[must_use]
    pub fn new(columns: impl IntoIterator<Item = KanbanColumn<'a>>) -> Self {
        Self {
            columns: columns.into_iter().collect(),
            compact: false,
        }
    }

    /// Enables tighter padding for dense dashboard layouts.
    #[must_use]
    pub const fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// Builds the multi-column GPU Kanban board tree.
    #[must_use]
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let pad = if self.compact { 8.0 } else { 12.0 };
        let gap = if self.compact { 6.0 } else { 10.0 };

        let mut col_nodes = Vec::with_capacity(self.columns.len());
        for col in self.columns {
            let count = col.cards.len();
            let over_wip = col.wip_limit.is_some_and(|lim| count > lim);
            let count_lbl = match col.wip_limit {
                Some(lim) => format!("{count}/{lim}"),
                None => format!("{count}"),
            };

            let mut hdr_left = vec![
                text_semibold(arena, col.title, c.text, theme.type_scale.small),
                Badge::new(count_lbl)
                    .tone(if over_wip {
                        BadgeTone::Danger
                    } else {
                        BadgeTone::Neutral
                    })
                    .build(arena, theme),
            ];
            if over_wip {
                hdr_left.push(
                    Badge::new("WIP")
                        .tone(BadgeTone::Warning)
                        .build(arena, theme),
                );
            }

            let mut hdr_items = vec![
                div()
                    .row()
                    .items_center()
                    .gap(6.0)
                    .children(hdr_left)
                    .build(arena),
            ];
            if let Some(add_act) = col.on_add {
                hdr_items.push(
                    Button::new("+")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Xs)
                        .on_click(Action::from_id(add_act))
                        .build(arena, theme),
                );
            }
            let col_hdr = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .children(hdr_items)
                .build(arena);

            let mut card_nodes = Vec::with_capacity(col.cards.len().max(1));
            if col.cards.is_empty() {
                card_nodes.push(
                    div()
                        .row()
                        .w_full()
                        .items_center()
                        .justify_center()
                        .py(20.0)
                        .border(1.0, c.border)
                        .rounded(theme.radius.md)
                        .child(text(arena, "No cards", c.text_muted, 11.5))
                        .build(arena),
                );
            } else {
                for card in col.cards {
                    // Cards glide to their new column/slot when moved (FLIP).
                    let card_key =
                        card.id
                            .map(|id| id ^ 0x4B41_4E42_0000_0000)
                            .unwrap_or_else(|| {
                                use std::hash::{DefaultHasher, Hash, Hasher};
                                let mut h = DefaultHasher::new();
                                ("kanban", card.title, card.tag, card.assignee).hash(&mut h);
                                h.finish()
                            });
                    let top_badges = div()
                        .row()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .gap(4.0)
                        .children([
                            Badge::new(card.tag)
                                .tone(BadgeTone::Neutral)
                                .build(arena, theme),
                            Badge::new(card.priority.label())
                                .tone(card.priority.tone())
                                .build(arena, theme),
                        ])
                        .build(arena);

                    let title_node = text_medium(arena, card.title, c.text, theme.type_scale.small);
                    let prog =
                        ProgressBar::new(140.0, card.progress.clamp(0.0, 1.0)).build(arena, theme);

                    let mut nav_btns = Vec::new();
                    if let Some(left_act) = card.on_move_left {
                        nav_btns.push(
                            Button::new("‹")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Xs)
                                .on_click(Action::from_id(left_act))
                                .build(arena, theme),
                        );
                    }
                    if let Some(right_act) = card.on_move_right {
                        nav_btns.push(
                            Button::new("›")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Xs)
                                .on_click(Action::from_id(right_act))
                                .build(arena, theme),
                        );
                    }

                    let card_foot = div()
                        .row()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .children([
                            text(arena, card.assignee, c.text_muted, 11.0),
                            div().row().gap(2.0).children(nav_btns).build(arena),
                        ])
                        .build(arena);

                    card_nodes.push(
                        div()
                            .col()
                            .w_full()
                            .gap(6.0)
                            .p(pad)
                            .bg(c.surface)
                            .border(1.0, c.border)
                            .hover_bg(c.elevated)
                            .rounded(theme.radius.md)
                            .layout_key(card_key)
                            .children([top_badges, title_node, prog, card_foot])
                            .build(arena),
                    );
                }
            }

            col_nodes.push(
                div()
                    .col()
                    .grow(1.0)
                    .basis_0()
                    .min_w(200.0)
                    .gap(gap)
                    .p(pad)
                    .bg(c.canvas)
                    .border(1.0, if over_wip { c.danger } else { c.border })
                    .rounded(theme.radius.lg)
                    .children([col_hdr, Separator::horizontal().build(arena, theme)])
                    .children(card_nodes)
                    .build(arena),
            );
        }

        div()
            .row()
            .wrap()
            .w_full()
            .items_start()
            .gap(gap)
            .children(col_nodes)
            .build(arena)
    }
}
