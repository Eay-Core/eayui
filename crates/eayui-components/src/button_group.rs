//! Composable button group primitives: [`ButtonGroup`], [`ButtonGroupSeparator`], and [`ButtonGroupText`].

use std::borrow::Cow;

use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div, text_medium, text_no_wrap};

use crate::{BORDER_W, ControlSize, Icon, IconKind};

/// Layout axis for [`ButtonGroup`] and [`ButtonGroupSeparator`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonGroupOrientation {
    /// Side-by-side horizontal row (default for [`ButtonGroup`]).
    #[default]
    Horizontal,
    /// Stacked vertical column (default for [`ButtonGroupSeparator`]).
    Vertical,
}

/// Reading direction for [`ButtonGroup`] horizontal item ordering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonGroupDirection {
    /// Standard left-to-right item ordering.
    #[default]
    Ltr,
    /// Right-to-left reversed horizontal item ordering.
    Rtl,
}

/// Per-instance style overrides for [`ButtonGroup`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ButtonGroupStyle {
    /// Override outer container background colour.
    pub bg: Option<Rgba>,
    /// Override outer container border colour.
    pub border: Option<Rgba>,
    /// Override outer container border width in logical pixels.
    pub border_width: Option<f32>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
    /// Override spacing between items in logical pixels.
    pub gap: Option<f32>,
    /// Override inner container padding in logical pixels.
    pub pad: Option<f32>,
}

/// Container that groups related buttons, inputs, separators, and text addons with consistent styling.
///
/// Mirrors shadcn/ui's `<ButtonGroup orientation="horizontal" | "vertical">`, including:
/// - Horizontal and vertical orientation
/// - Nested group spacing via `.nested(true)`
/// - Optional automatic hairline dividers (`.auto_dividers(true)` by default, or `false` when using explicit [`ButtonGroupSeparator`])
/// - Accessible group label metadata (`.aria_label(...)`)
/// - Right-to-left ordering (`.direction(ButtonGroupDirection::Rtl)`)
#[derive(Debug, Clone)]
pub struct ButtonGroup<'a> {
    items: Vec<NodeId>,
    orientation: ButtonGroupOrientation,
    direction: ButtonGroupDirection,
    nested: bool,
    auto_dividers: bool,
    aria_label: Option<Cow<'a, str>>,
    style: ButtonGroupStyle,
}

