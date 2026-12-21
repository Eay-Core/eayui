use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, FocusNav, NodeId, Rgba, UiArena, div,
    text_medium, text_semibold,
};

use crate::{BORDER_W, Badge, BadgeTone, ControlSize, Icon, IconKind};

/// Clamps `active` into a valid index for a tab collection of length `len`.
#[must_use]
pub const fn clamp_active_tab(active: usize, len: usize) -> usize {
    if len == 0 {
        0
    } else if active >= len {
        len - 1
    } else {
        active
    }
}

/// Visual presentation style of an [`InteractiveTabs`] strip.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TabVariant {
    /// Bottom-border underline indicator beneath the active tab.
    #[default]
    Underline,
    /// Segmented pill strip with elevated active tab surface.
    Pill,
    /// Bordered card tabs joined seamlessly with the content panel below.
    Enclosed,
}

/// A single tab entry inside [`InteractiveTabs`], optionally carrying a GPU icon,
/// count badge, close button, disabled flag, and associated panel [`NodeId`].
#[derive(Debug, Clone)]
pub struct InteractiveTabItem<'a> {
    /// Tab heading label.
    pub label: Cow<'a, str>,
    /// Action dispatched when this tab is clicked.
    pub on_select: ActionId,
    /// Optional leading GPU [`IconKind`].
    pub icon: Option<IconKind>,
    /// Optional trailing badge text (e.g. `"4"`, `"Beta"`).
    pub badge: Option<Cow<'a, str>>,
    /// Disables click interaction and mutes visual emphasis when `true`.
    pub disabled: bool,
    /// Optional close (`X`) button action for closable workspace/editor tabs.
    pub on_close: Option<ActionId>,
    /// Optional panel [`NodeId`] displayed below the strip when this tab is active.
    pub panel: Option<NodeId>,
}

impl<'a> InteractiveTabItem<'a> {
    /// Creates a new [`InteractiveTabItem`] with `label` and `on_select` action.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, on_select: impl Into<Action>) -> Self {
        Self {
            label: label.into(),
            on_select: on_select.into().id(),
            icon: None,
            badge: None,
            disabled: false,
            on_close: None,
            panel: None,
        }
    }

    /// Attaches a leading GPU [`IconKind`].
    #[must_use]
    pub fn icon(mut self, icon: IconKind) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Attaches a trailing badge count or tag.
    #[must_use]
    pub fn badge(mut self, badge: impl Into<Cow<'a, str>>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// Marks this tab as disabled.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Enables a trailing close (`X`) button firing `action`.
    #[must_use]
    pub fn on_close(mut self, action: impl Into<Action>) -> Self {
        self.on_close = Some(action.into().id());
        self
    }

    /// Binds a content panel [`NodeId`] rendered when this tab is active.
    #[must_use]
    pub fn panel(mut self, node: NodeId) -> Self {
        self.panel = Some(node);
        self
    }
}

/// Per-instance style overrides for [`InteractiveTabs`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct InteractiveTabsStyle {
    /// Override tab strip background colour.
    pub strip_bg: Option<Rgba>,
    /// Override active tab background fill.
    pub active_bg: Option<Rgba>,
    /// Override active indicator / underline accent colour.
    pub indicator_color: Option<Rgba>,
    /// Override active tab foreground colour.
    pub active_fg: Option<Rgba>,
    /// Override inactive tab foreground colour.
    pub inactive_fg: Option<Rgba>,
    /// Override panel container background colour.
    pub panel_bg: Option<Rgba>,
    /// Override hairline border colour.
    pub border: Option<Rgba>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
}

