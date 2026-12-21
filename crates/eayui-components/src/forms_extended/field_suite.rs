//! Composable `Field` layout containers: [`FieldSet`], [`FieldLegend`],
//! [`FieldGroup`], [`FieldSeparator`], and [`Field`].

use std::borrow::Cow;

use eayui_core::{EayTheme, NodeId, UiArena, div, text, text_medium, text_no_wrap, text_semibold};

use crate::BORDER_W;

use super::label::LabelDirection;

/// Layout orientation for a [`Field`] container.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FieldOrientation {
    /// Stacks label above control (default).
    #[default]
    Vertical,
    /// Places label/content and control side-by-side in a horizontal row.
    Horizontal,
    /// Switches between stacked vertical and side-by-side horizontal based on container width.
    Responsive,
}

/// Visual typography scale for [`FieldLegend`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FieldLegendVariant {
    /// Larger section heading weight (default).
    #[default]
    Legend,
    /// Compact form-label sizing matching [`super::FieldLabel`].
    Label,
}

/// Semantic fieldset container grouping related fields, legends, and descriptions.
#[derive(Debug, Clone)]
pub struct FieldSet {
    children: Vec<NodeId>,
    gap: Option<f32>,
    direction: LabelDirection,
}

impl FieldSet {
    /// Creates a new [`FieldSet`] wrapping `children`.
    #[must_use]
    pub fn new(children: impl IntoIterator<Item = NodeId>) -> Self {
        Self {
            children: children.into_iter().collect(),
            gap: None,
            direction: LabelDirection::Ltr,
        }
    }

    /// Overrides the vertical spacing between fieldset items.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = Some(gap);
        self
    }

    /// Sets reading direction (`Ltr` or `Rtl`).
    #[must_use]
    pub fn direction(mut self, direction: LabelDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Emits the fieldset container into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let mut col = div()
            .col()
            .w_full()
            .gap(self.gap.unwrap_or(theme.space.md))
            .children(self.children);
        if self.direction == LabelDirection::Rtl {
            col = col.items_end();
        }
        col.build(arena)
    }
}

/// Heading element for a [`FieldSet`], supporting `Legend` and `Label` visual variants.
#[derive(Debug, Clone)]
pub struct FieldLegend<'a> {
    text: Cow<'a, str>,
    variant: FieldLegendVariant,
}

impl<'a> FieldLegend<'a> {
    /// Creates a new [`FieldLegend`].
    #[must_use]
    pub fn new(text: impl Into<Cow<'a, str>>) -> Self {
        Self {
            text: text.into(),
            variant: FieldLegendVariant::Legend,
        }
    }

    /// Selects the typography variant (`Legend` or `Label`).
    #[must_use]
    pub fn variant(mut self, variant: FieldLegendVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Emits the legend node into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        match self.variant {
            FieldLegendVariant::Legend => {
                text_semibold(arena, self.text, theme.colors.text, theme.type_scale.label)
            }
            FieldLegendVariant::Label => {
                text_medium(arena, self.text, theme.colors.text, theme.type_scale.small)
            }
        }
    }
}

/// Layout wrapper that stacks [`Field`] and [`FieldSeparator`] entries with consistent rhythm.
#[derive(Debug, Clone)]
pub struct FieldGroup {
    children: Vec<NodeId>,
    gap: Option<f32>,
    direction: LabelDirection,
}

impl FieldGroup {
    /// Creates a new [`FieldGroup`] containing `children`.
    #[must_use]
    pub fn new(children: impl IntoIterator<Item = NodeId>) -> Self {
        Self {
            children: children.into_iter().collect(),
            gap: None,
            direction: LabelDirection::Ltr,
        }
    }

    /// Overrides vertical gap between grouped fields.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = Some(gap);
        self
    }

    /// Sets reading direction (`Ltr` or `Rtl`).
    #[must_use]
    pub fn direction(mut self, direction: LabelDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Emits the field group into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let mut col = div()
            .col()
            .w_full()
            .gap(self.gap.unwrap_or(theme.space.md))
            .children(self.children);
        if self.direction == LabelDirection::Rtl {
            col = col.items_end();
        }
        col.build(arena)
    }
}

