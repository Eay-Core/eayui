//! Display components: [`Badge`], [`Card`], [`StatTile`], [`AlertBanner`], and [`ProgressBar`].
//!
//! Each component follows the builder + `Style` override pattern so callers
//! get monochrome theme defaults while being able to override colours, spacing,
//! radii, and sizes per instance.

use std::borrow::Cow;

use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div, text, text_bold, text_semibold};

use crate::{
    BORDER_W, BadgeTone, PROGRESS_HEIGHT, PROGRESS_MIN_FILL, TINT_BADGE, TINT_BANNER,
    TINT_BANNER_BORDER,
};

// ---------------------------------------------------------------------------
// Badge
// ---------------------------------------------------------------------------

/// Per-instance style overrides for [`Badge`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct BadgeStyle {
    /// Override background fill colour.
    pub bg: Option<Rgba>,
    /// Override label foreground colour.
    pub fg: Option<Rgba>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
    /// Override horizontal padding in logical pixels.
    pub pad_x: Option<f32>,
    /// Override vertical padding in logical pixels.
    pub pad_y: Option<f32>,
    /// Override label font size in logical pixels.
    pub font_size: Option<f32>,
}

/// Resolved visual properties for [`Badge`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedBadgeStyle {
    /// Background fill colour.
    pub bg: Rgba,
    /// Label foreground colour.
    pub fg: Rgba,
    /// Corner radius in logical pixels.
    pub radius: f32,
    /// Horizontal padding in logical pixels.
    pub pad_x: f32,
    /// Vertical padding in logical pixels.
    pub pad_y: f32,
    /// Label font size in logical pixels.
    pub font_size: f32,
}

/// Resolves a [`Badge`]'s visual properties from `theme`, `tone`, and `overrides`.
#[must_use]
pub fn resolve_badge_style(
    theme: &EayTheme,
    tone: BadgeTone,
    overrides: BadgeStyle,
) -> ResolvedBadgeStyle {
    let c = &theme.colors;
    let (default_bg, default_fg) = match tone {
        BadgeTone::Neutral => (c.elevated, c.text_secondary),
        BadgeTone::Accent => (c.accent_subtle, c.accent),
        BadgeTone::Success => (c.success.with_alpha(TINT_BADGE), c.success),
        BadgeTone::Warning => (c.warning.with_alpha(TINT_BADGE), c.warning),
        BadgeTone::Danger => (c.danger.with_alpha(TINT_BADGE), c.danger),
    };

    ResolvedBadgeStyle {
        bg: overrides.bg.unwrap_or(default_bg),
        fg: overrides.fg.unwrap_or(default_fg),
        radius: overrides.radius.unwrap_or(theme.radius.sm),
        pad_x: overrides.pad_x.unwrap_or(theme.space.sm),
        pad_y: overrides.pad_y.unwrap_or(theme.space.xs),
        font_size: overrides.font_size.unwrap_or(theme.type_scale.caption),
    }
}

/// A small non-interactive status label.
#[derive(Debug, Clone)]
pub struct Badge<'a> {
    label: Cow<'a, str>,
    tone: BadgeTone,
    style: BadgeStyle,
}

impl<'a> Badge<'a> {
    /// Creates a new neutral [`Badge`].
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            label: label.into(),
            tone: BadgeTone::Neutral,
            style: BadgeStyle::default(),
        }
    }

    /// Sets the semantic tone.
    #[must_use]
    pub fn tone(mut self, tone: BadgeTone) -> Self {
        self.tone = tone;
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: BadgeStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the badge into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_badge_style(theme, self.tone, self.style);
        let txt = text(arena, self.label, s.fg, s.font_size);
        div()
            .row()
            .items_center()
            .justify_center()
            .px(s.pad_x)
            .py(s.pad_y)
            .bg(s.bg)
            .rounded(s.radius)
            .child(txt)
            .build(arena)
    }
}

// ---------------------------------------------------------------------------
// Card
// ---------------------------------------------------------------------------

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
        padding: overrides.padding.unwrap_or(CardSize::Default.default_spacing()),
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
        text_semibold(arena, self.text, theme.colors.text, theme.type_scale.label)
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
        text(arena, self.text, theme.colors.text_muted, theme.type_scale.small)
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

        let mut text_col = div().col().grow(1.0).min_w(0.0).gap(4.0).children(text_nodes);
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

