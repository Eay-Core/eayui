use std::borrow::Cow;

#[cfg(doc)]
use super::Tooltip;
#[cfg(doc)]
use eayui_core::UiArena;
use eayui_core::{Action, ActionId, EayTheme, NodeId, Rgba};

/// Default z-index for [`super::Tooltip`] floating hints (above modals).
pub const TOOLTIP_Z_INDEX: i32 = 300;

/// Text and placement direction for [`Tooltip`] and [`TooltipProvider`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TooltipDirection {
    /// Left-to-right reading order and standard placement.
    #[default]
    Ltr,
    /// Right-to-left reading order (`Left` and `Right` sides mirror automatically).
    Rtl,
}

/// Placement of a [`Tooltip`] hint box relative to its trigger element.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TooltipPlacement {
    /// Positioned above the trigger.
    #[default]
    Top,
    /// Positioned below the trigger.
    Bottom,
    /// Positioned to the left of the trigger.
    Left,
    /// Positioned to the right of the trigger.
    Right,
}

impl TooltipPlacement {
    /// Resolves effective visual placement given a [`TooltipDirection`].
    #[must_use]
    pub const fn resolve(self, direction: TooltipDirection) -> Self {
        match (self, direction) {
            (Self::Left, TooltipDirection::Rtl) => Self::Right,
            (Self::Right, TooltipDirection::Rtl) => Self::Left,
            _ => self,
        }
    }
}

/// Shared configuration provider for a group of [`Tooltip`] instances.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TooltipProvider {
    /// Delay before opening in milliseconds (metadata / configuration hook).
    pub delay_duration: u32,
    /// Skip-delay window between adjacent tooltips in milliseconds.
    pub skip_delay_duration: u32,
    /// Default gap between trigger and tooltip bubble in logical pixels.
    pub side_offset: f32,
    /// Whether tooltips render a subtle directional pointer caret by default.
    pub arrow: bool,
    /// Default layout direction (`Ltr` or `Rtl`).
    pub direction: TooltipDirection,
}

impl Default for TooltipProvider {
    fn default() -> Self {
        Self {
            delay_duration: 180,
            skip_delay_duration: 300,
            side_offset: 8.0,
            arrow: true,
            direction: TooltipDirection::Ltr,
        }
    }
}

impl TooltipProvider {
    /// Creates a new [`TooltipProvider`] with sensible shadcn/ui defaults.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the open delay duration in milliseconds.
    #[must_use]
    pub const fn delay_duration(mut self, ms: u32) -> Self {
        self.delay_duration = ms;
        self
    }

    /// Sets the skip-delay window in milliseconds.
    #[must_use]
    pub const fn skip_delay_duration(mut self, ms: u32) -> Self {
        self.skip_delay_duration = ms;
        self
    }

    /// Sets the default distance between trigger and tooltip bubble in logical pixels.
    #[must_use]
    pub const fn side_offset(mut self, offset: f32) -> Self {
        self.side_offset = offset;
        self
    }

    /// Controls whether tooltips render a directional pointer arrow by default.
    #[must_use]
    pub const fn arrow(mut self, arrow: bool) -> Self {
        self.arrow = arrow;
        self
    }

    /// Sets the default text and side mirroring direction.
    #[must_use]
    pub const fn direction(mut self, direction: TooltipDirection) -> Self {
        self.direction = direction;
        self
    }
}

/// Trigger descriptor for [`Tooltip::from_trigger`], enabling disabled-element wrapping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TooltipTrigger {
    /// Underlying trigger node emitted into the arena.
    pub node: NodeId,
    /// Optional hover action ID used for pointer hover detection.
    pub hover_action: Option<ActionId>,
    /// Marks the trigger as wrapping a disabled control (kept hoverable via outer span).
    pub wrap_disabled: bool,
}

impl TooltipTrigger {
    /// Wraps an interactive or static trigger node.
    #[must_use]
    pub const fn new(node: NodeId) -> Self {
        Self {
            node,
            hover_action: None,
            wrap_disabled: false,
        }
    }

    /// Attaches a hover action ID so [`UiArena::is_hovered`] drives open/close smoothly.
    #[must_use]
    pub fn hover_action(mut self, action: impl Into<Action>) -> Self {
        self.hover_action = Some(action.into().id());
        self
    }

    /// Marks the wrapped control as disabled while keeping the outer trigger span hoverable.
    #[must_use]
    pub const fn wrap_disabled(mut self, disabled: bool) -> Self {
        self.wrap_disabled = disabled;
        self
    }
}

