//! Composable application [`Sidebar`] with collapsible icon rail, nested
//! [`SidebarSubItem`] children, GPU icons, badges, header, and footer slots.

use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, Rgba, UiArena, div, text,
    text_medium, text_semibold,
};

use crate::{BORDER_W, Icon, IconKind};

/// Default expanded width of a [`Sidebar`] in logical pixels.
pub const SIDEBAR_WIDTH: f32 = 240.0;
/// Collapsed icon-rail width of a [`Sidebar`] in logical pixels.
pub const SIDEBAR_COLLAPSED_WIDTH: f32 = 56.0;

/// A nested child link inside a collapsible [`SidebarItem`].
#[derive(Debug, Clone)]
pub struct SidebarSubItem<'a> {
    /// Sub-item display label (e.g. `"History"`, `"Starred"`).
    pub label: Cow<'a, str>,
    /// Whether this sub-item is currently active.
    pub active: bool,
    /// Action dispatched on click.
    pub on_click: ActionId,
}

impl<'a> SidebarSubItem<'a> {
    /// Creates a new [`SidebarSubItem`].
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, active: bool, on_click: impl Into<Action>) -> Self {
        Self {
            label: label.into(),
            active,
            on_click: on_click.into().id(),
        }
    }
}

/// A top-level link item inside a [`SidebarGroup`], optionally containing an
/// icon, count badge, and nested collapsible [`SidebarSubItem`] children.
#[derive(Debug, Clone)]
pub struct SidebarItem<'a> {
    /// Link label.
    pub label: Cow<'a, str>,
    /// Whether this item is currently active.
    pub active: bool,
    /// Action dispatched on click (or to toggle nested children).
    pub on_click: ActionId,
    /// Optional leading GPU icon.
    pub icon: Option<IconKind>,
    /// Optional trailing compact badge text (e.g. `"3"`).
    pub badge: Option<Cow<'a, str>>,
    /// Optional nested child links rendered with an indented tree guide line.
    pub children: Vec<SidebarSubItem<'a>>,
    /// Whether nested `children` are currently expanded.
    pub expanded: bool,
}

impl<'a> SidebarItem<'a> {
    /// Creates a new [`SidebarItem`].
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, active: bool, on_click: impl Into<Action>) -> Self {
        Self {
            label: label.into(),
            active,
            on_click: on_click.into().id(),
            icon: None,
            badge: None,
            children: Vec::new(),
            expanded: false,
        }
    }

    /// Attaches a leading GPU [`IconKind`] to this item.
    #[must_use]
    pub fn icon(mut self, icon: IconKind) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Attaches a trailing compact badge pill (e.g. unread count).
    #[must_use]
    pub fn badge(mut self, badge: impl Into<Cow<'a, str>>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// Attaches nested collapsible [`SidebarSubItem`] children to this item.
    #[must_use]
    pub fn children(mut self, items: impl IntoIterator<Item = SidebarSubItem<'a>>) -> Self {
        self.children = items.into_iter().collect();
        self
    }

    /// Controls whether nested `children` are expanded (default `false`).
    #[must_use]
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }
}

/// A titled group of [`SidebarItem`]s inside a [`Sidebar`].
#[derive(Debug, Clone)]
pub struct SidebarGroup<'a> {
    /// Section heading (hidden when the sidebar is collapsed to icon-rail mode).
    pub title: Cow<'a, str>,
    /// Links inside this group.
    pub items: Vec<SidebarItem<'a>>,
}

impl<'a> SidebarGroup<'a> {
    /// Creates a new [`SidebarGroup`].
    #[must_use]
    pub fn new(
        title: impl Into<Cow<'a, str>>,
        items: impl IntoIterator<Item = SidebarItem<'a>>,
    ) -> Self {
        Self {
            title: title.into(),
            items: items.into_iter().collect(),
        }
    }
}

/// Per-instance style overrides for [`Sidebar`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SidebarStyle {
    /// Override sidebar background colour.
    pub bg: Option<Rgba>,
    /// Override sidebar border colour.
    pub border: Option<Rgba>,
    /// Override active item background colour.
    pub active_bg: Option<Rgba>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
}

/// Fully resolved visual properties for [`Sidebar`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedSidebarStyle {
    /// Sidebar background colour.
    pub bg: Rgba,
    /// Sidebar border colour.
    pub border: Rgba,
    /// Active item background colour.
    pub active_bg: Rgba,
    /// Corner radius in logical pixels.
    pub radius: f32,
}

