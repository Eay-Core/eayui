//! Versatile shadcn Base-Nova [`Item`] content-row primitives: [`Item`],
//! [`ItemGroup`], [`ItemSeparator`], [`ItemMedia`], [`ItemContent`],
//! [`ItemTitle`], [`ItemDescription`], [`ItemActions`], [`ItemHeader`], and
//! [`ItemFooter`].

mod parts;

pub use parts::{
    ItemActions, ItemContent, ItemDescription, ItemFooter, ItemHeader, ItemMedia, ItemTitle,
};

use eayui_core::{Action, ActionId, EayTheme, NodeId, Rgba, UiArena, div};

use crate::{BORDER_W, FOCUS_RING_W, Separator};

/// Visual surface style for an [`Item`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ItemVariant {
    /// Transparent resting surface with subtle hover highlight.
    #[default]
    Default,
    /// Card-like surface with a crisp 1px border (`variant="outline"`).
    Outline,
    /// Subdued filled container (`variant="muted"`).
    Muted,
}

/// Spacing and density tier for an [`Item`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ItemSize {
    /// Standard comfortable padding (`default`).
    #[default]
    Default,
    /// Compact padding and tighter gap (`sm`).
    Sm,
    /// Extra-compact dense padding (`xs`).
    Xs,
}

/// Visual treatment for [`ItemMedia`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ItemMediaVariant {
    /// Renders media directly without a decorative box (`default`).
    #[default]
    Default,
    /// Framed square icon badge (`variant="icon"`).
    Icon,
    /// Circular container tuned for avatars (`variant="avatar"`).
    Avatar,
    /// Rounded clipped thumbnail frame (`variant="image"`).
    Image,
}

/// Reading direction for [`Item`] layout mirroring.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ItemDirection {
    /// Standard left-to-right flow (`media -> content -> actions`).
    #[default]
    Ltr,
    /// Right-to-left mirrored flow (`actions -> content -> media`).
    Rtl,
}

/// Per-instance style overrides for [`Item`].
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ItemStyle {
    /// Override resting background colour.
    pub bg: Option<Rgba>,
    /// Override hover background colour.
    pub hover_bg: Option<Rgba>,
    /// Override border colour.
    pub border: Option<Rgba>,
    /// Override corner radius.
    pub radius: Option<f32>,
}

/// Resolved visual tokens produced by [`resolve_item_style`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedItemStyle {
    /// Resting fill colour (`None` when transparent).
    pub bg: Option<Rgba>,
    /// Hover fill colour when interactive.
    pub hover_bg: Rgba,
    /// Border colour (`None` when borderless).
    pub border: Option<Rgba>,
    /// Border width in logical pixels.
    pub border_width: f32,
    /// Horizontal padding.
    pub pad_x: f32,
    /// Vertical padding.
    pub pad_y: f32,
    /// Flex gap between media, content, and actions.
    pub gap: f32,
    /// Corner radius.
    pub radius: f32,
}

/// Pure deterministic style resolver for [`Item`].
#[must_use]
pub fn resolve_item_style(
    theme: &EayTheme,
    variant: ItemVariant,
    size: ItemSize,
    focused: bool,
    overrides: ItemStyle,
) -> ResolvedItemStyle {
    let c = &theme.colors;
    let (pad_x, pad_y, gap) = match size {
        ItemSize::Default => (14.0, 12.0, 12.0),
        ItemSize::Sm => (12.0, 9.0, 10.0),
        ItemSize::Xs => (10.0, 6.0, 8.0),
    };
    let bg = overrides.bg.or(match variant {
        ItemVariant::Default => None,
        ItemVariant::Outline => Some(c.surface),
        ItemVariant::Muted => Some(c.elevated),
    });
    let border = if focused {
        Some(c.focus_ring)
    } else {
        overrides.border.or(match variant {
            ItemVariant::Outline => Some(c.border),
            ItemVariant::Default | ItemVariant::Muted => None,
        })
    };
    let border_width = if focused { FOCUS_RING_W } else { BORDER_W };
    ResolvedItemStyle {
        bg,
        hover_bg: overrides.hover_bg.unwrap_or(c.hover),
        border,
        border_width,
        pad_x,
        pad_y,
        gap,
        radius: overrides.radius.unwrap_or(theme.radius.md),
    }
}

/// Hairline separator designed to sit between [`Item`] rows inside an [`ItemGroup`].
#[derive(Debug, Clone, Copy, Default)]
pub struct ItemSeparator;

impl ItemSeparator {
    /// Creates a new [`ItemSeparator`].
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Emits a horizontal hairline separator into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        Separator::horizontal().build(arena, theme)
    }
}

