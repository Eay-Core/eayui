//! Action controls, freeform input, and validation error sub-components for
//! [`crate::Questionnaire`].

use std::borrow::Cow;

use eayui_core::{Action, ActionId, EayTheme, NodeId, UiArena, div, text, text_medium};

use crate::{BORDER_W, Button, ButtonVariant, ControlSize, Icon, IconKind};

/// Freeform answer text input inside a [`crate::QuestionnaireItem`].
#[derive(Debug, Clone)]
pub struct QuestionnaireInput<'a> {
    value: Cow<'a, str>,
    placeholder: Cow<'a, str>,
    focused: bool,
    invalid: bool,
    on_click: ActionId,
}

impl<'a> QuestionnaireInput<'a> {
    /// Creates a [`QuestionnaireInput`] displaying `value`.
    #[must_use]
    pub fn new(value: impl Into<Cow<'a, str>>, on_click: impl Into<Action>) -> Self {
        Self {
            value: value.into(),
            placeholder: Cow::Borrowed("Type your answer..."),
            focused: false,
            invalid: false,
            on_click: on_click.into().id(),
        }
    }

    /// Sets the placeholder text shown when `value` is empty.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<Cow<'a, str>>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Marks the input as actively focused (accent ring + caret).
    #[must_use]
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// Marks the input with invalid validation styling (danger border).
    #[must_use]
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Emits the freeform answer field into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let border = if self.invalid {
            c.danger
        } else if self.focused {
            c.accent
        } else {
            c.border_strong
        };

        let a11y_label = if self.placeholder.is_empty() {
            "Answer".to_string()
        } else {
            self.placeholder.to_string()
        };
        let a11y_val = self.value.to_string();
        let mut parts = Vec::with_capacity(2);
        if self.value.is_empty() && !self.focused {
            parts.push(text(
                arena,
                self.placeholder,
                c.text_muted,
                theme.type_scale.body,
            ));
        } else {
            if !self.value.is_empty() {
                parts.push(text(arena, self.value, c.text, theme.type_scale.body));
            }
            if self.focused {
                parts.push(div().w(2.0).h(16.0).bg(c.accent).rounded(1.0).build(arena));
            }
        }

        div()
            .row()
            .w_full()
            .min_h(44.0)
            .items_center()
            .gap(2.0)
            .px(14.0)
            .py(10.0)
            .bg(c.surface)
            .border(
                if self.focused || self.invalid {
                    1.5
                } else {
                    BORDER_W
                },
                border,
            )
            .rounded(theme.radius.lg)
            .on_click(Action::from_id(self.on_click))
            .accessible(
                eayui_core::Accessible::new(eayui_core::AccessRole::TextInput, a11y_label)
                    .value(a11y_val)
                    .invalid(self.invalid),
            )
            .children(parts)
            .build(arena)
    }
}

/// Validation error feedback row displayed beneath choices or freeform input.
#[derive(Debug, Clone)]
pub struct QuestionnaireError<'a> {
    message: Cow<'a, str>,
}

impl<'a> QuestionnaireError<'a> {
    /// Creates a [`QuestionnaireError`] with `message`.
    #[must_use]
    pub fn new(message: impl Into<Cow<'a, str>>) -> Self {
        Self {
            message: message.into(),
        }
    }

    /// Emits the validation error row into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let ic = Icon::new(IconKind::AlertTriangle)
            .size(13.0)
            .color(c.danger)
            .build(arena, theme);
        let msg = text_medium(arena, self.message, c.danger, theme.type_scale.small);
        div()
            .row()
            .w_full()
            .items_center()
            .gap(6.0)
            .children([ic, msg])
            .build(arena)
    }
}

/// Footer navigation bar pairing left-aligned secondary actions (Previous) and
/// right-aligned progression controls (Skip, Next, Submit).
#[derive(Debug, Clone)]
pub struct QuestionnaireActions {
    leading: Vec<NodeId>,
    trailing: Vec<NodeId>,
}

impl QuestionnaireActions {
    /// Creates an action bar with `leading` (left) and `trailing` (right) button groups.
    #[must_use]
    pub fn new(
        leading: impl IntoIterator<Item = NodeId>,
        trailing: impl IntoIterator<Item = NodeId>,
    ) -> Self {
        Self {
            leading: leading.into_iter().collect(),
            trailing: trailing.into_iter().collect(),
        }
    }

