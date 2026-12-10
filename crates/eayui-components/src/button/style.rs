//! Sizing, state, variant, and style resolution types for [`super::Button`].

use eayui_core::{EayTheme, Rgba};

use crate::BORDER_W;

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

/// Complete shadcn-compatible button size scale covering text and square icon buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonSize {
    /// Extra-small compact button (`size="xs"`).
    Xs,
    /// Small button (`size="sm"`).
    Sm,
    /// Default button (`size="default"` / `ControlSize::Md`).
    #[default]
    Default,
    /// Large button (`size="lg"`).
    Lg,
    /// Extra-small square icon button (`size="icon-xs"`, `24x24`).
    IconXs,
    /// Small square icon button (`size="icon-sm"`, `28x28`).
    IconSm,
    /// Default square icon button (`size="icon"`, `34x34`).
    Icon,
    /// Large square icon button (`size="icon-lg"`, `40x40`).
    IconLg,
}

impl From<ControlSize> for ButtonSize {
    fn from(size: ControlSize) -> Self {
        match size {
            ControlSize::Sm => Self::Sm,
            ControlSize::Md => Self::Default,
            ControlSize::Lg => Self::Lg,
        }
    }
}

/// Inline placement of a leading/trailing icon or loading spinner inside a [`super::Button`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonIconPosition {
    /// Inline start (`data-icon="inline-start"`, left in LTR / right in RTL).
    #[default]
    Start,
    /// Inline end (`data-icon="inline-end"`, right in LTR / left in RTL).
    End,
}

/// Reading direction for [`super::Button`] icon ordering and directional glyph mirroring.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonDirection {
    /// Standard left-to-right layout.
    #[default]
    Ltr,
    /// Right-to-left mirrored layout and directional arrows/chevrons.
    Rtl,
}

/// Interactive state flags for controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ControlState {
    /// Control has keyboard focus and renders a 2px `focus_ring`.
    pub focused: bool,
    /// Control is non-interactive, muted, and registers no click action.
    pub disabled: bool,
}

/// Visual weight of a [`super::Button`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonVariant {
    /// Solid accent fill; the main action on a screen (`variant="default"`).
    #[default]
    Primary,
    /// Elevated fill with a hairline border (`variant="secondary"`).
    Secondary,
    /// Transparent fill with a crisp hairline border (`variant="outline"`).
    Outline,
    /// No fill until hovered (`variant="ghost"`).
    Ghost,
    /// Text-only link button (`variant="link"`).
    Link,
    /// Destructive action, tinted with `danger` (`variant="destructive"`).
    Danger,
}

/// Per-instance style overrides for [`super::Button`].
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

/// Fully resolved visual properties for a [`super::Button`].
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
    /// Square fixed dimension (`Some(px)`) for `IconXs`, `IconSm`, `Icon`, `IconLg`.
    pub fixed_square: Option<f32>,
    /// Resolved icon/spinner glyph size in logical pixels.
    pub icon_size: f32,
}

/// Pure style-resolution function for [`super::Button`].
///
/// Resolution order:
/// 1. Base variant colours and size metrics from `theme`.
/// 2. `state.disabled` mutes colours and clears `hover_bg`.
/// 3. `state.focused` (when enabled) applies a 2px `theme.colors.focus_ring` border.
/// 4. `overrides` (`ButtonStyle`) wins over all defaults.
pub fn resolve_button_style(
    theme: &EayTheme,
    variant: ButtonVariant,
    size: impl Into<ButtonSize>,
    state: ControlState,
    overrides: ButtonStyle,
) -> ResolvedButtonStyle {
    let c = &theme.colors;
    let size = size.into();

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

    let (pad_x, pad_y, font_size, fixed_square, icon_size) = match size {
        ButtonSize::Xs => (8.0, 3.0, 11.5, None, 11.0),
        ButtonSize::Sm => (
            theme.space.sm,
            theme.space.xs,
            theme.type_scale.small,
            None,
            12.0,
        ),
        ButtonSize::Default => (
            theme.space.md,
            theme.space.sm,
            theme.type_scale.body,
            None,
            14.0,
        ),
        ButtonSize::Lg => (
            theme.space.lg,
            theme.space.md,
            theme.type_scale.label,
            None,
            16.0,
        ),
        ButtonSize::IconXs => (0.0, 0.0, 11.5, Some(24.0), 11.0),
        ButtonSize::IconSm => (0.0, 0.0, theme.type_scale.small, Some(28.0), 12.0),
        ButtonSize::Icon => (0.0, 0.0, theme.type_scale.body, Some(34.0), 14.0),
        ButtonSize::IconLg => (0.0, 0.0, theme.type_scale.label, Some(40.0), 16.0),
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
        fixed_square,
        icon_size,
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

/// Computes reusable [`ButtonStyle`] tokens matching shadcn's `buttonVariants({ variant, size })`
/// so links or custom interactive containers can adopt button styling without button semantics.
#[must_use]
pub fn button_variants(
    theme: &EayTheme,
    variant: ButtonVariant,
    size: impl Into<ButtonSize>,
) -> ButtonStyle {
    let r = resolve_button_style(
        theme,
        variant,
        size,
        ControlState::default(),
        ButtonStyle::default(),
    );
    ButtonStyle {
        bg: r.bg,
        hover_bg: r.hover_bg,
        fg: Some(r.fg),
        border: r.border,
        border_width: Some(r.border_width),
        radius: Some(r.radius),
        pad_x: Some(r.pad_x),
        pad_y: Some(r.pad_y),
        font_size: Some(r.font_size),
    }
}
