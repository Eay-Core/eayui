//! Composable `Field` interior primitives: [`FieldContent`], [`FieldTitle`],
//! [`FieldLabel`], [`FieldDescription`], and [`FieldError`].

use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, UiArena, div, text, text_medium,
};

use crate::{BORDER_W, Icon, IconKind};

use super::label::{Label, LabelDirection};

/// Flex column grouping label/title and description alongside a control in horizontal fields.
#[derive(Debug, Clone)]
pub struct FieldContent {
    children: Vec<NodeId>,
    direction: LabelDirection,
    grow: bool,
}

impl FieldContent {
    /// Creates a new [`FieldContent`] column from `children`.
    #[must_use]
    pub fn new(children: impl IntoIterator<Item = NodeId>) -> Self {
        Self {
            children: children.into_iter().collect(),
            direction: LabelDirection::Ltr,
            grow: true,
        }
    }

    /// Sets reading direction (`Ltr` or `Rtl`).
    #[must_use]
    pub fn direction(mut self, direction: LabelDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Controls whether this content column expands with `flex_grow = 1.0` (default `true`).
    #[must_use]
    pub fn grow(mut self, grow: bool) -> Self {
        self.grow = grow;
        self
    }

    /// Emits the content column into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let mut col = div().col().gap(2.0).min_w(0.0).children(self.children);
        if self.grow {
            col = col.grow(1.0);
        }
        if self.direction == LabelDirection::Rtl {
            col = col.items_end();
        }
        let _ = theme;
        col.build(arena)
    }
}

/// Label-styled heading rendered inside [`FieldContent`] (e.g., inside Choice Cards or checkbox rows).
#[derive(Debug, Clone)]
pub struct FieldTitle<'a> {
    text: Cow<'a, str>,
    invalid: bool,
    disabled: bool,
}

impl<'a> FieldTitle<'a> {
    /// Creates a new [`FieldTitle`].
    #[must_use]
    pub fn new(text: impl Into<Cow<'a, str>>) -> Self {
        Self {
            text: text.into(),
            invalid: false,
            disabled: false,
        }
    }

    /// Marks the title invalid (danger tint).
    #[must_use]
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Marks the title disabled (muted tint).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Emits the title node into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let fg = if self.disabled {
            theme.colors.text_muted
        } else if self.invalid {
            theme.colors.danger
        } else {
            theme.colors.text
        };
        text_medium(arena, self.text, fg, theme.type_scale.small)
    }
}

/// Composable label primitive for [`super::Field`], supporting both direct text labels and
/// clickable Base-Nova Choice Cards (`FieldLabel::choice_card`).
#[derive(Debug, Clone)]
pub struct FieldLabel<'a> {
    inner: FieldLabelInner<'a>,
}

#[derive(Debug, Clone)]
enum FieldLabelInner<'a> {
    Text(Label<'a>),
    ChoiceCard {
        child: NodeId,
        selected: bool,
        disabled: bool,
        on_click: ActionId,
    },
}

impl<'a> FieldLabel<'a> {
    /// Creates a standard text [`FieldLabel`].
    #[must_use]
    pub fn new(text: impl Into<Cow<'a, str>>) -> Self {
        Self {
            inner: FieldLabelInner::Text(Label::new(text)),
        }
    }

    /// Wraps an entire [`super::Field`] node as an interactive Base-Nova Choice Card.
    #[must_use]
    pub fn choice_card(child: NodeId, selected: bool, on_click: impl Into<Action>) -> Self {
        Self {
            inner: FieldLabelInner::ChoiceCard {
                child,
                selected,
                disabled: false,
                on_click: on_click.into().id(),
            },
        }
    }

    /// Associates a text [`FieldLabel`] with a target control [`ActionId`].
    #[must_use]
    pub fn html_for(mut self, action: impl Into<Action>) -> Self {
        let action = action.into().id();
        if let FieldLabelInner::Text(ref mut l) = self.inner {
            *l = l.clone().html_for(Action::from_id(action));
        }
        self
    }

    /// Appends a semantic required (`*`) indicator on text labels.
    #[must_use]
    pub fn required(mut self, required: bool) -> Self {
        if let FieldLabelInner::Text(ref mut l) = self.inner {
            *l = l.clone().required(required);
        }
        self
    }

    /// Appends a muted `(optional)` hint on text labels.
    #[must_use]
    pub fn optional(mut self, optional: bool) -> Self {
        if let FieldLabelInner::Text(ref mut l) = self.inner {
            *l = l.clone().optional(optional);
        }
        self
    }

    /// Marks the label or Choice Card disabled.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        match &mut self.inner {
            FieldLabelInner::Text(l) => *l = l.clone().disabled(disabled),
            FieldLabelInner::ChoiceCard { disabled: d, .. } => *d = disabled,
        }
        self
    }

    /// Marks a text label invalid.
    #[must_use]
    pub fn invalid(mut self, invalid: bool) -> Self {
        if let FieldLabelInner::Text(ref mut l) = self.inner {
            *l = l.clone().invalid(invalid);
        }
        self
    }

    /// Sets reading direction (`Ltr` or `Rtl`) on text labels.
    #[must_use]
    pub fn direction(mut self, direction: LabelDirection) -> Self {
        if let FieldLabelInner::Text(ref mut l) = self.inner {
            *l = l.clone().direction(direction);
        }
        self
    }

    /// Emits the field label or Choice Card into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        match self.inner {
            FieldLabelInner::Text(label) => label.build(arena, theme),
            FieldLabelInner::ChoiceCard {
                child,
                selected,
                disabled,
                on_click,
            } => {
                let c = &theme.colors;
                let bg = if selected {
                    c.accent.with_alpha(0.08)
                } else {
                    c.surface
                };
                let border = if selected { c.accent } else { c.border };
                let card_lbl = first_text_in(arena, child).unwrap_or_else(|| "Choice".to_string());
                let mut card = div()
                    .col()
                    .w_full()
                    .p(theme.space.md)
                    .bg(bg)
                    .border(BORDER_W, border)
                    .rounded(theme.radius.lg)
                    .accessible(
                        Accessible::new(AccessRole::Button, card_lbl)
                            .selected(selected)
                            .disabled(disabled),
                    )
                    .child(child);
                if disabled {
                    card = card.opacity(0.55);
                } else {
                    card = card
                        .hover_bg(c.hover.with_alpha(0.45))
                        .on_click(Action::from_id(on_click));
                }
                card.build(arena)
            }
        }
    }
}

