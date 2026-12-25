//! Interactive renderers for `Sidebar -> Headers and sections` (`indices 67..=68`).

use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use crate::blocks::navbar::{ask, asked, pick, put, set};
use eayui_components::{
    Badge, BadgeTone, Icon, IconKind, SidebarSide, build_sidebar_resize_handle,
    resolve_sidebar_resize, ui,
};
use eayui_core::{BorderSides, CursorStyle, NodeId, UiArena};

impl DocsApp {
    /// #67 `sidebar-workspace-switcher` — Organization dropdown header switcher.
    pub(crate) fn render_block_sidebar_workspace_switcher(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        // Another workspace starts at its first page, and both choices close the menu.
        if let Some(org) = asked(arena, 67, 3, 3) {
            put(arena, 67, 0, org);
            put(arena, 67, 1, 0);
            put(arena, 67, 2, 0);
        }
        if let Some(page) = asked(arena, 67, 4, 4) {
            put(arena, 67, 1, page);
            put(arena, 67, 2, 0);
        }
        let org = pick(arena, 67, 0, 3, 0);
        let page = pick(arena, 67, 1, 4, 0);
        let menu_open = pick(arena, 67, 2, 2, 0) == 1;
        let preview_w = self.block_preview_width(arena, 67, max_w);
        let compact = preview_w < 540.0;

        const ORGS: [(&str, &str, &str, &str, [&str; 4]); 3] = [
            (
                "EC",
                "Eay Core",
                "Enterprise",
                "Production",
                [
                    "Renderer Core",
                    "Component Library",
                    "WASM Docs",
                    "Benchmarks",
                ],
            ),
            (
                "AC",
                "Acme Cloud",
                "Scale Plan",
                "Staging",
                ["Edge Nodes", "Billing Engine", "Auth Gateway", "Telemetry"],
            ),
            (
                "SL",
                "Studio Lab",
                "Pro Team",
                "Sandbox",
                ["Liquid Glass", "Motion Springs", "Typography", "Icon Forge"],
            ),
        ];

        let (init, org_name, plan, env, routes) = ORGS[org.min(2)];

        let ws_rs = resolve_sidebar_resize(
            arena,
            0x4853_5753_512E,
            248.0,
            196.0,
            340.0,
            SidebarSide::Left,
            None,
        );

        let active_route = routes[page.min(routes.len() - 1)];

        let drop_t = arena
            .animate_spring(0x4853_5753_0001, if menu_open { 1.0 } else { 0.0 })
            .clamp(0.0, 1.0);

        let body = ui!(arena, t =>
            Column(
                w_full,
                min_h: 330.0,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                clip,
                children: [
                    Container(
                        if compact { col } else { row },
                        w_full,
                        min_h: 330.0,
                        children: [
                            Column(
                                w: if compact { preview_w - 2.0 } else { ws_rs.width },
                                shrink_0,
                                clip,
                                p: 12.0,
                                gap: 10.0,
                                bg: c.surface,
                                border_sides: if compact {
                                    BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border)
                                } else {
                                    BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border)
                                },
                                children: [
                                    Row(
                                        w_full,
                                        items_center,
                                        justify_between,
                                        gap: 8.0,
                                        p: 8.0,
                                        rounded: t.radius.md,
                                        bg: c.elevated,
                                        border: (1.0, c.border_strong),
                                        hover_bg: c.hover,
                                        cursor: CursorStyle::Pointer,
                                        on_click: set(67, 2, usize::from(!menu_open)),
                                        children: [
                                            Row(
                                                items_center,
                                                gap: 8.0,
                                                children: [
                                                    Row(
                                                        w: 28.0,
                                                        h: 28.0,
                                                        shrink_0,
                                                        items_center,
                                                        justify_center,
                                                        rounded: t.radius.sm,
                                                        bg: c.accent,
                                                        child: Text(
                                                            init,
                                                            color: c.canvas,
                                                            size: 11.0,
                                                            weight: SemiBold,
                                                        ),
                                                    ),
                                                    Column(
                                                        gap: 1.0,
                                                        children: [
                                                            Text(
                                                                org_name,
                                                                color: c.text,
                                                                size: 12.5,
                                                                weight: SemiBold,
                                                            ),
                                                            Text(
                                                                plan,
                                                                color: c.text_muted,
                                                                size: 10.5,
                                                            ),
                                                        ],
                                                    ),
                                                ],
                                            ),
                                            Icon(
                                                if menu_open {
                                                    IconKind::ChevronUp
                                                } else {
                                                    IconKind::ChevronDown
                                                },
                                                size: 13.0,
                                                color: c.text_muted,
                                            ),
                                        ],
                                    ),
                                    Text(
                                        "PROJECTS",
                                        color: c.text_muted,
                                        size: 10.0,
                                        weight: SemiBold,
                                    ),
                                    Column(
                                        w_full,
                                        gap: 3.0,
                                        children: [
                                            for (i, &r) in routes.iter().enumerate() {
                                                let active = page == i;
                                                Row(
                                                    w_full,
                                                    items_center,
                                                    gap: 8.0,
                                                    px: 10.0,
                                                    py: 7.0,
                                                    rounded: t.radius.sm,
                                                    bg: if active {
                                                        c.elevated
                                                    } else {
                                                        c.canvas.with_alpha(0.0)
                                                    },
                                                    hover_bg: c.hover,
                                                    cursor: CursorStyle::Pointer,
                                                    on_click: ask(67, 4, i),
                                                    children: [
                                                        Icon(
                                                            IconKind::Folder,
                                                            size: 13.0,
                                                            color: if active {
                                                                c.accent
                                                            } else {
                                                                c.text_muted
                                                            },
                                                        ),
                                                        Text(
                                                            r,
                                                            color: if active { c.text } else { c.text_muted },
                                                            size: 12.0,
                                                            weight: Medium,
                                                            no_wrap,
                                                        ),
                                                    ],
                                                )
                                            }
                                        ],
                                    ),
                                    if !compact {
                                        build_sidebar_resize_handle(
                                            arena,
                                            t,
                                            SidebarSide::Left,
                                            eayui_core::Action::from_id(ws_rs.action),
                                            ws_rs.dragging,
                                        )
                                    }
                                ],
                            ),
                            Column(
                                grow: 1.0,
                                min_w: 0.0,
                                p: 20.0,
                                gap: 12.0,
                                children: [
                                    Row(
                                        wrap,
                                        w_full,
                                        justify_between,
                                        items_center,
                                        gap: 8.0,
                                        children: [
                                            Text(
                                                format!("{org_name} / {active_route}"),
                                                color: c.text,
                                                size: 16.0,
                                                weight: SemiBold,
                                            ),
                                            Badge(env, tone: BadgeTone::Accent),
                                        ],
                                    ),
                                    Text(
                                        "Click the workspace card in the sidebar header to switch organizations and watch the project list, plan tier, and environment update live.",
                                        color: c.text_muted,
                                        size: 12.5,
                                    ),
                                ],
                            ),
                        ],
                    ),
                    if drop_t > 0.01 {
                        Container(
                            absolute,
                            inset_all: 0.0,
                            z_index: 10,
                            bg: c.canvas.with_alpha(0.25 * drop_t),
                            on_click: set(67, 2, usize::from(!menu_open)),
                        ),
                        let drop_y = 52.0 + 8.0 * drop_t;
                        Column(
                            absolute,
                            inset: (Some(drop_y), None, None, Some(12.0)),
                            z_index: 20,
                            w: 224.0,
                            opacity: drop_t,
                            gap: 3.0,
                            p: 6.0,
                            rounded: t.radius.md,
                            bg: c.surface,
                            border: (1.0, c.border_strong),
                            shadow_lg,
                            children: [
                                for (i, &(oi, oname, oplan, _, _)) in ORGS.iter().enumerate() {
                                    let sel = org == i;
                                    Row(
                                        w_full,
                                        items_center,
                                        justify_between,
                                        px: 10.0,
                                        py: 7.5,
                                        rounded: t.radius.sm,
                                        bg: if sel { c.elevated } else { c.canvas.with_alpha(0.0) },
                                        hover_bg: c.hover,
                                        cursor: CursorStyle::Pointer,
                                        on_click: ask(67, 3, i),
                                        children: [
                                            Row(
                                                items_center,
                                                gap: 8.0,
                                                children: [
                                                    Text(
                                                        oi,
                                                        color: c.accent,
                                                        size: 10.5,
                                                        family: Mono,
                                                    ),
                                                    Text(
                                                        oname,
                                                        color: c.text,
                                                        size: 12.0,
                                                        weight: Medium,
                                                    ),
                                                ],
                                            ),
                                            Text(oplan, color: c.text_muted, size: 10.5),
                                        ],
                                    )
                                }
                            ],
                        ),
                    }
                ],
            )
        );

        self.block_frame(
            arena,
            BlockMeta {
                index: 67,
                slug: "sidebar-workspace-switcher",
                title: "Workspace Switcher Header Sidebar",
            },
            order,
            preview_w,
            max_w,
            body,
        )
    }

    /// #68 `sidebar-search-header` — Command search bar + scope tabs (`All`, `Recent`, `Starred`).
    pub(crate) fn render_block_sidebar_search_header(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let scope = pick(arena, 68, 0, 3, 0);
        let current = pick(arena, 68, 1, 5, 0);
        let preview_w = self.block_preview_width(arena, 68, max_w);
        let compact = preview_w < 540.0;

        const ITEMS: [(&str, IconKind, bool, bool); 5] = [
            ("Deploy Pipeline", IconKind::Rocket, true, true),
            ("Shader Inspector", IconKind::Layers, true, false),
            ("Theme Tokens", IconKind::Sparkles, false, true),
            ("Database Replicas", IconKind::Database, true, false),
            ("Access Policies", IconKind::ShieldCheck, false, true),
        ];

        let cur = ITEMS[current.min(ITEMS.len() - 1)];
        let scope_name = ["All Views", "Recent Views", "Starred Views"][scope.min(2)];

        let body = ui!(arena, t =>
            Container(
                if compact { col } else { row },
                w_full,
                min_h: 320.0,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                clip,
                children: [
                    Column(
                        w: if compact { preview_w - 2.0 } else { 256.0 },
                        shrink_0,
                        p: 12.0,
                        gap: 8.0,
                        bg: c.surface,
                        border_sides: if compact {
                            BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border)
                        } else {
                            BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border)
                        },
                        children: [
                            Row(
                                w_full,
                                items_center,
                                justify_between,
                                px: 10.0,
                                py: 7.0,
                                rounded: t.radius.md,
                                bg: c.canvas,
                                border: (1.0, c.border_strong),
                                children: [
                                    Row(
                                        items_center,
                                        gap: 6.0,
                                        children: [
                                            Icon(IconKind::Search, size: 13.0, color: c.text_muted),
                                            Text(
                                                "Jump to view...",
                                                color: c.text_muted,
                                                size: 12.0,
                                            ),
                                        ],
                                    ),
                                    Row(
                                        px: 5.0,
                                        py: 1.5,
                                        rounded: 4.0,
                                        bg: c.elevated,
                                        child: Text(
                                            "⌘K",
                                            color: c.text_muted,
                                            size: 10.0,
                                            family: Mono,
                                            no_wrap,
                                        ),
                                    ),
                                ],
                            ),
                            Row(
                                w_full,
                                gap: 4.0,
                                children: [
                                    for (i, &lbl) in ["All", "Recent", "Starred"].iter().enumerate() {
                                        let active = scope == i;
                                        Row(
                                            grow: 1.0,
                                            basis: 0.0,
                                            justify_center,
                                            py: 4.5,
                                            rounded: t.radius.sm,
                                            bg: if active { c.elevated } else { c.canvas },
                                            border: (
                                                1.0,
                                                if active { c.border_strong } else { c.border },
                                            ),
                                            hover_bg: c.hover,
                                            cursor: CursorStyle::Pointer,
                                            on_click: set(68, 0, i),
                                            child: Text(
                                                lbl,
                                                color: if active { c.text } else { c.text_muted },
                                                size: 11.0,
                                                weight: Medium,
                                                no_wrap,
                                            ),
                                        )
                                    }
                                ],
                            ),
                            Column(
                                w_full,
                                gap: 3.0,
                                children: [
                                    for (i, &(name, ic, _, starred)) in ITEMS.iter().enumerate().filter(|(_, item)| match scope {
                                        1 => item.2,
                                        2 => item.3,
                                        _ => true,
                                    }) {
                                        let active = current == i;
                                        Row(
                                            w_full,
                                            items_center,
                                            justify_between,
                                            px: 9.0,
                                            py: 7.0,
                                            rounded: t.radius.sm,
                                            bg: if active {
                                                c.elevated
                                            } else {
                                                c.canvas.with_alpha(0.0)
                                            },
                                            hover_bg: c.hover,
                                            cursor: CursorStyle::Pointer,
                                            on_click: set(68, 1, i),
                                            children: [
                                                Row(
                                                    items_center,
                                                    gap: 8.0,
                                                    children: [
                                                        Icon(
                                                            ic,
                                                            size: 13.0,
                                                            color: if active {
                                                                c.accent
                                                            } else {
                                                                c.text_muted
                                                            },
                                                        ),
                                                        Text(
                                                            name,
                                                            color: if active { c.text } else { c.text_muted },
                                                            size: 12.0,
                                                            weight: Medium,
                                                            no_wrap,
                                                        ),
                                                    ],
                                                ),
                                                if starred {
                                                    Icon(
                                                        IconKind::Star,
                                                        size: 11.0,
                                                        color: c.accent,
                                                    )
                                                } else {
                                                    Container(w: 0.0, h: 0.0)
                                                }
                                            ],
                                        )
                                    }
                                ],
                            ),
                        ],
                    ),
                    Column(
                        grow: 1.0,
                        min_w: 0.0,
                        p: 20.0,
                        gap: 10.0,
                        children: [
                            Row(
                                w_full,
                                justify_between,
                                items_center,
                                children: [
                                    Text(cur.0, color: c.text, size: 16.0, weight: SemiBold),
                                    Badge(scope_name, tone: BadgeTone::Accent),
                                ],
                            ),
                            Text(
                                "Switch between All, Recent, and Starred in the sidebar header to filter navigation routes instantly without losing context.",
                                color: c.text_muted,
                                size: 12.5,
                            ),
                        ],
                    ),
                ],
            )
        );

        self.block_frame(
            arena,
            BlockMeta {
                index: 68,
                slug: "sidebar-search-header",
                title: "Quick-Search & Scope Header Sidebar",
            },
            order,
            preview_w,
            max_w,
            body,
        )
    }
}
