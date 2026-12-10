use super::chrome::BlockMeta;
use super::state::*;
use crate::DocsApp;
use crate::previews::{
    ACT_PREVIEW_CHART_SELECT_BASE, ACT_PREVIEW_TABLE_PAGE_NEXT, ACT_PREVIEW_TABLE_PAGE_PREV,
    ACT_PREVIEW_TABLE_ROW_BASE, ACT_PREVIEW_TABLE_SORT_BASE, ACT_PREVIEW_TABLE_TOGGLE_ALL,
};
use eayui_components::{
    AppShell, AvatarStatus, BadgeTone, Button, ButtonVariant, Chart, ChartKind, ChartSeries,
    ColumnAlign, ControlSize, DataTable, IconKind, LayoutGrid, Navbar, Sidebar, SidebarGroup,
    SidebarItem, StatTile, Status, StatusKind, TableColumn, TableRow, Toast, ToastTone, UserTile,
    chart_blue_palette,
};
use eayui_core::{NodeId, UiArena, div, text, text_medium, text_no_wrap, text_semibold};

const DASH_NAV_NAMES: [&str; 7] = [
    "Dashboard",
    "Lifecycle",
    "Analytics",
    "Projects",
    "Team",
    "Data Library",
    "Reports",
];

impl DocsApp {
    /// Renders `dashboard-01`: full SaaS Executive Dashboard with collapsible sidebar,
    /// 4 responsive KPI StatTiles, dual-series hover-tooltip Area Chart with time-range tabs,
    /// and filterable/sortable/selectable/paginated DataTable.
    pub(super) fn render_block_dashboard_01(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        stagger_order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let b = &self.blocks;
        let pal = chart_blue_palette();
        let preview_w = self.block_preview_width(arena, 0, max_w);
        let compact = preview_w < 680.0;
        let show_sidebar = preview_w >= 620.0;

        let quick_create = Button::new(if b.dash_sidebar_collapsed {
            "+"
        } else {
            "+ Quick Create"
        })
        .variant(ButtonVariant::Primary)
        .size(ControlSize::Sm)
        .full_width(true)
        .on_click(ACT_BLOCKS_DASH_QUICK_CREATE)
        .build(arena, t);

        let user_footer = UserTile::new("shadcn")
            .subtitle("m@example.com")
            .status(AvatarStatus::Online)
            .compact(b.dash_sidebar_collapsed)
            .on_click(ACT_BLOCKS_DASH_NAV_BASE)
            .build(arena, t);

        let side = Sidebar::new([
            SidebarGroup::new(
                "",
                [
                    SidebarItem::new("Dashboard", b.dash_nav == 0, ACT_BLOCKS_DASH_NAV_BASE)
                        .icon(IconKind::Grid),
                    SidebarItem::new("Lifecycle", b.dash_nav == 1, ACT_BLOCKS_DASH_NAV_BASE + 1)
                        .icon(IconKind::ChevronRight),
                    SidebarItem::new("Analytics", b.dash_nav == 2, ACT_BLOCKS_DASH_NAV_BASE + 2)
                        .icon(IconKind::Sparkles),
                    SidebarItem::new("Projects", b.dash_nav == 3, ACT_BLOCKS_DASH_NAV_BASE + 3)
                        .icon(IconKind::Folder)
                        .badge("4"),
                    SidebarItem::new("Team", b.dash_nav == 4, ACT_BLOCKS_DASH_NAV_BASE + 4)
                        .icon(IconKind::Plus),
                ],
            ),
            SidebarGroup::new(
                "Documents",
                [
                    SidebarItem::new(
                        "Data Library",
                        b.dash_nav == 5,
                        ACT_BLOCKS_DASH_NAV_BASE + 5,
                    )
                    .icon(IconKind::File),
                    SidebarItem::new("Reports", b.dash_nav == 6, ACT_BLOCKS_DASH_NAV_BASE + 6)
                        .icon(IconKind::Check),
                ],
            ),
        ])
        .id(501)
        .width(205.0)
        .collapsed(b.dash_sidebar_collapsed)
        .header(quick_create)
        .footer(user_footer)
        .build(arena, t);

        let active_title = DASH_NAV_NAMES[b.dash_nav % DASH_NAV_NAMES.len()];
        let nav = Navbar::new()
            .height(48.0)
            .on_toggle_sidebar(ACT_BLOCKS_DASH_COLLAPSE)
            .left([text_semibold(
                arena,
                active_title,
                c.text,
                t.type_scale.small,
            )])
            .right([
                Status::new("Live 120 FPS", StatusKind::Online).build(arena, t),
                Button::new("+ Quick Create")
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Sm)
                    .on_click(ACT_BLOCKS_DASH_QUICK_CREATE)
                    .build(arena, t),
            ])
            .build(arena, t);

