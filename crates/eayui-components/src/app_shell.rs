//! Application shell layout primitives: [`Navbar`], [`UserTile`], [`LayoutGrid`],
//! and [`AppShell`].

use std::borrow::Cow;

use eayui_core::{
    ActionId, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium, text_semibold,
};

use crate::{Avatar, AvatarShape, AvatarStatus, BORDER_W, ControlSize, Icon, IconKind};

// ---------------------------------------------------------------------------
// UserTile
// ---------------------------------------------------------------------------

/// Per-instance style overrides for [`UserTile`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct UserTileStyle {
    /// Override resting background colour.
    pub bg: Option<Rgba>,
    /// Override hover background colour.
    pub hover_bg: Option<Rgba>,
    /// Override border colour.
    pub border: Option<Rgba>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
}

/// Fully resolved visual properties for [`UserTile`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedUserTileStyle {
    /// Resting background colour.
    pub bg: Rgba,
    /// Hover background colour.
    pub hover_bg: Rgba,
    /// Border colour.
    pub border: Rgba,
    /// Corner radius in logical pixels.
    pub radius: f32,
}

/// Pure style-resolution function for [`UserTile`].
#[must_use]
pub fn resolve_user_tile_style(
    theme: &EayTheme,
    overrides: UserTileStyle,
) -> ResolvedUserTileStyle {
    let c = &theme.colors;
    ResolvedUserTileStyle {
        bg: overrides.bg.unwrap_or(Rgba::rgba8(0, 0, 0, 0)),
        hover_bg: overrides.hover_bg.unwrap_or(c.hover),
        border: overrides.border.unwrap_or(c.border),
        radius: overrides.radius.unwrap_or(theme.radius.md),
    }
}

/// Sidebar/header user profile tile pairing an [`Avatar`], display name,
/// secondary email/role line, and optional click action.
#[derive(Debug, Clone)]
pub struct UserTile<'a> {
    name: Cow<'a, str>,
    subtitle: Option<Cow<'a, str>>,
    status: Option<AvatarStatus>,
    compact: bool,
    bordered: bool,
    on_click: Option<ActionId>,
    style: UserTileStyle,
}

impl<'a> UserTile<'a> {
    /// Creates a new [`UserTile`] for `name`.
    #[must_use]
    pub fn new(name: impl Into<Cow<'a, str>>) -> Self {
        Self {
            name: name.into(),
            subtitle: None,
            status: None,
            compact: false,
            bordered: false,
            on_click: None,
            style: UserTileStyle::default(),
        }
    }

    /// Sets the secondary line below the name (e.g. `"m@example.com"` or `"Workspace Admin"`).
    #[must_use]
    pub fn subtitle(mut self, subtitle: impl Into<Cow<'a, str>>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Attaches an online/presence status dot to the avatar.
    #[must_use]
    pub fn status(mut self, status: AvatarStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Collapses the tile to avatar-only mode (ideal for collapsed sidebars).
    #[must_use]
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// Draws a subtle hairline border around the tile.
    #[must_use]
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Attaches a click action ID (e.g. to open account menu).
    #[must_use]
    pub fn on_click(mut self, action: ActionId) -> Self {
        self.on_click = Some(action);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: UserTileStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the user tile into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let s = resolve_user_tile_style(theme, self.style);

        let mut av = Avatar::new(self.name.as_ref())
            .size(ControlSize::Sm)
            .shape(AvatarShape::RoundedSquare);
        if let Some(st) = self.status {
            av = av.status(st);
        }
        let avatar_node = av.build(arena, theme);

        let mut row = div()
            .row()
            .w_full()
            .items_center()
            .p(if self.compact { 4.0 } else { theme.space.xs })
            .bg(s.bg)
            .hover_bg(s.hover_bg)
            .rounded(s.radius);

        if self.bordered {
            row = row.border(BORDER_W, s.border);
        }
        if let Some(act) = self.on_click {
            row = row.on_click(act);
        }

        if self.compact {
            return row.justify_center().child(avatar_node).build(arena);
        }

        let mut text_lines = vec![text_semibold(
            arena,
            self.name,
            c.text,
            theme.type_scale.small,
        )];
        if let Some(sub) = self.subtitle {
            text_lines.push(text(arena, sub, c.text_muted, 11.0));
        }
        let info = div()
            .col()
            .grow(1.0)
            .gap(1.0)
            .children(text_lines)
            .build(arena);

        let left = div()
            .row()
            .grow(1.0)
            .items_center()
            .gap(theme.space.sm)
            .children([avatar_node, info])
            .build(arena);

        let trailing = text_medium(arena, "↕", c.text_muted, theme.type_scale.caption);

        row.justify_between()
            .gap(theme.space.xs)
            .children([left, trailing])
            .build(arena)
    }
}

// ---------------------------------------------------------------------------
// Navbar
// ---------------------------------------------------------------------------

/// Per-instance style overrides for [`Navbar`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct NavbarStyle {
    /// Override navbar background colour.
    pub bg: Option<Rgba>,
    /// Override bottom border colour.
    pub border: Option<Rgba>,
    /// Override horizontal padding in logical pixels.
    pub pad_x: Option<f32>,
}

/// Fully resolved visual properties for [`Navbar`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedNavbarStyle {
    /// Navbar background colour.
    pub bg: Rgba,
    /// Bottom border colour.
    pub border: Rgba,
    /// Horizontal padding in logical pixels.
    pub pad_x: f32,
}