/// A composable bordered surface container (`Card`) with `--card-spacing`, size presets,
/// optional cover media, header (`title`/`description`/`action`), inset or edge-to-edge
/// content, bordered footer, and RTL support.
#[derive(Debug, Clone)]
pub struct Card<'a> {
    title: Option<Cow<'a, str>>,
    subtitle: Option<Cow<'a, str>>,
    action: Option<NodeId>,
    header_border: bool,
    media: Option<NodeId>,
    children: Vec<NodeId>,
    edge_to_edge_nodes: Vec<NodeId>,
    footer_children: Vec<NodeId>,
    raw_sections: Vec<NodeId>,
    size: CardSize,
    spacing: Option<f32>,
    direction: CardDirection,
    width: Option<f32>,
    style: CardStyle,
}

impl<'a> Card<'a> {
    /// Creates a new [`Card`] with a header title (shorthand for `CardHeader`).
    #[must_use]
    pub fn new(title: impl Into<Cow<'a, str>>) -> Self {
        Self {
            title: Some(title.into()),
            subtitle: None,
            action: None,
            header_border: false,
            media: None,
            children: Vec::new(),
            edge_to_edge_nodes: Vec::new(),
            footer_children: Vec::new(),
            raw_sections: Vec::new(),
            size: CardSize::Default,
            spacing: None,
            direction: CardDirection::Ltr,
            width: None,
            style: CardStyle::default(),
        }
    }

    /// Creates a headless [`Card`] root for manual composition with [`CardHeader`],
    /// [`CardContent`], and [`CardFooter`].
    #[must_use]
    pub fn root() -> Self {
        Self {
            title: None,
            subtitle: None,
            action: None,
            header_border: false,
            media: None,
            children: Vec::new(),
            edge_to_edge_nodes: Vec::new(),
            footer_children: Vec::new(),
            raw_sections: Vec::new(),
            size: CardSize::Default,
            spacing: None,
            direction: CardDirection::Ltr,
            width: None,
            style: CardStyle::default(),
        }
    }

    /// Sets an optional muted subtitle (`CardDescription`) below the title.
    #[must_use]
    pub fn subtitle(mut self, subtitle: impl Into<Cow<'a, str>>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Alias for [`Card::subtitle`] matching shadcn/ui `CardDescription`.
    #[must_use]
    pub fn description(self, description: impl Into<Cow<'a, str>>) -> Self {
        self.subtitle(description)
    }

    /// Places an action node (`CardAction`, e.g. a button or badge) in the header corner.
    #[must_use]
    pub fn action(mut self, action: NodeId) -> Self {
        self.action = Some(action);
        self
    }

    /// Adds a bottom hairline divider below the card header.
    #[must_use]
    pub fn header_border(mut self, enabled: bool) -> Self {
        self.header_border = enabled;
        self
    }

    /// Renders an edge-to-edge top cover image/media node flush against the top corners (`pt-0`).
    #[must_use]
    pub fn media(mut self, media: NodeId) -> Self {
        self.media = Some(media);
        self
    }

    /// Appends a single child node into the inset [`CardContent`] body.
    #[must_use]
    pub fn child(mut self, child: NodeId) -> Self {
        self.children.push(child);
        self
    }

    /// Appends multiple child nodes into the inset [`CardContent`] body.
    #[must_use]
    pub fn children(mut self, children: impl IntoIterator<Item = NodeId>) -> Self {
        self.children.extend(children);
        self
    }

    /// Appends an edge-to-edge full-bleed content node (`-mx-(--card-spacing)`).
    /// When followed immediately by a footer, removes the gap above the footer (`-mb-(--card-spacing)`).
    #[must_use]
    pub fn edge_to_edge(mut self, node: NodeId) -> Self {
        self.edge_to_edge_nodes.push(node);
        self
    }

    /// Appends a single footer node into the bordered muted [`CardFooter`] bar.
    #[must_use]
    pub fn footer(mut self, node: NodeId) -> Self {
        self.footer_children.push(node);
        self
    }

    /// Appends multiple footer nodes into the bordered muted [`CardFooter`] bar.
    #[must_use]
    pub fn footer_children(mut self, nodes: impl IntoIterator<Item = NodeId>) -> Self {
        self.footer_children.extend(nodes);
        self
    }

    /// Appends pre-built standalone sections (e.g. [`CardHeader`], [`CardContent`], [`CardFooter`])
    /// directly inside a [`Card::root`] container.
    #[must_use]
    pub fn section(mut self, section: NodeId) -> Self {
        self.raw_sections.push(section);
        self
    }

    /// Appends multiple pre-built standalone sections inside a [`Card::root`] container.
    #[must_use]
    pub fn sections(mut self, sections: impl IntoIterator<Item = NodeId>) -> Self {
        self.raw_sections.extend(sections);
        self
    }

    /// Sets the card size tier (`CardSize::Default` = `16px`, `CardSize::Sm` = `12px`).
    #[must_use]
    pub fn size(mut self, size: CardSize) -> Self {
        self.size = size;
        self
    }

    /// Overrides the shared `--card-spacing` token (section gap, content inset, footer padding).
    #[must_use]
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = Some(spacing.max(0.0));
        self
    }

