//! Flutter-inspired app chrome and adaptive navigation primitives:
//! `ExpansionTile`, `BottomNavigationBar`, `FloatingActionButton` (with Speed Dial),
//! `NavigationRail`, and `TagInput`.

mod fab;
mod rail_tags;
mod tab_bar;

pub use fab::{FabDialItem, FabSize, FabTone, FloatingActionButton};
pub use rail_tags::{NavRailDestination, NavigationRail, TagInput, add_unique_tag};
pub use tab_bar::{FloatingTabBar, TabBarMetrics, resolve_tab_bar_metrics};

use crate::{BORDER_W, Badge, BadgeTone, Icon, IconKind};
use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, UiArena, div, text, text_medium,
    text_no_wrap, text_semibold,
};

// ---------------------------------------------------------------------------
// ExpansionTile
// ---------------------------------------------------------------------------

/// Flutter-inspired expandable list tile with leading icon, title/subtitle,
/// optional badge, rotating chevron indicator, and spring-animated collapsible body.
pub struct ExpansionTile {
    id: u64,
    title: String,
    subtitle: Option<String>,
    expanded: bool,
    on_toggle: ActionId,
    leading_icon: Option<IconKind>,
    badge: Option<(String, BadgeTone)>,
    body: NodeId,
    width: Option<f32>,
    bordered: bool,
}

impl ExpansionTile {
    /// Creates a new [`ExpansionTile`] keyed by `id` with collapsible `body`.
    #[must_use]
    pub fn new(
        id: u64,
        title: impl Into<String>,
        expanded: bool,
        on_toggle: impl Into<Action>,
        body: NodeId,
    ) -> Self {
        Self {
            id,
            title: title.into(),
            subtitle: None,
            expanded,
            on_toggle: on_toggle.into().id(),
            leading_icon: None,
            badge: None,
            body,
            width: None,
            bordered: true,
        }
    }

    /// Sets a muted secondary description line below the title.
    #[must_use]
    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Sets a leading geometric [`IconKind`] inside an elevated square container.
    #[must_use]
    pub fn leading_icon(mut self, icon: IconKind) -> Self {
        self.leading_icon = Some(icon);
        self
    }

    /// Displays a compact status [`Badge`] beside the expand chevron.
    #[must_use]
    pub fn badge(mut self, label: impl Into<String>, tone: BadgeTone) -> Self {
        self.badge = Some((label.into(), tone));
        self
    }