/// Vertical container grouping related [`Item`] and [`ItemSeparator`] nodes.
#[derive(Debug, Clone)]
pub struct ItemGroup {
    children: Vec<NodeId>,
    gap: f32,
    bordered: bool,
    width: Option<f32>,
}

impl ItemGroup {
    /// Creates an [`ItemGroup`] containing `children`.
    #[must_use]
    pub fn new(children: impl IntoIterator<Item = NodeId>) -> Self {
        Self {
            children: children.into_iter().collect(),
            gap: 6.0,
            bordered: false,
            width: None,
        }
    }

    /// Sets vertical spacing between items (default `6.0`; use `0.0` with [`ItemSeparator`]).
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.0);
        self
    }

    /// Wraps the group in a unified bordered surface container.
    #[must_use]
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Sets an explicit outer width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(120.0));
        self
    }

    /// Emits the item group into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let mut col = div().col().gap(self.gap).children(self.children);
        if self.bordered {
            col = col
                .bg(c.surface)
                .border(BORDER_W, c.border)
                .rounded(theme.radius.lg)
                .clip();
        }
        if let Some(w) = self.width {
            col = col.w(w);
        } else {
            col = col.w_full();
        }
        col.build(arena)
    }
}

/// Versatile flex container displaying media, title, description, actions,
/// optional header/footer, and interactive link hover/focus states.
#[derive(Debug, Clone)]
pub struct Item {
    variant: ItemVariant,
    size: ItemSize,
    direction: ItemDirection,
    header: Option<NodeId>,
    media: Option<NodeId>,
    content: Option<NodeId>,
    actions: Option<NodeId>,
    footer: Option<NodeId>,
    on_click: Option<ActionId>,
    as_link: bool,
    focused: bool,
    disabled: bool,
    width: Option<f32>,
    style: ItemStyle,
}

impl Default for Item {
    fn default() -> Self {
        Self::new()
    }
}

impl Item {
    /// Creates an empty [`Item`] builder (`Default` variant, `Default` size, `Ltr`).
    #[must_use]
    pub fn new() -> Self {
        Self {
            variant: ItemVariant::Default,
            size: ItemSize::Default,
            direction: ItemDirection::Ltr,
            header: None,
            media: None,
            content: None,
            actions: None,
            footer: None,
            on_click: None,
            as_link: false,
            focused: false,
            disabled: false,
            width: None,
            style: ItemStyle::default(),
        }
    }

