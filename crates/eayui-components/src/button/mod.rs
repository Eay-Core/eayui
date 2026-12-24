//! Customizable button component, variant helpers, and shared control sizing/state types.

mod style;
#[cfg(test)]
mod tests;

pub use style::{
    ButtonDirection, ButtonIconPosition, ButtonSize, ButtonStyle, ButtonVariant, ControlSize,
    ControlState, FOCUS_RING_W, ResolvedButtonStyle, button_variants, resolve_button_style,
};

use eayui_core::{
    Action, ActionId, BoxDecoration, EayTheme, NodeId, UiArena, div, text_medium, text_no_wrap,
};
use std::borrow::Cow;

use crate::{BORDER_W, Icon, IconKind, Spinner};

/// Renders a semantic link styled with [`button_variants`] (mirrors `<a className={buttonVariants(...)}>`).
pub fn button_link(
    arena: &mut UiArena,
    theme: &EayTheme,
    label: &str,
    variant: ButtonVariant,
    size: impl Into<ButtonSize>,
    on_click: impl Into<Action>,
) -> NodeId {
    let on_click = on_click.into().id();
    let s = button_variants(theme, variant, size);
    let fg = s.fg.unwrap_or(theme.colors.text);
    let raw = text_medium(
        arena,
        label,
        fg,
        s.font_size.unwrap_or(theme.type_scale.body),
    );
    let txt = text_no_wrap(arena, raw);
    let mut b = div()
        .row()
        .items_center()
        .justify_center()
        .shrink_0()
        .gap(6.0)
        .px(s.pad_x.unwrap_or(16.0))
        .py(s.pad_y.unwrap_or(7.0))
        .rounded(s.radius.unwrap_or(theme.radius.md))
        .on_click(Action::from_id(on_click))
        .accessible(eayui_core::Accessible::new(
            eayui_core::AccessRole::Link,
            label,
        ))
        .child(txt);
    if let Some(bg) = s.bg {
        b = b.bg(bg);
    }
    if let Some(h) = s.hover_bg {
        b = b.hover_bg(h);
    }
    if let Some(bd) = s.border
        && s.border_width.unwrap_or(0.0) > 0.0
    {
        b = b.border(s.border_width.unwrap_or(BORDER_W), bd);
    }
    b.build(arena)
}

fn mirror_rtl_icon(icon: IconKind) -> IconKind {
    match icon {
        IconKind::ArrowRight => IconKind::ArrowLeft,
        IconKind::ArrowLeft => IconKind::ArrowRight,
        IconKind::ChevronRight => IconKind::ChevronLeft,
        IconKind::ChevronLeft => IconKind::ChevronRight,
        other => other,
    }
}

/// Builder for a clickable themed button.
#[derive(Debug, Clone)]
pub struct Button<'a> {
    label: Cow<'a, str>,
    variant: ButtonVariant,
    size: ButtonSize,
    state: ControlState,
    full_width: bool,
    rounded_full: bool,
    leading_icon: Option<IconKind>,
    trailing_icon: Option<IconKind>,
    loading: bool,
    loading_position: ButtonIconPosition,
    direction: ButtonDirection,
    style: ButtonStyle,
    decoration: Option<BoxDecoration>,
    on_click: Option<ActionId>,
    a11y_label: Option<Cow<'a, str>>,
}