/// Composable content specification for [`Tooltip`].
#[derive(Debug, Clone)]
pub struct TooltipContent<'a> {
    /// Primary tooltip label text.
    pub text: Cow<'a, str>,
    /// Optional keyboard shortcut keycap displayed alongside the label.
    pub shortcut: Option<Cow<'a, str>>,
    /// Side relative to the trigger (`Top`, `Bottom`, `Left`, `Right`).
    pub side: TooltipPlacement,
    /// Optional override for gap distance from trigger in logical pixels.
    pub side_offset: Option<f32>,
    /// Optional override for showing the directional caret arrow.
    pub arrow: Option<bool>,
    /// Optional override for text/side direction (`Ltr` or `Rtl`).
    pub direction: Option<TooltipDirection>,
    /// Per-instance style overrides.
    pub style: TooltipStyle,
}

impl<'a> TooltipContent<'a> {
    /// Creates a new [`TooltipContent`] with label text.
    #[must_use]
    pub fn new(text: impl Into<Cow<'a, str>>) -> Self {
        Self {
            text: text.into(),
            shortcut: None,
            side: TooltipPlacement::Top,
            side_offset: None,
            arrow: None,
            direction: None,
            style: TooltipStyle::default(),
        }
    }

    /// Adds a keyboard shortcut badge (e.g. `"Ctrl+S"` or `"Cmd+K"`).
    #[must_use]
    pub fn shortcut(mut self, shortcut: impl Into<Cow<'a, str>>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Sets the side placement relative to the trigger.
    #[must_use]
    pub const fn side(mut self, side: TooltipPlacement) -> Self {
        self.side = side;
        self
    }

    /// Overrides the distance between trigger and tooltip in logical pixels.
    #[must_use]
    pub const fn side_offset(mut self, offset: f32) -> Self {
        self.side_offset = Some(offset);
        self
    }

    /// Controls whether the directional pointer arrow is rendered.
    #[must_use]
    pub const fn arrow(mut self, arrow: bool) -> Self {
        self.arrow = Some(arrow);
        self
    }

    /// Overrides the layout direction (`Ltr` or `Rtl`).
    #[must_use]
    pub const fn direction(mut self, direction: TooltipDirection) -> Self {
        self.direction = Some(direction);
        self
    }

    /// Applies per-instance [`TooltipStyle`] overrides.
    #[must_use]
    pub const fn style(mut self, style: TooltipStyle) -> Self {
        self.style = style;
        self
    }
}

/// Per-instance style overrides for [`Tooltip`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TooltipStyle {
    /// Override tooltip background colour.
    pub bg: Option<Rgba>,
    /// Override tooltip text colour.
    pub fg: Option<Rgba>,
    /// Override tooltip border colour.
    pub border: Option<Rgba>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
    /// Override horizontal padding in logical pixels.
    pub pad_x: Option<f32>,
    /// Override vertical padding in logical pixels.
    pub pad_y: Option<f32>,
    /// Override text font size in logical pixels.
    pub font_size: Option<f32>,
    /// Override stacking z-index.
    pub z_index: Option<i32>,
}

/// Fully resolved visual properties for [`Tooltip`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedTooltipStyle {
    /// Tooltip background colour.
    pub bg: Rgba,
    /// Tooltip text colour.
    pub fg: Rgba,
    /// Tooltip border colour.
    pub border: Rgba,
    /// Corner radius in logical pixels.
    pub radius: f32,
    /// Horizontal padding in logical pixels.
    pub pad_x: f32,
    /// Vertical padding in logical pixels.
    pub pad_y: f32,
    /// Font size in logical pixels.
    pub font_size: f32,
    /// Stacking z-index layer.
    pub z_index: i32,
}

/// Pure style-resolution function for [`Tooltip`].
#[must_use]
pub fn resolve_tooltip_style(theme: &EayTheme, overrides: TooltipStyle) -> ResolvedTooltipStyle {
    let c = &theme.colors;
    ResolvedTooltipStyle {
        bg: overrides.bg.unwrap_or(c.accent),
        fg: overrides.fg.unwrap_or(c.on_accent),
        border: overrides.border.unwrap_or(c.border_strong),
        radius: overrides.radius.unwrap_or(theme.radius.sm),
        pad_x: overrides.pad_x.unwrap_or(10.0),
        pad_y: overrides.pad_y.unwrap_or(5.0),
        font_size: overrides.font_size.unwrap_or(theme.type_scale.caption),
        z_index: overrides.z_index.unwrap_or(TOOLTIP_Z_INDEX),
    }
}