    /// Sets the visual style (`Default`, `Outline`, `Muted`).
    #[must_use]
    pub fn variant(mut self, variant: ItemVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets spacing density (`Default`, `Sm`, `Xs`).
    #[must_use]
    pub fn size(mut self, size: ItemSize) -> Self {
        self.size = size;
        self
    }

    /// Sets reading direction (`Ltr` or mirrored `Rtl`).
    #[must_use]
    pub fn direction(mut self, direction: ItemDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Places a header node above the main horizontal row.
    #[must_use]
    pub fn header(mut self, header: NodeId) -> Self {
        self.header = Some(header);
        self
    }

    /// Places leading media (`ItemMedia`) on the inline-start side.
    #[must_use]
    pub fn media(mut self, media: NodeId) -> Self {
        self.media = Some(media);
        self
    }

    /// Places main content (`ItemContent`) in the growing center slot.
    #[must_use]
    pub fn content(mut self, content: NodeId) -> Self {
        self.content = Some(content);
        self
    }

    /// Places trailing controls (`ItemActions`) on the inline-end side.
    #[must_use]
    pub fn actions(mut self, actions: NodeId) -> Self {
        self.actions = Some(actions);
        self
    }

    /// Places a footer node below the main horizontal row.
    #[must_use]
    pub fn footer(mut self, footer: NodeId) -> Self {
        self.footer = Some(footer);
        self
    }

    /// Makes the entire item clickable and applies link hover/focus treatment
    /// (mirrors shadcn's `render={<a href="..." />}`).
    #[must_use]
    pub fn as_link(mut self, on_click: impl Into<Action>) -> Self {
        let on_click = on_click.into().id();
        self.as_link = true;
        self.on_click = Some(on_click);
        self
    }

    /// Dispatches `on_click` when the item surface is clicked.
    #[must_use]
    pub fn on_click(mut self, on_click: impl Into<Action>) -> Self {
        self.on_click = Some(on_click.into().id());
        self
    }

    /// Highlights the item with a keyboard focus ring.
    #[must_use]
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// Disables click handling and hover feedback.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets an explicit outer width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(120.0));
        self
    }

    /// Applies per-instance [`ItemStyle`] overrides.
    #[must_use]
    pub fn style(mut self, style: ItemStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the composed [`Item`] into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let rtl = self.direction == ItemDirection::Rtl;
        let resolved = resolve_item_style(theme, self.variant, self.size, self.focused, self.style);

        let mut row_parts = Vec::with_capacity(3);
        if rtl {
            if let Some(a) = self.actions {
                row_parts.push(a);
            }
            if let Some(ct) = self.content {
                row_parts.push(ct);
            }
            if let Some(m) = self.media {
                row_parts.push(m);
            }
        } else {
            if let Some(m) = self.media {
                row_parts.push(m);
            }
            if let Some(ct) = self.content {
                row_parts.push(ct);
            }
            if let Some(a) = self.actions {
                row_parts.push(a);
            }
        }

        let main_row = div()
            .row()
            .w_full()
            .items_center()
            .gap(resolved.gap)
            .children(row_parts)
            .build(arena);

        let has_hf = self.header.is_some() || self.footer.is_some();
        let mut shell = if has_hf {
            let mut vertical = Vec::with_capacity(3);
            if let Some(h) = self.header {
                vertical.push(h);
            }
            vertical.push(main_row);
            if let Some(f) = self.footer {
                vertical.push(f);
            }
            div()
                .col()
                .gap(resolved.gap)
                .px(resolved.pad_x)
                .py(resolved.pad_y)
                .rounded(resolved.radius)
                .children(vertical)
        } else {
            div()
                .row()
                .items_center()
                .gap(resolved.gap)
                .px(resolved.pad_x)
                .py(resolved.pad_y)
                .rounded(resolved.radius)
                .child(main_row)
        };

        if let Some(bg) = resolved.bg {
            shell = shell.bg(bg);
        }
        if let Some(bd) = resolved.border {
            shell = shell.border(resolved.border_width, bd);
        }
        if !self.disabled && (self.as_link || self.on_click.is_some()) {
            shell = shell.hover_bg(resolved.hover_bg);
            if let Some(act) = self.on_click {
                let lbl = self
                    .content
                    .or(self.header)
                    .and_then(|id| first_text_in(arena, id))
                    .unwrap_or_else(|| "List item".to_string());
                shell =
                    shell
                        .on_click(Action::from_id(act))
                        .accessible(eayui_core::Accessible::new(
                            eayui_core::AccessRole::ListItem,
                            lbl,
                        ));
            }
        }
        if let Some(w) = self.width {
            shell = shell.w(w);
        } else {
            shell = shell.w_full();
        }
        shell.build(arena)
    }
}

fn first_text_in(arena: &UiArena, id: NodeId) -> Option<String> {
    let node = arena.nodes.get(id)?;
    if let eayui_core::element::NodeKind::Text { content, .. } = &node.kind {
        let trimmed = content.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }
    for &child in &node.children {
        if let Some(found) = first_text_in(arena, child) {
            return Some(found);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::IconKind;

    #[test]
    fn item_should_build_with_media_content_actions_and_header_footer() {
        let mut arena = UiArena::default();
        let t = EayTheme::dark();
        let media = ItemMedia::icon(IconKind::Info).build(&mut arena, &t);
        let title = ItemTitle::new("Basic Item").build(&mut arena, &t);
        let desc = ItemDescription::new("Subtitle text").build(&mut arena, &t);
        let content = ItemContent::new([title, desc]).build(&mut arena);
        let hdr = ItemHeader::new(div().h(32.0).build(&mut arena)).build(&mut arena);
        let ftr = ItemFooter::new(div().h(16.0).build(&mut arena)).build(&mut arena);

        let item = Item::new()
            .variant(ItemVariant::Outline)
            .size(ItemSize::Sm)
            .header(hdr)
            .media(media)
            .content(content)
            .footer(ftr)
            .build(&mut arena, &t);
        assert_eq!(arena.nodes[item].children.len(), 3);
    }

    #[test]
    fn item_group_should_support_separators_and_link_items() {
        let mut arena = UiArena::default();
        let t = EayTheme::dark();
        let i1 = Item::new()
            .as_link(Action::from_id(10))
            .build(&mut arena, &t);
        let sep = ItemSeparator::new().build(&mut arena, &t);
        let i2 = Item::new()
            .variant(ItemVariant::Muted)
            .build(&mut arena, &t);
        let grp = ItemGroup::new([i1, sep, i2])
            .bordered(true)
            .gap(0.0)
            .build(&mut arena, &t);
        assert_eq!(arena.nodes[grp].children.len(), 3);
    }
}