impl<'a> Button<'a> {
    /// Creates a new button builder with the given label.
    pub fn new(label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            label: label.into(),
            variant: ButtonVariant::Primary,
            size: ButtonSize::Default,
            state: ControlState::default(),
            full_width: false,
            rounded_full: false,
            leading_icon: None,
            trailing_icon: None,
            loading: false,
            loading_position: ButtonIconPosition::Start,
            direction: ButtonDirection::Ltr,
            style: ButtonStyle::default(),
            decoration: None,
            on_click: None,
            a11y_label: None,
        }
    }

    /// Sets an explicit accessible label for screen readers (useful for icon-only buttons).
    pub fn a11y_label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.a11y_label = Some(label.into());
        self
    }

    /// Prepends a leading GPU [`IconKind`] inside the button (`inline-start`).
    pub fn leading_icon(mut self, icon: IconKind) -> Self {
        self.leading_icon = Some(icon);
        self
    }

    /// Appends a trailing GPU [`IconKind`] inside the button (`inline-end`).
    pub fn trailing_icon(mut self, icon: IconKind) -> Self {
        self.trailing_icon = Some(icon);
        self
    }

    /// Displays an animated [`Spinner`] and disables clicks while loading.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Sets whether the loading [`Spinner`] appears at `Start` (`inline-start`) or `End` (`inline-end`).
    pub fn loading_position(mut self, position: ButtonIconPosition) -> Self {
        self.loading_position = position;
        self
    }

    /// Sets the visual variant (`Primary`, `Outline`, `Secondary`, `Ghost`, `Link`, `Danger`).
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the button size (`ControlSize` or full [`ButtonSize`] including `Xs`, `IconXs`, `IconSm`, `Icon`, `IconLg`).
    pub fn size(mut self, size: impl Into<ButtonSize>) -> Self {
        self.size = size.into();
        self
    }

    /// Applies full pill / circular corner radius (`rounded-full`).
    pub fn rounded_full(mut self, rounded_full: bool) -> Self {
        self.rounded_full = rounded_full;
        self
    }

    /// Sets reading direction (`Ltr` or mirrored `Rtl`).
    pub fn direction(mut self, direction: ButtonDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Marks the button as disabled (muted appearance, no click action registered).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.state.disabled = disabled;
        self
    }

    /// Marks the button as keyboard-focused (2px `focus_ring` border).
    pub fn focused(mut self, focused: bool) -> Self {
        self.state.focused = focused;
        self
    }

    /// Stretches the button to fill available parent width (`flex_grow = 1.0`).
    pub fn full_width(mut self, full_width: bool) -> Self {
        self.full_width = full_width;
        self
    }

    /// Applies per-instance style overrides on top of variant/size/state defaults.
    pub fn style(mut self, style: ButtonStyle) -> Self {
        self.style = style;
        self
    }

    /// Applies a CSS/Flutter-style [`BoxDecoration`] (gradients, layered shadows, per-side
    /// borders, per-corner radii, outlines, backdrop blur, background images, or transforms)
    /// on top of the resolved button surface.
    pub fn decoration(mut self, decoration: BoxDecoration) -> Self {
        self.decoration = Some(decoration);
        self
    }

    /// Attaches what a click dispatches: a typed message or a plain action ID
    /// (ignored when `disabled(true)` or `loading(true)`).
    pub fn on_click(mut self, action: impl Into<Action>) -> Self {
        self.on_click = Some(action.into().id());
        self
    }

    /// Allocates the button node tree in `arena` using tokens from `theme`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let effective_state = ControlState {
            focused: self.state.focused,
            disabled: self.state.disabled || self.loading,
        };
        let mut style_ov = self.style;
        if self.rounded_full && style_ov.radius.is_none() {
            style_ov.radius = Some(theme.radius.full);
        }
        let resolved =
            resolve_button_style(theme, self.variant, self.size, effective_state, style_ov);
        let is_rtl = self.direction == ButtonDirection::Rtl;

        let start_node = if self.loading && self.loading_position == ButtonIconPosition::Start {
            Some(
                Spinner::new()
                    .size(resolved.icon_size)
                    .color(resolved.fg)
                    .build(arena, theme),
            )
        } else {
            self.leading_icon.map(|ic| {
                let kind = if is_rtl { mirror_rtl_icon(ic) } else { ic };
                Icon::new(kind)
                    .size(resolved.icon_size)
                    .color(resolved.fg)
                    .build(arena, theme)
            })
        };

        let end_node = if self.loading && self.loading_position == ButtonIconPosition::End {
            Some(
                Spinner::new()
                    .size(resolved.icon_size)
                    .color(resolved.fg)
                    .build(arena, theme),
            )
        } else {
            self.trailing_icon.map(|ic| {
                let kind = if is_rtl { mirror_rtl_icon(ic) } else { ic };
                Icon::new(kind)
                    .size(resolved.icon_size)
                    .color(resolved.fg)
                    .build(arena, theme)
            })
        };

        let label_node = if !self.label.is_empty() {
            let raw_txt = text_medium(arena, self.label.as_ref(), resolved.fg, resolved.font_size);
            let txt = text_no_wrap(arena, raw_txt);
            if self.variant == ButtonVariant::Link {
                Some(
                    div()
                        .col()
                        .gap(1.0)
                        .children([
                            txt,
                            div()
                                .w_full()
                                .h(1.0)
                                .bg(resolved.fg.with_alpha(0.45))
                                .build(arena),
                        ])
                        .build(arena),
                )
            } else {
                Some(txt)
            }
        } else {
            None
        };

        let mut inner = Vec::with_capacity(3);
        if is_rtl {
            if let Some(n) = end_node {
                inner.push(n);
            }
            if let Some(n) = label_node {
                inner.push(n);
            }
            if let Some(n) = start_node {
                inner.push(n);
            }
        } else {
            if let Some(n) = start_node {
                inner.push(n);
            }
            if let Some(n) = label_node {
                inner.push(n);
            }
            if let Some(n) = end_node {
                inner.push(n);
            }
        }

        let mut builder = div()
            .row()
            .items_center()
            .justify_center()
            .gap(6.0)
            .rounded(resolved.radius)
            .children(inner);

        if let Some(sq) = resolved.fixed_square {
            builder = builder.w(sq).h(sq);
        } else if self.variant == ButtonVariant::Link {
            builder = builder.px(4.0).py(2.0);
        } else {
            builder = builder
                .min_h(resolved.min_h)
                .px(resolved.pad_x)
                .py(resolved.pad_y);
        }

        if self.full_width {
            builder = builder.w_full();
        } else {
            builder = builder.shrink_0();
        }

        if !effective_state.disabled
            && let Some(action) = self.on_click
        {
            let action = Action::from_id(action);
            builder = builder.on_click(action).press_effect(action);
        }

        if let Some(bg) = resolved.bg {
            builder = builder.bg(bg);
        }
        if let Some(hover) = resolved.hover_bg {
            builder = builder.hover_bg(hover);
        }
        if let Some(border) = resolved.border
            && resolved.border_width > 0.0
        {
            builder = builder.border(resolved.border_width, border);
        }

        if let Some(deco) = self.decoration {
            builder = builder.decoration(deco);
        }

        let node = builder.build(arena);
        let a11y_name = self.a11y_label.as_deref().unwrap_or(self.label.as_ref());
        arena.set_accessible(
            node,
            eayui_core::Accessible::new(eayui_core::AccessRole::Button, a11y_name)
                .disabled(effective_state.disabled),
        );
        node
    }
}

/// Legacy free-function wrapper over [`Button`].
pub fn button(
    arena: &mut UiArena,
    theme: &EayTheme,
    label: &str,
    variant: ButtonVariant,
    on_click: impl Into<Action>,
) -> NodeId {
    let on_click = on_click.into().id();
    Button::new(label)
        .variant(variant)
        .on_click(Action::from_id(on_click))
        .build(arena, theme)
}
