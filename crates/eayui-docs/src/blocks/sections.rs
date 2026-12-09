use crate::previews::{
    ACT_PREVIEW_CHART_SELECT_BASE, ACT_PREVIEW_PRIMARY,
    ACT_PREVIEW_SIDEBAR_COLLAPSE, ACT_PREVIEW_SIDEBAR_EXPAND_CHILD, ACT_PREVIEW_SIDEBAR_SUB_BASE,
    ACT_PREVIEW_TABLE_PAGE_NEXT, ACT_PREVIEW_TABLE_PAGE_PREV, ACT_PREVIEW_TABLE_ROW_BASE,
    ACT_PREVIEW_TABLE_SORT_BASE, ACT_PREVIEW_TABLE_TOGGLE_ALL,
};
use crate::DocsApp;
use eayui_components::{
    AppShell, Attachment, AvatarStatus, Badge, BadgeTone, Breadcrumb, BreadcrumbItem,
    Button, ButtonVariant, Chart, ChartKind, ChartPoint, ChatMarker, ChatMessage, ChatRole,
    ColumnAlign, ControlSize, DataTable, IconKind, InputPrompt, LayoutGrid, Navbar, Separator,
    Sidebar, SidebarGroup, SidebarItem, SidebarSubItem, Status, StatusKind, TableColumn,
    TableRow, UserTile,
};
use eayui_core::{NodeId, UiArena, div, text, text_bold, text_semibold};

impl DocsApp {
    /// Renders `sidebar-07`: collapsible icon-rail sidebar with nested children,
    /// `UserTile` footer, `Navbar` + `Breadcrumb`, and 3-column `LayoutGrid`.
    pub(super) fn render_sidebar_07_block(&self, arena: &mut UiArena, vw: f32) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let sub_names = ["History", "Starred", "Settings"];

        let ws_header = UserTile::new("EAY Corp")
            .subtitle("Enterprise")
            .compact(self.preview.sidebar_collapsed)
            .bordered(true)
            .on_click(ACT_PREVIEW_PRIMARY)
            .build(arena, t);

        let user_footer = UserTile::new("shadcn")
            .subtitle("m@example.com")
            .status(AvatarStatus::Online)
            .compact(self.preview.sidebar_collapsed)
            .on_click(ACT_PREVIEW_PRIMARY)
            .build(arena, t);

        let side = Sidebar::new([
            SidebarGroup::new(
                "Platform",
                [
                    SidebarItem::new("Playground", true, ACT_PREVIEW_SIDEBAR_EXPAND_CHILD)
                        .icon(IconKind::Grid)
                        .expanded(self.preview.sidebar_playground_open)
                        .children([
                            SidebarSubItem::new(
                                "History",
                                self.preview.sidebar_active_sub == 0,
                                ACT_PREVIEW_SIDEBAR_SUB_BASE,
                            ),
                            SidebarSubItem::new(
                                "Starred",
                                self.preview.sidebar_active_sub == 1,
                                ACT_PREVIEW_SIDEBAR_SUB_BASE + 1,
                            ),
                            SidebarSubItem::new(
                                "Settings",
                                self.preview.sidebar_active_sub == 2,
                                ACT_PREVIEW_SIDEBAR_SUB_BASE + 2,
                            ),
                        ]),
                    SidebarItem::new("Models", false, ACT_PREVIEW_PRIMARY).icon(IconKind::Copy),
                    SidebarItem::new("Documentation", false, ACT_PREVIEW_PRIMARY)
                        .icon(IconKind::Search),
                    SidebarItem::new("Settings", false, ACT_PREVIEW_PRIMARY).icon(IconKind::Menu),
                ],
            ),
            SidebarGroup::new(
                "Projects",
                [
                    SidebarItem::new("Design Engineering", false, ACT_PREVIEW_PRIMARY)
                        .icon(IconKind::Grid),
                    SidebarItem::new("Sales & Marketing", false, ACT_PREVIEW_PRIMARY)
                        .icon(IconKind::Plus),
                    SidebarItem::new("Travel", false, ACT_PREVIEW_PRIMARY).icon(IconKind::Check),
                ],
            ),
        ])
        .id(1)
        .width(230.0)
        .collapsed(self.preview.sidebar_collapsed)
        .header(ws_header)
        .footer(user_footer)
        .build(arena, t);