/// Pure style-resolution function for [`Sidebar`].
#[must_use]
pub fn resolve_sidebar_style(theme: &EayTheme, overrides: SidebarStyle) -> ResolvedSidebarStyle {
    let c = &theme.colors;
    ResolvedSidebarStyle {
        bg: overrides.bg.unwrap_or(c.surface),
        border: overrides.border.unwrap_or(c.border),
        active_bg: overrides.active_bg.unwrap_or(c.elevated),
        radius: overrides.radius.unwrap_or(theme.radius.lg),
    }
}

pub use crate::sidebar_resize::{
    SIDEBAR_MAX_WIDTH, SIDEBAR_MIN_WIDTH, SidebarResizeState, SidebarSide,
    build_sidebar_resize_divider, build_sidebar_resize_handle, resolve_sidebar_resize,
};

/// Vertical workspace navigation rail with grouped links, collapsible nested
/// sub-items, icon-rail collapse mode, interactive drag-to-resize edge handle,
/// header slot, and bottom-pinned footer slot.
#[derive(Debug, Clone)]
pub struct Sidebar<'a> {
    groups: Vec<SidebarGroup<'a>>,
    width: f32,
    collapsed_width: f32,
    min_width: f32,
    max_width: f32,
    resizable: bool,
    side: SidebarSide,
    on_resize: Option<ActionId>,
    collapsed: bool,
    anim_id: Option<u64>,
    header: Option<NodeId>,
    footer: Option<NodeId>,
    style: SidebarStyle,
}

impl<'a> Sidebar<'a> {
    /// Creates a new [`Sidebar`] from navigation `groups`.
    #[must_use]
    pub fn new(groups: impl IntoIterator<Item = SidebarGroup<'a>>) -> Self {
        Self {
            groups: groups.into_iter().collect(),
            width: SIDEBAR_WIDTH,
            collapsed_width: SIDEBAR_COLLAPSED_WIDTH,
            min_width: SIDEBAR_MIN_WIDTH,
            max_width: SIDEBAR_MAX_WIDTH,
            resizable: false,
            side: SidebarSide::Left,
            on_resize: None,
            collapsed: false,
            anim_id: None,
            header: None,
            footer: None,
            style: SidebarStyle::default(),
        }
    }

    /// Assigns a unique animation ID so collapse/expand and resize state persist
    /// smoothly without colliding with other [`Sidebar`] instances on the same screen.
    #[must_use]
    pub fn id(mut self, id: u64) -> Self {
        self.anim_id = Some(id);
        self
    }

