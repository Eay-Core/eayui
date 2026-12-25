use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use crate::blocks::navbar::{flag, pick, set, toggle};
use eayui_components::{
    AppShell, AvatarStatus, Badge, BadgeTone, Breadcrumb, BreadcrumbItem, Button, ButtonVariant,
    ControlSize, IconKind, LayoutGrid, Navbar, ProgressBar, Sidebar, SidebarGroup, SidebarItem,
    SidebarSubItem, UserTile, ui,
};
use eayui_core::{NodeId, UiArena};

const S07_ITEMS: [(&str, &str, &str, &str); 8] = [
    (
        "History",
        "Playground",
        "142 Runs",
        "Inspect recent GPU layout passes, shader compilations, and interactive session replays.",
    ),
    (
        "Starred",
        "Playground",
        "18 Saved",
        "Pinned prompt benchmarks and verified monochrome theme tokens ready for production.",
    ),
    (
        "Settings",
        "Playground",
        "120 Hz",
        "Configure subpixel text shaping, frame pacing, and deterministic arena memory budgets.",
    ),
    (
        "Models",
        "Platform",
        "4 Active",
        "Manage local inference endpoints, streaming markdown parsers, and latency budgets.",
    ),
    (
        "Documentation",
        "Platform",
        "82 Widgets",
        "Browse live Rust API contracts, accessibility guarantees, and layout composition guides.",
    ),
    (
        "Design Engineering",
        "Projects",
        "94% Ready",
        "Tokenized surface hierarchy, spring-physics micro-interactions, and responsive blocks.",
    ),
    (
        "Sales & Marketing",
        "Projects",
        "+28.4%",
        "Interactive landing page funnel metrics, pricing experiments, and conversion dashboards.",
    ),
    (
        "Travel",
        "Projects",
        "6 Trips",
        "Team offsite schedules, calendar availability blocks, and shared budget trackers.",
    ),
];

