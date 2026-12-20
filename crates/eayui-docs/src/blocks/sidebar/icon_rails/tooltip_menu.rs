//! Block #29 (`sidebar-tooltip-menu`): Always-compact 58px icon rail anchoring floating
//! `Tooltip` labels (with keyboard chords) or nested `Flyout Menu` popovers on `z_index(20)`.

use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use crate::blocks::sidebar::variants::{mini_metric, pill_btn};
use eayui_components::{Badge, BadgeTone, Icon, IconKind};
use eayui_core::{
    BorderSides, CursorStyle, NodeId, UiArena, div, text, text_medium, text_mono, text_no_wrap,
    text_semibold,
};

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
        let ir = &self.blocks.ir;
        let preview_w = self.block_preview_width(arena, 29, max_w);
        let icon_idx = ir.tm_icon % RAIL_MENUS.len();
        let spec = &RAIL_MENUS[icon_idx];
        let child_idx = ir.tm_child % spec.children.len();
        let (child_name, child_desc) = spec.children[child_idx];

        let mut rail_kids = vec![
            div()
                .row()
                .w(34.0)
                .h(34.0)
                .items_center()
                .justify_center()
                .rounded(t.radius.md)
                .bg(c.text)
                .child(
                    Icon::new(IconKind::Command)
                        .size(15.0)
                        .color(c.canvas)
                        .build(arena, t),
                )
                .build(arena),
        ];

        for (i, item) in RAIL_MENUS.iter().enumerate() {
            let is_act = i == icon_idx;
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
                    crate::block_msg::MiscBlockMsg::IrTmIconBase((i as u64) as usize),
                ))
                .child(
                    Icon::new(item.icon)
                        .size(15.5)
                        .color(if is_act { c.accent } else { c.text_muted })
                        .build(arena, t),
                );
            if is_act {
                btn = btn.bg(c.elevated).border(1.0, c.border_strong);
            }
            rail_kids.push(btn.build(arena));
        }

        let icon_rail = div()
            .col()
            .w(58.0)
            .min_w(58.0)
            .max_w(58.0)
            .shrink_0()
            .items_center()
            .py(12.0)
            .gap(6.0)
            .bg(c.surface)
            .border_sides(BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border))
            .children(rail_kids)
            .build(arena);

        let main_hdr = div()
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
                        text_semibold(arena, spec.label, c.text, 13.5),
                        Icon::new(IconKind::ChevronRight)
                            .size(12.0)
                            .color(c.text_muted)
                            .build(arena, t),
                        text_medium(arena, child_name, c.text_secondary, 12.5),
                        Badge::new(spec.shortcut)
                            .tone(BadgeTone::Neutral)
                            .build(arena, t),
                    ])
                    .build(arena),
                div()
                    .row()
                    .items_center()
                    .gap(4.0)
                    .children([
                        pill_btn(
                            arena,
                            t,
                            "Tooltip",
                            !ir.tm_flyout,
                            crate::Msg::Block(crate::BlockMsg::Misc(
                                crate::block_msg::MiscBlockMsg::IrTmStyleBase(0),
                            )),
                        ),
                        pill_btn(
                            arena,
                            t,
                            "Flyout Menu",
                            ir.tm_flyout,
                            crate::Msg::Block(crate::BlockMsg::Misc(
                                crate::block_msg::MiscBlockMsg::IrTmStyleBase(1),
                            )),
                        ),
                    ])
                    .build(arena),
            ])
            .build(arena);

        let main_body = div()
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
                        text_semibold(arena, format!("{} / {}", spec.label, child_name), c.text, 14.0),
                        text(arena, child_desc, c.text_muted, 12.5),
                        text(
                            arena,
                            "Click any icon on the 58px left rail to anchor its floating Tooltip or Flyout Sub-Menu.",
                            c.text_muted,
                            11.5,
                        ),
                    ])
                    .build(arena),
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .gap(10.0)
                    .children([
                        mini_metric(arena, t, "Rail Width", "58 px", "Always icon-only"),
                        mini_metric(
                            arena,
                            t,
                            "Popover Style",
                            if ir.tm_flyout { "Flyout Menu" } else { "Tooltip" },
                            "Anchored on z_index(20)",
                        ),
                        mini_metric(arena, t, "Chord", spec.shortcut, spec.label),
                    ])
                    .build(arena),
            ])
            .build(arena);

        let base_row = div()
            .row()
            .w_full()
            .min_h(420.0)
            .children([
                icon_rail,
                div()
                    .col()
                    .grow(1.0)
                    .min_w(0.0)
                    .children([main_hdr, main_body])
                    .build(arena),
            ])
            .build(arena);

        let pop_t = arena
            .animate_spring(0x4952_544D_0001, if ir.tm_open { 1.0 } else { 0.0 })
            .clamp(0.0, 1.0);
        let raw_y = 52.0 + (icon_idx as f32) * 44.0;
        let target_y = if ir.tm_flyout {
            raw_y.min(220.0)
        } else {
            raw_y.min(350.0)
        };
        let anchor_y = arena.animate_spring(0x4952_544D_0002, target_y);

        let mut layers = vec![base_row];
        if pop_t > 0.01 {
            let pop_x = 58.0 + 8.0 * pop_t;

            let popover = if ir.tm_flyout {
                let mut f_kids = vec![
                    div()
                        .row()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .px(8.0)
                        .pb(6.0)
                        .border_sides(BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border))
                        .children([
                            div()
                                .row()
                                .items_center()
                                .gap(6.0)
                                .children([
                                    text_semibold(arena, spec.label, c.text, 12.5),
                                    text_mono(arena, spec.shortcut, c.text_muted, 9.5),
                                ])
                                .build(arena),
                            div()
                                .row()
                                .p(3.0)
                                .rounded(t.radius.sm)
                                .hover_bg(c.hover)
                                .cursor(CursorStyle::Pointer)
                                .on_click(crate::Msg::from(
                                    crate::block_msg::MiscBlockMsg::IrTmDismiss,
                                ))
                                .child(
                                    Icon::new(IconKind::Close)
                                        .size(11.0)
                                        .color(c.text_muted)
                                        .build(arena, t),
                                )
                                .build(arena),
                        ])
                        .build(arena),
                ];
                for (ci, &(c_lbl, c_sub)) in spec.children.iter().enumerate() {
                    let c_act = ci == child_idx;
                    let lbl_node = if c_act {
                        text_medium(arena, c_lbl, c.text, 12.0)
                    } else {
                        text(arena, c_lbl, c.text_secondary, 12.0)
                    };
                    let mut row = div()
                        .col()
                        .w_full()
                        .gap(1.5)
                        .px(8.0)
                        .py(6.5)
                        .rounded(t.radius.md)
                        .hover_bg(c.hover)
                        .cursor(CursorStyle::Pointer)
                        .on_click(crate::Msg::from(
                            crate::block_msg::MiscBlockMsg::IrTmChildBase((ci as u64) as usize),
                        ))
                        .children([
                            text_no_wrap(arena, lbl_node),
                            text(arena, c_sub, c.text_muted, 10.5),
                        ]);
                    if c_act {
                        row = row.bg(c.elevated).border(1.0, c.border);
                    }
                    f_kids.push(row.build(arena));
                }
                div()
                    .absolute()
                    .inset(Some(anchor_y), None, None, Some(pop_x))
                    .z_index(20)
                    .w(218.0)
                    .opacity(pop_t)
                    .p(8.0)
                    .gap(3.0)
                    .rounded(12.0)
                    .bg(c.surface)
                    .border(1.0, c.border_strong)
                    .shadow_lg()
                    .children(f_kids)
                    .build(arena)
            } else {
                div()
                    .absolute()
                    .inset(Some(anchor_y + 4.0), None, None, Some(pop_x))
                    .z_index(20)
                    .row()
                    .items_center()
                    .gap(8.0)
                    .opacity(pop_t)
                    .px(10.0)
                    .py(6.5)
                    .rounded(t.radius.md)
                    .bg(c.surface)
                    .border(1.0, c.border_strong)
                    .shadow_lg()
                    .cursor(CursorStyle::Pointer)
                    .on_click(crate::Msg::from(
                        crate::block_msg::MiscBlockMsg::IrTmDismiss,
                    ))
                    .children([
                        text_medium(arena, spec.label, c.text, 12.0),
                        div()
                            .row()
                            .px(5.0)
                            .py(1.5)
                            .rounded(4.0)
                            .bg(c.elevated)
                            .border(1.0, c.border)
                            .child(text_mono(arena, spec.shortcut, c.text_muted, 9.5))
                            .build(arena),
                    ])
                    .build(arena)
            };
            layers.push(popover);
        }

        let shell = div()
            .col()
            .w_full()
            .min_h(420.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .clip()
            .children(layers)
            .build(arena);

        self.block_frame(
            arena,
            BlockMeta {
                index: 29,
                slug: "sidebar-tooltip-menu",
                title: "Icon Rail with Tooltip & Flyout Menu",
                description: "Always-compact 58px icon rail with anchored floating Tooltip or nested Flyout Sub-Menu.",
                code: "",
            },
            order,
            preview_w,
            max_w,
            shell,
        )
    }
}