        let crumb = Breadcrumb::new([
            BreadcrumbItem::link(
                "Building Your Application",
                ACT_PREVIEW_SIDEBAR_EXPAND_CHILD,
            ),
            BreadcrumbItem::current(sub_names[self.preview.sidebar_active_sub % 3]),
        ])
        .build(arena, t);
        let nav = Navbar::new()
            .height(48.0)
            .on_toggle_sidebar(ACT_PREVIEW_SIDEBAR_COLLAPSE)
            .left([crumb])
            .build(arena, t);

        let grid_cards: Vec<NodeId> = (0..3)
            .map(|_| {
                div()
                    .h(100.0)
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .rounded(t.radius.lg)
                    .build(arena)
            })
            .collect();
        let top_grid = LayoutGrid::responsive((vw - 360.0).max(260.0), 180.0, 3, grid_cards)
            .gap(t.space.md)
            .build(arena, t);
        let main_canvas = div()
            .w_full()
            .h(160.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .build(arena);
        let content = div()
            .col()
            .w_full()
            .gap(t.space.md)
            .children([top_grid, main_canvas])
            .build(arena);

        let shell = AppShell::new(side, nav, content).build(arena, t);

        div()
            .col()
            .w_full()
            .gap(t.space.sm)
            .children([
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .children([
                        Badge::new("sidebar-07 • Collapsible Icon Sidebar + Nested Children")
                            .tone(BadgeTone::Neutral)
                            .build(arena, t),
                        text(
                            arena,
                            "Click the top-left menu icon to collapse to icons, or Playground to toggle children.",
                            c.text_muted,
                            t.type_scale.caption,
                        ),
                    ])
                    .build(arena),
                shell,
            ])
            .build(arena)
    }

    /// Renders `dashboard-01`: full dashboard AppShell with Quick Create sidebar,
    /// interactive Area Chart, and sortable/selectable/paginated DataTable.
    pub(super) fn render_dashboard_01_block(&self, arena: &mut UiArena, vw: f32) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let quick_create = Button::new("+ Quick Create")
            .variant(ButtonVariant::Primary)
            .size(ControlSize::Sm)
            .full_width(true)
            .on_click(ACT_PREVIEW_PRIMARY)
            .build(arena, t);

        let user_footer = UserTile::new("shadcn")
            .subtitle("m@example.com")
            .status(AvatarStatus::Online)
            .on_click(ACT_PREVIEW_PRIMARY)
            .build(arena, t);

        let side = Sidebar::new([
            SidebarGroup::new(
                "",
                [
                    SidebarItem::new("Dashboard", true, ACT_PREVIEW_PRIMARY).icon(IconKind::Grid),
                    SidebarItem::new("Lifecycle", false, ACT_PREVIEW_PRIMARY)
                        .icon(IconKind::ChevronRight),
                    SidebarItem::new("Analytics", false, ACT_PREVIEW_PRIMARY)
                        .icon(IconKind::Search),
                    SidebarItem::new("Projects", false, ACT_PREVIEW_PRIMARY)
                        .icon(IconKind::Copy)
                        .badge("3"),
                    SidebarItem::new("Team", false, ACT_PREVIEW_PRIMARY).icon(IconKind::Plus),
                ],
            ),
            SidebarGroup::new(
                "Documents",
                [
                    SidebarItem::new("Data Library", false, ACT_PREVIEW_PRIMARY)
                        .icon(IconKind::Copy),
                    SidebarItem::new("Reports", false, ACT_PREVIEW_PRIMARY).icon(IconKind::Check),
                ],
            ),
        ])
        .id(2)
        .width(210.0)
        .header(quick_create)
        .footer(user_footer)
        .build(arena, t);

        let nav = Navbar::new()
            .height(48.0)
            .left([text_semibold(
                arena,
                "Documents & Telemetry",
                c.text,
                t.type_scale.small,
            )])
            .right([Button::new("+ Add Section")
                .variant(ButtonVariant::Secondary)
                .size(ControlSize::Sm)
                .on_click(ACT_PREVIEW_PRIMARY)
                .build(arena, t)])
            .build(arena, t);

        let chart_w = (vw - 380.0).clamp(260.0, 860.0);
        let chart = Chart::new([
            ChartPoint::new("Jun 1", 142.0),
            ChartPoint::new("Jun 6", 218.0),
            ChartPoint::new("Jun 12", 184.0),
            ChartPoint::new("Jun 18", 276.0),
            ChartPoint::new("Jun 24", 248.0),
            ChartPoint::new("Jun 30", 332.0),
        ])
        .kind(ChartKind::Area)
        .color(c.accent)
        .size(chart_w, 110.0)
        .title("Total Visitors — Last 30 Days")
        .selected(self.preview.chart_selected)
        .on_select_base(ACT_PREVIEW_CHART_SELECT_BASE)
        .build(arena, t);

