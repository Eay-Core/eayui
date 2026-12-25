//! Block #29 (`sidebar-tooltip-menu`): Always-compact 58px icon rail anchoring floating
//! `Tooltip` labels (with keyboard chords) or nested `Flyout Menu` popovers on `z_index(20)`.

use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use crate::blocks::navbar::{ask, asked, pick, put, set};
use crate::blocks::sidebar::variants::{mini_metric, pill_btn};
use eayui_components::{Badge, BadgeTone, Icon, IconKind, ui};
use eayui_core::{BorderSides, CursorStyle, NodeId, UiArena, text_no_wrap};

struct RailMenuSpec {
    icon: IconKind,
    label: &'static str,
    shortcut: &'static str,
    children: [(&'static str, &'static str); 3],
}

const RAIL_MENUS: [RailMenuSpec; 6] = [
    RailMenuSpec {
        icon: IconKind::Home,
        label: "Dashboard",
        shortcut: "G D",
        children: [
            ("Executive KPIs", "Live revenue & seats"),
            ("Traffic Map", "24 global edge PoPs"),
            ("System Health", "99.99% uptime"),
        ],
    },
    RailMenuSpec {
        icon: IconKind::Inbox,
        label: "Inbox",
        shortcut: "G I",
        children: [
            ("Unread Queue", "5 items waiting"),
            ("Escalations", "2 urgent alerts"),
            ("Archive", "Resolved history"),
        ],
    },
    RailMenuSpec {
        icon: IconKind::Rocket,
        label: "Deployments",
        shortcut: "G R",
        children: [
            ("Production", "v0.18.0 · Healthy"),
            ("Preview Branches", "4 active PR builds"),
            ("Edge Logs", "Streaming 120 FPS"),
        ],
    },
    RailMenuSpec {
        icon: IconKind::Database,
        label: "Databases",
        shortcut: "G B",
        children: [
            ("Primary Cluster", "us-east · 4ms p95"),
            ("Read Replicas", "3 synced regions"),
            ("Backups", "Hourly WAL snapshots"),
        ],
    },
    RailMenuSpec {
        icon: IconKind::ShieldCheck,
        label: "Security",
        shortcut: "G S",
        children: [
            ("SSO & SAML", "Okta connected"),
            ("API Keys", "Scoped tokens"),
            ("Audit Trail", "90-day retention"),
        ],
    },
    RailMenuSpec {
        icon: IconKind::Settings,
        label: "Settings",
        shortcut: "G ,",
        children: [
            ("General", "Workspace identity"),
            ("Billing", "Pro · $148/mo"),
            ("Notifications", "Slack & email rules"),
        ],
    },
];

