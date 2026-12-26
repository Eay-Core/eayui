//! Application shell layout primitives: [`Navbar`], [`UserTile`], [`LayoutGrid`],
//! and [`AppShell`].

mod user_tile;
pub use user_tile::{ResolvedUserTileStyle, UserTile, UserTileStyle, resolve_user_tile_style};

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, Responsive, Rgba, UiArena, div,
};

use crate::{BORDER_W, DRAWER_Z_INDEX, Icon, IconKind};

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
    pub fn on_toggle_sidebar(mut self, action: impl Into<Action>) -> Self {
        self.sidebar_toggle = Some(action.into().id());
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
                .shrink_0()
                .w(28.0)
                .h(28.0)
                .items_center()
                .justify_center()
                .rounded(theme.radius.sm)
                .hover_bg(c.hover)
                .on_click(Action::from_id(toggle_act))
                .accessible(Accessible::new(AccessRole::Button, "Toggle sidebar"))
                .child(icon)
                .build(arena);
            let divider = div().shrink_0().w(1.0).h(16.0).bg(c.border);
            let divider = divider.build(arena);
            left_children.push(btn);
            left_children.push(divider);
        }
        left_children.extend(self.left);

        let left_group = div()
            .row()
            .min_w(0.0)
            .items_center()
            .gap(theme.space.sm)
            .children(left_children)
            .build(arena);

        let right_group = div()
            .row()
            .shrink_0()
            .items_center()
            .gap(theme.space.sm)
            .children(self.right)
            .build(arena);

        let mut bar_children = vec![left_group];
        // The centre slot (search, tabs) is dropped on phones so left/right never collide.
        if let Some(mid) = self.center
            && !arena.is_compact()
        {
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
            .accessible(Accessible::new(AccessRole::Navigation, "Main navigation"))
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
    breakpoints: Option<Responsive<usize>>,
    gap: Option<f32>,
    children: Vec<NodeId>,
}

