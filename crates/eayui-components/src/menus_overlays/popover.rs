use eayui_core::{ActionId, EayTheme, NodeId, Rgba, UiArena, div};

use crate::BORDER_W;

/// Default z-index for [`Popover`] and [`HoverCard`] floating surfaces.
pub const POPOVER_Z_INDEX: i32 = 160;


/// Per-instance style overrides for [`Popover`] and [`HoverCard`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PopoverStyle {
    /// Override panel background colour.
    pub bg: Option<Rgba>,
    /// Override panel border colour.
    pub border: Option<Rgba>,
    /// Override panel width in logical pixels.
    pub width: Option<f32>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
}

/// Fully resolved visual properties for [`Popover`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedPopoverStyle {
    /// Panel background colour.
    pub bg: Rgba,
    /// Panel border colour.
    pub border: Rgba,
    /// Panel width in logical pixels.
    pub width: f32,
    /// Corner radius in logical pixels.
    pub radius: f32,
}

/// Pure style-resolution function for [`Popover`].
#[must_use]
pub fn resolve_popover_style(theme: &EayTheme, overrides: PopoverStyle) -> ResolvedPopoverStyle {
    ResolvedPopoverStyle {
        bg: overrides.bg.unwrap_or(theme.colors.elevated),
        border: overrides.border.unwrap_or(theme.colors.border_strong),
        width: overrides.width.unwrap_or(280.0).max(160.0),
        radius: overrides.radius.unwrap_or(theme.radius.lg),
    }
}

/// Z-layered floating content panel anchored below a `trigger` element.
#[derive(Debug, Clone)]
pub struct Popover {
    trigger: NodeId,
    content: NodeId,
    open: bool,
    on_dismiss: Option<ActionId>,
    style: PopoverStyle,
}

impl Popover {
    /// Creates a new [`Popover`] pairing `trigger` with floating `content`.
    #[must_use]
    pub fn new(trigger: NodeId, content: NodeId) -> Self {
        Self {
            trigger,
            content,
            open: false,
            on_dismiss: None,
            style: PopoverStyle::default(),
        }
    }

    /// Controls whether the floating panel is open.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Attaches backdrop scrim dismissal action.
    #[must_use]
    pub fn on_dismiss(mut self, action: ActionId) -> Self {
        self.on_dismiss = Some(action);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: PopoverStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the popover into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        if !self.open {
            return self.trigger;
        }
        let s = resolve_popover_style(theme, self.style);
        let mut children = vec![self.trigger];
        if let Some(dismiss) = self.on_dismiss {
            children.push(
                div()
                    .absolute()
                    .inset_all(0.0)
                    .z_index(POPOVER_Z_INDEX)
                    .on_click(dismiss)
                    .build(arena),
            );
        }
        let panel = div()
            .col()
            .w(s.width)
            .p(theme.space.md)
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(s.radius)
            .shadow_md()
            .z_index(POPOVER_Z_INDEX + 1)
            .child(self.content)
            .build(arena);
        children.push(panel);
        div()
            .col()
            .gap(theme.space.xs)
            .children(children)
            .build(arena)
    }
}

/// Rich preview card floating near a trigger element when hovered/visible.
#[derive(Debug, Clone)]
pub struct HoverCard {
    trigger: NodeId,
    content: NodeId,
    visible: bool,
    style: PopoverStyle,
}

impl HoverCard {
    /// Creates a new [`HoverCard`].
    #[must_use]
    pub fn new(trigger: NodeId, content: NodeId) -> Self {
        Self {
            trigger,
            content,
            visible: false,
            style: PopoverStyle::default(),
        }
    }

    /// Controls whether the hover preview card is visible.
    #[must_use]
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: PopoverStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the hover card into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        Popover::new(self.trigger, self.content)
            .open(self.visible)
            .style(self.style)
            .build(arena, theme)
    }
}

