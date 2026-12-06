//! Ready-to-use UI template blocks (`/blocks`) mirroring `v3.shadcn.com/blocks`:
//! Authentication, Workspace Settings, Analytics Dashboard, and Task Board.

use crate::previews::{
    ACT_PREVIEW_CHART_SELECT_BASE, ACT_PREVIEW_CHECKBOX, ACT_PREVIEW_PRIMARY,
    ACT_PREVIEW_RADIO_BASE, ACT_PREVIEW_SIDEBAR_COLLAPSE, ACT_PREVIEW_SIDEBAR_EXPAND_CHILD,
    ACT_PREVIEW_SIDEBAR_SUB_BASE, ACT_PREVIEW_SWITCH, ACT_PREVIEW_TABLE_PAGE_NEXT,
    ACT_PREVIEW_TABLE_PAGE_PREV, ACT_PREVIEW_TABLE_ROW_BASE, ACT_PREVIEW_TABLE_SORT_BASE,
    ACT_PREVIEW_TABLE_TOGGLE_ALL,
};
use crate::{ACT_NAV_COMPONENTS, DocsApp, SCROLL_MAIN};
use eayui_components::{
    AppShell, Avatar, AvatarStatus, Badge, BadgeTone, Breadcrumb, BreadcrumbItem, Button,
    ButtonVariant, Chart, ChartKind, ChartPoint, Checkbox, ColumnAlign, ControlSize, DataTable,
    FormField, IconKind, InputOtp, LayoutGrid, Navbar, ProgressBar, RadioGroup, RadioItem,
    RadioOrientation, Separator, Sidebar, SidebarGroup, SidebarItem, SidebarSubItem, StatTile,
    Switch, TableColumn, TableRow, TextInput, Toast, ToastTone, UserTile,
};
use eayui_core::{NodeId, UiArena, div, text, text_bold, text_medium, text_semibold};

