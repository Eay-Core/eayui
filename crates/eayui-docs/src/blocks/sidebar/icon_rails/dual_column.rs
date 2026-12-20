//! Block #27 (`sidebar-dual-column`): Two-column split sidebar pairing a 56px domain
//! icon rail on the far left with a collapsible 216px contextual secondary navigation column.

use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use crate::blocks::sidebar::variants::{icon_toggle_btn, mini_metric};
use eayui_components::{
    Badge, BadgeTone, Icon, IconKind, SidebarSide, build_sidebar_resize_handle,
    resolve_sidebar_resize,
};
use eayui_core::{
    BorderSides, CursorStyle, NodeId, UiArena, div, text, text_medium, text_mono, text_no_wrap,
    text_semibold,
};

struct DomainSpec {
    icon: IconKind,
    name: &'static str,
    badge: &'static str,
    items: [(&'static str, &'static str, &'static str); 5],
}

const DOMAINS: [DomainSpec; 5] = [
    DomainSpec {
        icon: IconKind::Inbox,
        name: "Inbox",
        badge: "14",
        items: [
            (
                "Priority Triage",
                "6",
                "Escalated customer threads and production alerts.",
            ),
            (
                "Assigned to Me",
                "4",
                "Reviews and sprint questions awaiting your reply.",
            ),
            (
                "Mentions",
                "4",
                "Direct @mentions across PRs, docs, and channels.",
            ),
            (
                "Snoozed",
                "2",
                "Deferred conversations scheduled for tomorrow 9am.",
            ),
            ("Archive", "128", "Resolved threads searchable in < 12ms."),
        ],
    },
    DomainSpec {
        icon: IconKind::Folder,
        name: "Projects",
        badge: "5",
        items: [
            (
                "eayui Core",
                "v0.18",
                "WGSL shaders, Taffy layout, and cosmic-text shaping.",
            ),
            (
                "Component Kit",
                "161",
                "Pure-Rust accessible widgets with zero HTML/CSS.",
            ),
            (
                "Liquid Glass",
                "GPU",
                "Multi-pass optical refraction and backdrop blur.",
            ),
            (
                "Blocks Library",
                "30",
                "Production workspace shells and sidebar patterns.",
            ),
            (
                "WASM Runtime",
                "120Hz",
                "WebGL2 / WebGPU zero-copy frame loop.",
            ),
        ],
    },
    DomainSpec {
        icon: IconKind::Layers,
        name: "Docs",
        badge: "New",
        items: [
            (
                "Quick Start",
                "3 min",
                "Add eayui to Cargo.toml and render your first frame.",
            ),
            (
                "ui! Macro DSL",
                "Guide",
                "Flutter-inspired declarative layout syntax.",
            ),
            (
                "BoxDecoration",
                "API",
                "Gradients, multi-shadows, borders, and blur.",
            ),
            (
                "Responsive API",
                "Grid",
                "Mobile-first breakpoints and LayoutGrid presets.",
            ),
            (
                "Agent Skills",
                "SKILL",
                "Official SKILL.md package for AI coding agents.",
            ),
        ],
    },
    DomainSpec {
        icon: IconKind::BarChart,
        name: "Analytics",
        badge: "Live",
        items: [
            (
                "Frame Pacing",
                "0.4ms",
                "P50 / P99 GPU render pass timings across targets.",
            ),
            (
                "Bundle Weight",
                "1.1MB",
                "Release wasm-opt footprint with brotli compression.",
            ),
            (
                "Active Sessions",
                "4.8k",
                "Concurrent desktop and browser canvas users.",
            ),
            (
                "Error Rate",
                "0.00%",
                "Zero panics recorded across the last 24h window.",
            ),
            (
                "Exports",
                "CSV",
                "Scheduled Parquet and CSV telemetry snapshots.",
            ),
        ],
    },
    DomainSpec {
        icon: IconKind::Settings,
        name: "Settings",
        badge: "Org",
        items: [
            (
                "Workspace",
                "Pro",
                "Organization identity, custom domain, and seats.",
            ),
            (
                "Members & Roles",
                "14",
                "RBAC policies and SSO directory sync.",
            ),
            (
                "API Tokens",
                "3",
                "Scoped read/write keys with automatic rotation.",
            ),
            (
                "Webhooks",
                "6",
                "Signed delivery endpoints with retry backoff.",
            ),
            (
                "Audit Log",
                "90d",
                "Immutable security trail for compliance exports.",
            ),
        ],
    },
];

impl DocsApp {
    /// Block #27: `sidebar-dual-column` — Slim 56px domain icon rail + contextual 216px sub-rail.
    pub(crate) fn render_block_sidebar_dual_column(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let ir = &self.blocks.ir;
        let preview_w = self.block_preview_width(arena, 27, max_w);
        let dom_idx = ir.dc_domain % DOMAINS.len();
        let domain = &DOMAINS[dom_idx];
        let item_idx = ir.dc_item % domain.items.len();
        let (item_name, item_meta, item_desc) = domain.items[item_idx];
        let show_sec = ir.dc_secondary_open && preview_w >= 540.0;

        // Column 1: Slim 56px primary domain icon rail
        let mut primary_icons = Vec::with_capacity(DOMAINS.len());
        for (i, d) in DOMAINS.iter().enumerate() {
            let active = i == dom_idx;
            let mut btn = div()
                .row()
                .w(38.0)
                .h(38.0)
                .items_center()
                .justify_center()
                .rounded(t.radius.md)
                .hover_bg(c.hover)
                .cursor(CursorStyle::Pointer)
                .on_click(crate::Msg::from(
                    crate::block_msg::MiscBlockMsg::IrDcDomainBase((i as u64) as usize),
                ))
                .child(
                    Icon::new(d.icon)
                        .size(16.0)
                        .color(if active { c.accent } else { c.text_muted })
                        .build(arena, t),
                );
            if active {
                btn = btn.bg(c.surface).border(1.0, c.border_strong);
            }
            let ind_h =
                arena.animate_spring(0x4952_4443_1000 + i as u64, if active { 18.0 } else { 0.0 });
            let indicator = div()
                .w(3.0)
                .h(ind_h.max(0.0))
                .rounded(2.0)
                .bg(c.accent)
                .build(arena);
            primary_icons.push(
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .gap(5.0)
                    .children([indicator, btn.build(arena)])
                    .build(arena),
            );
        }

        let brand_badge = div()
            .row()
            .w(34.0)
            .h(34.0)
            .items_center()
            .justify_center()
            .rounded(t.radius.md)
            .bg(c.text)
            .child(
                Icon::new(IconKind::Zap)
                    .size(15.0)
                    .color(c.canvas)
                    .build(arena, t),
            )
            .build(arena);

        let user_avatar = div()
            .row()
            .w(32.0)
            .h(32.0)
            .items_center()
            .justify_center()
            .rounded(t.radius.full)
            .bg(c.surface)
            .border(1.0, c.border)
            .child(text_semibold(arena, "EK", c.text, 10.5))
            .build(arena);

        let primary_rail = div()
            .col()
            .w(56.0)
            .min_w(56.0)
            .max_w(56.0)
            .shrink_0()
            .items_center()
            .justify_between()
            .py(12.0)
            .pr(4.0)
            .bg(c.elevated)
            .border_sides(BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border))
            .children([
                div()
                    .col()
                    .w_full()
                    .items_center()
                    .gap(12.0)
                    .children([
                        brand_badge,
                        div()
                            .col()
                            .w_full()
                            .gap(4.0)
                            .children(primary_icons)
                            .build(arena),
                    ])
                    .build(arena),
                user_avatar,
            ])
            .build(arena);

        // Column 2: Spring-collapsible & drag-resizable contextual secondary column
        let rs = resolve_sidebar_resize(
            arena,
            0x4952_4443_512E,
            216.0,
            176.0,
            300.0,
            SidebarSide::Left,
            None,
        );
        let open_t = arena
            .animate_spring(0x4952_4443_0001, if show_sec { 1.0 } else { 0.0 })
            .clamp(0.0, 1.0);
        let smooth_w = if rs.dragging {
            rs.width
        } else {
            arena.animate_spring(0x4952_4443_0002, rs.width)
        };
        let sec_w = smooth_w * open_t;
        let mut cols = vec![primary_rail];

        if sec_w > 2.0 {
            let mut sec_kids = vec![
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .px(8.0)
                    .pb(10.0)
                    .border_sides(BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border))
                    .children([
                        text_semibold(arena, domain.name, c.text, 13.0),
                        Badge::new(domain.badge)
                            .tone(BadgeTone::Neutral)
                            .build(arena, t),
                    ])
                    .build(arena),
            ];
            for (i, &(lbl, meta, _)) in domain.items.iter().enumerate() {
                let is_act = i == item_idx;
                let name_n = if is_act {
                    text_medium(arena, lbl, c.text, 12.5)
                } else {
                    text(arena, lbl, c.text_secondary, 12.5)
                };
                let mut row = div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(6.0)
                    .px(9.0)
                    .py(7.5)
                    .rounded(t.radius.md)
                    .hover_bg(c.hover)
                    .cursor(CursorStyle::Pointer)
                    .on_click(crate::Msg::from(
                        crate::block_msg::MiscBlockMsg::IrDcItemBase((i as u64) as usize),
                    ))
                    .children([
                        text_no_wrap(arena, name_n),
                        text_mono(arena, meta, c.text_muted, 10.0),
                    ]);
                if is_act {
                    row = row.bg(c.elevated).border(1.0, c.border);
                }
                sec_kids.push(row.build(arena));
            }
            if show_sec && open_t > 0.85 {
                sec_kids.push(build_sidebar_resize_handle(
                    arena,
                    t,
                    SidebarSide::Left,
                    eayui_core::Action::from_id(rs.action),
                    rs.dragging,
                ));
            }
            cols.push(
                div()
                    .col()
                    .w(sec_w)
                    .min_w(sec_w)
                    .max_w(sec_w)
                    .shrink_0()
                    .clip()
                    .opacity(open_t)
                    .p(10.0)
                    .gap(4.0)
                    .bg(c.surface)
                    .border_sides(BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border))
                    .children(sec_kids)
                    .build(arena),
            );
        }