    /// Sets the reading/layout direction (`CardDirection::Ltr` or `CardDirection::Rtl`).
    #[must_use]
    pub fn direction(mut self, direction: CardDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Sets an explicit fixed width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(40.0));
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: CardStyle) -> Self {
        self.style = style;
        self
    }

    /// Returns the resolved `--card-spacing` value for this card instance.
    #[must_use]
    pub fn resolved_spacing(&self) -> f32 {
        self.spacing
            .or(self.style.padding)
            .unwrap_or_else(|| self.size.default_spacing())
    }

    /// Emits the card into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let card_spacing = self.resolved_spacing();
        let s = resolve_card_style(theme, self.style);
        let section_gap = self.style.gap.unwrap_or(card_spacing);

        let has_media = self.media.is_some();
        let has_footer = !self.footer_children.is_empty();
        let has_edge_to_edge = !self.edge_to_edge_nodes.is_empty();

        let mut parts: Vec<NodeId> = Vec::new();

        // Top inset (`pt-(--card-spacing)`, omitted when cover media is first child -> `pt-0`)
        if !has_media && card_spacing > 0.0 {
            parts.push(div().w_full().h(card_spacing).build(arena));
        }

        if let Some(media) = self.media {
            parts.push(div().col().w_full().clip().child(media).build(arena));
        }

        // Optional built-in header (`CardHeader`)
        let has_header = self.title.is_some() || self.subtitle.is_some() || self.action.is_some();
        if has_header {
            if has_media && section_gap > 0.0 {
                parts.push(div().w_full().h(section_gap).build(arena));
            }
            let mut hdr = CardHeader::new()
                .spacing(card_spacing)
                .border_bottom(self.header_border)
                .direction(self.direction);
            if let Some(title) = self.title {
                hdr = hdr.title(title);
            }
            if let Some(desc) = self.subtitle {
                hdr = hdr.description(desc);
            }
            if let Some(act) = self.action {
                hdr = hdr.action(act);
            }
            parts.push(hdr.build(arena, theme));
        }

        // Inset body (`CardContent`)
        if !self.children.is_empty() {
            if (has_header || has_media) && section_gap > 0.0 {
                parts.push(div().w_full().h(section_gap).build(arena));
            }
            let body = CardContent::new()
                .spacing(card_spacing)
                .gap(theme.space.sm)
                .direction(self.direction)
                .children(self.children)
                .build(arena, theme);
            parts.push(body);
        }

        // Edge-to-edge full-bleed content (`-mx-(--card-spacing)`)
        if has_edge_to_edge {
            if (has_header || has_media || !parts.is_empty()) && section_gap > 0.0 {
                parts.push(div().w_full().h(section_gap).build(arena));
            }
            let bleed = CardContent::new()
                .spacing(card_spacing)
                .gap(theme.space.xs)
                .edge_to_edge(true)
                .direction(self.direction)
                .children(self.edge_to_edge_nodes)
                .build(arena, theme);
            parts.push(bleed);
        }

        // Raw composed sections (when using Card::root().sections([...]))
        for (i, sec) in self.raw_sections.into_iter().enumerate() {
            if (i > 0 || has_header || has_media) && section_gap > 0.0 {
                parts.push(div().w_full().h(section_gap).build(arena));
            }
            parts.push(sec);
        }

        // Footer bar (`CardFooter`) — omits bottom card padding (`pb-0`) and omits gap after edge-to-edge
        if has_footer {
            if !has_edge_to_edge && section_gap > 0.0 {
                parts.push(div().w_full().h(section_gap).build(arena));
            }
            let footer = CardFooter::new()
                .spacing(card_spacing)
                .direction(self.direction)
                .bg(s.footer_bg)
                .children(self.footer_children)
                .build(arena, theme);
            parts.push(footer);
        } else if card_spacing > 0.0 {
            parts.push(div().w_full().h(card_spacing).build(arena));
        }

        let mut root = div()
            .col()
            .bg(s.bg)
            .border(s.border_width, s.border)
            .rounded(s.radius)
            .clip()
            .children(parts);
        if let Some(w) = self.width {
            root = root.w(w);
        }
        root.build(arena)
    }
}

