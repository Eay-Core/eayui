//! Composable shadcn Base-Nova presentation sub-components for [`crate::Questionnaire`]:
//! progress track, title, description, choices container, and selectable choice cards.

use std::borrow::Cow;

use eayui_core::{
    Action, ActionId, EayTheme, NodeId, UiArena, div, text, text_medium, text_semibold,
};

use crate::{BORDER_W, Icon, IconKind, Kbd};

/// Keyboard shortcut display mode for [`QuestionnaireChoice`] items.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum QuestionnaireShortcutKind {
    /// Numeric shortcuts (`1`, `2`, `3`, ...).
    #[default]
    Numbers,
    /// Alphabetic shortcuts (`A`, `B`, `C`, ...).
    Letters,
}

impl QuestionnaireShortcutKind {
    /// Formats the 0-based `index` into a short keycap label (`"1"` or `"A"`).
    #[must_use]
    pub fn label_for(self, index: usize) -> String {
        match self {
            Self::Numbers => (index + 1).to_string(),
            Self::Letters => {
                let offset = (index % 26) as u8;
                char::from(b'A' + offset).to_string()
            }
        }
    }
}

/// Animated linear progress indicator for multi-step questionnaires.
#[derive(Debug, Clone)]
pub struct QuestionnaireProgress {
    current: usize,
    total: usize,
    show_label: bool,
    anim_id: Option<u64>,
    width: Option<f32>,
}

impl QuestionnaireProgress {
    /// Creates a progress bar for `current` (0-based step index) out of `total` steps.
    #[must_use]
    pub fn new(current: usize, total: usize) -> Self {
        Self {
            current,
            total: total.max(1),
            show_label: true,
            anim_id: None,
            width: None,
        }
    }

    /// Toggles the compact `"Step X of Y"` counter caption above the bar (default `true`).
    #[must_use]
    pub fn show_label(mut self, show: bool) -> Self {
        self.show_label = show;
        self
    }

    /// Enables smooth 120 FPS GPU spring fill transitions keyed by `anim_id`.
    #[must_use]
    pub fn anim_id(mut self, anim_id: u64) -> Self {
        self.anim_id = Some(anim_id);
        self
    }

    /// Overrides the track width in logical pixels (defaults to full width).
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(80.0));
        self
    }

    /// Emits the progress indicator into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let step_num = (self.current + 1).min(self.total);
        let target_ratio = (step_num as f32 / self.total as f32).clamp(0.0, 1.0);
        let ratio = if let Some(key) = self.anim_id {
            arena
                .animate_spring(0x5150_5247_0000_0000 ^ key, target_ratio)
                .clamp(0.02, 1.0)
        } else {
            target_ratio
        };

        let track_w = self.width.unwrap_or(360.0);
        let fill_w = (track_w * ratio).clamp(8.0, track_w);
        let fill = div()
            .w(fill_w)
            .h(5.0)
            .bg(c.accent)
            .rounded(theme.radius.full)
            .build(arena);
        let mut track = div()
            .row()
            .h(5.0)
            .bg(c.elevated)
            .rounded(theme.radius.full)
            .child(fill);
        track = if let Some(w) = self.width {
            track.w(w)
        } else {
            track.w_full()
        };
        let track_node = track.build(arena);

        if !self.show_label {
            return track_node;
        }

        let pct = (target_ratio * 100.0).round() as u32;
        let left = text(
            arena,
            format!("Step {step_num} of {}", self.total),
            c.text_muted,
            theme.type_scale.caption,
        );
        let right = text_medium(
            arena,
            format!("{pct}%"),
            c.text_secondary,
            theme.type_scale.caption,
        );
        let header = div()
            .row()
            .w_full()
            .justify_between()
            .items_center()
            .children([left, right])
            .build(arena);

        div()
            .col()
            .w_full()
            .gap(6.0)
            .children([header, track_node])
            .build(arena)
    }
}

/// Primary question heading inside a [`crate::QuestionnaireItem`].
#[derive(Debug, Clone)]
pub struct QuestionnaireTitle<'a> {
    label: Cow<'a, str>,
}

impl<'a> QuestionnaireTitle<'a> {
    /// Creates a [`QuestionnaireTitle`] displaying `label`.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            label: label.into(),
        }
    }

    /// Emits the title text into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        text_semibold(
            arena,
            self.label,
            theme.colors.text,
            theme.type_scale.heading,
        )
    }
}

/// Supporting prompt explanation below [`QuestionnaireTitle`].
#[derive(Debug, Clone)]
pub struct QuestionnaireDescription<'a> {
    content: Cow<'a, str>,
}

impl<'a> QuestionnaireDescription<'a> {
    /// Creates a [`QuestionnaireDescription`] displaying `content`.
    #[must_use]
    pub fn new(content: impl Into<Cow<'a, str>>) -> Self {
        Self {
            content: content.into(),
        }
    }

    /// Emits the description text into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        text(
            arena,
            self.content,
            theme.colors.text_muted,
            theme.type_scale.small,
        )
    }
}

/// Vertical list container for [`QuestionnaireChoice`] options.
#[derive(Debug, Clone)]
pub struct QuestionnaireChoices {
    choices: Vec<NodeId>,
    gap: f32,
}