        // Column 3: Main workspace canvas
        let hdr = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(8.0)
            .px(16.0)
            .py(11.0)
            .border_sides(BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border))
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(8.0)
                    .children([
                        icon_toggle_btn(
                            arena,
                            t,
                            IconKind::PanelLeft,
                            crate::Msg::Block(crate::BlockMsg::Misc(
                                crate::block_msg::MiscBlockMsg::IrDcToggleSec,
                            )),
                        ),
                        text(arena, domain.name, c.text_muted, 12.5),
                        Icon::new(IconKind::ChevronRight)
                            .size(12.0)
                            .color(c.text_muted)
                            .build(arena, t),
                        text_semibold(arena, item_name, c.text, 13.0),
                    ])
                    .build(arena),
                Badge::new(if show_sec {
                    "56px + 216px"
                } else {
                    "56px Icon Only"
                })
                .tone(BadgeTone::Accent)
                .build(arena, t),
            ])
            .build(arena);

        let body = div()
            .col()
            .w_full()
            .grow(1.0)
            .gap(14.0)
            .p(18.0)
            .children([
                div()
                    .col()
                    .w_full()
                    .gap(6.0)
                    .p(16.0)
                    .rounded(t.radius.lg)
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .children([
                        div()
                            .row()
                            .w_full()
                            .items_center()
                            .justify_between()
                            .children([
                                text_semibold(arena, item_name, c.text, 14.5),
                                Badge::new(item_meta)
                                    .tone(BadgeTone::Neutral)
                                    .build(arena, t),
                            ])
                            .build(arena),
                        text(arena, item_desc, c.text_muted, 12.5),
                    ])
                    .build(arena),
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .gap(10.0)
                    .children([
                        mini_metric(arena, t, "Primary Rail", "56 px", "Domain icon switcher"),
                        mini_metric(
                            arena,
                            t,
                            "Secondary Rail",
                            if show_sec { "216 px" } else { "0 px" },
                            domain.name,
                        ),
                        mini_metric(arena, t, "Active Route", item_meta, item_name),
                    ])
                    .build(arena),
            ])
            .build(arena);

        cols.push(
            div()
                .col()
                .grow(1.0)
                .min_w(0.0)
                .children([hdr, body])
                .build(arena),
        );

        let shell = div()
            .row()
            .w_full()
            .min_h(420.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .clip()
            .children(cols)
            .build(arena);

        self.block_frame(
            arena,
            BlockMeta {
                index: 27,
                slug: "sidebar-dual-column",
                title: "Dual-Column Split Icon Rail",
                description: "56px primary domain icon rail paired with a spring-collapsible 216px secondary navigation column.",
                code: "",
            },
            order,
            preview_w,
            max_w,
            shell,
        )
    }
}