impl DocsApp {
    /// Renders the `/blocks` showcase page with 4 composable Pure Rust UI blocks.
    pub(crate) fn render_blocks_page(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let vw = arena.viewport_width;
        let is_wide = vw >= 1040.0;
        let page_px = if vw < 800.0 { t.space.md } else { t.space.xl };

        // --- Header ---
        let hdr_title = text_bold(arena, "Building Blocks for Native & Web", c.text, 30.0);
        let hdr_sub = text(
            arena,
            "Production-ready UI compositions built 100% from eayui-components. Copy and drop straight into your Rust app.",
            c.text_muted,
            t.type_scale.body,
        );
        let hdr_btn = Button::new("Browse all 49 Components ->")
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(ACT_NAV_COMPONENTS)
            .build(arena, t);
        let header = div()
            .col()
            .w_full()
            .gap(t.space.sm)
            .children([hdr_title, hdr_sub, div().row().child(hdr_btn).build(arena)])
            .build(arena);

        // --- Block 1: Authentication Card ---
        let email_in = TextInput::new("ada@eay.core")
            .placeholder("name@example.com")
            .build(arena, t);
        let email_field = FormField::new("Email", email_in)
            .required(true)
            .build(arena, t);
        let otp = InputOtp::new("482910", 6)
            .separator_after(Some(3))
            .size(ControlSize::Sm)
            .build(arena, t);
        let otp_field = FormField::new("Two-Factor Code", otp)
            .description("Enter the 6-digit code from your authenticator.")
            .build(arena, t);
        let remember = Checkbox::new(self.preview.checkbox_state)
            .label("Keep this device signed in for 30 days")
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_CHECKBOX)
            .build(arena, t);
        let sign_in = Button::new("Sign In")
            .variant(ButtonVariant::Primary)
            .full_width(true)
            .on_click(ACT_PREVIEW_PRIMARY)
            .build(arena, t);
        let oauth_gh = Button::new("Continue with GitHub")
            .variant(ButtonVariant::Secondary)
            .full_width(true)
            .on_click(ACT_PREVIEW_PRIMARY)
            .build(arena, t);
        let auth_card = div()
            .col()
            .grow(1.0)
            .gap(t.space.md)
            .p(t.space.lg)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                Badge::new("Block 01 • Authentication")
                    .tone(BadgeTone::Neutral)
                    .build(arena, t),
                text_semibold(
                    arena,
                    "Sign in to EAY Workspace",
                    c.text,
                    t.type_scale.heading,
                ),
                text(
                    arena,
                    "Enter your email and 2FA code to access your native workspace.",
                    c.text_muted,
                    t.type_scale.small,
                ),
                email_field,
                otp_field,
                remember,
                sign_in,
                Separator::horizontal().build(arena, t),
                oauth_gh,
            ])
            .build(arena);

        // --- Block 2: Workspace Settings ---
        let settings_sidebar = Sidebar::new([SidebarGroup::new(
            "Settings",
            [
                SidebarItem::new("General", true, ACT_PREVIEW_PRIMARY),
                SidebarItem::new("GPU Renderer", false, ACT_PREVIEW_PRIMARY),
                SidebarItem::new("Shortcuts", false, ACT_PREVIEW_PRIMARY),
                SidebarItem::new("Billing", false, ACT_PREVIEW_PRIMARY),
            ],
        )])
        .width(160.0)
        .build(arena, t);

        let sw_vsync = Switch::new(
            if self.preview.switch_on {
                "Hardware VSync (120 Hz)"
            } else {
                "Uncapped Frame Pacing"
            },
            self.preview.switch_on,
        )
        .size(ControlSize::Sm)
        .on_click(ACT_PREVIEW_SWITCH)
        .build(arena, t);
        let backend_rg = RadioGroup::new(
            [
                RadioItem::new("Metal", ACT_PREVIEW_RADIO_BASE),
                RadioItem::new("Vulkan", ACT_PREVIEW_RADIO_BASE + 1),
                RadioItem::new("WebGPU", ACT_PREVIEW_RADIO_BASE + 2),
            ],
            Some(self.preview.radio_selected),
        )
        .orientation(RadioOrientation::Horizontal)
        .size(ControlSize::Sm)
        .build(arena, t);
        let save_btn = Button::new("Save Preferences")
            .variant(ButtonVariant::Primary)
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_PRIMARY)
            .build(arena, t);

        let settings_body = div()
            .col()
            .grow(1.0)
            .gap(t.space.md)
            .children([
                text_semibold(arena, "Renderer & Theme", c.text, t.type_scale.label),
                text(
                    arena,
                    "Configure GPU presentation and graphics backend preferences.",
                    c.text_muted,
                    t.type_scale.caption,
                ),
                sw_vsync,
                Separator::horizontal().build(arena, t),
                text_medium(
                    arena,
                    "Preferred Backend",
                    c.text_secondary,
                    t.type_scale.small,
                ),
                backend_rg,
                div().row().child(save_btn).build(arena),
            ])
            .build(arena);

        let settings_inner = if is_wide {
            div()
                .row()
                .w_full()
                .gap(t.space.lg)
                .children([settings_sidebar, settings_body])
                .build(arena)
        } else {
            settings_body
        };

        let settings_card = div()
            .col()
            .grow(1.0)
            .gap(t.space.md)
            .p(t.space.lg)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                Badge::new("Block 02 • Settings Panel")
                    .tone(BadgeTone::Neutral)
                    .build(arena, t),
                settings_inner,
            ])
            .build(arena);

        let row1 = if is_wide {
            div()
                .row()
                .w_full()
                .gap(t.space.lg)
                .children([auth_card, settings_card])
                .build(arena)
        } else {
            div()
                .col()
                .w_full()
                .gap(t.space.lg)
                .children([auth_card, settings_card])
                .build(arena)
        };

        // --- Block 3: Analytics Dashboard ---
        let kpi_row = div()
            .row()
            .w_full()
            .gap(t.space.md)
            .children([
                StatTile::new("Active Sessions", "12,840")
                    .tag("+18.4%", BadgeTone::Success)
                    .build(arena, t),
                StatTile::new("Avg Frame Time", "0.41 ms")
                    .tag("120 FPS", BadgeTone::Accent)
                    .build(arena, t),
                StatTile::new("Crash Rate", "0.01%")
                    .tag("Healthy", BadgeTone::Success)
                    .build(arena, t),
            ])
            .build(arena);
        let dash_chart = Chart::new([
            ChartPoint::new("Mon", 142.0),
            ChartPoint::new("Tue", 210.0),
            ChartPoint::new("Wed", 184.0),
            ChartPoint::new("Thu", 268.0),
            ChartPoint::new("Fri", 312.0),
            ChartPoint::new("Sat", 245.0),
            ChartPoint::new("Sun", 290.0),
        ])
        .kind(ChartKind::Line)
        .size(if is_wide { 520.0 } else { 300.0 }, 110.0)
        .title("Weekly GPU Frame Throughput")
        .build(arena, t);
        let dash_table = DataTable::new(
            [
                TableColumn::new("Service").width(150.0),
                TableColumn::new("Region"),
                TableColumn::new("Latency")
                    .width(90.0)
                    .align(ColumnAlign::Right),
            ],
            [
                TableRow::new(["eay-gateway", "ap-southeast-1", "11 ms"]),
                TableRow::new(["eay-docs-wasm", "global-edge", "4 ms"]),
                TableRow::new(["eay-sweep-cli", "local-metal", "0.4 ms"]),
            ],
        )
        .build(arena, t);
        let dash_toast = Toast::new(
            "All systems operational",
            "Zero degraded nodes in the last 30 days.",
        )
        .tone(ToastTone::Success)
        .build(arena, t);

        let dash_block = div()
            .col()
            .w_full()
            .gap(t.space.md)
            .p(t.space.lg)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                Badge::new("Block 03 • Analytics Dashboard")
                    .tone(BadgeTone::Neutral)
                    .build(arena, t),
                kpi_row,
                dash_chart,
                dash_table,
                dash_toast,
            ])
            .build(arena);

        // --- Block 4: Task / Kanban Board ---
        let kanban_card = |arena: &mut UiArena,
                           title: &str,
                           tag: &str,
                           tone: BadgeTone,
                           assignee: &str,
                           progress: f32| {
            let top = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .children([
                    Badge::new(tag).tone(tone).build(arena, t),
                    Avatar::new(assignee)
                        .size(ControlSize::Sm)
                        .status(AvatarStatus::Online)
                        .build(arena, t),
                ])
                .build(arena);
            let pb = ProgressBar::new(180.0, progress).build(arena, t);
            div()
                .col()
                .w_full()
                .gap(t.space.sm)
                .p(t.space.md)
                .bg(c.elevated)
                .border(1.0, c.border)
                .rounded(t.radius.md)
                .children([
                    top,
                    text_medium(arena, title, c.text, t.type_scale.small),
                    pb,
                ])
                .build(arena)
        };

        let kanban_col = |arena: &mut UiArena, heading: &str, count: &str, cards: Vec<NodeId>| {
            let hdr = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .children([
                    text_semibold(arena, heading, c.text, t.type_scale.small),
                    Badge::new(count).tone(BadgeTone::Neutral).build(arena, t),
                ])
                .build(arena);
            let mut items = vec![hdr];
            items.extend(cards);
            div()
                .col()
                .grow(1.0)
                .gap(t.space.sm)
                .p(t.space.md)
                .bg(c.canvas)
                .border(1.0, c.border)
                .rounded(t.radius.md)
                .children(items)
                .build(arena)
        };

        let c1 = kanban_card(
            arena,
            "Subpixel glyph caching",
            "Core",
            BadgeTone::Accent,
            "Ada Lovelace",
            0.25,
        );
        let c2 = kanban_card(
            arena,
            "Soft SDF drop-shadow pass",
            "Shader",
            BadgeTone::Warning,
            "Grace Hopper",
            0.72,
        );
        let c3 = kanban_card(
            arena,
            "49 shadcn/ui components",
            "Shipped",
            BadgeTone::Success,
            "Linus Torvalds",
            1.0,
        );
        let col_todo = kanban_col(arena, "Backlog", "1", vec![c1]);
        let col_wip = kanban_col(arena, "In Progress", "1", vec![c2]);
        let col_done = kanban_col(arena, "Done", "1", vec![c3]);

        let board_cols = if is_wide {
            div()
                .row()
                .w_full()
                .gap(t.space.md)
                .children([col_todo, col_wip, col_done])
                .build(arena)
        } else {
            div()
                .col()
                .w_full()
                .gap(t.space.md)
                .children([col_todo, col_wip, col_done])
                .build(arena)
        };

        let kanban_block = div()
            .col()
            .w_full()
            .gap(t.space.md)
            .p(t.space.lg)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                Badge::new("Block 04 • Kanban Task Board")
                    .tone(BadgeTone::Neutral)
                    .build(arena, t),
                board_cols,
            ])
            .build(arena);

        let sidebar_07_block = self.render_sidebar_07_block(arena, vw);
        let dashboard_01_block = self.render_dashboard_01_block(arena, vw);

        let container = div()
            .col()
            .w_full()
            .max_w(1280.0)
            .gap(t.space.lg)
            .px(page_px)
            .py(t.space.lg)
            .children([
                header,
                Separator::horizontal().build(arena, t),
                sidebar_07_block,
                dashboard_01_block,
                row1,
                dash_block,
                kanban_block,
            ])
            .build(arena);

        div()
            .col()
            .w_full()
            .grow(1.0)
            .items_center()
            .scroll_y(SCROLL_MAIN)
            .child(container)
            .build(arena)
    }

    /// Renders `sidebar-07`: collapsible icon-rail sidebar with nested children,
    /// `UserTile` footer, `Navbar` + `Breadcrumb`, and 3-column `LayoutGrid`.
    fn render_sidebar_07_block(&self, arena: &mut UiArena, vw: f32) -> NodeId {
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
    fn render_dashboard_01_block(&self, arena: &mut UiArena, vw: f32) -> NodeId {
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
}