impl QuestionnaireChoices {
    /// Creates a choices container from pre-built choice nodes.
    #[must_use]
    pub fn new(choices: impl IntoIterator<Item = NodeId>) -> Self {
        Self {
            choices: choices.into_iter().collect(),
            gap: 8.0,
        }
    }

    /// Overrides the vertical spacing between choices (default `8.0`).
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.0);
        self
    }

    /// Emits the choices column into `arena`.
    pub fn build(self, arena: &mut UiArena) -> NodeId {
        div()
            .col()
            .w_full()
            .gap(self.gap)
            .children(self.choices)
            .build(arena)
    }
}

/// Selectable option card inside [`QuestionnaireChoices`].
///
/// Renders either a radio ring (single-choice) or a checkbox square (multiple-choice),
/// title, optional muted description, and an optional keyboard shortcut [`Kbd`] keycap.
#[derive(Debug, Clone)]
pub struct QuestionnaireChoice<'a> {
    title: Cow<'a, str>,
    description: Option<Cow<'a, str>>,
    selected: bool,
    multiple: bool,
    disabled: bool,
    shortcut: Option<Cow<'a, str>>,
    on_click: ActionId,
}

impl<'a> QuestionnaireChoice<'a> {
    /// Creates a [`QuestionnaireChoice`] option card.
    #[must_use]
    pub fn new(
        title: impl Into<Cow<'a, str>>,
        selected: bool,
        on_click: impl Into<Action>,
    ) -> Self {
        Self {
            title: title.into(),
            description: None,
            selected,
            multiple: false,
            disabled: false,
            shortcut: None,
            on_click: on_click.into().id(),
        }
    }

    /// Adds a supporting description line beneath the option title.
    #[must_use]
    pub fn description(mut self, description: impl Into<Cow<'a, str>>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Switches indicator style from single-choice radio to multi-select checkbox.
    #[must_use]
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// Disables pointer interaction and dims the option card.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Displays a keyboard shortcut [`Kbd`] badge on the trailing edge (e.g. `"1"` or `"A"`).
    #[must_use]
    pub fn shortcut(mut self, shortcut: impl Into<Cow<'a, str>>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Emits the choice card into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let indicator = if self.multiple {
            let mut sq = div()
                .row()
                .w(16.0)
                .h(16.0)
                .shrink_0()
                .items_center()
                .justify_center()
                .rounded(theme.radius.sm)
                .border(
                    BORDER_W,
                    if self.selected {
                        c.accent
                    } else {
                        c.border_strong
                    },
                );
            if self.selected {
                let chk = Icon::new(IconKind::Check)
                    .size(11.0)
                    .color(c.on_accent)
                    .build(arena, theme);
                sq = sq.bg(c.accent).child(chk);
            } else {
                sq = sq.bg(c.surface);
            }
            sq.build(arena)
        } else {
            let mut ring = div()
                .row()
                .w(16.0)
                .h(16.0)
                .shrink_0()
                .items_center()
                .justify_center()
                .rounded(theme.radius.full)
                .border(
                    BORDER_W,
                    if self.selected {
                        c.accent
                    } else {
                        c.border_strong
                    },
                );
            if self.selected {
                let dot = div()
                    .w(7.0)
                    .h(7.0)
                    .bg(c.on_accent)
                    .rounded(theme.radius.full)
                    .build(arena);
                ring = ring.bg(c.accent).child(dot);
            } else {
                ring = ring.bg(c.surface);
            }
            ring.build(arena)
        };

        let title_fg = if self.disabled { c.text_muted } else { c.text };
        let a11y_title = self.title.into_owned();
        let title_node = text_medium(arena, &a11y_title, title_fg, theme.type_scale.body);
        let mut copy_nodes = vec![title_node];
        if let Some(desc) = self.description {
            copy_nodes.push(text(arena, desc, c.text_muted, theme.type_scale.caption));
        }
        let copy_col = div()
            .col()
            .grow(1.0)
            .min_w(0.0)
            .gap(2.0)
            .children(copy_nodes)
            .build(arena);

        let mut row_parts = vec![indicator, copy_col];
        if let Some(sc) = self.shortcut {
            row_parts.push(Kbd::new(sc).build(arena, theme));
        }

        let border_col = if self.selected { c.accent } else { c.border };
        let bg_col = if self.selected {
            c.accent.with_alpha(0.09)
        } else {
            c.surface
        };

        let mut card = div()
            .row()
            .w_full()
            .items_center()
            .gap(12.0)
            .px(14.0)
            .py(11.0)
            .bg(bg_col)
            .border(BORDER_W, border_col)
            .rounded(theme.radius.lg)
            .children(row_parts);

        if self.disabled {
            card = card.opacity(0.5);
        } else {
            if !self.selected {
                card = card.hover_bg(c.hover);
            }
            card = card.on_click(Action::from_id(self.on_click));
        }
        let a11y = if self.multiple {
            eayui_core::Accessible::new(eayui_core::AccessRole::CheckBox, a11y_title)
                .checked(self.selected)
                .disabled(self.disabled)
        } else {
            eayui_core::Accessible::new(eayui_core::AccessRole::RadioButton, a11y_title)
                .selected(self.selected)
                .disabled(self.disabled)
        };
        card.accessible(a11y).build(arena)
    }
}
