//! Composable sub-parts for [`crate::Item`]: [`ItemMedia`], [`ItemTitle`],
//! [`ItemDescription`], [`ItemContent`], [`ItemActions`], [`ItemHeader`], and
//! [`ItemFooter`].

use std::borrow::Cow;

use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div, text, text_medium, text_semibold};

use crate::{BORDER_W, Icon, IconKind};

use super::ItemMediaVariant;

/// Leading media slot inside an [`crate::Item`] supporting icons, avatars, and images.
#[derive(Debug, Clone)]
pub struct ItemMedia {
    variant: ItemMediaVariant,
    icon: Option<IconKind>,
    child: Option<NodeId>,
    size: f32,
    tint: Option<Rgba>,
}

impl ItemMedia {
    /// Creates an [`ItemMedia`] wrapping an arbitrary child `NodeId` (`Default` variant).
    #[must_use]
    pub fn new(child: NodeId) -> Self {
        Self {
            variant: ItemMediaVariant::Default,
            icon: None,
            child: Some(child),
            size: 36.0,
            tint: None,
        }
    }

    /// Creates a framed GPU icon media box (`ItemMediaVariant::Icon`).
    #[must_use]
    pub fn icon(icon: IconKind) -> Self {
        Self {
            variant: ItemMediaVariant::Icon,
            icon: Some(icon),
            child: None,
            size: 34.0,
            tint: None,
        }
    }

    /// Creates an avatar media container (`ItemMediaVariant::Avatar`).
    #[must_use]
    pub fn avatar(avatar_node: NodeId) -> Self {
        Self {
            variant: ItemMediaVariant::Avatar,
            icon: None,
            child: Some(avatar_node),
            size: 36.0,
            tint: None,
        }
    }

    /// Creates a clipped rounded thumbnail media box (`ItemMediaVariant::Image`).
    #[must_use]
    pub fn image(image_node: NodeId) -> Self {
        Self {
            variant: ItemMediaVariant::Image,
            icon: None,
            child: Some(image_node),
            size: 40.0,
            tint: None,
        }
    }

    /// Overrides the media visual variant (`Default`, `Icon`, `Avatar`, `Image`).
    #[must_use]
    pub fn variant(mut self, variant: ItemMediaVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the square box dimension in logical pixels.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.max(20.0);
        self
    }

    /// Overrides icon foreground colour or image placeholder tint.
    #[must_use]
    pub fn tint(mut self, tint: Rgba) -> Self {
        self.tint = Some(tint);
        self
    }

    /// Emits the media node into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        match self.variant {
            ItemMediaVariant::Icon => {
                let inner = if let Some(ic) = self.icon {
                    Icon::new(ic)
                        .size((self.size * 0.46).clamp(13.0, 20.0))
                        .color(self.tint.unwrap_or(c.text_secondary))
                        .build(arena, theme)
                } else if let Some(ch) = self.child {
                    ch
                } else {
                    div().build(arena)
                };
                div()
                    .row()
                    .w(self.size)
                    .h(self.size)
                    .shrink_0()
                    .items_center()
                    .justify_center()
                    .bg(c.elevated)
                    .border(BORDER_W, c.border)
                    .rounded(theme.radius.md)
                    .child(inner)
                    .build(arena)
            }
            ItemMediaVariant::Image => {
                let mut frame = div()
                    .row()
                    .w(self.size)
                    .h(self.size)
                    .shrink_0()
                    .items_center()
                    .justify_center()
                    .bg(self.tint.unwrap_or(c.elevated))
                    .border(BORDER_W, c.border)
                    .rounded(theme.radius.md)
                    .clip();
                if let Some(ch) = self.child {
                    frame = frame.child(ch);
                }
                frame.build(arena)
            }
            ItemMediaVariant::Avatar | ItemMediaVariant::Default => {
                let mut wrap = div().row().shrink_0().items_center().justify_center();
                if let Some(ch) = self.child {
                    wrap = wrap.child(ch);
                } else if let Some(ic) = self.icon {
                    let glyph = Icon::new(ic)
                        .size(16.0)
                        .color(self.tint.unwrap_or(c.text_secondary))
                        .build(arena, theme);
                    wrap = wrap.child(glyph);
                }
                wrap.build(arena)
            }
        }
    }
}

/// Primary heading text inside an [`ItemContent`] block.
#[derive(Debug, Clone)]
pub struct ItemTitle<'a> {
    text: Cow<'a, str>,
    bold: bool,
    color: Option<Rgba>,
}