/// Fully resolved visual properties for [`InteractiveTabs`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedInteractiveTabsStyle {
    /// Tab strip background colour.
    pub strip_bg: Rgba,
    /// Active tab background fill colour.
    pub active_bg: Rgba,
    /// Active underline / accent indicator colour.
    pub indicator_color: Rgba,
    /// Active tab text colour.
    pub active_fg: Rgba,
    /// Inactive tab text colour.
    pub inactive_fg: Rgba,
    /// Tab panel container background colour.
    pub panel_bg: Rgba,
    /// Border colour shared by strip and panel.
    pub border: Rgba,
    /// Corner radius in logical pixels.
    pub radius: f32,
    /// Horizontal tab padding.
    pub pad_x: f32,
    /// Vertical tab padding.
    pub pad_y: f32,
    /// Label font size.
    pub font_size: f32,
}

/// Pure style-resolution function for [`InteractiveTabs`].
#[must_use]
pub fn resolve_interactive_tabs_style(
    theme: &EayTheme,
    variant: TabVariant,
    size: ControlSize,
    overrides: InteractiveTabsStyle,
) -> ResolvedInteractiveTabsStyle {
    let c = &theme.colors;
    let (pad_x, pad_y, font_size) = match size {
        ControlSize::Sm => (theme.space.sm, 5.0, theme.type_scale.caption),
        ControlSize::Md => (theme.space.md, 7.0, theme.type_scale.small),
        ControlSize::Lg => (theme.space.lg, 9.0, theme.type_scale.body),
    };
    let default_strip_bg = match variant {
        TabVariant::Underline => Rgba::rgba8(0, 0, 0, 0),
        TabVariant::Pill => c.surface,
        TabVariant::Enclosed => c.canvas,
    };
    let default_active_bg = match variant {
        TabVariant::Underline => Rgba::rgba8(0, 0, 0, 0),
        TabVariant::Pill => c.elevated,
        TabVariant::Enclosed => c.surface,
    };
    ResolvedInteractiveTabsStyle {
        strip_bg: overrides.strip_bg.unwrap_or(default_strip_bg),
        active_bg: overrides.active_bg.unwrap_or(default_active_bg),
        indicator_color: overrides.indicator_color.unwrap_or(c.accent),
        active_fg: overrides.active_fg.unwrap_or(c.text),
        inactive_fg: overrides.inactive_fg.unwrap_or(c.text_muted),
        panel_bg: overrides.panel_bg.unwrap_or(c.surface),
        border: overrides.border.unwrap_or(c.border),
        radius: overrides.radius.unwrap_or(theme.radius.md),
        pad_x,
        pad_y,
        font_size,
    }
}

/// Full-featured [`InteractiveTabs`] widget combining a styled tab bar (`Underline`,
/// `Pill`, or `Enclosed`), optional icons/badges/close buttons, trailing slot,
/// and an automatically switched active content panel.
#[derive(Debug, Clone)]
pub struct InteractiveTabs<'a> {
    items: Vec<InteractiveTabItem<'a>>,
    active_index: usize,
    variant: TabVariant,
    size: ControlSize,
    full_width: bool,
    trailing: Option<NodeId>,
    anim_id: Option<u64>,
    animated: bool,
    style: InteractiveTabsStyle,
}

impl<'a> InteractiveTabs<'a> {
    /// Creates a new [`InteractiveTabs`] widget from `items` with `active_index`.
    #[must_use]
    pub fn new(
        items: impl IntoIterator<Item = InteractiveTabItem<'a>>,
        active_index: usize,
    ) -> Self {
        Self {
            items: items.into_iter().collect(),
            active_index,
            variant: TabVariant::Underline,
            size: ControlSize::Md,
            full_width: false,
            trailing: None,
            anim_id: None,
            animated: true,
            style: InteractiveTabsStyle::default(),
        }
    }