    /// Sets an explicit container width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(160.0));
        self
    }

    /// Enables or disables outer surface border and rounded corners.
    #[must_use]
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Builds the spring-collapsible [`ExpansionTile`] into `arena`.
    #[must_use]
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let mut left_parts = Vec::with_capacity(2);
        if let Some(icon) = self.leading_icon {
            let ic = Icon::new(icon)
                .size(14.0)
                .color(if self.expanded {
                    c.accent
                } else {
                    c.text_secondary
                })
                .build(arena, theme);
            left_parts.push(
                div()
                    .row()
                    .w(28.0)
                    .h(28.0)
                    .shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded(theme.radius.sm)
                    .bg(if self.expanded {
                        c.accent.with_alpha(0.14)
                    } else {
                        c.elevated
                    })
                    .child(ic)
                    .build(arena),
            );
        }

        let mut text_lines = vec![text_semibold(
            arena,
            &self.title,
            c.text,
            theme.type_scale.small,
        )];
        if let Some(sub) = &self.subtitle {
            text_lines.push(text(arena, sub, c.text_muted, theme.type_scale.caption));
        }
        left_parts.push(
            div()
                .col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .children(text_lines)
                .build(arena),
        );

        let left = div()
            .row()
            .grow(1.0)
            .min_w(0.0)
            .items_center()
            .gap(theme.space.sm)
            .children(left_parts)
            .build(arena);

        let mut right_parts = Vec::with_capacity(2);
        if let Some((lbl, tone)) = self.badge {
            right_parts.push(Badge::new(lbl).tone(tone).build(arena, theme));
        }
        right_parts.push(
            Icon::new(if self.expanded {
                IconKind::ChevronUp
            } else {
                IconKind::ChevronDown
            })
            .size(13.0)
            .color(if self.expanded { c.text } else { c.text_muted })
            .build(arena, theme),
        );
        let right = div()
            .row()
            .shrink_0()
            .items_center()
            .gap(8.0)
            .children(right_parts)
            .build(arena);

        let header = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(theme.space.sm)
            .px(theme.space.md)
            .py(10.0)
            .hover_bg(c.hover)
            .on_click(Action::from_id(self.on_toggle))
            .accessible(Accessible::new(AccessRole::Button, &self.title).expanded(self.expanded))
            .children([left, right])
            .build(arena);

        let mut children = vec![header];
        let body = self.body;
        if let Some(collapsible) =
            arena.collapsible_box(0x4558_5054_0000 ^ self.id, self.expanded, |arena| {
                let divider = div().w_full().h(BORDER_W).bg(c.border).build(arena);
                let inner = div()
                    .col()
                    .w_full()
                    .px(theme.space.md)
                    .py(theme.space.sm)
                    .bg(c.canvas.with_alpha(0.6))
                    .child(body)
                    .build(arena);
                div().col().w_full().children([divider, inner]).build(arena)
            })
        {
            children.push(collapsible);
        }

        let mut root = div().col().clip();
        if let Some(w) = self.width {
            root = root.w(w);
        } else {
            root = root.w_full();
        }
        if self.bordered {
            root = root
                .bg(c.surface)
                .border(
                    BORDER_W,
                    if self.expanded {
                        c.border_strong
                    } else {
                        c.border
                    },
                )
                .rounded(theme.radius.md);
        }
        root.children(children).build(arena)
    }
}

// ---------------------------------------------------------------------------
// BottomNavigationBar
// ---------------------------------------------------------------------------

/// Visual presentation style for [`BottomNavigationBar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BottomNavStyle {
    /// Full-width docked bottom bar with top active indicator strip (default).
    #[default]
    Fixed,
    /// Active item expands into a subtle accent pill capsule.
    Shifting,
    /// Detached floating pill dock with soft elevation.
    FloatingPill,
}

/// Single destination inside a [`BottomNavigationBar`].
#[derive(Debug, Clone)]
pub struct BottomNavItem {
    /// Short destination label (e.g. `"Home"`, `"Inbox"`).
    pub label: String,
    /// Geometric destination icon.
    pub icon: IconKind,
    /// Action dispatched when the user clicks this tab.
    pub action: ActionId,
    /// Optional compact unread badge string (e.g. `"3"`).
    pub badge: Option<String>,
}

impl BottomNavItem {
    /// Creates a new [`BottomNavItem`].
    #[must_use]
    pub fn new(label: impl Into<String>, icon: IconKind, action: impl Into<Action>) -> Self {
        Self {
            label: label.into(),
            icon,
            action: action.into().id(),
            badge: None,
        }
    }

    /// Attaches an unread count or short badge label to this destination.
    #[must_use]
    pub fn badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }
}

/// Flutter-inspired mobile & compact app bottom navigation bar with active indicators,
/// unread badges, and `Fixed` / `Shifting` / `FloatingPill` variants.
pub struct BottomNavigationBar {
    items: Vec<BottomNavItem>,
    active: usize,
    style: BottomNavStyle,
    width: Option<f32>,
    show_labels: bool,
}