// ---------------------------------------------------------------------------
// StatTile
// ---------------------------------------------------------------------------

/// Per-instance style overrides for [`StatTile`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct StatTileStyle {
    /// Override surface background colour.
    pub bg: Option<Rgba>,
    /// Override border colour.
    pub border: Option<Rgba>,
    /// Override border thickness in logical pixels.
    pub border_width: Option<f32>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
    /// Override inner padding in logical pixels.
    pub padding: Option<f32>,
}

/// Resolved visual properties for [`StatTile`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedStatTileStyle {
    /// Surface background colour.
    pub bg: Rgba,
    /// Border colour.
    pub border: Rgba,
    /// Border thickness in logical pixels.
    pub border_width: f32,
    /// Corner radius in logical pixels.
    pub radius: f32,
    /// Inner padding in logical pixels.
    pub padding: f32,
}

/// Resolves a [`StatTile`]'s visual properties from `theme` and `overrides`.
#[must_use]
pub fn resolve_stat_tile_style(
    theme: &EayTheme,
    overrides: StatTileStyle,
) -> ResolvedStatTileStyle {
    ResolvedStatTileStyle {
        bg: overrides.bg.unwrap_or(theme.colors.surface),
        border: overrides.border.unwrap_or(theme.colors.border),
        border_width: overrides.border_width.unwrap_or(BORDER_W),
        radius: overrides.radius.unwrap_or(theme.radius.md),
        padding: overrides.padding.unwrap_or(theme.space.lg),
    }
}

/// A labelled metric tile, optionally followed by a [`Badge`].
#[derive(Debug, Clone)]
pub struct StatTile<'a> {
    label: Cow<'a, str>,
    value: Cow<'a, str>,
    tag: Option<(Cow<'a, str>, BadgeTone)>,
    style: StatTileStyle,
}

impl<'a> StatTile<'a> {
    /// Creates a new [`StatTile`] with a label and primary value.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, value: impl Into<Cow<'a, str>>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            tag: None,
            style: StatTileStyle::default(),
        }
    }

    /// Attaches a status badge beside the metric value.
    #[must_use]
    pub fn tag(mut self, label: impl Into<Cow<'a, str>>, tone: BadgeTone) -> Self {
        self.tag = Some((label.into(), tone));
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: StatTileStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the stat tile into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_stat_tile_style(theme, self.style);
        let c = &theme.colors;
        let lbl = text(arena, self.label, c.text_muted, theme.type_scale.caption);
        let val = text_bold(arena, self.value, c.text, theme.type_scale.title);

        let mut row_items = vec![val];
        if let Some((tag_text, tone)) = self.tag {
            row_items.push(Badge::new(tag_text).tone(tone).build(arena, theme));
        }

        let value_row = div()
            .row()
            .items_center()
            .gap(theme.space.sm)
            .children(row_items)
            .build(arena);

        div()
            .col()
            .gap(theme.space.sm)
            .p(s.padding)
            .grow(1.0)
            .bg(s.bg)
            .border(s.border_width, s.border)
            .rounded(s.radius)
            .child(lbl)
            .child(value_row)
            .build(arena)
    }
}