impl DocsApp {
    /// Renders `sidebar-07`: collapsible icon-rail sidebar with nested expandable children,
    /// live breadcrumb synchronization, and contextual workspace cards.
    pub(crate) fn render_block_sidebar_07(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        stagger_order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let current = pick(arena, 1, 0, 8, 0);
        let collapsed = flag(arena, 1, 1, false);
        let playground_open = flag(arena, 1, 2, true);
        let preview_w = self.block_preview_width(arena, 1, max_w);
        let active = current % S07_ITEMS.len();
        let (item_name, group_name, metric_val, item_desc) = S07_ITEMS[active];

        let inner_w = (preview_w - if collapsed { 96.0 } else { 268.0 }).max(220.0);
        // `LayoutGrid::responsive` is a plain call, so its cards are mounted up front.
        let make_card = |arena: &mut UiArena, k: &str, v: &str, sub: &str, prog: f32| {
            ui!(arena, t =>
                Column(
                    gap: 8.0,
                    p: 14.0,
                    bg: c.surface,
                    border: (1.0, c.border),
                    rounded: t.radius.lg,
                    children: [
                        Text(k, color: c.text_muted, size: t.type_scale.caption),
                        Text(v, size: 18.0, weight: SemiBold),
                        ProgressBar(140.0, prog),
                        Text(sub, color: c.text_muted, size: 11.0),
                    ],
                )
            )
        };
        let cards = [
            make_card(arena, "Active Route", item_name, group_name, 0.85),
            make_card(arena, "Throughput", metric_val, "Zero layout thrash", 0.72),
            make_card(
                arena,
                "Rail Width",
                if collapsed { "52 px" } else { "226 px" },
                "Spring interpolated",
                if collapsed { 0.35 } else { 1.0 },
            ),
        ];

        let shell = ui!(arena, t =>
            AppShell(
                Sidebar(
                    [
                        SidebarGroup::new(
                            "Platform",
                            [
                                SidebarItem::new("Playground", active <= 2, toggle(1, 2))
                                    .icon(IconKind::Grid)
                                    .expanded(playground_open)
                                    .children([
                                        SidebarSubItem::new("History", active == 0, set(1, 0, 0)),
                                        SidebarSubItem::new("Starred", active == 1, set(1, 0, 1)),
                                        SidebarSubItem::new("Settings", active == 2, set(1, 0, 2)),
                                    ]),
                                SidebarItem::new("Models", active == 3, set(1, 0, 3))
                                    .icon(IconKind::Sparkles),
                                SidebarItem::new("Documentation", active == 4, set(1, 0, 4))
                                    .icon(IconKind::File),
                            ],
                        ),
                        SidebarGroup::new(
                            "Projects",
                            [
                                SidebarItem::new("Design Engineering", active == 5, set(1, 0, 5))
                                    .icon(IconKind::Folder),
                                SidebarItem::new("Sales & Marketing", active == 6, set(1, 0, 6))
                                    .icon(IconKind::Star),
                                SidebarItem::new("Travel", active == 7, set(1, 0, 7))
                                    .icon(IconKind::Calendar),
                            ],
                        ),
                    ],
                    id: 502,
                    width: 226.0,
                    resizable: true,
                    min_width: 180.0,
                    max_width: 320.0,
                    collapsed: collapsed,
                    header: UserTile(
                        "EAY Corp",
                        subtitle: "Enterprise",
                        compact: collapsed,
                        bordered: true,
                        on_click: toggle(1, 1),
                    ),
                    footer: UserTile(
                        "nannndev",
                        subtitle: "github.com/Eay-Core/eayui",
                        status: AvatarStatus::Online,
                        compact: collapsed,
                        on_click: set(1, 0, 2_usize),
                    ),
                ),
                Navbar(
                    height: 48.0,
                    on_toggle_sidebar: toggle(1, 1),
                    left: [
                        Breadcrumb(
                            [
                                BreadcrumbItem::link(group_name, toggle(1, 2)),
                                BreadcrumbItem::current(item_name),
                            ],
                        ),
                    ],
                    right: [
                        Badge(
                            if collapsed { "Icon Rail" } else { "Expanded" },
                            tone: BadgeTone::Neutral,
                        ),
                    ],
                ),
                Column(
                    w_full,
                    gap: t.space.md,
                    children: [
                        LayoutGrid::responsive(inner_w, 165.0, 3, cards).gap(t.space.sm),
                        Column(
                            w_full,
                            gap: 10.0,
                            p: 18.0,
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
                                        Text(
                                            format!("{group_name} / {item_name}"),
                                            size: t.type_scale.label,
                                            weight: SemiBold,
                                        ),
                                        Text(
                                            format!("route::{}", item_name.to_lowercase()),
                                            color: c.text_muted,
                                            size: 11.0,
                                            family: Mono,
                                        ),
                                    ],
                                ),
                                Text(item_desc, color: c.text_secondary, size: t.type_scale.small),
                                Row(
                                    wrap,
                                    gap: 8.0,
                                    children: [
                                        Button(
                                            if collapsed {
                                                "Expand Sidebar"
                                            } else {
                                                "Collapse to Icons"
                                            },
                                            variant: ButtonVariant::Outline,
                                            size: ControlSize::Sm,
                                            on_click: toggle(1, 1),
                                        ),
                                        Button(
                                            if playground_open {
                                                "Hide Playground Sub-items"
                                            } else {
                                                "Expand Playground Sub-items"
                                            },
                                            variant: ButtonVariant::Ghost,
                                            size: ControlSize::Sm,
                                            on_click: toggle(1, 2),
                                        ),
                                    ],
                                ),
                            ],
                        ),
                    ],
                ),
            )
        );

        self.block_frame(
            arena,
            BlockMeta {
                index: 1,
                slug: "sidebar-07",
                title: "Collapsible Icon-Rail Shell",
            },
            stagger_order,
            preview_w,
            max_w,
            shell,
        )
    }
}