/// Pure style-resolution function for [`Navbar`].
#[must_use]
pub fn resolve_navbar_style(theme: &EayTheme, overrides: NavbarStyle) -> ResolvedNavbarStyle {
    let c = &theme.colors;
    ResolvedNavbarStyle {
        bg: overrides.bg.unwrap_or(c.surface),
        border: overrides.border.unwrap_or(c.border),
        pad_x: overrides.pad_x.unwrap_or(theme.space.md),
    }
}

/// Top application bar with optional sidebar collapse trigger, left breadcrumb/title
/// slot, optional center slot, and right action slot.
#[derive(Debug, Clone)]
pub struct Navbar {
    height: f32,
    sidebar_toggle: Option<ActionId>,
    left: Vec<NodeId>,
    center: Option<NodeId>,
    right: Vec<NodeId>,
    bg: Option<Rgba>,
    style: NavbarStyle,
}

impl Default for Navbar {
    fn default() -> Self {
        Self::new()
    }
}

impl Navbar {
    /// Creates an empty [`Navbar`] with default `52px` height.
    #[must_use]
    pub fn new() -> Self {
        Self {
            height: 52.0,
            sidebar_toggle: None,
            left: Vec::new(),
            center: None,
            right: Vec::new(),
            bg: None,
            style: NavbarStyle::default(),
        }
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: NavbarStyle) -> Self {
        self.style = style;
        self
    }

    /// Sets the navbar height in logical pixels (default `52.0`).
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(36.0);
        self
    }

    /// Adds a leading sidebar toggle icon button with a vertical divider.
    #[must_use]
    pub fn on_toggle_sidebar(mut self, action: ActionId) -> Self {
        self.sidebar_toggle = Some(action);
        self
    }

    /// Appends nodes to the left section (e.g. brand title or [`crate::Breadcrumb`]).
    #[must_use]
    pub fn left(mut self, nodes: impl IntoIterator<Item = NodeId>) -> Self {
        self.left.extend(nodes);
        self
    }

    /// Sets an optional centered node (e.g. search bar or tabs).
    #[must_use]
    pub fn center(mut self, node: NodeId) -> Self {
        self.center = Some(node);
        self
    }

    /// Appends nodes to the right section (e.g. theme toggle, CTA button, or [`UserTile`]).
    #[must_use]
    pub fn right(mut self, nodes: impl IntoIterator<Item = NodeId>) -> Self {
        self.right.extend(nodes);
        self
    }

    /// Overrides the navbar background colour.
    #[must_use]
    pub fn bg(mut self, bg: Rgba) -> Self {
        self.bg = Some(bg);
        self
    }

    /// Emits the navbar into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let mut left_children = Vec::with_capacity(self.left.len() + 2);

        if let Some(toggle_act) = self.sidebar_toggle {
            let icon = Icon::new(IconKind::Menu)
                .size(14.0)
                .color(c.text_secondary)
                .build(arena, theme);
            let btn = div()
                .row()
                .w(28.0)
                .h(28.0)
                .items_center()
                .justify_center()
                .rounded(theme.radius.sm)
                .hover_bg(c.hover)
                .on_click(toggle_act)
                .child(icon)
                .build(arena);
            let divider = div().w(1.0).h(16.0).bg(c.border).build(arena);
            left_children.push(btn);
            left_children.push(divider);
        }
        left_children.extend(self.left);

        let left_group = div()
            .row()
            .items_center()
            .gap(theme.space.sm)
            .children(left_children)
            .build(arena);

        let right_group = div()
            .row()
            .items_center()
            .gap(theme.space.sm)
            .children(self.right)
            .build(arena);

        let mut bar_children = vec![left_group];
        if let Some(mid) = self.center {
            bar_children.push(mid);
        }
        bar_children.push(right_group);

        let s = resolve_navbar_style(theme, self.style);
        div()
            .row()
            .w_full()
            .h(self.height)
            .items_center()
            .justify_between()
            .px(s.pad_x)
            .bg(self.bg.unwrap_or(s.bg))
            .border(BORDER_W, s.border)
            .children(bar_children)
            .build(arena)
    }
}

// ---------------------------------------------------------------------------
// LayoutGrid
// ---------------------------------------------------------------------------

/// Computes the responsive column count for `available_width` given `min_col_width`
/// and `max_columns`.
#[must_use]
pub fn compute_grid_columns(available_width: f32, min_col_width: f32, max_columns: usize) -> usize {
    let min_w = min_col_width.max(80.0);
    let max_c = max_columns.max(1);
    ((available_width / min_w).floor() as usize).clamp(1, max_c)
}