/// Visual divider separating sections inside a [`FieldGroup`], with optional centered text.
#[derive(Debug, Clone)]
pub struct FieldSeparator<'a> {
    label: Option<Cow<'a, str>>,
}

impl<'a> FieldSeparator<'a> {
    /// Creates a plain hairline [`FieldSeparator`].
    #[must_use]
    pub fn new() -> Self {
        Self { label: None }
    }

    /// Creates a [`FieldSeparator`] displaying centered inline `label` text.
    #[must_use]
    pub fn with_label(label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            label: Some(label.into()),
        }
    }

    /// Emits the separator into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let line_color = theme.colors.border;
        let Some(lbl) = self.label else {
            return div().w_full().h(BORDER_W).bg(line_color).build(arena);
        };
        let left = div().grow(1.0).h(BORDER_W).bg(line_color).build(arena);
        let raw_mid = text(
            arena,
            lbl,
            theme.colors.text_muted,
            theme.type_scale.caption,
        );
        let mid = text_no_wrap(arena, raw_mid);
        let right = div().grow(1.0).h(BORDER_W).bg(line_color).build(arena);
        div()
            .row()
            .w_full()
            .items_center()
            .gap(theme.space.sm)
            .py(theme.space.xs)
            .children([left, mid, right])
            .build(arena)
    }
}

impl Default for FieldSeparator<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// Composable form-field container grouping [`super::FieldLabel`], controls,
/// [`super::FieldContent`], [`super::FieldDescription`], and [`super::FieldError`].
#[derive(Debug, Clone)]
pub struct Field {
    children: Vec<NodeId>,
    orientation: FieldOrientation,
    responsive_horizontal: bool,
    invalid: bool,
    direction: LabelDirection,
    gap: Option<f32>,
}

impl Field {
    /// Creates a new [`Field`] container from child nodes.
    #[must_use]
    pub fn new(children: impl IntoIterator<Item = NodeId>) -> Self {
        Self {
            children: children.into_iter().collect(),
            orientation: FieldOrientation::Vertical,
            responsive_horizontal: true,
            invalid: false,
            direction: LabelDirection::Ltr,
            gap: None,
        }
    }

    /// Sets layout orientation (`Vertical`, `Horizontal`, or `Responsive`).
    #[must_use]
    pub fn orientation(mut self, orientation: FieldOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Hints whether `FieldOrientation::Responsive` renders horizontally (`true`) or stacks (`false`).
    #[must_use]
    pub fn responsive_horizontal(mut self, horizontal: bool) -> Self {
        self.responsive_horizontal = horizontal;
        self
    }

    /// Marks the field container invalid (`data-invalid="true"`).
    #[must_use]
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Sets reading direction (`Ltr` or mirrored `Rtl`).
    #[must_use]
    pub fn direction(mut self, direction: LabelDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Overrides the spacing between field slots.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = Some(gap);
        self
    }

    /// Emits the field container into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let is_horizontal = match self.orientation {
            FieldOrientation::Vertical => false,
            FieldOrientation::Horizontal => true,
            FieldOrientation::Responsive => self.responsive_horizontal,
        };
        let mut children = self.children;
        if is_horizontal {
            if self.direction == LabelDirection::Rtl {
                children.reverse();
            }
            return div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(self.gap.unwrap_or(theme.space.md))
                .accessible(
                    eayui_core::Accessible::new(eayui_core::AccessRole::Group, "Field")
                        .invalid(self.invalid),
                )
                .children(children)
                .build(arena);
        }

        let mut col = div()
            .col()
            .w_full()
            .gap(self.gap.unwrap_or(theme.space.xs))
            .accessible(
                eayui_core::Accessible::new(eayui_core::AccessRole::Group, "Field")
                    .invalid(self.invalid),
            )
            .children(children);
        if self.direction == LabelDirection::Rtl {
            col = col.items_end();
        }
        col.build(arena)
    }
}