impl<'a> ButtonGroup<'a> {
    /// Creates a [`ButtonGroup`] from pre-built child nodes (buttons, inputs, separators, text addons, or nested groups).
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = NodeId>) -> Self {
        Self {
            items: items.into_iter().collect(),
            orientation: ButtonGroupOrientation::Horizontal,
            direction: ButtonGroupDirection::Ltr,
            nested: false,
            auto_dividers: true,
            aria_label: None,
            style: ButtonGroupStyle::default(),
        }
    }

    /// Sets the group axis (`Horizontal` default, or `Vertical`).
    #[must_use]
    pub fn orientation(mut self, orientation: ButtonGroupOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Sets reading direction (`Ltr` default, or `Rtl` which reverses horizontal child order).
    #[must_use]
    pub fn direction(mut self, direction: ButtonGroupDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Configures this group as a borderless outer container spacing nested child [`ButtonGroup`]s (`gap = space.sm`).
    #[must_use]
    pub fn nested(mut self, nested: bool) -> Self {
        self.nested = nested;
        if nested {
            self.auto_dividers = false;
        }
        self
    }

    /// Controls whether hairline dividers are inserted automatically between items (default `true`).
    ///
    /// Disable when composing explicit [`ButtonGroupSeparator`] nodes or bordered inputs/controls.
    #[must_use]
    pub fn auto_dividers(mut self, enabled: bool) -> Self {
        self.auto_dividers = enabled;
        self
    }

    /// Sets an accessible `aria-label` description for this `role="group"` container.
    #[must_use]
    pub fn aria_label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Applies per-instance container style overrides.
    #[must_use]
    pub fn style(mut self, style: ButtonGroupStyle) -> Self {
        self.style = style;
        self
    }

    /// Returns the configured accessible label, if any.
    #[must_use]
    pub fn label(&self) -> Option<&str> {
        self.aria_label.as_deref()
    }

    /// Emits the button group node tree into `arena`.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let is_vert = self.orientation == ButtonGroupOrientation::Vertical;
        if !is_vert && self.direction == ButtonGroupDirection::Rtl {
            self.items.reverse();
        }

        if self.nested {
            let gap = self.style.gap.unwrap_or(theme.space.sm);
            let mut b = if is_vert {
                div().col().items_start()
            } else {
                div().row().items_center()
            };
            b = b.gap(gap).children(self.items);
            if let Some(bg) = self.style.bg {
                b = b.bg(bg);
            }
            return b.build(arena);
        }

        let mut children = Vec::with_capacity(if self.auto_dividers {
            self.items.len().saturating_mul(2)
        } else {
            self.items.len()
        });
        for (i, item) in self.items.into_iter().enumerate() {
            if self.auto_dividers && i > 0 {
                let divider = if is_vert {
                    div().w_full().h(1.0).bg(c.border).build(arena)
                } else {
                    div().w(1.0).h(20.0).bg(c.border).build(arena)
                };
                children.push(divider);
            }
            children.push(item);
        }

        let bg = self.style.bg.unwrap_or(c.surface);
        let border = self.style.border.unwrap_or(c.border);
        let border_w = self.style.border_width.unwrap_or(BORDER_W);
        let gap = self.style.gap.unwrap_or(2.0);
        let pad = self.style.pad.unwrap_or(3.0);
        let radius = self.style.radius.unwrap_or(theme.radius.md + pad);

        let mut b = if is_vert {
            div().col().items_stretch()
        } else {
            div().row().items_center().shrink_0()
        };
        b = b
            .p(pad)
            .gap(gap)
            .bg(bg)
            .border(border_w, border)
            .rounded(radius)
            .accessible(eayui_core::Accessible::new(
                eayui_core::AccessRole::Group,
                self.aria_label.as_deref().unwrap_or("Button group"),
            ))
            .children(children);
        b.build(arena)
    }
}

/// Visual divider separating buttons or controls inside a [`ButtonGroup`].
///
/// Defaults to [`ButtonGroupOrientation::Vertical`] (matching shadcn's `orientation = "vertical"`).
#[derive(Debug, Clone, Copy)]
pub struct ButtonGroupSeparator {
    orientation: ButtonGroupOrientation,
    length: Option<f32>,
    color: Option<Rgba>,
}

impl Default for ButtonGroupSeparator {
    fn default() -> Self {
        Self::new()
    }
}

impl ButtonGroupSeparator {
    /// Creates a vertical [`ButtonGroupSeparator`] (`1px` wide by `22px` tall).
    #[must_use]
    pub fn new() -> Self {
        Self {
            orientation: ButtonGroupOrientation::Vertical,
            length: None,
            color: None,
        }
    }

    /// Sets separator orientation (`Vertical` default, or `Horizontal` for vertical button groups).
    #[must_use]
    pub fn orientation(mut self, orientation: ButtonGroupOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Overrides the separator length in logical pixels.
    #[must_use]
    pub fn length(mut self, length: f32) -> Self {
        self.length = Some(length);
        self
    }

    /// Overrides the separator line colour.
    #[must_use]
    pub fn color(mut self, color: Rgba) -> Self {
        self.color = Some(color);
        self
    }

    /// Emits the separator node into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let col = self.color.unwrap_or(theme.colors.border_strong);
        match self.orientation {
            ButtonGroupOrientation::Vertical => {
                let h = self.length.unwrap_or(22.0);
                div().w(1.0).h(h).bg(col).build(arena)
            }
            ButtonGroupOrientation::Horizontal => {
                let mut b = div().h(1.0).bg(col);
                b = if let Some(w) = self.length {
                    b.w(w)
                } else {
                    b.w_full()
                };
                b.build(arena)
            }
        }
    }
}