/// Equal-width multi-column GPU layout grid that chunks `children` into aligned
/// flexbox rows with optional responsive breakpoint sizing.
#[derive(Debug, Clone)]
pub struct LayoutGrid {
    columns: usize,
    gap: Option<f32>,
    children: Vec<NodeId>,
}

impl LayoutGrid {
    /// Creates a [`LayoutGrid`] with a fixed `columns` count (`>= 1`).
    #[must_use]
    pub fn new(columns: usize, children: impl IntoIterator<Item = NodeId>) -> Self {
        Self {
            columns: columns.max(1),
            gap: None,
            children: children.into_iter().collect(),
        }
    }

    /// Creates a responsive [`LayoutGrid`] deriving column count from `available_width`
    /// and `min_col_width`, clamped to `1..=max_columns`.
    #[must_use]
    pub fn responsive(
        available_width: f32,
        min_col_width: f32,
        max_columns: usize,
        children: impl IntoIterator<Item = NodeId>,
    ) -> Self {
        let cols = compute_grid_columns(available_width, min_col_width, max_columns);
        Self::new(cols, children)
    }

    /// Sets the uniform row and column gap in logical pixels (defaults to `theme.space.md`).
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = Some(gap.max(0.0));
        self
    }

    /// Emits the grid rows into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let gap = self.gap.unwrap_or(theme.space.md);
        let cols = self.columns.max(1);

        let mut rows = Vec::new();
        for chunk in self.children.chunks(cols) {
            let mut row_cells: Vec<NodeId> = chunk
                .iter()
                .map(|&child| div().col().grow(1.0).child(child).build(arena))
                .collect();
            // Pad incomplete final row with invisible spacers so columns stay aligned.
            while row_cells.len() < cols {
                row_cells.push(div().col().grow(1.0).build(arena));
            }
            rows.push(
                div()
                    .row()
                    .w_full()
                    .gap(gap)
                    .children(row_cells)
                    .build(arena),
            );
        }

        div().col().w_full().gap(gap).children(rows).build(arena)
    }
}

// ---------------------------------------------------------------------------
// AppShell
// ---------------------------------------------------------------------------

/// Full workspace shell pairing a left [`crate::Sidebar`], top [`Navbar`],
/// and flexible main content area.
#[derive(Debug, Clone, Copy)]
pub struct AppShell {
    sidebar: NodeId,
    navbar: NodeId,
    content: NodeId,
    padding: Option<f32>,
}

impl AppShell {
    /// Creates a new [`AppShell`] from pre-built `sidebar`, `navbar`, and `content` nodes.
    #[must_use]
    pub fn new(sidebar: NodeId, navbar: NodeId, content: NodeId) -> Self {
        Self {
            sidebar,
            navbar,
            content,
            padding: None,
        }
    }

    /// Overrides the inner padding around `content` (defaults to `theme.space.md`).
    #[must_use]
    pub fn content_padding(mut self, padding: f32) -> Self {
        self.padding = Some(padding.max(0.0));
        self
    }

    /// Emits the app shell into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let pad = self.padding.unwrap_or(theme.space.md);

        let body = div()
            .col()
            .w_full()
            .grow(1.0)
            .p(pad)
            .gap(theme.space.md)
            .child(self.content)
            .build(arena);

        let main_col = div()
            .col()
            .grow(1.0)
            .bg(c.canvas)
            .children([self.navbar, body])
            .build(arena);

        div()
            .row()
            .w_full()
            .bg(c.canvas)
            .border(BORDER_W, c.border)
            .rounded(theme.radius.lg)
            .clip()
            .children([self.sidebar, main_col])
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compute_grid_columns_should_clamp_within_bounds() {
        assert_eq!(compute_grid_columns(960.0, 280.0, 4), 3);
        assert_eq!(compute_grid_columns(1400.0, 280.0, 3), 3);
        assert_eq!(compute_grid_columns(200.0, 280.0, 3), 1);
    }

    #[test]
    fn user_tile_navbar_grid_and_app_shell_should_build_cleanly() {
        let mut arena = UiArena::default();
        let t = EayTheme::dark();

        let user = UserTile::new("nannndev")
            .subtitle("github.com/Eay-Core/eayui")
            .status(AvatarStatus::Online)
            .on_click(1)
            .build(&mut arena, &t);
        let nav = Navbar::new()
            .on_toggle_sidebar(2)
            .left([text(&mut arena, "Dashboard", t.colors.text, 14.0)])
            .right([user])
            .build(&mut arena, &t);
        let c1 = div().h(60.0).build(&mut arena);
        let c2 = div().h(60.0).build(&mut arena);
        let c3 = div().h(60.0).build(&mut arena);
        let grid = LayoutGrid::new(3, [c1, c2, c3]).build(&mut arena, &t);
        let side = div().w(200.0).build(&mut arena);
        let shell = AppShell::new(side, nav, grid).build(&mut arena, &t);
        assert_eq!(arena.nodes[shell].children.len(), 2);
    }
}
