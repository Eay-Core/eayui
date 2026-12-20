//! Interactive renderers for `Sidebar -> Headers and sections` (`indices 67..=68`).

use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use eayui_components::{
    Badge, BadgeTone, Icon, IconKind, SidebarSide, build_sidebar_resize_handle,
    resolve_sidebar_resize,
};
use eayui_core::{
    BorderSides, CursorStyle, NodeId, UiArena, div, text, text_medium, text_mono, text_no_wrap,
    text_semibold,
};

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
        let hs = &self.blocks.hs;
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

        let (init, org_name, plan, env, routes) = ORGS[hs.ws_org.min(2)];
        let trigger = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(8.0)
            .p(8.0)
            .rounded(t.radius.md)
            .bg(c.elevated)
            .border(1.0, c.border_strong)
            .hover_bg(c.hover)
            .cursor(CursorStyle::Pointer)
            .on_click(crate::Msg::from(crate::block_msg::MiscBlockMsg::HsWsToggle))
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(8.0)
                    .children([
                        div()
                            .row()
                            .w(28.0)
                            .h(28.0)
                            .shrink_0()
                            .items_center()
                            .justify_center()
                            .rounded(t.radius.sm)
                            .bg(c.accent)
                            .child(text_semibold(arena, init, c.canvas, 11.0))
                            .build(arena),
                        div()
                            .col()
                            .gap(1.0)
                            .children([
                                text_semibold(arena, org_name, c.text, 12.5),
                                text(arena, plan, c.text_muted, 10.5),
                            ])
                            .build(arena),
                    ])
                    .build(arena),
                Icon::new(if hs.ws_menu_open {
                    IconKind::ChevronUp
                } else {
                    IconKind::ChevronDown
                })
                .size(13.0)
                .color(c.text_muted)
                .build(arena, t),
            ])
            .build(arena);

        let route_nodes: Vec<NodeId> = routes
            .iter()
            .enumerate()
            .map(|(i, &r)| {
                let active = hs.ws_item == i;
                let lbl = text_medium(arena, r, if active { c.text } else { c.text_muted }, 12.0);
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .gap(8.0)
                    .px(10.0)
                    .py(7.0)
                    .rounded(t.radius.sm)
                    .bg(if active {
                        c.elevated
                    } else {
                        c.canvas.with_alpha(0.0)
                    })
                    .hover_bg(c.hover)
                    .cursor(CursorStyle::Pointer)
                    .on_click(crate::Msg::from(
                        crate::block_msg::MiscBlockMsg::HsWsItemBase((i as u64) as usize),
                    ))
                    .children([
                        Icon::new(IconKind::Folder)
                            .size(13.0)
                            .color(if active { c.accent } else { c.text_muted })
                            .build(arena, t),
                        text_no_wrap(arena, lbl),
                    ])
                    .build(arena)
            })
            .collect();

        let ws_rs = resolve_sidebar_resize(
            arena,
            0x4853_5753_512E,
            248.0,
            196.0,
            340.0,
            SidebarSide::Left,
            None,
        );
        let mut ws_kids = vec![
            trigger,
            text_semibold(arena, "PROJECTS", c.text_muted, 10.0),
            div()
                .col()
                .w_full()
                .gap(3.0)
                .children(route_nodes)
                .build(arena),
        ];
        if !compact {
            ws_kids.push(build_sidebar_resize_handle(
                arena,
                t,
                SidebarSide::Left,
                eayui_core::Action::from_id(ws_rs.action),
                ws_rs.dragging,
            ));
        }

        let sidebar = div()
            .col()
            .w(if compact {
                preview_w - 2.0
            } else {
                ws_rs.width
            })
            .shrink_0()
            .clip()
            .p(12.0)
            .gap(10.0)
            .bg(c.surface)
            .border_sides(if compact {
                BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border)
            } else {
                BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border)
            })
            .children(ws_kids)
            .build(arena);

        let active_route = routes[hs.ws_item.min(routes.len() - 1)];
        let canvas = div()
            .col()
            .grow(1.0)
            .min_w(0.0)
            .p(20.0)
            .gap(12.0)
            .children([
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .gap(8.0)
                    .children([
                        text_semibold(arena, format!("{org_name} / {active_route}"), c.text, 16.0),
                        Badge::new(env).tone(BadgeTone::Accent).build(arena, t),
                    ])
                    .build(arena),
                text(
                    arena,
                    "Click the workspace card in the sidebar header to switch organizations and watch the project list, plan tier, and environment update live.",
                    c.text_muted,
                    12.5,
                ),
            ])
            .build(arena);

        let base = if compact { div().col() } else { div().row() }
            .w_full()
            .min_h(330.0)
            .children([sidebar, canvas])
            .build(arena);

        let drop_t = arena
            .animate_spring(0x4853_5753_0001, if hs.ws_menu_open { 1.0 } else { 0.0 })
            .clamp(0.0, 1.0);
        let mut layers = vec![base];
        if drop_t > 0.01 {
            let org_rows: Vec<NodeId> = ORGS
                .iter()
                .enumerate()
                .map(|(i, &(oi, oname, oplan, _, _))| {
                    let sel = hs.ws_org == i;
                    div()
                        .row()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .px(10.0)
                        .py(7.5)
                        .rounded(t.radius.sm)
                        .bg(if sel {
                            c.elevated
                        } else {
                            c.canvas.with_alpha(0.0)
                        })
                        .hover_bg(c.hover)
                        .cursor(CursorStyle::Pointer)
                        .on_click(crate::Msg::from(
                            crate::block_msg::MiscBlockMsg::HsWsOrgBase((i as u64) as usize),
                        ))
                        .children([
                            div()
                                .row()
                                .items_center()
                                .gap(8.0)
                                .children([
                                    text_mono(arena, oi, c.accent, 10.5),
                                    text_medium(arena, oname, c.text, 12.0),
                                ])
                                .build(arena),
                            text(arena, oplan, c.text_muted, 10.5),
                        ])
                        .build(arena)
                })
                .collect();
            layers.push(
                div()
                    .absolute()
                    .inset_all(0.0)
                    .z_index(10)
                    .bg(c.canvas.with_alpha(0.25 * drop_t))
                    .on_click(crate::Msg::from(crate::block_msg::MiscBlockMsg::HsWsToggle))
                    .build(arena),
            );
            let drop_y = 52.0 + 8.0 * drop_t;
            layers.push(
                div()
                    .absolute()
                    .inset(Some(drop_y), None, None, Some(12.0))
                    .z_index(20)
                    .w(224.0)
                    .opacity(drop_t)
                    .col()
                    .gap(3.0)
                    .p(6.0)
                    .rounded(t.radius.md)
                    .bg(c.surface)
                    .border(1.0, c.border_strong)
                    .shadow_lg()
                    .children(org_rows)
                    .build(arena),
            );
        }

        let body = div()
            .col()
            .w_full()
            .min_h(330.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .clip()
            .children(layers)
            .build(arena);

        self.block_frame(
            arena,
            BlockMeta {
                index: 67,
                slug: "sidebar-workspace-switcher",
                title: "Workspace Switcher Header Sidebar",
                description: "",
                code: "",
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
        let hs = &self.blocks.hs;
        let preview_w = self.block_preview_width(arena, 68, max_w);
        let compact = preview_w < 540.0;

        const ITEMS: [(&str, IconKind, bool, bool); 5] = [
            ("Deploy Pipeline", IconKind::Rocket, true, true),
            ("Shader Inspector", IconKind::Layers, true, false),
            ("Theme Tokens", IconKind::Sparkles, false, true),
            ("Database Replicas", IconKind::Database, true, false),
            ("Access Policies", IconKind::ShieldCheck, false, true),
        ];

        let kbd = text_mono(arena, "⌘K", c.text_muted, 10.0);
        let search_bar = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(10.0)
            .py(7.0)
            .rounded(t.radius.md)
            .bg(c.canvas)
            .border(1.0, c.border_strong)
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(6.0)
                    .children([
                        Icon::new(IconKind::Search)
                            .size(13.0)
                            .color(c.text_muted)
                            .build(arena, t),
                        text(arena, "Jump to view...", c.text_muted, 12.0),
                    ])
                    .build(arena),
                div()
                    .row()
                    .px(5.0)
                    .py(1.5)
                    .rounded(4.0)
                    .bg(c.elevated)
                    .child(text_no_wrap(arena, kbd))
                    .build(arena),
            ])
            .build(arena);

        let scope_pills: Vec<NodeId> = ["All", "Recent", "Starred"]
            .iter()
            .enumerate()
            .map(|(i, &lbl)| {
                let active = hs.sh_scope == i;
                let txt = text_medium(arena, lbl, if active { c.text } else { c.text_muted }, 11.0);
                div()
                    .row()
                    .grow(1.0)
                    .basis(0.0)
                    .justify_center()
                    .py(4.5)
                    .rounded(t.radius.sm)
                    .bg(if active { c.elevated } else { c.canvas })
                    .border(1.0, if active { c.border_strong } else { c.border })
                    .hover_bg(c.hover)
                    .cursor(CursorStyle::Pointer)
                    .on_click(crate::Msg::from(
                        crate::block_msg::MiscBlockMsg::HsShScopeBase((i as u64) as usize),
                    ))
                    .child(text_no_wrap(arena, txt))
                    .build(arena)
            })
            .collect();

        let rows: Vec<NodeId> = ITEMS
            .iter()
            .enumerate()
            .filter(|(_, item)| match hs.sh_scope {
                1 => item.2,
                2 => item.3,
                _ => true,
            })
            .map(|(i, &(name, ic, _, starred))| {
                let active = hs.sh_item == i;
                let lbl = text_medium(
                    arena,
                    name,
                    if active { c.text } else { c.text_muted },
                    12.0,
                );
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .px(9.0)
                    .py(7.0)
                    .rounded(t.radius.sm)
                    .bg(if active {
                        c.elevated
                    } else {
                        c.canvas.with_alpha(0.0)
                    })
                    .hover_bg(c.hover)
                    .cursor(CursorStyle::Pointer)
                    .on_click(crate::Msg::from(
                        crate::block_msg::MiscBlockMsg::HsShItemBase((i as u64) as usize),
                    ))
                    .children([
                        div()
                            .row()
                            .items_center()
                            .gap(8.0)
                            .children([
                                Icon::new(ic)
                                    .size(13.0)
                                    .color(if active { c.accent } else { c.text_muted })
                                    .build(arena, t),
                                text_no_wrap(arena, lbl),
                            ])
                            .build(arena),
                        if starred {
                            Icon::new(IconKind::Star)
                                .size(11.0)
                                .color(c.accent)
                                .build(arena, t)
                        } else {
                            div().w(0.0).h(0.0).build(arena)
                        },
                    ])
                    .build(arena)
            })
            .collect();

        let sidebar = div()
            .col()
            .w(if compact { preview_w - 2.0 } else { 256.0 })
            .shrink_0()
            .p(12.0)
            .gap(8.0)
            .bg(c.surface)
            .border_sides(if compact {
                BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border)
            } else {
                BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border)
            })
            .children([
                search_bar,
                div()
                    .row()
                    .w_full()
                    .gap(4.0)
                    .children(scope_pills)
                    .build(arena),
                div().col().w_full().gap(3.0).children(rows).build(arena),
            ])
            .build(arena);

        let cur = ITEMS[hs.sh_item.min(ITEMS.len() - 1)];
        let scope_name = ["All Views", "Recent Views", "Starred Views"][hs.sh_scope.min(2)];
        let canvas = div()
            .col()
            .grow(1.0)
            .min_w(0.0)
            .p(20.0)
            .gap(10.0)
            .children([
                div()
                    .row()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .children([
                        text_semibold(arena, cur.0, c.text, 16.0),
                        Badge::new(scope_name).tone(BadgeTone::Accent).build(arena, t),
                    ])
                    .build(arena),
                text(
                    arena,
                    "Switch between All, Recent, and Starred in the sidebar header to filter navigation routes instantly without losing context.",
                    c.text_muted,
                    12.5,
                ),
            ])
            .build(arena);

        let body = if compact { div().col() } else { div().row() }
            .w_full()
            .min_h(320.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .clip()
            .children([sidebar, canvas])
            .build(arena);

        self.block_frame(
            arena,
            BlockMeta {
                index: 68,
                slug: "sidebar-search-header",
                title: "Quick-Search & Scope Header Sidebar",
                description: "",
                code: "",
            },
            order,
            preview_w,
            max_w,
            body,
        )
    }
}