        let dataset = [
            ("Cover page", "Cover page", "In Process", "18", "Eddie Lake"),
            ("Table of contents", "Contents", "Done", "29", "Eddie Lake"),
            ("Executive summary", "Narrative", "Done", "10", "Eddie Lake"),
            (
                "Technical approach",
                "Narrative",
                "Done",
                "27",
                "Jamik Tashpulatov",
            ),
            (
                "Design",
                "Narrative",
                "In Process",
                "2",
                "Jamik Tashpulatov",
            ),
            (
                "Capabilities",
                "Narrative",
                "In Process",
                "20",
                "Jamik Tashpulatov",
            ),
            (
                "Integration",
                "Narrative",
                "In Process",
                "19",
                "Jamik Tashpulatov",
            ),
            ("Innovation", "Narrative", "Done", "25", "Assign reviewer"),
        ];
        let all_selected = self.preview.table_selected.iter().all(|&s| s);
        let rows: Vec<TableRow<'_>> = dataset
            .iter()
            .enumerate()
            .map(|(i, &(hdr, sec, st, tgt, rev))| {
                TableRow::new([hdr, sec, st, tgt, rev])
                    .selected(self.preview.table_selected[i])
                    .on_click(ACT_PREVIEW_TABLE_ROW_BASE + i as u64)
            })
            .collect();

        let table = DataTable::new(
            [
                TableColumn::new("Header").sortable(ACT_PREVIEW_TABLE_SORT_BASE),
                TableColumn::new("Section Type")
                    .width(105.0)
                    .sortable(ACT_PREVIEW_TABLE_SORT_BASE + 1),
                TableColumn::new("Status")
                    .width(96.0)
                    .align(ColumnAlign::Center)
                    .sortable(ACT_PREVIEW_TABLE_SORT_BASE + 2),
                TableColumn::new("Target")
                    .width(72.0)
                    .align(ColumnAlign::Right)
                    .sortable(ACT_PREVIEW_TABLE_SORT_BASE + 3),
                TableColumn::new("Reviewer").width(135.0),
            ],
            rows,
        )
        .sort(self.preview.table_sort_col, self.preview.table_sort_dir)
        .selectable(all_selected, ACT_PREVIEW_TABLE_TOGGLE_ALL)
        .compact(true)
        .pagination(
            self.preview.table_page,
            4,
            ACT_PREVIEW_TABLE_PAGE_PREV,
            ACT_PREVIEW_TABLE_PAGE_NEXT,
        )
        .build(arena, t);

        let content = div()
            .col()
            .w_full()
            .gap(t.space.md)
            .children([chart, table])
            .build(arena);

        let shell = AppShell::new(side, nav, content).build(arena, t);