impl BottomNavigationBar {
    /// Creates a [`BottomNavigationBar`] over `items` highlighting index `active`.
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = BottomNavItem>, active: usize) -> Self {
        Self {
            items: items.into_iter().collect(),
            active,
            style: BottomNavStyle::Fixed,
            width: None,
            show_labels: true,
        }
    }

    /// Sets the bar presentation style (`Fixed`, `Shifting`, or `FloatingPill`).
    #[must_use]
    pub fn style(mut self, style: BottomNavStyle) -> Self {
        self.style = style;
        self
    }

    /// Sets an explicit bar width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(200.0));
        self
    }

    /// Toggles text labels beneath icons (default `true`).
    #[must_use]
    pub fn show_labels(mut self, show: bool) -> Self {
        self.show_labels = show;
        self
    }

    /// Builds the [`BottomNavigationBar`] into `arena`.
    #[must_use]
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let count = self.items.len();
        let active = if count == 0 {
            0
        } else {
            self.active.min(count - 1)
        };

        let mut tab_nodes = Vec::with_capacity(count);
        for (idx, item) in self.items.into_iter().enumerate() {
            let is_active = idx == active;
            let fg = if is_active { c.accent } else { c.text_muted };
            let icon_node = Icon::new(item.icon)
                .size(15.0)
                .color(fg)
                .build(arena, theme);

            let mut icon_row_kids = vec![icon_node];
            if let Some(b) = item.badge {
                let raw = text(arena, b, c.on_accent, 9.5);
                let b_txt = text_no_wrap(arena, raw);
                icon_row_kids.push(
                    div()
                        .px(5.0)
                        .py(1.0)
                        .rounded(theme.radius.full)
                        .bg(if is_active { c.accent } else { c.danger })
                        .child(b_txt)
                        .build(arena),
                );
            }
            let icon_wrap = div()
                .row()
                .items_center()
                .justify_center()
                .gap(4.0)
                .px(12.0)
                .py(4.0)
                .rounded(theme.radius.full)
                .bg(if is_active && self.style != BottomNavStyle::Fixed {
                    c.accent.with_alpha(0.16)
                } else {
                    c.surface.with_alpha(0.0)
                })
                .children(icon_row_kids)
                .build(arena);

            let mut col_kids = Vec::with_capacity(3);
            if self.style == BottomNavStyle::Fixed {
                col_kids.push(
                    div()
                        .w(24.0)
                        .h(2.5)
                        .rounded(2.0)
                        .bg(if is_active {
                            c.accent
                        } else {
                            c.surface.with_alpha(0.0)
                        })
                        .build(arena),
                );
            }
            col_kids.push(icon_wrap);
            if self.show_labels || (self.style == BottomNavStyle::Shifting && is_active) {
                let lbl_node = if is_active {
                    text_semibold(arena, &item.label, c.text, 11.0)
                } else {
                    text_medium(arena, &item.label, c.text_muted, 11.0)
                };
                col_kids.push(text_no_wrap(arena, lbl_node));
            }

            let tab = div()
                .col()
                .grow(1.0)
                .basis_0()
                .items_center()
                .justify_center()
                .gap(3.0)
                .py(6.0)
                .rounded(if self.style == BottomNavStyle::FloatingPill {
                    theme.radius.full
                } else {
                    theme.radius.sm
                })
                .hover_bg(c.hover)
                .on_click(Action::from_id(item.action))
                .accessible(Accessible::new(AccessRole::Link, &item.label).current(is_active))
                .children(col_kids)
                .build(arena);
            tab_nodes.push(tab);
        }

        let mut bar = div()
            .row()
            .items_center()
            .justify_between()
            .px(8.0)
            .py(4.0)
            .bg(c.surface)
            .border(BORDER_W, c.border)
            .rounded(if self.style == BottomNavStyle::FloatingPill {
                theme.radius.full
            } else {
                theme.radius.lg
            });
        if self.style == BottomNavStyle::FloatingPill {
            bar = bar.box_shadow(theme.shadow.md);
        }
        if let Some(w) = self.width {
            bar = bar.w(w);
        } else {
            bar = bar.w_full();
        }
        bar.accessible(Accessible::new(AccessRole::Navigation, "Bottom navigation"))
            .children(tab_nodes)
            .build(arena)
    }
}