fn first_text_in(arena: &UiArena, node: NodeId) -> Option<String> {
    let n = arena.nodes.get(node)?;
    if let eayui_core::element::NodeKind::Text { content, .. } = &n.kind
        && !content.trim().is_empty()
    {
        return Some(content.clone());
    }
    for &c in &n.children {
        if let Some(found) = first_text_in(arena, c) {
            return Some(found);
        }
    }
    None
}

/// Muted helper description rendered inside a [`super::Field`], [`FieldContent`], or [`super::FieldSet`].
#[derive(Debug, Clone)]
pub struct FieldDescription<'a> {
    text: Cow<'a, str>,
}

impl<'a> FieldDescription<'a> {
    /// Creates a new [`FieldDescription`].
    #[must_use]
    pub fn new(text: impl Into<Cow<'a, str>>) -> Self {
        Self { text: text.into() }
    }

    /// Emits the helper description node into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        text(
            arena,
            self.text,
            theme.colors.text_muted,
            theme.type_scale.caption,
        )
    }
}

/// Semantic validation error display inside a [`super::Field`], supporting either a single message
/// or a multi-error list (`FieldError::list`).
#[derive(Debug, Clone)]
pub struct FieldError<'a> {
    messages: Vec<Cow<'a, str>>,
}

impl<'a> FieldError<'a> {
    /// Creates a single-message [`FieldError`].
    #[must_use]
    pub fn new(text: impl Into<Cow<'a, str>>) -> Self {
        Self {
            messages: vec![text.into()],
        }
    }

    /// Creates a [`FieldError`] from an iterator of validation error strings (deduplicated).
    #[must_use]
    pub fn list<I, S>(messages: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<Cow<'a, str>>,
    {
        let mut deduped: Vec<Cow<'a, str>> = Vec::new();
        for msg in messages {
            let cow: Cow<'a, str> = msg.into();
            if !cow.is_empty() && !deduped.iter().any(|existing| existing == &cow) {
                deduped.push(cow);
            }
        }
        Self { messages: deduped }
    }

    /// Emits the validation error node (or a zero-height spacer if empty) into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let fg = theme.colors.danger;
        let fs = theme.type_scale.caption;
        match self.messages.len() {
            0 => div().h(0.0).build(arena),
            1 => {
                let msg = self.messages.into_iter().next().unwrap_or_default();
                text_medium(arena, msg, fg, fs)
            }
            _ => {
                let mut rows = Vec::with_capacity(self.messages.len());
                for msg in self.messages {
                    let dot = Icon::new(IconKind::AlertTriangle)
                        .size(11.0)
                        .color(fg)
                        .build(arena, theme);
                    let lbl = text_medium(arena, msg, fg, fs);
                    rows.push(
                        div()
                            .row()
                            .items_center()
                            .gap(6.0)
                            .children([dot, lbl])
                            .build(arena),
                    );
                }
                div().col().gap(3.0).children(rows).build(arena)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::field_suite::{
        Field, FieldGroup, FieldLegend, FieldLegendVariant, FieldOrientation, FieldSeparator,
        FieldSet,
    };
    use super::*;

    #[test]
    fn field_suite_should_compose_fieldset_choice_card_separator_and_multi_errors() {
        let t = EayTheme::dark();
        let mut arena = UiArena::default();

        let legend = FieldLegend::new("Billing Address")
            .variant(FieldLegendVariant::Legend)
            .build(&mut arena, &t);
        let desc = FieldDescription::new("Used on invoices.").build(&mut arena, &t);
        let title = FieldTitle::new("Kubernetes").build(&mut arena, &t);
        let content = FieldContent::new([title, desc]).build(&mut arena, &t);
        let inner_field = Field::new([content])
            .orientation(FieldOrientation::Horizontal)
            .build(&mut arena, &t);
        let card =
            FieldLabel::choice_card(inner_field, true, Action::from_id(501)).build(&mut arena, &t);
        assert_eq!(arena.nodes[card].on_click, Some(501));

        let sep = FieldSeparator::with_label("Or continue with").build(&mut arena, &t);
        assert_eq!(arena.nodes[sep].children.len(), 3);

        let multi_err = FieldError::list([
            "Must be at least 8 characters",
            "Must include a number",
            "Must include a number",
        ])
        .build(&mut arena, &t);
        assert_eq!(arena.nodes[multi_err].children.len(), 2);

        let group = FieldGroup::new([card, sep, multi_err]).build(&mut arena, &t);
        let fieldset = FieldSet::new([legend, group]).build(&mut arena, &t);
        assert_eq!(arena.nodes[fieldset].children.len(), 2);
    }
}