impl<'a> ItemTitle<'a> {
    /// Creates an [`ItemTitle`] displaying `text`.
    #[must_use]
    pub fn new(text: impl Into<Cow<'a, str>>) -> Self {
        Self {
            text: text.into(),
            bold: false,
            color: None,
        }
    }

    /// Uses semibold weight instead of medium.
    #[must_use]
    pub fn semibold(mut self, semibold: bool) -> Self {
        self.bold = semibold;
        self
    }

    /// Overrides title colour (defaults to `theme.colors.text`).
    #[must_use]
    pub fn color(mut self, color: Rgba) -> Self {
        self.color = Some(color);
        self
    }

    /// Emits the title text node into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let fg = self.color.unwrap_or(theme.colors.text);
        if self.bold {
            text_semibold(arena, self.text, fg, theme.type_scale.body)
        } else {
            text_medium(arena, self.text, fg, theme.type_scale.body)
        }
    }
}

/// Muted supporting description text inside an [`ItemContent`] block.
#[derive(Debug, Clone)]
pub struct ItemDescription<'a> {
    text: Cow<'a, str>,
    color: Option<Rgba>,
}

impl<'a> ItemDescription<'a> {
    /// Creates an [`ItemDescription`] displaying `text`.
    #[must_use]
    pub fn new(text: impl Into<Cow<'a, str>>) -> Self {
        Self {
            text: text.into(),
            color: None,
        }
    }

    /// Overrides description colour (defaults to `theme.colors.text_muted`).
    #[must_use]
    pub fn color(mut self, color: Rgba) -> Self {
        self.color = Some(color);
        self
    }

    /// Emits the description text node into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let fg = self.color.unwrap_or(theme.colors.text_muted);
        text(arena, self.text, fg, theme.type_scale.small)
    }
}

/// Content column wrapping [`ItemTitle`] and optional [`ItemDescription`].
#[derive(Debug, Clone)]
pub struct ItemContent {
    children: Vec<NodeId>,
    rtl: bool,
}

impl ItemContent {
    /// Creates an [`ItemContent`] from arbitrary child nodes (e.g. `[title, description]`).
    #[must_use]
    pub fn new(children: impl IntoIterator<Item = NodeId>) -> Self {
        Self {
            children: children.into_iter().collect(),
            rtl: false,
        }
    }

    /// Right-aligns content lines for RTL layouts.
    #[must_use]
    pub fn rtl(mut self, rtl: bool) -> Self {
        self.rtl = rtl;
        self
    }

    /// Emits the growing content column into `arena`.
    pub fn build(self, arena: &mut UiArena) -> NodeId {
        let mut col = div().col().grow(1.0).min_w(0.0).gap(2.0);
        if self.rtl {
            col = col.items_end();
        }
        col.children(self.children).build(arena)
    }
}

/// Trailing container for buttons, badges, or chevrons inside an [`crate::Item`].
#[derive(Debug, Clone)]
pub struct ItemActions {
    children: Vec<NodeId>,
}

impl ItemActions {
    /// Creates an [`ItemActions`] row from `children`.
    #[must_use]
    pub fn new(children: impl IntoIterator<Item = NodeId>) -> Self {
        Self {
            children: children.into_iter().collect(),
        }
    }

    /// Emits the trailing action row into `arena`.
    pub fn build(self, arena: &mut UiArena) -> NodeId {
        div()
            .row()
            .shrink_0()
            .items_center()
            .gap(6.0)
            .children(self.children)
            .build(arena)
    }
}

/// Full-width header slot rendered above an [`crate::Item`]'s main row.
#[derive(Debug, Clone)]
pub struct ItemHeader {
    child: NodeId,
}

impl ItemHeader {
    /// Wraps `child` as an [`ItemHeader`].
    #[must_use]
    pub const fn new(child: NodeId) -> Self {
        Self { child }
    }

    /// Emits the header wrapper into `arena`.
    pub fn build(self, arena: &mut UiArena) -> NodeId {
        div().col().w_full().child(self.child).build(arena)
    }
}

/// Full-width footer slot rendered below an [`crate::Item`]'s main row.
#[derive(Debug, Clone)]
pub struct ItemFooter {
    child: NodeId,
}

impl ItemFooter {
    /// Wraps `child` as an [`ItemFooter`].
    #[must_use]
    pub const fn new(child: NodeId) -> Self {
        Self { child }
    }

    /// Emits the footer wrapper into `arena`.
    pub fn build(self, arena: &mut UiArena) -> NodeId {
        div()
            .row()
            .w_full()
            .items_center()
            .child(self.child)
            .build(arena)
    }
}
