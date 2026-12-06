//! Customizable button component and shared control sizing/state types.

use eayui_core::{ActionId, EayTheme, NodeId, Rgba, UiArena, div, text_medium};
use std::borrow::Cow;

use crate::{BORDER_W, Icon, IconKind, Spinner};

/// Thickness of the keyboard focus ring in logical pixels.
pub const FOCUS_RING_W: f32 = 2.0;

/// Standard size tier for interactive controls (`Button`, `Switch`, `Tabs`, `TextInput`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ControlSize {
    /// Compact control using `space.sm` / `space.xs` and `type_scale.small`.
    Sm,
    /// Default control using `space.md` / `space.sm` and `type_scale.body`.
    #[default]
    Md,
    /// Spacious control using `space.lg` / `space.md` and `type_scale.label`.
    Lg,
}

/// Interactive state flags for controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ControlState {
    /// Control has keyboard focus and renders a 2px `focus_ring`.
    pub focused: bool,
    /// Control is non-interactive, muted, and registers no click action.
    pub disabled: bool,
}

/// Visual weight of a [`Button`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonVariant {
    /// Solid accent fill; the main action on a screen.
    #[default]
    Primary,
    /// Elevated fill with a hairline border.
    Secondary,
    /// Transparent fill with a crisp hairline border (`shadcn` `variant="outline"`).
    Outline,
    /// No fill until hovered.
    Ghost,
    /// Text-only link button (`shadcn` `variant="link"`).
    Link,
    /// Destructive action, tinted with `danger`.
    Danger,
}

/// Per-instance style overrides for [`Button`].
///
/// Any `Some(...)` field overrides the resolved variant, size, and state
/// defaults so callers always have final say.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ButtonStyle {
    /// Override background fill colour.
    pub bg: Option<Rgba>,
    /// Override hover background fill colour.
    pub hover_bg: Option<Rgba>,
    /// Override label foreground colour.
    pub fg: Option<Rgba>,
    /// Override border / focus ring colour.
    pub border: Option<Rgba>,
    /// Override border / focus ring thickness in logical pixels.
    pub border_width: Option<f32>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
    /// Override horizontal inner padding in logical pixels.
    pub pad_x: Option<f32>,
    /// Override vertical inner padding in logical pixels.
    pub pad_y: Option<f32>,
    /// Override label font size in logical pixels.
    pub font_size: Option<f32>,
}

/// Fully resolved visual properties for a [`Button`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedButtonStyle {
    /// Background fill, if any.
    pub bg: Option<Rgba>,
    /// Hover background fill, if any.
    pub hover_bg: Option<Rgba>,
    /// Label text colour.
    pub fg: Rgba,
    /// Border or focus ring colour, if any.
    pub border: Option<Rgba>,
    /// Border or focus ring width in logical pixels.
    pub border_width: f32,
    /// Corner radius in logical pixels.
    pub radius: f32,
    /// Horizontal inner padding in logical pixels.
    pub pad_x: f32,
    /// Vertical inner padding in logical pixels.
    pub pad_y: f32,
    /// Label font size in logical pixels.
    pub font_size: f32,
}

/// Pure style-resolution function for [`Button`].
///
/// Resolution order:
/// 1. Base variant colours and size metrics from `theme`.
/// 2. `state.disabled` mutes colours and clears `hover_bg`.
/// 3. `state.focused` (when enabled) applies a 2px `theme.colors.focus_ring` border.
/// 4. `overrides` (`ButtonStyle`) wins over all defaults.
pub fn resolve_button_style(
    theme: &EayTheme,
    variant: ButtonVariant,
    size: ControlSize,
    state: ControlState,
    overrides: ButtonStyle,
) -> ResolvedButtonStyle {
    let c = &theme.colors;

    let (mut bg, mut hover_bg, mut fg, mut border, mut border_width) = match variant {
        ButtonVariant::Primary => (Some(c.accent), Some(c.accent_hover), c.on_accent, None, 0.0),
        ButtonVariant::Secondary => (
            Some(c.elevated),
            Some(c.hover),
            c.text,
            Some(c.border),
            BORDER_W,
        ),
        ButtonVariant::Outline => (
            None,
            Some(c.elevated),
            c.text,
            Some(c.border_strong),
            BORDER_W,
        ),
        ButtonVariant::Ghost => (None, Some(c.elevated), c.text_secondary, None, 0.0),
        ButtonVariant::Link => (None, None, c.accent, None, 0.0),
        ButtonVariant::Danger => (
            Some(c.danger.with_alpha(0.18)),
            Some(c.danger.with_alpha(0.28)),
            c.danger,
            Some(c.danger.with_alpha(0.4)),
            BORDER_W,
        ),
    };

    let (pad_x, pad_y, font_size) = match size {
        ControlSize::Sm => (theme.space.sm, theme.space.xs, theme.type_scale.small),
        ControlSize::Md => (theme.space.md, theme.space.sm, theme.type_scale.body),
        ControlSize::Lg => (theme.space.lg, theme.space.md, theme.type_scale.label),
    };

    if state.disabled {
        bg = bg.map(|_| c.elevated);
        hover_bg = None;
        fg = c.text_muted;
        border = border.map(|_| c.border);
    } else if state.focused {
        border = Some(c.focus_ring);
        border_width = FOCUS_RING_W;
    }

    let mut resolved = ResolvedButtonStyle {
        bg,
        hover_bg,
        fg,
        border,
        border_width,
        radius: theme.radius.sm,
        pad_x,
        pad_y,
        font_size,
    };

    if let Some(v) = overrides.bg {
        resolved.bg = Some(v);
    }
    if let Some(v) = overrides.hover_bg {
        resolved.hover_bg = Some(v);
    }
    if let Some(v) = overrides.fg {
        resolved.fg = v;
    }
    if let Some(v) = overrides.border {
        resolved.border = Some(v);
        if resolved.border_width == 0.0 {
            resolved.border_width = BORDER_W;
        }
    }
    if let Some(v) = overrides.border_width {
        resolved.border_width = v;
    }
    if let Some(v) = overrides.radius {
        resolved.radius = v;
    }
    if let Some(v) = overrides.pad_x {
        resolved.pad_x = v;
    }
    if let Some(v) = overrides.pad_y {
        resolved.pad_y = v;
    }
    if let Some(v) = overrides.font_size {
        resolved.font_size = v;
    }

    resolved
}