// ---------------------------------------------------------------------------
// AlertBanner
// ---------------------------------------------------------------------------

/// Per-instance style overrides for [`AlertBanner`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AlertBannerStyle {
    /// Override background tint colour.
    pub bg: Option<Rgba>,
    /// Override border colour.
    pub border: Option<Rgba>,
    /// Override title accent colour.
    pub accent: Option<Rgba>,
    /// Override border thickness in logical pixels.
    pub border_width: Option<f32>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
    /// Override inner padding in logical pixels.
    pub padding: Option<f32>,
}

/// Resolved visual properties for [`AlertBanner`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedAlertBannerStyle {
    /// Background tint colour.
    pub bg: Rgba,
    /// Border colour.
    pub border: Rgba,
    /// Title accent colour.
    pub accent: Rgba,
    /// Border thickness in logical pixels.
    pub border_width: f32,
    /// Corner radius in logical pixels.
    pub radius: f32,
    /// Inner padding in logical pixels.
    pub padding: f32,
}

/// Resolves an [`AlertBanner`]'s visual properties from `theme`, `tone`, and `overrides`.
#[must_use]
pub fn resolve_alert_banner_style(
    theme: &EayTheme,
    tone: BadgeTone,
    overrides: AlertBannerStyle,
) -> ResolvedAlertBannerStyle {
    let c = &theme.colors;
    let base_accent = match tone {
        BadgeTone::Accent | BadgeTone::Neutral => c.accent,
        BadgeTone::Success => c.success,
        BadgeTone::Warning => c.warning,
        BadgeTone::Danger => c.danger,
    };
    let accent = overrides.accent.unwrap_or(base_accent);

    ResolvedAlertBannerStyle {
        bg: overrides
            .bg
            .unwrap_or_else(|| accent.with_alpha(TINT_BANNER)),
        border: overrides
            .border
            .unwrap_or_else(|| accent.with_alpha(TINT_BANNER_BORDER)),
        accent,
        border_width: overrides.border_width.unwrap_or(BORDER_W),
        radius: overrides.radius.unwrap_or(theme.radius.md),
        padding: overrides.padding.unwrap_or(theme.space.md),
    }
}

/// A tinted full-width message with a title line and body text.
#[derive(Debug, Clone)]
pub struct AlertBanner<'a> {
    title: Cow<'a, str>,
    message: Cow<'a, str>,
    tone: BadgeTone,
    style: AlertBannerStyle,
}

impl<'a> AlertBanner<'a> {
    /// Creates a new neutral [`AlertBanner`].
    #[must_use]
    pub fn new(title: impl Into<Cow<'a, str>>, message: impl Into<Cow<'a, str>>) -> Self {
        Self {
            title: title.into(),
            message: message.into(),
            tone: BadgeTone::Neutral,
            style: AlertBannerStyle::default(),
        }
    }

    /// Sets the semantic tone.
    #[must_use]
    pub fn tone(mut self, tone: BadgeTone) -> Self {
        self.tone = tone;
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: AlertBannerStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the alert banner into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_alert_banner_style(theme, self.tone, self.style);
        let t_node = text(arena, self.title, s.accent, theme.type_scale.body);
        let m_node = text(
            arena,
            self.message,
            theme.colors.text_secondary,
            theme.type_scale.small,
        );

        div()
            .col()
            .gap(theme.space.xs)
            .p(s.padding)
            .bg(s.bg)
            .border(s.border_width, s.border)
            .rounded(s.radius)
            .child(t_node)
            .child(m_node)
            .build(arena)
    }
}

// ---------------------------------------------------------------------------
// ProgressBar
// ---------------------------------------------------------------------------