        let side_w = if !show_sidebar {
            0.0
        } else if b.dash_sidebar_collapsed {
            58.0
        } else {
            212.0
        };
        let content_w = (preview_w - side_w - 48.0).max(260.0);

        let kpis = LayoutGrid::responsive(
            content_w,
            170.0,
            4,
            [
                StatTile::new("Total Revenue", "$45,231.89")
                    .tag("+12.5%", BadgeTone::Success)
                    .build(arena, t),
                StatTile::new("New Customers", "1,234")
                    .tag("-4.2%", BadgeTone::Warning)
                    .build(arena, t),
                StatTile::new("Active Accounts", "45,678")
                    .tag("+18.4%", BadgeTone::Success)
                    .build(arena, t),
                StatTile::new("Growth Rate", "4.8%")
                    .tag("Steady", BadgeTone::Accent)
                    .build(arena, t),
            ],
        )
        .gap(t.space.sm)
        .build(arena, t);

        let range_labels = ["Last 3 months", "Last 30 days", "Last 7 days"];
        let range_btns: Vec<NodeId> = range_labels
            .iter()
            .enumerate()
            .map(|(i, &lbl)| {
                Button::new(lbl)
                    .variant(if b.dash_range == i {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Outline
                    })
                    .size(ControlSize::Sm)
                    .on_click(ACT_BLOCKS_DASH_RANGE_BASE + i as u64)
                    .build(arena, t)
            })
            .collect();

        let (cats, desktop, mobile): (&[&str], &[f32], &[f32]) = match b.dash_range {
            1 => (
                &["Jun 1", "Jun 6", "Jun 12", "Jun 18", "Jun 24", "Jun 30"],
                &[186.0, 248.0, 224.0, 312.0, 294.0, 368.0],
                &[112.0, 160.0, 148.0, 196.0, 184.0, 240.0],
            ),
            2 => (
                &["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"],
                &[210.0, 265.0, 242.0, 318.0, 344.0, 290.0, 336.0],
                &[130.0, 174.0, 158.0, 205.0, 224.0, 198.0, 218.0],
            ),
            _ => (
                &["Apr", "May", "Jun", "Jul", "Aug", "Sep"],
                &[162.0, 228.0, 204.0, 286.0, 268.0, 348.0],
                &[98.0, 144.0, 138.0, 182.0, 176.0, 226.0],
            ),
        };

        let chart_header = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(8.0)
            .children([
                div()
                    .col()
                    .gap(2.0)
                    .children([
                        text_semibold(arena, "Total Visitors", c.text, t.type_scale.small),
                        text(
                            arena,
                            "Hover anywhere on the plot for spring tooltips",
                            c.text_muted,
                            t.type_scale.caption,
                        ),
                    ])
                    .build(arena),
                div()
                    .row()
                    .wrap()
                    .gap(6.0)
                    .children(range_btns)
                    .build(arena),
            ])
            .build(arena);

        let area_chart = Chart::multi_series(
            cats.iter().copied(),
            [
                ChartSeries::new("Desktop", pal[2], desktop.iter().copied()),
                ChartSeries::new("Mobile", pal[0], mobile.iter().copied()),
            ],
        )
        .kind(ChartKind::Area)
        .framed(false)
        .legend_bottom(true)
        .size((content_w - 28.0).clamp(240.0, 860.0), 130.0)
        .selected(self.preview.chart_selected)
        .on_select_base(ACT_PREVIEW_CHART_SELECT_BASE)
        .id(5011 + b.dash_range as u64)
        .build(arena, t);