    /// Sets the expanded sidebar width in logical pixels (default `240.0`).
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(120.0);
        self
    }

    /// Sets the collapsed width in logical pixels (default `56.0`; pass `0.0` for offcanvas hide).
    #[must_use]
    pub fn collapsed_width(mut self, width: f32) -> Self {
        self.collapsed_width = width.max(0.0);
        self
    }

    /// Enables interactive drag-to-resize along the sidebar's active edge (default `false`).
    #[must_use]
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// Sets the minimum expanded width in logical pixels when [`Self::resizable`] is enabled (default `180.0`).
    #[must_use]
    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = width.max(120.0);
        self
    }

    /// Sets the maximum expanded width in logical pixels when [`Self::resizable`] is enabled (default `420.0`).
    #[must_use]
    pub fn max_width(mut self, width: f32) -> Self {
        self.max_width = width.max(140.0);
        self
    }

    /// Sets which edge this sidebar anchors to (`Left` or `Right`, default `Left`).
    #[must_use]
    pub fn side(mut self, side: SidebarSide) -> Self {
        self.side = side;
        self
    }

    /// Optionally overrides the drag [`ActionId`] used by the resize edge handle.
    #[must_use]
    pub fn on_resize(mut self, action: impl Into<Action>) -> Self {
        self.on_resize = Some(action.into().id());
        self.resizable = true;
        self
    }

    /// Collapses the sidebar into a compact icon rail (or `0px` when `collapsed_width(0.0)`).
    #[must_use]
    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    /// Attaches a top header node (e.g. workspace switcher or `Quick Create` button).
    #[must_use]
    pub fn header(mut self, node: NodeId) -> Self {
        self.header = Some(node);
        self
    }

    /// Attaches a bottom-pinned footer node (e.g. [`crate::UserTile`]).
    #[must_use]
    pub fn footer(mut self, node: NodeId) -> Self {
        self.footer = Some(node);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: SidebarStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the sidebar into `arena`.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        crate::auto::sidebar(arena, &mut self.groups);
        let c = &theme.colors;
        let s = resolve_sidebar_style(theme, self.style);
        let fallback_id = self
            .groups
            .first()
            .and_then(|g| g.items.first())
            .map(|i| i.on_click);
        let base_id = self.anim_id.or(fallback_id).unwrap_or(0x51DB_0001);
        let anim_key = 0x51DB_0000_0000_0000 ^ base_id;
        let resize_state = self.resizable.then(|| {
            resolve_sidebar_resize(
                arena,
                base_id,
                self.width,
                self.min_width,
                self.max_width,
                self.side,
                self.on_resize,
            )
        });
        let target_expanded_w = resize_state.map_or(self.width, |r| r.width);
        let expand_t = arena
            .animate_spring(anim_key, if self.collapsed { 0.0 } else { 1.0 })
            .clamp(0.0, 1.0);
        let smooth_expanded_w = if resize_state.is_some_and(|r| r.dragging) {
            target_expanded_w
        } else {
            arena.animate_spring(anim_key ^ 0x51DB_00FF, target_expanded_w)
        };
        let anim_w = self.collapsed_width + (smooth_expanded_w - self.collapsed_width) * expand_t;
        let label_alpha = ((expand_t - 0.22) / 0.68).clamp(0.0, 1.0);
        let show_labels = label_alpha > 0.02;
        let (clear, small) = (Rgba::rgba8(0, 0, 0, 0), theme.type_scale.small);

        let mut nav_nodes = Vec::new();
        for g in self.groups {
            if show_labels && !g.title.is_empty() {
                let heading = text_medium(arena, g.title, c.text_muted, theme.type_scale.caption);
                nav_nodes.push(
                    div()
                        .row()
                        .w_full()
                        .px(theme.space.sm)
                        .py(4.0)
                        .opacity(label_alpha)
                        .child(heading)
                        .build(arena),
                );
            }

            for item in g.items {
                let has_children = !item.children.is_empty();
                let fg = if item.active {
                    c.text
                } else {
                    c.text_secondary
                };
                let bg = if item.active { s.active_bg } else { clear };

                let mut row_left = Vec::new();
                if let Some(icon_kind) = item.icon {
                    row_left.push(
                        Icon::new(icon_kind)
                            .size(14.0)
                            .color(fg)
                            .build(arena, theme),
                    );
                } else if !show_labels {
                    let initial = item
                        .label
                        .chars()
                        .next()
                        .map(|ch| ch.to_uppercase().to_string())
                        .unwrap_or_else(|| "•".to_string());
                    row_left.push(text_semibold(arena, initial, fg, theme.type_scale.caption));
                }

                if show_labels {
                    let lbl = sidebar_label(arena, item.label.as_ref(), item.active, fg, small);
                    row_left.push(div().row().opacity(label_alpha).child(lbl).build(arena));
                }

                let left_group = div()
                    .row()
                    .items_center()
                    .gap(theme.space.sm)
                    .children(row_left)
                    .build(arena);

                let mut row_parts = vec![left_group];
                if show_labels {
                    if let Some(badge_txt) = item.badge {
                        let b = div()
                            .row()
                            .items_center()
                            .justify_center()
                            .px(6.0)
                            .py(1.0)
                            .bg(c.elevated)
                            .border(BORDER_W, c.border)
                            .rounded(theme.radius.full)
                            .opacity(label_alpha)
                            .child(text_medium(arena, badge_txt, c.text_muted, 10.0))
                            .build(arena);
                        row_parts.push(b);
                    } else if has_children {
                        let chev = if item.expanded {
                            IconKind::ChevronDown
                        } else {
                            IconKind::ChevronRight
                        };
                        let chev_icon = Icon::new(chev)
                            .size(12.0)
                            .color(c.text_muted)
                            .build(arena, theme);
                        row_parts.push(
                            div()
                                .row()
                                .opacity(label_alpha)
                                .child(chev_icon)
                                .build(arena),
                        );
                    }
                }

                let item_a11y = if has_children {
                    Accessible::new(AccessRole::Button, item.label.as_ref())
                        .expanded(item.expanded)
                        .current(item.active)
                } else {
                    Accessible::new(AccessRole::Link, item.label.as_ref()).current(item.active)
                };
                let mut item_row = div()
                    .row()
                    .w_full()
                    .items_center()
                    .px(if show_labels { theme.space.sm } else { 0.0 })
                    .py(6.0)
                    .bg(bg)
                    .hover_bg(c.hover)
                    .rounded(theme.radius.sm)
                    .on_click(Action::from_id(item.on_click))
                    .accessible(item_a11y)
                    .children(row_parts);
                item_row = if show_labels {
                    item_row.justify_between()
                } else {
                    item_row.justify_center()
                };
                nav_nodes.push(item_row.build(arena));

                // Smoothly collapsible nested sub-items with vertical guide rail
                if has_children {
                    let sub_key = 0x51D5_0000_0000_0000
                        ^ item.on_click
                        ^ self.anim_id.unwrap_or(0).rotate_left(17);
                    let sub_open = !self.collapsed && show_labels && item.expanded;
                    let sub_items = item.children;
                    if let Some(tree) = arena.collapsible_box(sub_key, sub_open, |arena| {
                        let sub_nodes: Vec<NodeId> = sub_items
                            .into_iter()
                            .map(|sub| {
                                let sub_fg = if sub.active { c.text } else { c.text_secondary };
                                let sub_bg = if sub.active { s.active_bg } else { clear };
                                let sub_lbl = sidebar_label(
                                    arena,
                                    sub.label.as_ref(),
                                    sub.active,
                                    sub_fg,
                                    small,
                                );
                                let sub_a11y =
                                    Accessible::new(AccessRole::Link, sub.label.as_ref())
                                        .current(sub.active);
                                div()
                                    .row()
                                    .w_full()
                                    .items_center()
                                    .px(theme.space.sm)
                                    .py(5.0)
                                    .bg(sub_bg)
                                    .hover_bg(c.hover)
                                    .rounded(theme.radius.sm)
                                    .on_click(Action::from_id(sub.on_click))
                                    .accessible(sub_a11y)
                                    .child(sub_lbl)
                                    .build(arena)
                            })
                            .collect();

                        let indent = div().w(12.0).build(arena);
                        let guide = div().w(1.0).bg(c.border).build(arena);
                        let sub_col = div()
                            .col()
                            .grow(1.0)
                            .gap(2.0)
                            .children(sub_nodes)
                            .build(arena);
                        div()
                            .row()
                            .w_full()
                            .gap(theme.space.sm)
                            .opacity(label_alpha)
                            .children([indent, guide, sub_col])
                            .build(arena)
                    }) {
                        nav_nodes.push(tree);
                    }
                }
            }
        }

        // Its scrollbar goes in the padding of the rail, beside the entries.
        let nav_body = div()
            .col()
            .mr(-theme.space.sm)
            .pr(theme.space.sm)
            .grow(1.0)
            .min_h(0.0)
            .scroll_y(0x51DB_5C01_0000_0000 ^ base_id)
            .gap(3.0)
            .children(nav_nodes)
            .build(arena);

        let parts = self.header.into_iter().chain([nav_body]);
        let mut rail_children: Vec<_> = parts.chain(self.footer).collect();
        if let Some(rs) = resize_state
            && !self.collapsed
            && expand_t > 0.85
        {
            rail_children.push(build_sidebar_resize_handle(
                arena,
                theme,
                self.side,
                Action::from_id(rs.action),
                rs.dragging,
            ));
        }

        let nav_a11y = Accessible::new(AccessRole::Navigation, "Sidebar navigation");
        let mut rail = div()
            .col()
            .w(anim_w)
            .min_w(anim_w)
            .max_w(anim_w)
            .shrink_0()
            .gap(theme.space.sm)
            .p(if anim_w < 8.0 { 0.0 } else { theme.space.sm })
            .bg(s.bg)
            .border(if anim_w < 2.0 { 0.0 } else { BORDER_W }, s.border)
            .rounded(s.radius)
            .clip()
            .accessible(nav_a11y)
            .children(rail_children);
        if self.collapsed_width < 1.0 && expand_t < 0.99 {
            rail = rail.opacity(expand_t);
        }
        rail.build(arena)
    }
}

fn sidebar_label(arena: &mut UiArena, label: &str, active: bool, fg: Rgba, size: f32) -> NodeId {
    if active {
        text_semibold(arena, label, fg, size)
    } else {
        text(arena, label, fg, size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sidebar_with_nested_children_and_collapse_should_build() {
        let mut arena = UiArena::default();
        let t = EayTheme::dark();

        let expanded = Sidebar::new([SidebarGroup::new(
            "Platform",
            [SidebarItem::new("Playground", true, Action::from_id(1))
                .icon(IconKind::Grid)
                .expanded(true)
                .children([
                    SidebarSubItem::new("History", false, Action::from_id(2)),
                    SidebarSubItem::new("Starred", true, Action::from_id(3)),
                ])],
        )])
        .build(&mut arena, &t);
        assert!(!arena.nodes[expanded].children.is_empty());

        let collapsed = Sidebar::new([SidebarGroup::new(
            "Platform",
            [SidebarItem::new("Playground", true, Action::from_id(1)).icon(IconKind::Grid)],
        )])
        .collapsed(true)
        .build(&mut arena, &t);
        assert!(!arena.nodes[collapsed].children.is_empty());
    }
}