    /// Emits the action bar into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let left = div()
            .row()
            .items_center()
            .gap(theme.space.xs)
            .children(self.leading)
            .build(arena);
        let right = div()
            .row()
            .items_center()
            .gap(theme.space.xs)
            .children(self.trailing)
            .build(arena);
        div()
            .row()
            .w_full()
            .justify_between()
            .items_center()
            .gap(theme.space.sm)
            .children([left, right])
            .build(arena)
    }
}

/// Semantic "Previous" button for [`QuestionnaireActions`].
#[derive(Debug, Clone)]
pub struct QuestionnairePrevious<'a> {
    label: Cow<'a, str>,
    disabled: bool,
    on_click: ActionId,
}

impl<'a> QuestionnairePrevious<'a> {
    /// Creates a "Previous" button dispatching `on_click`.
    #[must_use]
    pub fn new(on_click: impl Into<Action>) -> Self {
        Self {
            label: Cow::Borrowed("Previous"),
            disabled: false,
            on_click: on_click.into().id(),
        }
    }

    /// Overrides the button label.
    #[must_use]
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = label.into();
        self
    }

    /// Disables the button (e.g. on the first enabled step).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Emits the button into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        Button::new(self.label)
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .leading_icon(IconKind::ArrowLeft)
            .disabled(self.disabled)
            .on_click(Action::from_id(self.on_click))
            .build(arena, theme)
    }
}

/// Semantic "Skip" button for optional steps inside [`QuestionnaireActions`].
#[derive(Debug, Clone)]
pub struct QuestionnaireSkip<'a> {
    label: Cow<'a, str>,
    disabled: bool,
    on_click: ActionId,
}

impl<'a> QuestionnaireSkip<'a> {
    /// Creates a "Skip" ghost button dispatching `on_click`.
    #[must_use]
    pub fn new(on_click: impl Into<Action>) -> Self {
        Self {
            label: Cow::Borrowed("Skip"),
            disabled: false,
            on_click: on_click.into().id(),
        }
    }

    /// Overrides the button label.
    #[must_use]
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = label.into();
        self
    }

    /// Disables the skip button.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Emits the button into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        Button::new(self.label)
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Sm)
            .disabled(self.disabled)
            .on_click(Action::from_id(self.on_click))
            .build(arena, theme)
    }
}

/// Semantic "Next" progression button for [`QuestionnaireActions`].
#[derive(Debug, Clone)]
pub struct QuestionnaireNext<'a> {
    label: Cow<'a, str>,
    disabled: bool,
    on_click: ActionId,
}

impl<'a> QuestionnaireNext<'a> {
    /// Creates a "Next" primary button dispatching `on_click`.
    #[must_use]
    pub fn new(on_click: impl Into<Action>) -> Self {
        Self {
            label: Cow::Borrowed("Next"),
            disabled: false,
            on_click: on_click.into().id(),
        }
    }

    /// Overrides the button label.
    #[must_use]
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = label.into();
        self
    }

    /// Disables the button (e.g. when a required question is unanswered).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Emits the button into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        Button::new(self.label)
            .variant(ButtonVariant::Primary)
            .size(ControlSize::Sm)
            .trailing_icon(IconKind::ArrowRight)
            .disabled(self.disabled)
            .on_click(Action::from_id(self.on_click))
            .build(arena, theme)
    }
}

/// Semantic "Submit" finalization button for the last step in [`QuestionnaireActions`].
#[derive(Debug, Clone)]
pub struct QuestionnaireSubmit<'a> {
    label: Cow<'a, str>,
    disabled: bool,
    on_click: ActionId,
}

impl<'a> QuestionnaireSubmit<'a> {
    /// Creates a "Submit" primary button dispatching `on_click`.
    #[must_use]
    pub fn new(on_click: impl Into<Action>) -> Self {
        Self {
            label: Cow::Borrowed("Submit"),
            disabled: false,
            on_click: on_click.into().id(),
        }
    }

    /// Overrides the button label.
    #[must_use]
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = label.into();
        self
    }

    /// Disables the submit button.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Emits the button into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        Button::new(self.label)
            .variant(ButtonVariant::Primary)
            .size(ControlSize::Sm)
            .trailing_icon(IconKind::Check)
            .disabled(self.disabled)
            .on_click(Action::from_id(self.on_click))
            .build(arena, theme)
    }
}
