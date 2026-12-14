use std::borrow::Cow;

use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div, text, text_weighted};

#[cfg(doc)]
use super::Card;
use crate::BORDER_W;

/// Size preset for [`Card`] controlling its default `--card-spacing` inset and section gap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CardSize {
    /// Standard spacing (`16.0` px, equivalent to `--spacing(4)`).
    #[default]
    Default,
    /// Compact spacing (`12.0` px, equivalent to `--spacing(3)`).
    Sm,
}

impl CardSize {
    /// Returns the default logical spacing in pixels (`--card-spacing`) for this size tier.
    #[must_use]
    pub const fn default_spacing(self) -> f32 {
        match self {
            Self::Default => 16.0,
            Self::Sm => 12.0,
        }
    }
}

/// Reading/layout direction for [`Card`] header actions and footer alignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CardDirection {
    /// Left-to-right layout (title left, action right).
    #[default]
    Ltr,
    /// Right-to-left layout (action left, title right, end-aligned content).
    Rtl,
}

/// Per-instance style overrides for [`Card`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CardStyle {
    /// Override surface background colour.
    pub bg: Option<Rgba>,
    /// Override border colour.
    pub border: Option<Rgba>,
    /// Override border thickness in logical pixels.
    pub border_width: Option<f32>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
    /// Override `--card-spacing` inset padding in logical pixels.
    pub padding: Option<f32>,
    /// Override vertical gap between children in logical pixels.
    pub gap: Option<f32>,
    /// Override footer bar background colour.
    pub footer_bg: Option<Rgba>,
}

/// Resolved visual properties for [`Card`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedCardStyle {
    /// Surface background colour.
    pub bg: Rgba,
    /// Border colour.
    pub border: Rgba,
    /// Border thickness in logical pixels.
    pub border_width: f32,
    /// Corner radius in logical pixels.
    pub radius: f32,
    /// Inset spacing (`--card-spacing`) in logical pixels.
    pub padding: f32,
    /// Vertical gap between sections in logical pixels.
    pub gap: f32,
    /// Footer bar background colour.
    pub footer_bg: Rgba,
}

/// Resolves a [`Card`]'s visual properties from `theme` and `overrides`.
#[must_use]
pub fn resolve_card_style(theme: &EayTheme, overrides: CardStyle) -> ResolvedCardStyle {
    ResolvedCardStyle {
        bg: overrides.bg.unwrap_or(theme.colors.surface),
        border: overrides.border.unwrap_or(theme.colors.border),
        border_width: overrides.border_width.unwrap_or(BORDER_W),
        radius: overrides.radius.unwrap_or(theme.radius.lg),
        padding: overrides
            .padding
            .unwrap_or(CardSize::Default.default_spacing()),
        gap: overrides.gap.unwrap_or(CardSize::Default.default_spacing()),
        footer_bg: overrides.footer_bg.unwrap_or(theme.colors.elevated),
    }
}

/// Composable title primitive (`CardTitle`) for a [`CardHeader`].
#[derive(Debug, Clone)]
pub struct CardTitle<'a> {
    text: Cow<'a, str>,
}

impl<'a> CardTitle<'a> {
    /// Creates a new [`CardTitle`].
    #[must_use]
    pub fn new(text: impl Into<Cow<'a, str>>) -> Self {
        Self { text: text.into() }
    }

    /// Emits the card title into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        text_weighted(
            arena,
            self.text,
            theme.colors.text,
            theme.type_scale.label,
            theme.font.heading_weight,
        )
    }
}

/// Composable muted description primitive (`CardDescription`) for a [`CardHeader`].
#[derive(Debug, Clone)]
pub struct CardDescription<'a> {
    text: Cow<'a, str>,
}

impl<'a> CardDescription<'a> {
    /// Creates a new [`CardDescription`].
    #[must_use]
    pub fn new(text: impl Into<Cow<'a, str>>) -> Self {
        Self { text: text.into() }
    }

    /// Emits the muted card description into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        text(
            arena,
            self.text,
            theme.colors.text_muted,
            theme.type_scale.small,
        )
    }
}

