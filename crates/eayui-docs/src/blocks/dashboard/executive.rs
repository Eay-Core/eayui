use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use crate::blocks::navbar::{flag, pick, set, set_each, toggle};
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, AppShell, AvatarStatus, BadgeTone, Button, ButtonVariant,
    Chart, ChartKind, ChartSeries, ColumnAlign, ControlSize, DataTable, IconKind, LayoutGrid,
    Navbar, Sidebar, SidebarGroup, SidebarItem, SortDirection, StatTile, Status, StatusKind,
    TableColumn, TableRow, Toast, ToastTone, UserTile, chart_blue_palette, ui,
};
use eayui_core::{NodeId, UiArena};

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
    pub(crate) fn render_block_dashboard_01(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        stagger_order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let page = pick(arena, 0, 0, 7, 0);
        let range = pick(arena, 0, 2, 3, 0);
        let filter = pick(arena, 0, 3, 3, 0);
        let created = pick(arena, 0, 4, 100, 0);
        // One bit per row of the table, then the sorted column with its direction.
        let picked = pick(arena, 0, 5, 256, 0b101);
        let sort = pick(arena, 0, 6, 8, 0);
        let sorted_by = |col: usize| set(0, 6, if sort == col * 2 { sort + 1 } else { col * 2 });
        let table_page = pick(arena, 0, 7, 3, 1).max(1);
        let month = pick(arena, 0, 8, 8, 5);
        let pal = chart_blue_palette();
        let preview_w = self.block_preview_width(arena, 0, max_w);
        let compact = preview_w < 680.0;
        let show_sidebar = preview_w >= 620.0;

        let collapsed = flag(arena, 0, 1, false);

        let active_title = DASH_NAV_NAMES[page % DASH_NAV_NAMES.len()];
        let nav = ui!(arena, t =>
            Navbar(
                height: 48.0,
                on_toggle_sidebar: toggle(0, 1),
                left: [Text(active_title, size: t.type_scale.small, weight: SemiBold)],
                right: [
                    Status("Live 120 FPS", StatusKind::Online),
                    Button(
                        "+ Quick Create",
                        variant: ButtonVariant::Secondary,
                        size: ControlSize::Sm,
                        on_click: set(0, 4, created + 1),
                    ),
                ],
            )
        );

        let side_w = if !show_sidebar {
            0.0
        } else if collapsed {
            58.0
        } else {
            212.0
        };
        let content_w = (preview_w - side_w - 48.0).max(260.0);

        let (cats, desktop, mobile): (&[&str], &[f32], &[f32]) = match range {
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
        let all_selected = picked == 0xFF;
        let rows: Vec<TableRow<'_>> = dataset
            .iter()
            .enumerate()
            .filter(|(_, (_, _, st, _, _))| match filter {
                1 => *st == "Done",
                2 => *st == "In Process",
                _ => true,
            })
            .map(|(i, &(hdr, sec, st, tgt, rev))| {
                TableRow::new([hdr, sec, st, tgt, rev])
                    .selected(picked & (1 << i) != 0)
                    .on_click(set(0, 5, picked ^ (1 << i)))
            })
            .collect();

        let toast_node = arena.collapsible_box(0xD454_70A5, created > 0, |arena| {
            ui!(arena, t =>
                Toast(
                    "Quick Create dispatched",
                    format!(
                        "Draft #{:02} created under {active_title} and synced to workspace.",
                        created.max(1)
                    ),
                    tone: ToastTone::Success,
                )
            )
        });

        let content = ui!(arena, t =>
            Column(
                w_full,
                gap: t.space.md,
                children: [
                    if let Some(tn) = toast_node {
                        tn
                    }
                    // `LayoutGrid::responsive` is a plain call, so its tiles need their own `ui!`.
                    LayoutGrid::responsive(
                        content_w,
                        170.0,
                        4,
                        [
                            ui!(arena, t =>
                                StatTile(
                                    "Total Revenue",
                                    "$45,231.89",
                                    tag: ("+12.5%", BadgeTone::Success),
                                )
                            ),
                            ui!(arena, t =>
                                StatTile(
                                    "New Customers",
                                    "1,234",
                                    tag: ("-4.2%", BadgeTone::Warning),
                                )
                            ),
                            ui!(arena, t =>
                                StatTile(
                                    "Active Accounts",
                                    "45,678",
                                    tag: ("+18.4%", BadgeTone::Success),
                                )
                            ),
                            ui!(arena, t =>
                                StatTile("Growth Rate", "4.8%", tag: ("Steady", BadgeTone::Accent))
                            ),
                        ],
                    )
                    .gap(t.space.sm),
                    Column(
                        w_full,
                        gap: 10.0,
                        p: 14.0,
                        bg: c.surface,
                        border: (1.0, c.border),
                        rounded: t.radius.lg,
                        children: [
                            Row(
                                wrap,
                                w_full,
                                items_center,
                                justify_between,
                                gap: 8.0,
                                children: [
                                    Column(
                                        gap: 2.0,
                                        children: [
                                            Text(
                                                "Total Visitors",
                                                size: t.type_scale.small,
                                                weight: SemiBold,
                                            ),
                                            Text(
                                                "Hover anywhere on the plot for spring tooltips",
                                                color: c.text_muted,
                                                size: t.type_scale.caption,
                                            ),
                                        ],
                                    ),
                                    Row(
                                        wrap,
                                        gap: 6.0,
                                        children: [
                                            for (i, lbl) in ["Last 3 months", "Last 30 days", "Last 7 days"]
                                                .into_iter()
                                                .enumerate()
                                            {
                                                Button(
                                                    lbl,
                                                    variant: if range == i {
                                                        ButtonVariant::Primary
                                                    } else {
                                                        ButtonVariant::Outline
                                                    },
                                                    size: ControlSize::Sm,
                                                    on_click: set(0, 2, i),
                                                )
                                            }
                                        ],
                                    ),
                                ],
                            ),
                            Chart::multi_series(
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
                            .selected(Some(month))
                            .on_select(set_each(0, 8))
                            .id(5011 + range as u64),
                        ],
                    ),
                    Row(
                        wrap,
                        gap: 6.0,
                        children: [
                            for (i, lbl) in ["All Sections", "Done", "In Process"]
                                .into_iter()
                                .enumerate()
                            {
                                let active = filter == i;
                                Row(
                                    items_center,
                                    shrink_0,
                                    px: 10.0,
                                    py: 4.0,
                                    rounded: t.radius.full,
                                    bg: if active { c.elevated } else { c.canvas },
                                    border: (1.0, if active { c.border_strong } else { c.border }),
                                    hover_bg: c.hover,
                                    on_click: set(0, 3, i),
                                    child: Text(
                                        lbl,
                                        color: if active { c.text } else { c.text_muted },
                                        size: 11.5,
                                        weight: Medium,
                                        no_wrap,
                                    ),
                                )
                            }
                        ],
                    ),
                    AnimatedSwitcher(
                        0xD454_7AB1,
                        ((page as u64) << 4) | (filter as u64),
                        DataTable(
                            [
                                TableColumn::new("Header").sortable(sorted_by(0)),
                                TableColumn::new("Section")
                                    .width(if compact { 76.0 } else { 96.0 })
                                    .sortable(sorted_by(1)),
                                TableColumn::new("Status")
                                    .width(88.0)
                                    .align(ColumnAlign::Center)
                                    .sortable(sorted_by(2)),
                                TableColumn::new("Target")
                                    .width(64.0)
                                    .align(ColumnAlign::Right)
                                    .sortable(sorted_by(3)),
                                TableColumn::new("Reviewer").width(if compact {
                                    82.0
                                } else {
                                    112.0
                                }),
                            ],
                            rows,
                            sort: (
                                sort / 2,
                                if sort.is_multiple_of(2) {
                                    SortDirection::Asc
                                } else {
                                    SortDirection::Desc
                                },
                            ),
                            selectable: (all_selected, set(0, 5, if all_selected { 0 } else { 0xFF })),
                            compact: true,
                            pagination: (
                                table_page,
                                4,
                                set(0, 7, table_page - 1),
                                set(0, 7, table_page + 1),
                            ),
                        ),
                        preset: AnimatePreset::Fade,
                        distance: 6.0,
                        motion: t.motion,
                    ),
                ],
            )
        );

        let preview = ui!(arena, t =>
            if show_sidebar {
                AppShell(
                    Sidebar(
                        [
                            SidebarGroup::new(
                                "",
                                [
                                    SidebarItem::new("Dashboard", page == 0, set(0, 0, 0))
                                        .icon(IconKind::Grid),
                                    SidebarItem::new("Lifecycle", page == 1, set(0, 0, 1))
                                        .icon(IconKind::ChevronRight),
                                    SidebarItem::new("Analytics", page == 2, set(0, 0, 2))
                                        .icon(IconKind::Sparkles),
                                    SidebarItem::new("Projects", page == 3, set(0, 0, 3))
                                        .icon(IconKind::Folder)
                                        .badge("4"),
                                    SidebarItem::new("Team", page == 4, set(0, 0, 4))
                                        .icon(IconKind::Plus),
                                ],
                            ),
                            SidebarGroup::new(
                                "Documents",
                                [
                                    SidebarItem::new("Data Library", page == 5, set(0, 0, 5))
                                        .icon(IconKind::File),
                                    SidebarItem::new("Reports", page == 6, set(0, 0, 6))
                                        .icon(IconKind::Check),
                                ],
                            ),
                        ],
                        id: 501,
                        width: 205.0,
                        resizable: true,
                        min_width: 176.0,
                        max_width: 300.0,
                        collapsed: collapsed,
                        header: Button(
                            if collapsed { "+" } else { "+ Quick Create" },
                            variant: ButtonVariant::Primary,
                            size: ControlSize::Sm,
                            full_width: true,
                            on_click: set(0, 4, created + 1),
                        ),
                        footer: UserTile(
                            "nannndev",
                            subtitle: "github.com/Eay-Core/eayui",
                            status: AvatarStatus::Online,
                            compact: collapsed,
                            on_click: set(0, 0, 0),
                        ),
                    ),
                    nav,
                    content,
                )
            } else {
                Column(w_full, gap: t.space.sm, children: [nav, content])
            }
        );

        self.block_frame(
            arena,
            BlockMeta {
                index: 0,
                slug: "dashboard-01",
                title: "SaaS Executive Dashboard",
            },
            stagger_order,
            preview_w,
            max_w,
            preview,
        )
    }
}