/// Builder for a clickable themed button.
///
/// # Example
/// ```
/// use eayui_components::{Button, ButtonStyle, ButtonVariant, ControlSize};
/// use eayui_core::{EayTheme, UiArena};
///
/// let mut arena = UiArena::default();
/// let theme = EayTheme::default();
/// let id = Button::new("Save changes")
///     .variant(ButtonVariant::Primary)
///     .size(ControlSize::Md)
///     .on_click(1)
///     .build(&mut arena, &theme);
/// assert!(arena.nodes[id].on_click == Some(1));
/// ```
#[derive(Debug, Clone)]
pub struct Button<'a> {
    label: Cow<'a, str>,
    variant: ButtonVariant,
    size: ControlSize,
    state: ControlState,
    full_width: bool,
    leading_icon: Option<IconKind>,
    trailing_icon: Option<IconKind>,
    loading: bool,
    style: ButtonStyle,
    on_click: Option<ActionId>,
}

impl<'a> Button<'a> {
    /// Creates a new button builder with the given label.
    pub fn new(label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            label: label.into(),
            variant: ButtonVariant::Primary,
            size: ControlSize::Md,
            state: ControlState::default(),
            full_width: false,
            leading_icon: None,
            trailing_icon: None,
            loading: false,
            style: ButtonStyle::default(),
            on_click: None,
        }
    }

    /// Prepends a leading GPU [`IconKind`] inside the button.
    pub fn leading_icon(mut self, icon: IconKind) -> Self {
        self.leading_icon = Some(icon);
        self
    }

    /// Appends a trailing GPU [`IconKind`] inside the button.
    pub fn trailing_icon(mut self, icon: IconKind) -> Self {
        self.trailing_icon = Some(icon);
        self
    }

    /// Displays an animated [`Spinner`] and disables clicks while loading.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Sets the visual variant (`Primary`, `Secondary`, `Ghost`, `Danger`).
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the size tier (`Sm`, `Md`, `Lg`).
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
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

    /// Attaches a click action ID (ignored when `disabled(true)`).
    pub fn on_click(mut self, action_id: ActionId) -> Self {
        self.on_click = Some(action_id);
        self
    }

    /// Allocates the button node tree in `arena` using tokens from `theme`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let effective_state = ControlState {
            focused: self.state.focused,
            disabled: self.state.disabled || self.loading,
        };
        let resolved =
            resolve_button_style(theme, self.variant, self.size, effective_state, self.style);

        let icon_sz = match self.size {
            ControlSize::Sm => 12.0,
            ControlSize::Md => 14.0,
            ControlSize::Lg => 16.0,
        };
        let mut inner = Vec::with_capacity(3);
        if self.loading {
            inner.push(
                Spinner::new()
                    .size(icon_sz)
                    .color(resolved.fg)
                    .build(arena, theme),
            );
        } else if let Some(ic) = self.leading_icon {
            inner.push(
                Icon::new(ic)
                    .size(icon_sz)
                    .color(resolved.fg)
                    .build(arena, theme),
            );
        }
        if !self.label.is_empty() {
            inner.push(text_medium(
                arena,
                self.label.as_ref(),
                resolved.fg,
                resolved.font_size,
            ));
        }
        if let Some(ic) = self.trailing_icon {
            inner.push(
                Icon::new(ic)
                    .size(icon_sz)
                    .color(resolved.fg)
                    .build(arena, theme),
            );
        }

        let mut builder = div()
            .row()
            .items_center()
            .justify_center()
            .gap(6.0)
            .px(resolved.pad_x)
            .py(resolved.pad_y)
            .rounded(resolved.radius)
            .children(inner);

        if self.full_width {
            builder = builder.w_full();
        }

        if !effective_state.disabled
            && let Some(action) = self.on_click
        {
            builder = builder.on_click(action);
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

        builder.build(arena)
    }
}