/// Composable top-right (or top-left in RTL) header action slot (`CardAction`).
#[derive(Debug, Clone, Copy)]
pub struct CardAction {
    child: NodeId,
}

impl CardAction {
    /// Wraps `child` as a [`CardAction`] slot.
    #[must_use]
    pub const fn new(child: NodeId) -> Self {
        Self { child }
    }

    /// Emits the card action wrapper into `arena`.
    pub fn build(self, arena: &mut UiArena, _theme: &EayTheme) -> NodeId {
        div()
            .row()
            .shrink_0()
            .items_center()
            .child(self.child)
            .build(arena)
    }
}

/// Composable header section (`CardHeader`) pairing title, optional description, and optional action.
#[derive(Debug, Clone)]
pub struct CardHeader<'a> {
    title: Option<Cow<'a, str>>,
    description: Option<Cow<'a, str>>,
    action: Option<NodeId>,
    children: Vec<NodeId>,
    spacing: f32,
    border_bottom: bool,
    direction: CardDirection,
}

impl<'a> Default for CardHeader<'a> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> CardHeader<'a> {
    /// Creates an empty [`CardHeader`] ready for composition.
    #[must_use]
    pub fn new() -> Self {
        Self {
            title: None,
            description: None,
            action: None,
            children: Vec::new(),
            spacing: CardSize::Default.default_spacing(),
            border_bottom: false,
            direction: CardDirection::Ltr,
        }
    }

    /// Sets the [`CardTitle`] text.
    #[must_use]
    pub fn title(mut self, title: impl Into<Cow<'a, str>>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the [`CardDescription`] text.
    #[must_use]
    pub fn description(mut self, description: impl Into<Cow<'a, str>>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets the [`CardAction`] node placed opposite the title.
    #[must_use]
    pub fn action(mut self, action: NodeId) -> Self {
        self.action = Some(action);
        self
    }

    /// Appends a custom child node inside the header text column.
    #[must_use]
    pub fn child(mut self, child: NodeId) -> Self {
        self.children.push(child);
        self
    }

    /// Sets the horizontal inset spacing (`--card-spacing`) in logical pixels.
    #[must_use]
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing.max(0.0);
        self
    }

    /// Adds a bottom hairline divider below the header (`[.border-b]:pb-(--card-spacing)`).
    #[must_use]
    pub fn border_bottom(mut self, enabled: bool) -> Self {
        self.border_bottom = enabled;
        self
    }

    /// Sets reading direction (`Ltr` or `Rtl`).
    #[must_use]
    pub fn direction(mut self, direction: CardDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Emits the header section into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let mut text_nodes = Vec::new();
        if let Some(title) = self.title {
            text_nodes.push(CardTitle::new(title).build(arena, theme));
        }
        if let Some(desc) = self.description {
            text_nodes.push(CardDescription::new(desc).build(arena, theme));
        }
        text_nodes.extend(self.children);

        let mut text_col = div()
            .col()
            .grow(1.0)
            .min_w(0.0)
            .gap(4.0)
            .children(text_nodes);
        if self.direction == CardDirection::Rtl {
            text_col = text_col.items_end();
        }
        let text_col_id = text_col.build(arena);

        let row = if let Some(act) = self.action {
            let act_wrap = CardAction::new(act).build(arena, theme);
            let pair = match self.direction {
                CardDirection::Ltr => [text_col_id, act_wrap],
                CardDirection::Rtl => [act_wrap, text_col_id],
            };
            div()
                .row()
                .w_full()
                .items_start()
                .justify_between()
                .gap(theme.space.sm)
                .px(self.spacing)
                .children(pair)
                .build(arena)
        } else {
            div()
                .row()
                .w_full()
                .px(self.spacing)
                .child(text_col_id)
                .build(arena)
        };

        if self.border_bottom {
            let spacer = div().w_full().h(self.spacing).build(arena);
            let line = div()
                .w_full()
                .h(BORDER_W)
                .bg(theme.colors.border)
                .build(arena);
            div()
                .col()
                .w_full()
                .children([row, spacer, line])
                .build(arena)
        } else {
            row
        }
    }
}