/// Static text or custom-rendered label addon displayed inside a [`ButtonGroup`].
///
/// Mirrors shadcn/ui's `<ButtonGroupText>` and `<ButtonGroupText render={<Label ... />}>`.
#[derive(Debug, Clone)]
pub struct ButtonGroupText<'a> {
    label: Option<Cow<'a, str>>,
    custom_node: Option<NodeId>,
    leading_icon: Option<IconKind>,
    size: ControlSize,
}

impl<'a> ButtonGroupText<'a> {
    /// Creates a [`ButtonGroupText`] addon displaying a text string.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            label: Some(label.into()),
            custom_node: None,
            leading_icon: None,
            size: ControlSize::Md,
        }
    }

    /// Creates a [`ButtonGroupText`] wrapping a custom pre-built node (mirrors `render={<Label />}`).
    #[must_use]
    pub fn custom(node: NodeId) -> Self {
        Self {
            label: None,
            custom_node: Some(node),
            leading_icon: None,
            size: ControlSize::Md,
        }
    }

    /// Adds an optional leading GPU [`IconKind`] glyph before the text.
    #[must_use]
    pub fn leading_icon(mut self, icon: IconKind) -> Self {
        self.leading_icon = Some(icon);
        self
    }

    /// Sets the padding and font-size tier (`Sm`, `Md`, `Lg`).
    #[must_use]
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Emits the text addon container into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let (pad_x, pad_y, font_size, icon_sz, min_h) = match self.size {
            ControlSize::Sm => (10.0, 5.0, theme.type_scale.small, 12.0, 30.0),
            ControlSize::Md => (12.0, 7.0, theme.type_scale.small, 13.0, 36.0),
            ControlSize::Lg => (14.0, 9.0, theme.type_scale.body, 15.0, 42.0),
        };

        let mut children = Vec::with_capacity(2);
        if let Some(ic) = self.leading_icon {
            children.push(
                Icon::new(ic)
                    .size(icon_sz)
                    .color(c.text_muted)
                    .build(arena, theme),
            );
        }
        if let Some(node) = self.custom_node {
            children.push(node);
        } else if let Some(lbl) = self.label {
            let raw = text_medium(arena, lbl.as_ref(), c.text_secondary, font_size);
            children.push(text_no_wrap(arena, raw));
        }

        div()
            .row()
            .items_center()
            .justify_center()
            .shrink_0()
            .min_h(min_h)
            .gap(6.0)
            .px(pad_x)
            .py(pad_y)
            .bg(c.elevated)
            .rounded(theme.radius.md)
            .children(children)
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Button;

    #[test]
    fn button_group_should_support_vertical_nested_separator_text_and_rtl() {
        let mut arena = UiArena::default();
        let t = EayTheme::dark();

        let b1 = Button::new("First").build(&mut arena, &t);
        let b2 = Button::new("Second").build(&mut arena, &t);
        let rtl = ButtonGroup::new([b1, b2])
            .direction(ButtonGroupDirection::Rtl)
            .aria_label("Actions")
            .build(&mut arena, &t);
        assert_eq!(arena.nodes[rtl].children.len(), 3);
        assert_eq!(arena.nodes[rtl].children[0], b2);
        assert_eq!(arena.nodes[rtl].children[2], b1);

        let v1 = Button::new("+").build(&mut arena, &t);
        let sep = ButtonGroupSeparator::new()
            .orientation(ButtonGroupOrientation::Horizontal)
            .build(&mut arena, &t);
        let v2 = Button::new("-").build(&mut arena, &t);
        let vert = ButtonGroup::new([v1, sep, v2])
            .orientation(ButtonGroupOrientation::Vertical)
            .auto_dividers(false)
            .build(&mut arena, &t);
        assert_eq!(arena.nodes[vert].children.len(), 3);

        let txt = ButtonGroupText::new("https://").build(&mut arena, &t);
        let nested = ButtonGroup::new([rtl, vert, txt])
            .nested(true)
            .build(&mut arena, &t);
        assert_eq!(arena.nodes[nested].children.len(), 3);
    }
}