/// Legacy free-function wrapper over [`Button`].
pub fn button(
    arena: &mut UiArena,
    theme: &EayTheme,
    label: &str,
    variant: ButtonVariant,
    on_click: ActionId,
) -> NodeId {
    Button::new(label)
        .variant(variant)
        .on_click(on_click)
        .build(arena, theme)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn primary_variant_should_use_accent_and_on_accent() {
        let theme = EayTheme::default();
        let resolved = resolve_button_style(
            &theme,
            ButtonVariant::Primary,
            ControlSize::Md,
            ControlState::default(),
            ButtonStyle::default(),
        );
        assert_eq!(resolved.bg, Some(theme.colors.accent));
        assert_eq!(resolved.fg, theme.colors.on_accent);
    }

    #[test]
    fn size_sm_should_map_to_sm_xs_space_and_small_type() {
        let theme = EayTheme::default();
        let resolved = resolve_button_style(
            &theme,
            ButtonVariant::Secondary,
            ControlSize::Sm,
            ControlState::default(),
            ButtonStyle::default(),
        );
        assert_eq!(
            (resolved.pad_x, resolved.pad_y, resolved.font_size),
            (theme.space.sm, theme.space.xs, theme.type_scale.small)
        );
    }

    #[test]
    fn size_lg_should_map_to_lg_md_space_and_label_type() {
        let theme = EayTheme::default();
        let resolved = resolve_button_style(
            &theme,
            ButtonVariant::Secondary,
            ControlSize::Lg,
            ControlState::default(),
            ButtonStyle::default(),
        );
        assert_eq!(
            (resolved.pad_x, resolved.pad_y, resolved.font_size),
            (theme.space.lg, theme.space.md, theme.type_scale.label)
        );
    }

    #[test]
    fn focused_button_should_apply_2px_focus_ring_border() {
        let theme = EayTheme::default();
        let resolved = resolve_button_style(
            &theme,
            ButtonVariant::Primary,
            ControlSize::Md,
            ControlState {
                focused: true,
                disabled: false,
            },
            ButtonStyle::default(),
        );
        assert_eq!(resolved.border, Some(theme.colors.focus_ring));
        assert_eq!(resolved.border_width, 2.0);
    }

    #[test]
    fn disabled_button_should_mute_foreground_and_clear_hover() {
        let theme = EayTheme::default();
        let resolved = resolve_button_style(
            &theme,
            ButtonVariant::Primary,
            ControlSize::Md,
            ControlState {
                focused: true,
                disabled: true,
            },
            ButtonStyle::default(),
        );
        assert_eq!(resolved.fg, theme.colors.text_muted);
        assert_eq!(resolved.hover_bg, None);
    }

    #[test]
    fn override_radius_should_win_over_variant_default() {
        let theme = EayTheme::default();
        let resolved = resolve_button_style(
            &theme,
            ButtonVariant::Primary,
            ControlSize::Md,
            ControlState::default(),
            ButtonStyle {
                radius: Some(0.0),
                ..Default::default()
            },
        );
        assert_eq!(resolved.radius, 0.0);
    }

    #[test]
    fn override_bg_and_fg_should_win_over_disabled_state() {
        let theme = EayTheme::default();
        let custom_bg = Rgba::hex(0x336699);
        let custom_fg = Rgba::hex(0xE6E6E6);
        let resolved = resolve_button_style(
            &theme,
            ButtonVariant::Primary,
            ControlSize::Md,
            ControlState {
                focused: false,
                disabled: true,
            },
            ButtonStyle {
                bg: Some(custom_bg),
                fg: Some(custom_fg),
                ..Default::default()
            },
        );
        assert_eq!(resolved.bg, Some(custom_bg));
        assert_eq!(resolved.fg, custom_fg);
    }

    #[test]
    fn disabled_button_should_not_register_on_click() {
        let mut arena = UiArena::default();
        let theme = EayTheme::default();
        let id = Button::new("Disabled")
            .disabled(true)
            .on_click(42)
            .build(&mut arena, &theme);
        assert_eq!(arena.nodes[id].on_click, None);
    }

    #[test]
    fn full_width_button_should_set_width_percent() {
        let mut arena = UiArena::default();
        let theme = EayTheme::default();
        let id = Button::new("Stretch")
            .full_width(true)
            .build(&mut arena, &theme);
        assert!(arena.nodes[id].style.width_full);
    }

    #[test]
    fn legacy_button_wrapper_should_register_on_click() {
        let mut arena = UiArena::default();
        let theme = EayTheme::default();
        let id = button(&mut arena, &theme, "Go", ButtonVariant::Secondary, 7);
        assert_eq!(arena.nodes[id].on_click, Some(7));
    }
}
