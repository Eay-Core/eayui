use super::chrome::BlockMeta;
use super::state::*;
use crate::DocsApp;
use eayui_components::{
    AppShell, AvatarStatus, Badge, BadgeTone, Breadcrumb, BreadcrumbItem, Button, ButtonVariant,
    ControlSize, IconKind, LayoutGrid, Navbar, ProgressBar, Sidebar, SidebarGroup, SidebarItem,
    SidebarSubItem, UserTile,
};
use eayui_core::{NodeId, UiArena, div, text, text_mono, text_semibold};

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
    pub(super) fn render_block_sidebar_07(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        stagger_order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let b = &self.blocks;
        let preview_w = self.block_preview_width(arena, 1, max_w);
        let active = b.side07_active_item % S07_ITEMS.len();
        let (item_name, group_name, metric_val, item_desc) = S07_ITEMS[active];

        let ws_header = UserTile::new("EAY Corp")
            .subtitle("Enterprise")
            .compact(b.side07_collapsed)
            .bordered(true)
            .on_click(ACT_BLOCKS_S07_COLLAPSE)
            .build(arena, t);

        let user_footer = UserTile::new("shadcn")
            .subtitle("m@example.com")
            .status(AvatarStatus::Online)
            .compact(b.side07_collapsed)
            .on_click(ACT_BLOCKS_S07_ITEM_BASE + 2)
            .build(arena, t);

        let side = Sidebar::new([
            SidebarGroup::new(
                "Platform",
                [
                    SidebarItem::new("Playground", active <= 2, ACT_BLOCKS_S07_TOGGLE_PLAYGROUND)
                        .icon(IconKind::Grid)
                        .expanded(b.side07_playground_open)
                        .children([
                            SidebarSubItem::new("History", active == 0, ACT_BLOCKS_S07_ITEM_BASE),
                            SidebarSubItem::new(
                                "Starred",
                                active == 1,
                                ACT_BLOCKS_S07_ITEM_BASE + 1,
                            ),
                            SidebarSubItem::new(
                                "Settings",
                                active == 2,
                                ACT_BLOCKS_S07_ITEM_BASE + 2,
                            ),
                        ]),
                    SidebarItem::new("Models", active == 3, ACT_BLOCKS_S07_ITEM_BASE + 3)
                        .icon(IconKind::Sparkles),
                    SidebarItem::new("Documentation", active == 4, ACT_BLOCKS_S07_ITEM_BASE + 4)
                        .icon(IconKind::File),
                ],
            ),
            SidebarGroup::new(
                "Projects",
                [
                    SidebarItem::new(
                        "Design Engineering",
                        active == 5,
                        ACT_BLOCKS_S07_ITEM_BASE + 5,
                    )
                    .icon(IconKind::Folder),
                    SidebarItem::new(
                        "Sales & Marketing",
                        active == 6,
                        ACT_BLOCKS_S07_ITEM_BASE + 6,
                    )
                    .icon(IconKind::Star),
                    SidebarItem::new("Travel", active == 7, ACT_BLOCKS_S07_ITEM_BASE + 7)
                        .icon(IconKind::Calendar),
                ],
            ),
        ])
        .id(502)
        .width(226.0)
        .collapsed(b.side07_collapsed)
        .header(ws_header)
        .footer(user_footer)
        .build(arena, t);

        let crumb = Breadcrumb::new([
            BreadcrumbItem::link(group_name, ACT_BLOCKS_S07_TOGGLE_PLAYGROUND),
            BreadcrumbItem::current(item_name),
        ])
        .build(arena, t);

        let nav = Navbar::new()
            .height(48.0)
            .on_toggle_sidebar(ACT_BLOCKS_S07_COLLAPSE)
            .left([crumb])
            .right([Badge::new(if b.side07_collapsed {
                "Icon Rail"
            } else {
                "Expanded"
            })
            .tone(BadgeTone::Neutral)
            .build(arena, t)])
            .build(arena, t);

        let inner_w = (preview_w - if b.side07_collapsed { 96.0 } else { 268.0 }).max(220.0);

        let make_card = |arena: &mut UiArena, k: &str, v: &str, sub: &str, prog: f32| -> NodeId {
            div()
                .col()
                .gap(8.0)
                .p(14.0)
                .bg(c.surface)
                .border(1.0, c.border)
                .rounded(t.radius.lg)
                .children([
                    text(arena, k, c.text_muted, t.type_scale.caption),
                    text_semibold(arena, v, c.text, 18.0),
                    ProgressBar::new(140.0, prog).build(arena, t),
                    text(arena, sub, c.text_muted, 11.0),
                ])
                .build(arena)
        };

        let top_grid = LayoutGrid::responsive(
            inner_w,
            165.0,
            3,
            [
                make_card(arena, "Active Route", item_name, group_name, 0.85),
                make_card(arena, "Throughput", metric_val, "Zero layout thrash", 0.72),
                make_card(
                    arena,
                    "Rail Width",
                    if b.side07_collapsed {
                        "52 px"
                    } else {
                        "226 px"
                    },
                    "Spring interpolated",
                    if b.side07_collapsed { 0.35 } else { 1.0 },
                ),
            ],
        )
        .gap(t.space.sm)
        .build(arena, t);

        let detail_canvas = div()
            .col()
            .w_full()
            .gap(10.0)
            .p(18.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(8.0)
                    .children([
                        text_semibold(
                            arena,
                            format!("{group_name} / {item_name}"),
                            c.text,
                            t.type_scale.label,
                        ),
                        text_mono(
                            arena,
                            format!("route::{}", item_name.to_lowercase()),
                            c.text_muted,
                            11.0,
                        ),
                    ])
                    .build(arena),
                text(arena, item_desc, c.text_secondary, t.type_scale.small),
                div()
                    .row()
                    .wrap()
                    .gap(8.0)
                    .children([
                        Button::new(if b.side07_collapsed {
                            "Expand Sidebar"
                        } else {
                            "Collapse to Icons"
                        })
                        .variant(ButtonVariant::Outline)
                        .size(ControlSize::Sm)
                        .on_click(ACT_BLOCKS_S07_COLLAPSE)
                        .build(arena, t),
                        Button::new(if b.side07_playground_open {
                            "Hide Playground Sub-items"
                        } else {
                            "Expand Playground Sub-items"
                        })
                        .variant(ButtonVariant::Ghost)
                        .size(ControlSize::Sm)
                        .on_click(ACT_BLOCKS_S07_TOGGLE_PLAYGROUND)
                        .build(arena, t),
                    ])
                    .build(arena),
            ])
            .build(arena);

        let content = div()
            .col()
            .w_full()
            .gap(t.space.md)
            .children([top_grid, detail_canvas])
            .build(arena);

        let shell = AppShell::new(side, nav, content).build(arena, t);

        self.block_frame(
            arena,
            BlockMeta {
                index: 1,
                slug: "sidebar-07",
                title: "Collapsible Icon-Rail Shell",
                description: "Spring-animated sidebar that collapses smoothly to an icon rail with nested expandable children and live breadcrumb sync.",
                code: "let sidebar = Sidebar::new([platform_group, projects_group])\n    .width(226.0)\n    .collapsed(state.collapsed)\n    .header(workspace_tile)\n    .footer(user_tile)\n    .build(arena, theme);\nAppShell::new(sidebar, navbar_with_breadcrumb, workspace_content).build(arena, theme)",
            },
            stagger_order,
            preview_w,
            max_w,
            shell,
        )
    }
}