/// Per-instance style overrides for [`ProgressBar`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ProgressBarStyle {
    /// Override track background colour.
    pub track_bg: Option<Rgba>,
    /// Override fill colour.
    pub fill_bg: Option<Rgba>,
    /// Override bar height in logical pixels.
    pub height: Option<f32>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
}

/// Resolved visual properties for [`ProgressBar`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedProgressBarStyle {
    /// Track background colour.
    pub track_bg: Rgba,
    /// Fill colour.
    pub fill_bg: Rgba,
    /// Bar height in logical pixels.
    pub height: f32,
    /// Corner radius in logical pixels.
    pub radius: f32,
}

/// Resolves a [`ProgressBar`]'s visual properties from `theme` and `overrides`.
#[must_use]
pub fn resolve_progress_bar_style(
    theme: &EayTheme,
    overrides: ProgressBarStyle,
) -> ResolvedProgressBarStyle {
    ResolvedProgressBarStyle {
        track_bg: overrides.track_bg.unwrap_or(theme.colors.elevated),
        fill_bg: overrides.fill_bg.unwrap_or(theme.colors.accent),
        height: overrides.height.unwrap_or(PROGRESS_HEIGHT),
        radius: overrides.radius.unwrap_or(theme.radius.sm),
    }
}

/// A horizontal bar showing `ratio` (`0.0..=1.0`) of `width` filled.
#[derive(Debug, Clone, Copy)]
pub struct ProgressBar {
    width: f32,
    ratio: f32,
    style: ProgressBarStyle,
}

impl ProgressBar {
    /// Creates a new [`ProgressBar`] with `width` (logical px) and `ratio` (`0.0..=1.0`).
    #[must_use]
    pub fn new(width: f32, ratio: f32) -> Self {
        Self {
            width,
            ratio,
            style: ProgressBarStyle::default(),
        }
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: ProgressBarStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the progress bar into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_progress_bar_style(theme, self.style);
        let fill_w = (self.width * self.ratio.clamp(0.0, 1.0)).max(PROGRESS_MIN_FILL);

        let fill = div()
            .h(s.height)
            .w(fill_w)
            .bg(s.fill_bg)
            .rounded(s.radius)
            .build(arena);

        div()
            .row()
            .w(self.width)
            .h(s.height)
            .bg(s.track_bg)
            .rounded(s.radius)
            .child(fill)
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn badge_style_should_use_elevated_for_neutral_and_allow_override() {
        let t = EayTheme::dark();
        let neutral = resolve_badge_style(&t, BadgeTone::Neutral, BadgeStyle::default());
        assert_eq!(neutral.bg, t.colors.elevated);
        assert_eq!(neutral.fg, t.colors.text_secondary);

        let custom = Rgba::hex(0x123456);
        let overridden = resolve_badge_style(
            &t,
            BadgeTone::Neutral,
            BadgeStyle {
                bg: Some(custom),
                ..Default::default()
            },
        );
        assert_eq!(overridden.bg, custom);
    }

    #[test]
    fn card_and_stat_tile_should_use_theme_surface_and_space_lg() {
        let t = EayTheme::light();
        let card_s = resolve_card_style(&t, CardStyle::default());
        assert_eq!(card_s.bg, t.colors.surface);
        assert_eq!(card_s.padding, t.space.lg);
        assert_eq!(card_s.gap, t.space.md);

        let tile_s = resolve_stat_tile_style(&t, StatTileStyle::default());
        assert_eq!(tile_s.bg, t.colors.surface);
        assert_eq!(tile_s.padding, t.space.lg);
    }

    #[test]
    fn alert_banner_should_tint_from_tone_and_allow_accent_override() {
        let t = EayTheme::dark();
        let s = resolve_alert_banner_style(&t, BadgeTone::Warning, AlertBannerStyle::default());
        assert_eq!(s.accent, t.colors.warning);
        assert_eq!(s.padding, t.space.md);
    }

    #[test]
    fn progress_bar_should_fill_with_accent_and_allow_overrides() {
        let t = EayTheme::dark();
        let s = resolve_progress_bar_style(&t, ProgressBarStyle::default());
        assert_eq!(s.fill_bg, t.colors.accent);
        assert_eq!(s.track_bg, t.colors.elevated);
    }
}
