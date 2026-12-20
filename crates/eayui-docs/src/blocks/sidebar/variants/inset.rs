//! Block #24 (`sidebar-inset`): Flush sidebar on tinted canvas frame paired with
//! a rounded, bordered inset main workspace card (`Compact 8px`, `Default 12px`, `Spacious 18px`).

use super::{icon_toggle_btn, pill_btn};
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
    /// Block #24: `sidebar-inset` — Flush sidebar paired with rounded inset workspace card.
    pub(crate) fn render_block_sidebar_inset(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let sv = &self.blocks.sv;
        let preview_w = self.block_preview_width(arena, 24, max_w);
        let collapsed = sv.in_collapsed || preview_w < 540.0;
        let active = sv.in_item % 5;
        let pad_idx = sv.in_pad_idx % 3;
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

        let mut hdr_kids = vec![
            Icon::new(IconKind::Layers)
                .size(15.0)
                .color(c.text)
                .build(arena, t),
        ];
        if show_labels {
            hdr_kids.push(
                div()
                    .row()
                    .opacity(label_alpha)
                    .child(text_semibold(arena, "Linear Studio", c.text, 13.0))
                    .build(arena),
            );
        }
        let mut rail_kids = vec![
            div()
                .row()
                .w_full()
                .items_center()
                .gap(8.0)
                .px(8.0)
                .pb(10.0)
                .children(hdr_kids)
                .build(arena),
        ];

        for (i, &(ic, lbl, meta)) in ITEMS.iter().enumerate() {
            let is_act = i == active;
            let mut kids = vec![
                Icon::new(ic)
                    .size(13.5)
                    .color(if is_act { c.text } else { c.text_muted })
                    .build(arena, t),
            ];
            if show_labels {
                let name_n = if is_act {
                    text_medium(arena, lbl, c.text, 12.5)
                } else {
                    text(arena, lbl, c.text_secondary, 12.5)
                };
                kids.push(
                    div()
                        .row()
                        .grow(1.0)
                        .min_w(0.0)
                        .justify_between()
                        .items_center()
                        .opacity(label_alpha)
                        .children([
                            text_no_wrap(arena, name_n),
                            text_mono(arena, meta, c.text_muted, 10.0),
                        ])
                        .build(arena),
                );
            }
            let mut row = div()
                .row()
                .w_full()
                .items_center()
                .gap(8.0)
                .px(14.0 - 6.0 * expand_t)
                .py(7.0)
                .rounded(t.radius.md)
                .hover_bg(c.surface.with_alpha(0.7))
                .cursor(CursorStyle::Pointer)
                .on_click(crate::Msg::from(
                    crate::block_msg::MiscBlockMsg::SvInItemBase((i as u64) as usize),
                ))
                .children(kids);
            if is_act {
                row = row.bg(c.surface).border(1.0, c.border);
            }
            rail_kids.push(row.build(arena));
        }
        if !collapsed && expand_t > 0.85 {
            rail_kids.push(build_sidebar_resize_handle(
                arena,
                t,
                SidebarSide::Left,
                eayui_core::Action::from_id(rs.action),
                rs.dragging,
            ));
        }

        let flush_rail = div()
            .col()
            .w(rail_w)
            .min_w(rail_w)
            .max_w(rail_w)
            .shrink_0()
            .clip()
            .py(10.0)
            .px(4.0)
            .gap(2.0)
            .children(rail_kids)
            .build(arena);

        let pad_pills: Vec<NodeId> = ["Compact 8px", "Default 12px", "Spacious 18px"]
            .iter()
            .enumerate()
            .map(|(i, &lbl)| {
                pill_btn(
                    arena,
                    t,
                    lbl,
                    pad_idx == i,
                    crate::Msg::Block(crate::BlockMsg::Misc(
                        crate::block_msg::MiscBlockMsg::SvInPadBase((i as u64) as usize),
                    )),
                )
            })
            .collect();

        let (_, act_lbl, act_meta) = ITEMS[active];
        let inset_hdr = div()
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
                                crate::block_msg::MiscBlockMsg::SvInCollapse,
                            )),
                        ),
                        text_semibold(arena, act_lbl, c.text, 13.5),
                        Badge::new(act_meta)
                            .tone(BadgeTone::Neutral)
                            .build(arena, t),
                    ])
                    .build(arena),
                div().row().wrap().gap(4.0).children(pad_pills).build(arena),
            ])
            .build(arena);

        let rows: Vec<NodeId> = [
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
        .iter()
        .map(|&(key, title, st)| {
            div()
                .row()
                .wrap()
                .w_full()
                .items_center()
                .justify_between()
                .gap(8.0)
                .px(14.0)
                .py(10.0)
                .rounded(t.radius.md)
                .bg(c.canvas.with_alpha(0.5))
                .border(1.0, c.border)
                .children([
                    div()
                        .row()
                        .items_center()
                        .gap(10.0)
                        .children([
                            text_mono(arena, key, c.text_muted, 11.0),
                            text_medium(arena, title, c.text, 12.5),
                        ])
                        .build(arena),
                    Badge::new(st)
                        .tone(if st == "Done" {
                            BadgeTone::Success
                        } else {
                            BadgeTone::Accent
                        })
                        .build(arena, t),
                ])
                .build(arena)
        })
        .collect();

        let inset_card = div()
            .col()
            .grow(1.0)
            .min_w(0.0)
            .rounded(14.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .clip()
            .children([
                inset_hdr,
                div()
                    .col()
                    .w_full()
                    .gap(8.0)
                    .p(16.0)
                    .children(rows)
                    .build(arena),
            ])
            .build(arena);

        let shell = div()
            .row()
            .w_full()
            .min_h(410.0)
            .p(gutter)
            .gap(gutter)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([flush_rail, inset_card])
            .build(arena);

        self.block_frame(
            arena,
            BlockMeta {
                index: 24,
                slug: "sidebar-inset",
                title: "Inset Canvas Sidebar Variant",
                description: "Flush navigation rail paired with a rounded, bordered inset surface workspace card.",
                code: "",
            },
            order,
            preview_w,
            max_w,
            shell,
        )
    }
}
