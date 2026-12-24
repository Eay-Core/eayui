//! Block #24 (`sidebar-inset`): Flush sidebar on tinted canvas frame paired with
//! a rounded, bordered inset main workspace card (`Compact 8px`, `Default 12px`, `Spacious 18px`).

use super::{icon_toggle_btn, pill_btn};
use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use crate::blocks::navbar::{flag, pick, set, toggle};
use eayui_components::{
    Badge, BadgeTone, Icon, IconKind, SidebarSide, build_sidebar_resize_handle,
    resolve_sidebar_resize, ui,
};
use eayui_core::{BorderSides, CursorStyle, NodeId, UiArena, text_no_wrap};

impl DocsApp {
    /// Block #24: `sidebar-inset` — Flush sidebar paired with rounded inset workspace card.
    pub(crate) fn render_block_sidebar_inset(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let preview_w = self.block_preview_width(arena, 24, max_w);
        let collapsed = flag(arena, 24, 1, false) || preview_w < 540.0;
        let active = pick(arena, 24, 0, 5, 0) % 5;
        let pad_idx = pick(arena, 24, 2, 3, 1) % 3;
        let gutter = arena.animate_spring(0x5356_494E_0002, [8.0_f32, 12.0, 18.0][pad_idx]);

        const ITEMS: [(IconKind, &str, &str); 5] = [
            (IconKind::Inbox, "Inbox", "3 unread"),
            (IconKind::ListChecks, "My Issues", "12 open"),
            (IconKind::Kanban, "Active Cycle", "Cycle 18"),
            (IconKind::FolderTree, "Roadmap", "Q1 2027"),
            (IconKind::Layers, "Custom Views", "6 saved"),
        ];

        let rs = resolve_sidebar_resize(
            arena,
            0x5356_494E_512E,
            214.0,
            176.0,
            310.0,
            SidebarSide::Left,
            None,
        );
        let expand_t = arena
            .animate_spring(0x5356_494E_0001, if collapsed { 0.0 } else { 1.0 })
            .clamp(0.0, 1.0);
        let smooth_exp_w = if rs.dragging {
            rs.width
        } else {
            arena.animate_spring(0x5356_494E_0003, rs.width)
        };
        let rail_w = 52.0 + (smooth_exp_w - 52.0) * expand_t;
        let label_alpha = ((expand_t - 0.25) / 0.65).clamp(0.0, 1.0);
        let show_labels = label_alpha > 0.02;

        let (_, act_lbl, act_meta) = ITEMS[active];

        let shell = ui!(arena, t =>
            Row(
                w_full,
                min_h: 410.0,
                p: gutter,
                gap: gutter,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                children: [
                    Column(
                        w: rail_w,
                        min_w: rail_w,
                        max_w: rail_w,
                        shrink_0,
                        clip,
                        py: 10.0,
                        px: 4.0,
                        gap: 2.0,
                        children: [
                            Row(
                                w_full,
                                items_center,
                                gap: 8.0,
                                px: 8.0,
                                pb: 10.0,
                                children: [
                                    Icon(IconKind::Layers, size: 15.0, color: c.text),
                                    if show_labels {
                                        Row(
                                            opacity: label_alpha,
                                            child: Text(
                                                "Linear Studio",
                                                color: c.text,
                                                size: 13.0,
                                                weight: SemiBold,
                                            ),
                                        )
                                    }
                                ],
                            ),
                            for (i, &(ic, lbl, meta)) in ITEMS.iter().enumerate() {
                                let is_act = i == active;
                                Row(
                                    w_full,
                                    items_center,
                                    gap: 8.0,
                                    px: 14.0 - 6.0 * expand_t,
                                    py: 7.0,
                                    rounded: t.radius.md,
                                    hover_bg: c.surface.with_alpha(0.7),
                                    cursor: CursorStyle::Pointer,
                                    on_click: set(24, 0, i),
                                    if is_act { bg: c.surface, border: (1.0, c.border) },
                                    children: [
                                        Icon(
                                            ic,
                                            size: 13.5,
                                            color: if is_act { c.text } else { c.text_muted },
                                        ),
                                        if show_labels {
                                            let name_n = if is_act {
                                                ui!(arena, t =>
                                                    Text(
                                                        lbl,
                                                        color: c.text,
                                                        size: 12.5,
                                                        weight: Medium,
                                                    )
                                                )
                                            } else {
                                                ui!(arena, t =>
                                                    Text(lbl, color: c.text_secondary, size: 12.5)
                                                )
                                            };
                                            Row(
                                                grow: 1.0,
                                                min_w: 0.0,
                                                justify_between,
                                                items_center,
                                                opacity: label_alpha,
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
                                    ],
                                )
                            }
                            if !collapsed && expand_t > 0.85 {
                                build_sidebar_resize_handle(
                                    arena,
                                    t,
                                    SidebarSide::Left,
                                    eayui_core::Action::from_id(rs.action),
                                    rs.dragging,
                                )
                            }
                        ],
                    ),
                    Column(
                        grow: 1.0,
                        min_w: 0.0,
                        rounded: 14.0,
                        bg: c.surface,
                        border: (1.0, c.border),
                        clip,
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
                                            icon_toggle_btn(
                                                arena,
                                                t,
                                                IconKind::PanelLeft,
                                                toggle(24, 1),
                                            ),
                                            Text(
                                                act_lbl,
                                                color: c.text,
                                                size: 13.5,
                                                weight: SemiBold,
                                            ),
                                            Badge(act_meta, tone: BadgeTone::Neutral),
                                        ],
                                    ),
                                    Row(
                                        wrap,
                                        gap: 4.0,
                                        children: [
                                            for (i, &lbl) in ["Compact 8px", "Default 12px", "Spacious 18px"]
                                                .iter()
                                                .enumerate()
                                            {
                                                pill_btn(
                                                    arena,
                                                    t,
                                                    lbl,
                                                    pad_idx == i,
                                                    set(24, 2, i),
                                                )
                                            }
                                        ],
                                    ),
                                ],
                            ),
                            Column(
                                w_full,
                                gap: 8.0,
                                p: 16.0,
                                children: [
                                    for &(key, title, st) in [
                                        (
                                            "EAY-412",
                                            "Add nested subgroup support to /blocks sidebar",
                                            "In Progress",
                                        ),
                                        (
                                            "EAY-415",
                                            "Spring-animate Custom Width sidebar presets",
                                            "Done",
                                        ),
                                        (
                                            "EAY-419",
                                            "Support Inset & Floating shell frame tokens",
                                            "Review",
                                        ),
                                    ]
                                    .iter() {
                                        Row(
                                            wrap,
                                            w_full,
                                            items_center,
                                            justify_between,
                                            gap: 8.0,
                                            px: 14.0,
                                            py: 10.0,
                                            rounded: t.radius.md,
                                            bg: c.canvas.with_alpha(0.5),
                                            border: (1.0, c.border),
                                            children: [
                                                Row(
                                                    items_center,
                                                    gap: 10.0,
                                                    children: [
                                                        Text(
                                                            key,
                                                            color: c.text_muted,
                                                            size: 11.0,
                                                            family: Mono,
                                                        ),
                                                        Text(
                                                            title,
                                                            color: c.text,
                                                            size: 12.5,
                                                            weight: Medium,
                                                        ),
                                                    ],
                                                ),
                                                Badge(
                                                    st,
                                                    tone: if st == "Done" {
                                                        BadgeTone::Success
                                                    } else {
                                                        BadgeTone::Accent
                                                    },
                                                ),
                                            ],
                                        )
                                    }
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
                index: 24,
                slug: "sidebar-inset",
                title: "Inset Canvas Sidebar Variant",
            },
            order,
            preview_w,
            max_w,
            shell,
        )
    }
}