    /// Sets the visual presentation variant (`Underline`, `Pill`, or `Enclosed`).
    #[must_use]
    pub fn variant(mut self, variant: TabVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the control size tier (`Sm`, `Md`, `Lg`).
    #[must_use]
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Distributes tabs evenly across the full available width when `true`.
    #[must_use]
    pub fn full_width(mut self, full_width: bool) -> Self {
        self.full_width = full_width;
        self
    }

    /// Appends a trailing node at the right end of the tab bar (e.g. a `"+"` button).
    #[must_use]
    pub fn trailing(mut self, node: NodeId) -> Self {
        self.trailing = Some(node);
        self
    }

    /// Sets an explicit spring animation key for indicator and panel transitions.
    #[must_use]
    pub fn anim_id(mut self, anim_id: u64) -> Self {
        self.anim_id = Some(anim_id);
        self
    }

    /// Enables or disables GPU spring indicator and panel transitions (default `true`).
    #[must_use]
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: InteractiveTabsStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the tab strip and active content panel (if provided) into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_interactive_tabs_style(theme, self.variant, self.size, self.style);
        let c = &theme.colors;
        let active_idx = clamp_active_tab(self.active_index, self.items.len());
        let mut active_panel: Option<NodeId> = None;
        let mut active_label: Option<String> = None;
        let base_key = self
            .anim_id
            .unwrap_or_else(|| self.items.first().map_or(0x4954_4142, |it| it.on_select));

        let mut tab_nodes = Vec::with_capacity(self.items.len());
        for (idx, item) in self.items.into_iter().enumerate() {
            let is_active = idx == active_idx && !item.disabled;
            let spring = if self.animated {
                arena
                    .animate_spring(
                        0x4954_4200_0000_0000 ^ (base_key.wrapping_mul(31)) ^ item.on_select,
                        if is_active { 1.0 } else { 0.0 },
                    )
                    .clamp(0.0, 1.0)
            } else if is_active {
                1.0
            } else {
                0.0
            };
            let item_label = item.label.to_string();
            if is_active {
                active_panel = item.panel;
                active_label = Some(item_label.clone());
            }
            let fg = if item.disabled {
                c.text_muted.with_alpha(0.5)
            } else if is_active {
                s.active_fg
            } else {
                s.inactive_fg
            };

            let mut row_parts = Vec::new();
            if let Some(ic) = item.icon {
                row_parts.push(
                    Icon::new(ic)
                        .size(13.0)
                        .color(if is_active { s.indicator_color } else { fg })
                        .build(arena, theme),
                );
            }
            row_parts.push(if is_active {
                text_semibold(arena, item.label, fg, s.font_size)
            } else {
                text_medium(arena, item.label, fg, s.font_size)
            });
            if let Some(badge_txt) = item.badge {
                row_parts.push(
                    Badge::new(badge_txt)
                        .tone(if is_active {
                            BadgeTone::Accent
                        } else {
                            BadgeTone::Neutral
                        })
                        .build(arena, theme),
                );
            }
            if let Some(close_act) = item.on_close {
                let close_ic = Icon::new(IconKind::Close)
                    .size(10.0)
                    .color(c.text_muted)
                    .build(arena, theme);
                let mut close_btn = div()
                    .row()
                    .items_center()
                    .justify_center()
                    .p(2.0)
                    .rounded(theme.radius.sm)
                    .accessible(
                        Accessible::new(AccessRole::Button, format!("Close {item_label}"))
                            .disabled(item.disabled),
                    )
                    .child(close_ic);
                if !item.disabled {
                    close_btn = close_btn
                        .hover_bg(c.hover)
                        .on_click(Action::from_id(close_act));
                }
                row_parts.push(close_btn.build(arena));
            }

            let mut tab_row = div()
                .row()
                .items_center()
                .justify_center()
                .gap(6.0)
                .px(s.pad_x)
                .py(s.pad_y)
                .children(row_parts);

            let tab_a11y = Accessible::new(AccessRole::Tab, item_label)
                .selected(is_active)
                .disabled(item.disabled);
            let tab_node = match self.variant {
                TabVariant::Underline => {
                    let indicator = div()
                        .w_full()
                        .h(2.0)
                        .bg(s.indicator_color.with_alpha(spring))
                        .translate(0.0, (1.0 - spring) * 2.5)
                        .rounded(1.0)
                        .build(arena);
                    let mut col = div()
                        .col()
                        .items_center()
                        .rounded(theme.radius.sm)
                        .accessible(tab_a11y)
                        .children([tab_row.build(arena), indicator]);
                    if self.full_width {
                        col = col.grow(1.0);
                    }
                    if !item.disabled {
                        col = col
                            .hover_bg(c.hover)
                            .on_click(Action::from_id(item.on_select));
                    }
                    col.build(arena)
                }
                TabVariant::Pill => {
                    if self.full_width {
                        tab_row = tab_row.grow(1.0);
                    }
                    tab_row = tab_row.rounded(theme.radius.sm).accessible(tab_a11y);
                    if spring > 0.02 {
                        tab_row = tab_row
                            .bg(s.active_bg.with_alpha(spring))
                            .border(BORDER_W, s.border.with_alpha(spring));
                    }
                    if !item.disabled {
                        tab_row = tab_row
                            .hover_bg(c.hover)
                            .on_click(Action::from_id(item.on_select));
                    }
                    tab_row.build(arena)
                }
                TabVariant::Enclosed => {
                    if self.full_width {
                        tab_row = tab_row.grow(1.0);
                    }
                    tab_row = tab_row.rounded(theme.radius.sm).accessible(tab_a11y);
                    if spring > 0.02 {
                        tab_row = tab_row
                            .bg(s.active_bg.with_alpha(0.45 + 0.55 * spring))
                            .border(BORDER_W, c.border_strong.with_alpha(spring));
                    } else {
                        tab_row = tab_row.bg(c.elevated.with_alpha(0.45));
                    }
                    if !item.disabled {
                        tab_row = tab_row
                            .hover_bg(c.hover)
                            .on_click(Action::from_id(item.on_select));
                    }
                    tab_row.build(arena)
                }
            };
            tab_nodes.push(tab_node);
        }

        let tabs_row = div()
            .row()
            .grow(1.0)
            .items_center()
            .gap(theme.space.xs)
            .focus_nav(FocusNav::Horizontal)
            .focus_nav_activate(true)
            .accessible(Accessible::new(AccessRole::TabList, "Tabs"))
            .children(tab_nodes)
            .build(arena);

        let mut header_children = vec![tabs_row];
        if let Some(tr) = self.trailing {
            header_children.push(tr);
        }

        let header = match self.variant {
            TabVariant::Underline => {
                let row = div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(theme.space.xs)
                    .children(header_children)
                    .build(arena);
                let rule = div().w_full().h(1.0).bg(s.border).build(arena);
                div().col().w_full().children([row, rule]).build(arena)
            }
            TabVariant::Pill => div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(theme.space.xs)
                .p(4.0)
                .bg(s.strip_bg)
                .border(BORDER_W, s.border)
                .rounded(s.radius)
                .children(header_children)
                .build(arena),
            TabVariant::Enclosed => div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(theme.space.xs)
                .px(theme.space.xs)
                .py(theme.space.xs)
                .bg(s.strip_bg)
                .border(BORDER_W, s.border)
                .rounded(s.radius)
                .children(header_children)
                .build(arena),
        };

        if let Some(panel) = active_panel {
            let mut panel_b = div()
                .col()
                .w_full()
                .p(theme.space.md)
                .bg(s.panel_bg)
                .border(BORDER_W, s.border)
                .rounded(s.radius)
                .accessible(Accessible::new(
                    AccessRole::TabPanel,
                    active_label.as_deref().unwrap_or("Tab panel"),
                ))
                .child(panel);
            if self.animated {
                let p_key =
                    0x4954_4250_0000_0000 ^ (base_key.wrapping_mul(37)) ^ (active_idx as u64 + 1);
                let pt = arena.animate_stagger(p_key, 0.0, 0.22);
                panel_b = panel_b.opacity(pt).translate(0.0, (1.0 - pt) * 6.0);
            }
            let panel_box = panel_b.build(arena);
            div()
                .col()
                .w_full()
                .gap(theme.space.sm)
                .children([header, panel_box])
                .build(arena)
        } else {
            header
        }
    }
}
