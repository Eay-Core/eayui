//! Block #26 (`sidebar-right`): Right-anchored collapsible inspector & navigation sidebar
//! supporting `Bordered` or `Floating` dock styles synced with the primary left canvas.

use super::{icon_toggle_btn, mini_metric, pill_btn};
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
    /// Block #26: `sidebar-right` — Right-anchored collapsible inspector & nav sidebar.
    pub(crate) fn render_block_sidebar_right(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let sv = &self.blocks.sv;
        let preview_w = self.block_preview_width(arena, 26, max_w);
        let active = sv.rt_item % 5;

        const PANELS: [(IconKind, &str, &str, &str); 5] = [
            (
                IconKind::FileText,
                "Outline",
                "4 sections",
                "Jump directly to headings, hero frames, and export anchors.",
            ),
            (
                IconKind::Sliders,
                "Properties",
                "Tokenized",
                "Inspect width, corner radius, shadow blur, and Liquid Glass refraction.",
            ),
            (
                IconKind::Activity,
                "Activity",
                "6 events",
                "Track recent layout edits, theme swaps, and published builds.",
            ),
            (
                IconKind::MessageCircle,
                "Comments",
                "2 threads",
                "Inline reviewer notes anchored to the active design frame.",
            ),
            (
                IconKind::Download,
                "Export",
                "Rust / WASM",
                "Generate production ui! macro code or release WebAssembly bundles.",
            ),
        ];

        let (_, act_lbl, act_tag, act_desc) = PANELS[active];

        let left_hdr = div()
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
                        text_semibold(arena, "Design Canvas", c.text, 13.5),
                        Badge::new("side=\"right\"")
                            .tone(BadgeTone::Accent)
                            .build(arena, t),
                    ])
                    .build(arena),
                div()
                    .row()
                    .items_center()
                    .gap(6.0)
                    .children([
                        pill_btn(
                            arena,
                            t,
                            "Bordered",
                            !sv.rt_floating,
                            crate::Msg::Block(crate::BlockMsg::Misc(
                                crate::block_msg::MiscBlockMsg::SvRtStyleBase(0),
                            )),
                        ),
                        pill_btn(
                            arena,
                            t,
                            "Floating",
                            sv.rt_floating,
                            crate::Msg::Block(crate::BlockMsg::Misc(
                                crate::block_msg::MiscBlockMsg::SvRtStyleBase(1),
                            )),
                        ),
                        icon_toggle_btn(
                            arena,
                            t,
                            IconKind::PanelRight,
                            crate::Msg::Block(crate::BlockMsg::Misc(
                                crate::block_msg::MiscBlockMsg::SvRtToggle,
                            )),
                        ),
                    ])
                    .build(arena),
            ])
            .build(arena);

        let canvas_body = div()
            .col()
            .w_full()
            .grow(1.0)
            .gap(14.0)
            .p(18.0)
            .children([
                div()
                    .col()
                    .w_full()
                    .gap(8.0)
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
                                text_semibold(arena, format!("Inspector: {act_lbl}"), c.text, 14.0),
                                Badge::new(act_tag).tone(BadgeTone::Neutral).build(arena, t),
                            ])
                            .build(arena),
                        text(arena, act_desc, c.text_muted, 12.5),
                    ])
                    .build(arena),
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .gap(10.0)
                    .children([
                        mini_metric(arena, t, "Dock Edge", "Right", "Trailing column"),
                        mini_metric(
                            arena,
                            t,
                            "Dock Style",
                            if sv.rt_floating {
                                "Floating"
                            } else {
                                "Bordered"
                            },
                            if sv.rt_open {
                                "248 px open"
                            } else {
                                "Collapsed"
                            },
                        ),
                    ])
                    .build(arena),
            ])
            .build(arena);

        let main_col = div()
            .col()
            .grow(1.0)
            .min_w(0.0)
            .children([left_hdr, canvas_body])
            .build(arena);

        let rs = resolve_sidebar_resize(
            arena,
            0x5356_5254_512E,
            248.0,
            190.0,
            340.0,
            SidebarSide::Right,
            None,
        );
        let is_open = sv.rt_open && preview_w >= 540.0;
        let open_t = arena
            .animate_spring(0x5356_5254_0001, if is_open { 1.0 } else { 0.0 })
            .clamp(0.0, 1.0);
        let smooth_w = if rs.dragging {
            rs.width
        } else {
            arena.animate_spring(0x5356_5254_0002, rs.width)
        };
        let right_w = smooth_w * open_t;

        let mut cols = vec![main_col];
        if right_w > 2.0 {
            let mut r_kids = vec![
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .px(8.0)
                    .pb(8.0)
                    .children([
                        text_semibold(arena, "Inspector Rail", c.text, 12.5),
                        text_mono(arena, format!("{:.0}px", smooth_w), c.text_muted, 10.0),
                    ])
                    .build(arena),
            ];
            for (i, &(ic, lbl, tag, _)) in PANELS.iter().enumerate() {
                let is_act = i == active;
                let txt = if is_act {
                    text_medium(arena, lbl, c.text, 12.0)
                } else {
                    text(arena, lbl, c.text_secondary, 12.0)
                };
                let mut row = div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(6.0)
                    .px(9.0)
                    .py(7.0)
                    .rounded(t.radius.md)
                    .hover_bg(c.hover)
                    .cursor(CursorStyle::Pointer)
                    .on_click(crate::Msg::from(
                        crate::block_msg::MiscBlockMsg::SvRtItemBase((i as u64) as usize),
                    ))
                    .children([
                        div()
                            .row()
                            .items_center()
                            .gap(8.0)
                            .children([
                                Icon::new(ic)
                                    .size(13.5)
                                    .color(if is_act { c.accent } else { c.text_muted })
                                    .build(arena, t),
                                text_no_wrap(arena, txt),
                            ])
                            .build(arena),
                        text_mono(arena, tag, c.text_muted, 10.0),
                    ]);
                if is_act {
                    row = row.bg(c.elevated).border(1.0, c.border);
                }
                r_kids.push(row.build(arena));
            }
            if is_open && open_t > 0.85 {
                r_kids.push(build_sidebar_resize_handle(
                    arena,
                    t,
                    SidebarSide::Right,
                    eayui_core::Action::from_id(rs.action),
                    rs.dragging,
                ));
            }

            let right_rail = if sv.rt_floating {
                div()
                    .col()
                    .w(right_w)
                    .min_w(right_w)
                    .max_w(right_w)
                    .shrink_0()
                    .clip()
                    .opacity(open_t)
                    .p(10.0 * open_t)
                    .child(
                        div()
                            .col()
                            .w_full()
                            .h_full()
                            .p(10.0)
                            .gap(3.0)
                            .rounded(14.0)
                            .bg(c.surface)
                            .border(1.0, c.border_strong)
                            .children(r_kids)
                            .build(arena),
                    )
                    .build(arena)
            } else {
                div()
                    .col()
                    .w(right_w)
                    .min_w(right_w)
                    .max_w(right_w)
                    .shrink_0()
                    .clip()
                    .opacity(open_t)
                    .p(12.0)
                    .gap(3.0)
                    .bg(c.surface)
                    .border_sides(BorderSides::only(0.0, 0.0, 0.0, 1.0, c.border))
                    .children(r_kids)
                    .build(arena)
            };
            cols.push(right_rail);
        }

        let shell = div()
            .row()
            .w_full()
            .min_h(410.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .clip()
            .children(cols)
            .build(arena);

        self.block_frame(
            arena,
            BlockMeta {
                index: 26,
                slug: "sidebar-right",
                title: "Right-Side Inspector Sidebar",
                description: "Right-anchored collapsible sidebar supporting Bordered or Floating dock styles.",
                code: "",
            },
            order,
            preview_w,
            max_w,
            shell,
        )
    }
}