impl LayoutGrid {
    /// Creates a [`LayoutGrid`] with a fixed `columns` count (`>= 1`).
    #[must_use]
    pub fn new(columns: usize, children: impl IntoIterator<Item = NodeId>) -> Self {
        Self {
            columns: columns.max(1),
            breakpoints: None,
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

    /// Picks the column count per viewport [`eayui_core::Breakpoint`] at build
    /// time, e.g. `Responsive::new(1).md(2).xl(4)`.
    #[must_use]
    pub fn breakpoints(mut self, columns: Responsive<usize>) -> Self {
        self.breakpoints = Some(columns);
        self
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
        let cols = self
            .breakpoints
            .map_or(self.columns, |r| r.get(arena))
            .max(1);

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
    drawer: Option<(bool, ActionId)>,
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
            drawer: None,
        }
    }

    /// Overrides the inner padding around `content` (defaults to `theme.space.md`).
    #[must_use]
    pub fn content_padding(mut self, padding: f32) -> Self {
        self.padding = Some(padding.max(0.0));
        self
    }

    /// On compact viewports (< 768px) the sidebar leaves the row and becomes a
    /// slide-over drawer shown while `open`; tapping the scrim fires `on_dismiss`.
    /// Without this call the sidebar is simply hidden on phones.
    #[must_use]
    pub fn compact_drawer(mut self, open: bool, on_dismiss: impl Into<Action>) -> Self {
        let on_dismiss = on_dismiss.into().id();
        self.drawer = Some((open, on_dismiss));
        self
    }

    /// Emits the app shell into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let compact = arena.is_compact();
        let pad = self.padding.unwrap_or(if compact {
            theme.space.sm
        } else {
            theme.space.md
        });

        let body = div()
            .col()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .p(pad)
            .gap(theme.space.md)
            .child(self.content)
            .build(arena);

        let main_col = div()
            .col()
            .grow(1.0)
            .min_w(0.0)
            .min_h(0.0)
            .bg(c.canvas)
            .children([self.navbar, body])
            .build(arena);

        let mut children = vec![main_col];
        if !compact {
            children.insert(0, self.sidebar);
        } else if let Some((true, on_dismiss)) = self.drawer {
            let scrim = div()
                .absolute()
                .inset_all(0.0)
                .z_index(DRAWER_Z_INDEX)
                .bg(c.canvas.with_alpha(0.52))
                .on_click(Action::from_id(on_dismiss))
                .build(arena);
            // A row stretches the sidebar to the full height, which its scrolling list needs.
            let panel = div()
                .row()
                .absolute()
                .inset(Some(0.0), None, Some(0.0), Some(0.0))
                .z_index(DRAWER_Z_INDEX + 1)
                .max_w(arena.fit_width(320.0, 24.0))
                .bg(c.surface)
                .border(BORDER_W, c.border)
                .padding(eayui_core::EdgeInsets {
                    right: 0.0,
                    ..arena.safe_area
                })
                .box_shadow(theme.shadow.lg)
                .blocks_pointer()
                .child(self.sidebar)
                .build(arena);
            children.extend([scrim, panel]);
        }

        div()
            .row()
            .w_full()
            .bg(c.canvas)
            .border(BORDER_W, c.border)
            .rounded(theme.radius.lg)
            .padding(arena.safe_area)
            .clip()
            .children(children)
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::AvatarStatus;
    use eayui_core::text;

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
            .on_click(Action::from_id(1))
            .build(&mut arena, &t);
        let nav = Navbar::new()
            .on_toggle_sidebar(Action::from_id(2))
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

    #[test]
    fn app_shell_should_swap_sidebar_for_drawer_on_compact_viewports() {
        let t = EayTheme::dark();
        let mut arena = UiArena::default();
        arena.viewport_width = 390.0;
        let parts = |a: &mut UiArena| (div().w(200.0).build(a), div().build(a), div().build(a));
        let (side, nav, body) = parts(&mut arena);
        let closed = AppShell::new(side, nav, body).build(&mut arena, &t);
        assert_eq!(arena.nodes[closed].children.len(), 1);
        let (side, nav, body) = parts(&mut arena);
        let open = AppShell::new(side, nav, body)
            .compact_drawer(true, Action::from_id(9))
            .build(&mut arena, &t);
        assert_eq!(arena.nodes[open].children.len(), 3);
    }

    #[test]
    fn phone_drawer_shows_the_sidebar_items() {
        use crate::{Sidebar, SidebarGroup, SidebarItem};
        let t = EayTheme::dark();
        let mut arena = UiArena::default();
        arena.viewport_width = 390.0;
        let item = SidebarItem::new("Account", false, Action::from_id(3));
        let side = Sidebar::new([SidebarGroup::new("App", [item])]).build(&mut arena, &t);
        let (nav, body) = (div().build(&mut arena), div().build(&mut arena));
        let shell = AppShell::new(side, nav, body)
            .compact_drawer(true, Action::from_id(9))
            .build(&mut arena, &t);
        let mut text = eayui_core::text::TextEngine::new();
        eayui_core::layout::compute_layout(&mut arena, shell, 390.0, 800.0, &mut text).unwrap();
        let list = arena.nodes.iter().find(|n| n.style.scroll_id.is_some());
        assert!(list.unwrap().computed_bounds.height > 600.0);
    }

    #[test]
    fn app_shell_keeps_content_out_of_the_safe_area() {
        let t = EayTheme::dark();
        let mut arena = UiArena::default();
        arena.safe_area.top = 47.0;
        arena.safe_area.bottom = 34.0;
        let nav = div().w_full().h(52.0).build(&mut arena);
        let (side, body) = (div().build(&mut arena), div().build(&mut arena));
        let shell = AppShell::new(side, nav, body).build(&mut arena, &t);
        let mut text = eayui_core::text::TextEngine::new();
        eayui_core::layout::compute_layout(&mut arena, shell, 390.0, 800.0, &mut text).unwrap();
        assert!(arena.nodes[nav].computed_bounds.y >= 47.0);
        let main = arena.nodes[shell].children[0];
        let main = arena.nodes[main].computed_bounds;
        assert!(main.y + main.height <= 800.0 - 34.0);
    }

    #[test]
    fn layout_grid_breakpoints_should_follow_viewport() {
        let t = EayTheme::dark();
        let mut arena = UiArena::default();
        arena.viewport_width = 1300.0;
        let kids: Vec<_> = (0..8).map(|_| div().build(&mut arena)).collect();
        let grid = LayoutGrid::new(1, kids)
            .breakpoints(Responsive::new(1).md(2).xl(4))
            .build(&mut arena, &t);
        assert_eq!(arena.nodes[grid].children.len(), 2);
    }
}