impl DocsApp {
    /// Block #29: `sidebar-tooltip-menu` — 58px icon rail with anchored Tooltip / Flyout popover.
    pub(crate) fn render_block_sidebar_tooltip_menu(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        // The icon of the open menu closes it, another one opens its own.
        if let Some(icon) = asked(arena, 29, 4, 6) {
            let same = pick(arena, 29, 0, 6, 2) == icon && pick(arena, 29, 3, 2, 1) == 1;
            put(arena, 29, 3, usize::from(!same));
            if !same {
                put(arena, 29, 0, icon);
                put(arena, 29, 1, 0);
            }
        }
        if let Some(style) = asked(arena, 29, 5, 2) {
            put(arena, 29, 2, style);
            put(arena, 29, 3, 1);
        }
        let icon = pick(arena, 29, 0, 6, 2);
        let child = pick(arena, 29, 1, 3, 0);
        let flyout = pick(arena, 29, 2, 2, 1) == 1;
        let menu_open = pick(arena, 29, 3, 2, 1) == 1;
        let preview_w = self.block_preview_width(arena, 29, max_w);
        let icon_idx = icon % RAIL_MENUS.len();
        let spec = &RAIL_MENUS[icon_idx];
        let child_idx = child % spec.children.len();
        let (child_name, child_desc) = spec.children[child_idx];

        let pop_t = arena
            .animate_spring(0x4952_544D_0001, if menu_open { 1.0 } else { 0.0 })
            .clamp(0.0, 1.0);
        let raw_y = 52.0 + (icon_idx as f32) * 44.0;
        let target_y = if flyout {
            raw_y.min(220.0)
        } else {
            raw_y.min(350.0)
        };
        let anchor_y = arena.animate_spring(0x4952_544D_0002, target_y);

        let shell = ui!(arena, t =>
            Column(
                w_full,
                min_h: 420.0,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                clip,
                children: [
                    Row(
                        w_full,
                        min_h: 420.0,
                        children: [
                            Column(
                                w: 58.0,
                                min_w: 58.0,
                                max_w: 58.0,
                                shrink_0,
                                items_center,
                                py: 12.0,
                                gap: 6.0,
                                bg: c.surface,
                                border_sides: BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border),
                                children: [
                                    Row(
                                        w: 34.0,
                                        h: 34.0,
                                        items_center,
                                        justify_center,
                                        rounded: t.radius.md,
                                        bg: c.text,
                                        child: Icon(IconKind::Command, size: 15.0, color: c.canvas),
                                    ),
                                    for (i, item) in RAIL_MENUS.iter().enumerate() {
                                        let is_act = i == icon_idx;
                                        Row(
                                            w: 38.0,
                                            h: 38.0,
                                            items_center,
                                            justify_center,
                                            rounded: t.radius.md,
                                            hover_bg: c.hover,
                                            cursor: CursorStyle::Pointer,
                                            on_click: ask(29, 4, i),
                                            if is_act {
                                                bg: c.elevated,
                                                border: (1.0, c.border_strong),
                                            },
                                            child: Icon(
                                                item.icon,
                                                size: 15.5,
                                                color: if is_act { c.accent } else { c.text_muted },
                                            ),
                                        )
                                    }
                                ],
                            ),
                            Column(
                                grow: 1.0,
                                min_w: 0.0,
                                children: [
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
                                                    Text(
                                                        spec.label,
                                                        color: c.text,
                                                        size: 13.5,
                                                        weight: SemiBold,
                                                    ),
                                                    Icon(
                                                        IconKind::ChevronRight,
                                                        size: 12.0,
                                                        color: c.text_muted,
                                                    ),
                                                    Text(
                                                        child_name,
                                                        color: c.text_secondary,
                                                        size: 12.5,
                                                        weight: Medium,
                                                    ),
                                                    Badge(spec.shortcut, tone: BadgeTone::Neutral),
                                                ],
                                            ),
                                            Row(
                                                items_center,
                                                gap: 4.0,
                                                children: [
                                                    pill_btn(
                                                        arena,
                                                        t,
                                                        "Tooltip",
                                                        !flyout,
                                                        ask(29, 5, 0),
                                                    ),
                                                    pill_btn(
                                                        arena,
                                                        t,
                                                        "Flyout Menu",
                                                        flyout,
                                                        ask(29, 5, 1),
                                                    ),
                                                ],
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
                                                    Text(
                                                        format!("{} / {}", spec.label, child_name),
                                                        color: c.text,
                                                        size: 14.0,
                                                        weight: SemiBold,
                                                    ),
                                                    Text(
                                                        child_desc,
                                                        color: c.text_muted,
                                                        size: 12.5,
                                                    ),
                                                    Text(
                                                        "Click any icon on the 58px left rail to anchor its floating Tooltip or Flyout Sub-Menu.",
                                                        color: c.text_muted,
                                                        size: 11.5,
                                                    ),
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
                                                        "Rail Width",
                                                        "58 px",
                                                        "Always icon-only",
                                                    ),
                                                    mini_metric(
                                                        arena,
                                                        t,
                                                        "Popover Style",
                                                        if flyout {
                                                            "Flyout Menu"
                                                        } else {
                                                            "Tooltip"
                                                        },
                                                        "Anchored on z_index(20)",
                                                    ),
                                                    mini_metric(
                                                        arena,
                                                        t,
                                                        "Chord",
                                                        spec.shortcut,
                                                        spec.label,
                                                    ),
                                                ],
                                            ),
                                        ],
                                    ),
                                ],
                            ),
                        ],
                    ),
                    if pop_t > 0.01 {
                        let pop_x = 58.0 + 8.0 * pop_t;
                        let popover = if flyout {
                            ui!(arena, t =>
                                Container(
                                    absolute,
                                    inset: (Some(anchor_y), None, None, Some(pop_x)),
                                    z_index: 20,
                                    w: 218.0,
                                    opacity: pop_t,
                                    p: 8.0,
                                    gap: 3.0,
                                    rounded: 12.0,
                                    bg: c.surface,
                                    border: (1.0, c.border_strong),
                                    shadow_lg,
                                    children: [
                                        Row(
                                            w_full,
                                            items_center,
                                            justify_between,
                                            px: 8.0,
                                            pb: 6.0,
                                            border_sides: BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border),
                                            children: [
                                                Row(
                                                    items_center,
                                                    gap: 6.0,
                                                    children: [
                                                        Text(
                                                            spec.label,
                                                            color: c.text,
                                                            size: 12.5,
                                                            weight: SemiBold,
                                                        ),
                                                        Text(
                                                            spec.shortcut,
                                                            color: c.text_muted,
                                                            size: 9.5,
                                                            family: Mono,
                                                        ),
                                                    ],
                                                ),
                                                Row(
                                                    p: 3.0,
                                                    rounded: t.radius.sm,
                                                    hover_bg: c.hover,
                                                    cursor: CursorStyle::Pointer,
                                                    on_click: set(29, 3, 0),
                                                    child: Icon(
                                                        IconKind::Close,
                                                        size: 11.0,
                                                        color: c.text_muted,
                                                    ),
                                                ),
                                            ],
                                        ),
                                        for (ci, &(c_lbl, c_sub)) in spec.children.iter().enumerate() {
                                            let c_act = ci == child_idx;
                                            let lbl_node = if c_act {
                                                ui!(arena, t =>
                                                    Text(
                                                        c_lbl,
                                                        color: c.text,
                                                        size: 12.0,
                                                        weight: Medium,
                                                    )
                                                )
                                            } else {
                                                ui!(arena, t =>
                                                    Text(
                                                        c_lbl,
                                                        color: c.text_secondary,
                                                        size: 12.0,
                                                    )
                                                )
                                            };
                                            Column(
                                                w_full,
                                                gap: 1.5,
                                                px: 8.0,
                                                py: 6.5,
                                                rounded: t.radius.md,
                                                hover_bg: c.hover,
                                                cursor: CursorStyle::Pointer,
                                                on_click: set(29, 1, ci),
                                                if c_act {
                                                    bg: c.elevated,
                                                    border: (1.0, c.border),
                                                },
                                                children: [
                                                    text_no_wrap(arena, lbl_node),
                                                    Text(c_sub, color: c.text_muted, size: 10.5),
                                                ],
                                            )
                                        }
                                    ],
                                )
                            )
                        } else {
                            ui!(arena, t =>
                                Row(
                                    absolute,
                                    inset: (Some(anchor_y + 4.0), None, None, Some(pop_x)),
                                    z_index: 20,
                                    items_center,
                                    gap: 8.0,
                                    opacity: pop_t,
                                    px: 10.0,
                                    py: 6.5,
                                    rounded: t.radius.md,
                                    bg: c.surface,
                                    border: (1.0, c.border_strong),
                                    shadow_lg,
                                    cursor: CursorStyle::Pointer,
                                    on_click: set(29, 3, 0),
                                    children: [
                                        Text(spec.label, color: c.text, size: 12.0, weight: Medium),
                                        Row(
                                            px: 5.0,
                                            py: 1.5,
                                            rounded: 4.0,
                                            bg: c.elevated,
                                            border: (1.0, c.border),
                                            child: Text(
                                                spec.shortcut,
                                                color: c.text_muted,
                                                size: 9.5,
                                                family: Mono,
                                            ),
                                        ),
                                    ],
                                )
                            )
                        };
                        popover
                    }
                ],
            )
        );

        self.block_frame(
            arena,
            BlockMeta {
                index: 29,
                slug: "sidebar-tooltip-menu",
                title: "Icon Rail with Tooltip & Flyout Menu",
            },
            order,
            preview_w,
            max_w,
            shell,
        )
    }
}
