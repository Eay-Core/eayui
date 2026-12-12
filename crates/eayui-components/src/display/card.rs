use std::borrow::Cow;

use eayui_core::{BoxDecoration, EayTheme, NodeId, UiArena, div};

use super::card_parts::{
    CardContent, CardDirection, CardFooter, CardHeader, CardSize, CardStyle, resolve_card_style,
};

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
    decoration: Option<BoxDecoration>,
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
            decoration: None,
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
            decoration: None,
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

    /// Applies a CSS/Flutter-style [`BoxDecoration`] (gradients, layered shadows, backdrop blur,
    /// per-side borders, background images, or transforms) on top of the card container.
    #[must_use]
    pub fn decoration(mut self, decoration: BoxDecoration) -> Self {
        self.decoration = Some(decoration);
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
        if let Some(deco) = self.decoration {
            root = root.decoration(deco);
        }
        root.build(arena)
    }
}
