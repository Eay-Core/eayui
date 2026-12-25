//! Block #27 (`sidebar-dual-column`): Two-column split sidebar pairing a 56px domain
//! icon rail on the far left with a collapsible 216px contextual secondary navigation column.

use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use crate::blocks::navbar::{ask, asked, pick, put, set};
use crate::blocks::sidebar::variants::{icon_toggle_btn, mini_metric};
use eayui_components::{
    Badge, BadgeTone, Icon, IconKind, SidebarSide, build_sidebar_resize_handle,
    resolve_sidebar_resize, ui,
};
use eayui_core::{BorderSides, CursorStyle, NodeId, UiArena, text_no_wrap};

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
        // Another domain opens its own list at the first link.
        if let Some(domain) = asked(arena, 27, 3, 5) {
            put(arena, 27, 0, domain);
            put(arena, 27, 1, 0);
            put(arena, 27, 2, 1);
        }
        let domain_at = pick(arena, 27, 0, 5, 0);
        let link_at = pick(arena, 27, 1, 5, 0);
        let list_open = pick(arena, 27, 2, 2, 1) == 1;
        let preview_w = self.block_preview_width(arena, 27, max_w);
        let dom_idx = domain_at % DOMAINS.len();
        let domain = &DOMAINS[dom_idx];
        let item_idx = link_at % domain.items.len();
        let (item_name, item_meta, item_desc) = domain.items[item_idx];
        let show_sec = list_open && preview_w >= 540.0;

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

        let shell = ui!(arena, t =>
            Row(
                w_full,
                min_h: 420.0,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                clip,
                children: [
                    Column(
                        w: 56.0,
                        min_w: 56.0,
                        max_w: 56.0,
                        shrink_0,
                        items_center,
                        justify_between,
                        py: 12.0,
                        pr: 4.0,
                        bg: c.elevated,
                        border_sides: BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border),
                        children: [
                            Column(
                                w_full,
                                items_center,
                                gap: 12.0,
                                children: [
                                    Row(
                                        w: 34.0,
                                        h: 34.0,
                                        items_center,
                                        justify_center,
                                        rounded: t.radius.md,
                                        bg: c.text,
                                        child: Icon(IconKind::Zap, size: 15.0, color: c.canvas),
                                    ),
                                    Column(
                                        w_full,
                                        gap: 4.0,
                                        children: [
                                            // Column 1: Slim 56px primary domain icon rail
                                            for (i, d) in DOMAINS.iter().enumerate() {
                                                let active = i == dom_idx;
                                                let ind_h = arena.animate_spring(
                                                    0x4952_4443_1000 + i as u64,
                                                    if active { 18.0 } else { 0.0 },
                                                );
                                                Row(
                                                    w_full,
                                                    items_center,
                                                    gap: 5.0,
                                                    children: [
                                                        Container(
                                                            w: 3.0,
                                                            h: ind_h.max(0.0),
                                                            rounded: 2.0,
                                                            bg: c.accent,
                                                        ),
                                                        Row(
                                                            w: 38.0,
                                                            h: 38.0,
                                                            items_center,
                                                            justify_center,
                                                            rounded: t.radius.md,
                                                            hover_bg: c.hover,
                                                            cursor: CursorStyle::Pointer,
                                                            on_click: ask(27, 3, i),
                                                            if active {
                                                                bg: c.surface,
                                                                border: (1.0, c.border_strong),
                                                            },
                                                            child: Icon(
                                                                d.icon,
                                                                size: 16.0,
                                                                color: if active {
                                                                    c.accent
                                                                } else {
                                                                    c.text_muted
                                                                },
                                                            ),
                                                        ),
                                                    ],
                                                )
                                            }
                                        ],
                                    ),
                                ],
                            ),
                            Row(
                                w: 32.0,
                                h: 32.0,
                                items_center,
                                justify_center,
                                rounded: t.radius.full,
                                bg: c.surface,
                                border: (1.0, c.border),
                                child: Text("EK", color: c.text, size: 10.5, weight: SemiBold),
                            ),
                        ],
                    ),
                    if sec_w > 2.0 {
                        Column(
                            w: sec_w,
                            min_w: sec_w,
                            max_w: sec_w,
                            shrink_0,
                            clip,
                            opacity: open_t,
                            p: 10.0,
                            gap: 4.0,
                            bg: c.surface,
                            border_sides: BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border),
                            children: [
                                Row(
                                    w_full,
                                    items_center,
                                    justify_between,
                                    px: 8.0,
                                    pb: 10.0,
                                    border_sides: BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border),
                                    children: [
                                        Text(
                                            domain.name,
                                            color: c.text,
                                            size: 13.0,
                                            weight: SemiBold,
                                        ),
                                        Badge(domain.badge, tone: BadgeTone::Neutral),
                                    ],
                                ),
                                for (i, &(lbl, meta, _)) in domain.items.iter().enumerate() {
                                    let is_act = i == item_idx;
                                    let name_n = if is_act {
                                        ui!(arena, t =>
                                            Text(lbl, color: c.text, size: 12.5, weight: Medium)
                                        )
                                    } else {
                                        ui!(arena, t =>
                                            Text(lbl, color: c.text_secondary, size: 12.5)
                                        )
                                    };
                                    Row(
                                        w_full,
                                        items_center,
                                        justify_between,
                                        gap: 6.0,
                                        px: 9.0,
                                        py: 7.5,
                                        rounded: t.radius.md,
                                        hover_bg: c.hover,
                                        cursor: CursorStyle::Pointer,
                                        on_click: set(27, 1, i),
                                        if is_act {
                                            bg: c.elevated,
                                            border: (1.0, c.border),
                                        },
                                        children: [
                                            text_no_wrap(arena, name_n),
                                            Text(
                                                meta,
                                                color: c.text_muted,
                                                size: 10.0,
                                                family: Mono,
                                            ),
                                        ],
                                    )
                                }
                                if show_sec && open_t > 0.85 {
                                    build_sidebar_resize_handle(
                                        arena,
                                        t,
                                        SidebarSide::Left,
                                        eayui_core::Action::from_id(rs.action),
                                        rs.dragging,
                                    )
                                }
                            ],
                        )
                    }
                    Column(
                        grow: 1.0,
                        min_w: 0.0,
                        children: [
                            // Column 3: Main workspace canvas
                            Row(
                                wrap,
                                w_full,
                                items_center,
                                justify_between,
                                gap: 8.0,
                                px: 16.0,
                                py: 11.0,
                                border_sides: BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border),
                                children: [
                                    Row(
                                        items_center,
                                        gap: 8.0,
                                        children: [
                                            icon_toggle_btn(
                                                arena,
                                                t,
                                                IconKind::PanelLeft,
                                                set(27, 2, usize::from(!list_open)),
                                            ),
                                            Text(domain.name, color: c.text_muted, size: 12.5),
                                            Icon(
                                                IconKind::ChevronRight,
                                                size: 12.0,
                                                color: c.text_muted,
                                            ),
                                            Text(
                                                item_name,
                                                color: c.text,
                                                size: 13.0,
                                                weight: SemiBold,
                                            ),
                                        ],
                                    ),
                                    Badge(
                                        if show_sec { "56px + 216px" } else { "56px Icon Only" },
                                        tone: BadgeTone::Accent,
                                    ),
                                ],
                            ),
                            Column(
                                w_full,
                                grow: 1.0,
                                gap: 14.0,
                                p: 18.0,
                                children: [
                                    Column(
                                        w_full,
                                        gap: 6.0,
                                        p: 16.0,
                                        rounded: t.radius.lg,
                                        bg: c.surface,
                                        border: (1.0, c.border),
                                        children: [
                                            Row(
                                                w_full,
                                                items_center,
                                                justify_between,
                                                children: [
                                                    Text(
                                                        item_name,
                                                        color: c.text,
                                                        size: 14.5,
                                                        weight: SemiBold,
                                                    ),
                                                    Badge(item_meta, tone: BadgeTone::Neutral),
                                                ],
                                            ),
                                            Text(item_desc, color: c.text_muted, size: 12.5),
                                        ],
                                    ),
                                    Row(
                                        wrap,
                                        w_full,
                                        gap: 10.0,
                                        children: [
                                            mini_metric(
                                                arena,
                                                t,
                                                "Primary Rail",
                                                "56 px",
                                                "Domain icon switcher",
                                            ),
                                            mini_metric(
                                                arena,
                                                t,
                                                "Secondary Rail",
                                                if show_sec { "216 px" } else { "0 px" },
                                                domain.name,
                                            ),
                                            mini_metric(
                                                arena,
                                                t,
                                                "Active Route",
                                                item_meta,
                                                item_name,
                                            ),
                                        ],
                                    ),
                                ],
                            ),
                        ],
                    ),
                ],
            )
        );

        self.block_frame(
            arena,
            BlockMeta {
                index: 27,
                slug: "sidebar-dual-column",
                title: "Dual-Column Split Icon Rail",
            },
            order,
            preview_w,
            max_w,
            shell,
        )
    }
}