/// Composable content body (`CardContent`) inset by `--card-spacing`, with optional edge-to-edge bleed.
#[derive(Debug, Clone)]
pub struct CardContent {
    children: Vec<NodeId>,
    spacing: f32,
    gap: f32,
    edge_to_edge: bool,
    direction: CardDirection,
}

impl Default for CardContent {
    fn default() -> Self {
        Self::new()
    }
}

impl CardContent {
    /// Creates an empty [`CardContent`] body.
    #[must_use]
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
            spacing: CardSize::Default.default_spacing(),
            gap: 12.0,
            edge_to_edge: false,
            direction: CardDirection::Ltr,
        }
    }

    /// Appends a single child node.
    #[must_use]
    pub fn child(mut self, child: NodeId) -> Self {
        self.children.push(child);
        self
    }

    /// Appends multiple child nodes.
    #[must_use]
    pub fn children(mut self, children: impl IntoIterator<Item = NodeId>) -> Self {
        self.children.extend(children);
        self
    }

    /// Sets the horizontal inset spacing (`--card-spacing`) in logical pixels.
    #[must_use]
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing.max(0.0);
        self
    }

    /// Sets the vertical gap between children in logical pixels.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.0);
        self
    }

    /// Removes horizontal inset padding so content bleeds edge-to-edge (`-mx-(--card-spacing)`).
    #[must_use]
    pub fn edge_to_edge(mut self, enabled: bool) -> Self {
        self.edge_to_edge = enabled;
        self
    }

    /// Sets reading direction (`Ltr` or `Rtl`).
    #[must_use]
    pub fn direction(mut self, direction: CardDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Emits the card content container into `arena`.
    pub fn build(self, arena: &mut UiArena, _theme: &EayTheme) -> NodeId {
        let mut col = div()
            .col()
            .w_full()
            .gap(self.gap)
            .px(if self.edge_to_edge { 0.0 } else { self.spacing })
            .children(self.children);
        if self.direction == CardDirection::Rtl {
            col = col.items_end();
        }
        col.build(arena)
    }
}

/// Composable bottom footer bar (`CardFooter`) with top hairline border and subtle muted surface.
#[derive(Debug, Clone)]
pub struct CardFooter {
    children: Vec<NodeId>,
    spacing: f32,
    gap: f32,
    direction: CardDirection,
    bg: Option<Rgba>,
}

impl Default for CardFooter {
    fn default() -> Self {
        Self::new()
    }
}

impl CardFooter {
    /// Creates an empty [`CardFooter`] bar.
    #[must_use]
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
            spacing: CardSize::Default.default_spacing(),
            gap: 8.0,
            direction: CardDirection::Ltr,
            bg: None,
        }
    }

    /// Appends a single child node into the footer row.
    #[must_use]
    pub fn child(mut self, child: NodeId) -> Self {
        self.children.push(child);
        self
    }

    /// Appends multiple child nodes into the footer row.
    #[must_use]
    pub fn children(mut self, children: impl IntoIterator<Item = NodeId>) -> Self {
        self.children.extend(children);
        self
    }

    /// Sets the uniform footer padding (`--card-spacing`) in logical pixels.
    #[must_use]
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing.max(0.0);
        self
    }

    /// Sets the horizontal gap between footer items.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.0);
        self
    }

    /// Sets reading direction (`Ltr` or `Rtl`).
    #[must_use]
    pub fn direction(mut self, direction: CardDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Overrides the footer background colour.
    #[must_use]
    pub fn bg(mut self, color: Rgba) -> Self {
        self.bg = Some(color);
        self
    }

    /// Emits the bordered footer bar into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let mut items = self.children;
        if self.direction == CardDirection::Rtl {
            items.reverse();
        }
        let line = div()
            .w_full()
            .h(BORDER_W)
            .bg(theme.colors.border)
            .build(arena);
        let mut row = div()
            .row()
            .w_full()
            .items_center()
            .gap(self.gap)
            .p(self.spacing)
            .bg(self.bg.unwrap_or(theme.colors.elevated))
            .children(items);
        if self.direction == CardDirection::Rtl {
            row = row.justify_end();
        }
        let row_id = row.build(arena);
        div().col().w_full().children([line, row_id]).build(arena)
    }
}