        div()
            .col()
            .w_full()
            .gap(t.space.sm)
            .children([
                Badge::new("dashboard-01 • Sidebar + Charts + Interactive DataTable")
                    .tone(BadgeTone::Neutral)
                    .build(arena, t),
                shell,
            ])
            .build(arena)
    }

    /// Renders `chat-01`: AI Chat Workspace block with conversation sidebar,
    /// live Status navbar, ChatMessage + Attachment thread, and InputPrompt composer.
    pub(super) fn render_chat_workspace_block(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let new_chat = Button::new("+ New Chat")
            .variant(ButtonVariant::Primary)
            .size(ControlSize::Sm)
            .full_width(true)
            .on_click(ACT_PREVIEW_PRIMARY)
            .build(arena, t);
        let user_ftr = UserTile::new("EAY Dev")
            .subtitle("dev@eay.core")
            .status(AvatarStatus::Online)
            .on_click(ACT_PREVIEW_PRIMARY)
            .build(arena, t);
        let side = Sidebar::new([SidebarGroup::new(
            "Recent Threads",
            [
                SidebarItem::new("eayui v0.8.0 Architecture", true, ACT_PREVIEW_PRIMARY)
                    .icon(IconKind::Grid),
                SidebarItem::new("WGSL SDF Drop Shadows", false, ACT_PREVIEW_PRIMARY)
                    .icon(IconKind::Copy),
                SidebarItem::new("TextEngine Glyph Cache", false, ACT_PREVIEW_PRIMARY)
                    .icon(IconKind::Search),
            ],
        )])
        .id(10)
        .width(210.0)
        .header(new_chat)
        .footer(user_ftr)
        .build(arena, t);

        let nav = Navbar::new()
            .height(46.0)
            .left([text_semibold(
                arena,
                "eayui AI Workspace",
                c.text,
                t.type_scale.small,
            )])
            .right([Status::new("GPU Engine Online", StatusKind::Online).build(arena, t)])
            .build(arena, t);

        let mk = ChatMarker::new("Today").build(arena, t);
        let m1 = ChatMessage::new(
            "You",
            "Generate a Pure Rust GPU dashboard with collapsible sidebar and patterned charts.",
            ChatRole::User,
        )
        .timestamp("18:08")
        .id(11)
        .build(arena, t);
        let att = Attachment::new("dashboard.rs")
            .meta("6.4 KB")
            .build(arena, t);
        let m2 = ChatMessage::new(
            "Antigravity",
            "Done! Composed AppShell + Sidebar + Chart (Striped/Wave/Donut) + DataTable in 100% Pure Rust GPU with zero HTML/CSS.",
            ChatRole::Assistant,
        )
        .timestamp("18:09")
        .attachments([att])
        .id(12)
        .build(arena, t);
        let composer_att = Attachment::new("theme.toml")
            .meta("1.2 KB")
            .on_remove(ACT_PREVIEW_PRIMARY)
            .build(arena, t);
        let composer = InputPrompt::new("", ACT_PREVIEW_PRIMARY)
            .model_badge("eayui-gpu • 120 FPS")
            .attachments([composer_att])
            .on_attach(ACT_PREVIEW_PRIMARY)
            .build(arena, t);

        let content = div()
            .col()
            .w_full()
            .gap(t.space.md)
            .children([mk, m1, m2, composer])
            .build(arena);
        let shell = AppShell::new(side, nav, content).build(arena, t);

        div()
            .col()
            .w_full()
            .gap(t.space.sm)
            .children([
                Badge::new("chat-01 • AI Chat Workspace (Sidebar + ChatMessage + InputPrompt)")
                    .tone(BadgeTone::Neutral)
                    .build(arena, t),
                shell,
            ])
            .build(arena)
    }

    /// Renders `footer-01`: multi-column SaaS/OSS application footer block.
    pub(super) fn render_footer_block(&self, arena: &mut UiArena, vw: f32) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let col_list = |title: &str, links: &[&str], arena: &mut UiArena| -> NodeId {
            let mut items = vec![text_semibold(arena, title, c.text, t.type_scale.small)];
            for &l in links {
                items.push(text(arena, l, c.text_muted, t.type_scale.caption));
            }
            div().col().gap(6.0).children(items).build(arena)
        };

        let brand = div()
            .col()
            .gap(6.0)
            .children([
                text_bold(arena, "eayui", c.text, t.type_scale.label),
                text(
                    arena,
                    "82 Pure Rust GPU components for Native Desktop & WebAssembly.",
                    c.text_muted,
                    t.type_scale.caption,
                ),
                Status::new("v0.11.0 Stable", StatusKind::Online).build(arena, t),
            ])
            .build(arena);
        let col_docs = col_list(
            "Documentation",
            &[
                "Getting Started",
                "Components (82)",
                "Blocks",
                "Charts",
                "Themes",
            ],
            arena,
        );
        let col_engine = col_list(
            "Engine",
            &[
                "wgpu SDF Pipeline",
                "Taffy Flexbox",
                "Cosmic-Text Atlas",
                "WASM Target",
            ],
            arena,
        );
        let col_comm = col_list(
            "Ecosystem",
            &[
                "Eay-Core/eayui",
                "eay-workspace",
                "eay-sweep",
                "MIT License",
            ],
            arena,
        );

        let grid = LayoutGrid::responsive(
            (vw - 120.0).max(260.0),
            200.0,
            4,
            [brand, col_docs, col_engine, col_comm],
        )
        .gap(t.space.lg)
        .build(arena, t);

        let bottom = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([
                text(
                    arena,
                    "© 2026 EAY Corp. Built 100% in Rust.",
                    c.text_muted,
                    t.type_scale.caption,
                ),
                Badge::new("Zero HTML / CSS")
                    .tone(BadgeTone::Neutral)
                    .build(arena, t),
            ])
            .build(arena);

        let card = div()
            .col()
            .w_full()
            .gap(t.space.md)
            .p(t.space.lg)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([grid, Separator::horizontal().build(arena, t), bottom])
            .build(arena);

        div()
            .col()
            .w_full()
            .gap(t.space.sm)
            .children([
                Badge::new("footer-01 • Multi-Column Responsive Footer")
                    .tone(BadgeTone::Neutral)
                    .build(arena, t),
                card,
            ])
            .build(arena)
    }
}