        let chart_panel = div()
            .col()
            .w_full()
            .gap(10.0)
            .p(14.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([chart_header, area_chart])
            .build(arena);

        let filter_names = ["All Sections", "Done", "In Process"];
        let filter_pills: Vec<NodeId> = filter_names
            .iter()
            .enumerate()
            .map(|(i, &lbl)| {
                let active = b.dash_status_filter == i;
                let txt_raw =
                    text_medium(arena, lbl, if active { c.text } else { c.text_muted }, 11.5);
                let txt = text_no_wrap(arena, txt_raw);
                div()
                    .row()
                    .items_center()
                    .shrink_0()
                    .px(10.0)
                    .py(4.0)
                    .rounded(t.radius.full)
                    .bg(if active { c.elevated } else { c.canvas })
                    .border(1.0, if active { c.border_strong } else { c.border })
                    .hover_bg(c.hover)
                    .on_click(ACT_BLOCKS_DASH_FILTER_BASE + i as u64)
                    .child(txt)
                    .build(arena)
            })
            .collect();

        let dataset = [
            ("Cover page", "Cover", "In Process", "18", "Eddie Lake"),
            ("Table of contents", "Contents", "Done", "29", "Eddie Lake"),
            ("Executive summary", "Narrative", "Done", "10", "Eddie Lake"),
            ("Technical approach", "Narrative", "Done", "27", "Jamik T."),
            (
                "Design architecture",
                "Narrative",
                "In Process",
                "14",
                "Jamik T.",
            ),
            ("GPU shader pipeline", "Engine", "Done", "32", "Ada L."),
            ("WASM integration", "Engine", "In Process", "19", "Grace H."),
            ("Release sign-off", "Narrative", "Done", "25", "Linus T."),
        ];
        let all_selected = self.preview.table_selected.iter().all(|&s| s);
        let rows: Vec<TableRow<'_>> = dataset
            .iter()
            .enumerate()
            .filter(|(_, (_, _, st, _, _))| match b.dash_status_filter {
                1 => *st == "Done",
                2 => *st == "In Process",
                _ => true,
            })
            .map(|(i, &(hdr, sec, st, tgt, rev))| {
                TableRow::new([hdr, sec, st, tgt, rev])
                    .selected(self.preview.table_selected[i])
                    .on_click(ACT_PREVIEW_TABLE_ROW_BASE + i as u64)
            })
            .collect();

        let table = DataTable::new(
            [
                TableColumn::new("Header").sortable(ACT_PREVIEW_TABLE_SORT_BASE),
                TableColumn::new("Section")
                    .width(if compact { 76.0 } else { 96.0 })
                    .sortable(ACT_PREVIEW_TABLE_SORT_BASE + 1),
                TableColumn::new("Status")
                    .width(88.0)
                    .align(ColumnAlign::Center)
                    .sortable(ACT_PREVIEW_TABLE_SORT_BASE + 2),
                TableColumn::new("Target")
                    .width(64.0)
                    .align(ColumnAlign::Right)
                    .sortable(ACT_PREVIEW_TABLE_SORT_BASE + 3),
                TableColumn::new("Reviewer").width(if compact { 82.0 } else { 112.0 }),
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

        let mut body_items = Vec::new();
        if b.dash_quick_created > 0 {
            let msg = format!(
                "Draft #{:02} created under {active_title} and synced to workspace.",
                b.dash_quick_created
            );
            body_items.push(
                Toast::new("Quick Create dispatched", msg)
                    .tone(ToastTone::Success)
                    .build(arena, t),
            );
        }
        body_items.push(kpis);
        body_items.push(chart_panel);
        body_items.push(
            div()
                .row()
                .wrap()
                .gap(6.0)
                .children(filter_pills)
                .build(arena),
        );
        body_items.push(table);

        let content = div()
            .col()
            .w_full()
            .gap(t.space.md)
            .children(body_items)
            .build(arena);

        let preview = if show_sidebar {
            AppShell::new(side, nav, content).build(arena, t)
        } else {
            div()
                .col()
                .w_full()
                .gap(t.space.sm)
                .children([nav, content])
                .build(arena)
        };

        self.block_frame(
            arena,
            BlockMeta {
                index: 0,
                slug: "dashboard-01",
                title: "SaaS Executive Dashboard",
                description: "Collapsible AppShell with KPI stat tiles, hover-tooltip multi-series Area Chart, range filters, and sortable DataTable.",
                code: "let shell = AppShell::new(\n    Sidebar::new(groups).collapsed(collapsed).header(quick_create).footer(user_tile).build(arena, theme),\n    Navbar::new().on_toggle_sidebar(ACT_COLLAPSE).left([title]).right([status, action]).build(arena, theme),\n    div().col().gap(16.0).children([kpi_grid, area_chart_card, filter_pills, data_table]).build(arena),\n).build(arena, theme);",
            },
            stagger_order,
            preview_w,
            max_w,
            preview,
        )
    }
}
