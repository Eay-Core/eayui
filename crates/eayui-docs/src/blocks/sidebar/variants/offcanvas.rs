//! Block #25 (`sidebar-offcanvas`): Zero-width full-hide sidebar switching between
//! `Push` spring reflow and `Overlay` backdrop scrim modes.

use super::{icon_toggle_btn, mini_metric, pill_btn};
use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon, IconKind, SidebarSide,
    build_sidebar_resize_handle, resolve_sidebar_resize,
};
use eayui_core::{
    BorderSides, CursorStyle, NodeId, UiArena, div, text, text_medium, text_no_wrap, text_semibold,
};

impl DocsApp {
    /// Block #25: `sidebar-offcanvas` — Collapses completely to `0px` in `Push` or `Overlay` mode.
    pub(crate) fn render_block_sidebar_offcanvas(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let sv = &self.blocks.sv;
        let preview_w = self.block_preview_width(arena, 25, max_w);
        let active = sv.oc_item % 5;
        let overlay_mode = sv.oc_overlay || preview_w < 560.0;

        const ITEMS: [(IconKind, &str, &str); 5] = [
            (
                IconKind::LayoutDashboard,
                "Executive Overview",
                "100% canvas focus when rail hides",
            ),
            (
                IconKind::BarChart,
                "Funnel Analytics",
                "Compare cohorts side-by-side without clipping",
            ),
            (
                IconKind::Database,
                "SQL Workbench",
                "Wide result grids automatically expand +244 px",
            ),
            (
                IconKind::Workflow,
                "ETL Pipelines",
                "Inspect DAG stages across full horizontal span",
            ),
            (
                IconKind::Settings,
                "Cluster Config",
                "Zero-layout-shift scrim overlay on tablets",
            ),
        ];

        let rs = resolve_sidebar_resize(
            arena,
            0x5356_4F43_512E,
            244.0,
            190.0,
            340.0,
            SidebarSide::Left,
            None,
        );

        let build_rail =
            |arena: &mut UiArena, w: f32, opacity: f32, floating: bool, show_handle: bool| {
                let mut kids = vec![
                    div()
                        .row()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .px(8.0)
                        .pb(10.0)
                        .children([
                            text_semibold(arena, "DataForge", c.text, 13.0),
                            icon_toggle_btn(
                                arena,
                                t,
                                IconKind::Close,
                                crate::Msg::Block(crate::BlockMsg::Misc(
                                    crate::block_msg::MiscBlockMsg::SvOcToggle,
                                )),
                            ),
                        ])
                        .build(arena),
                ];
                for (i, &(ic, lbl, _)) in ITEMS.iter().enumerate() {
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
                        .gap(8.0)
                        .px(9.0)
                        .py(7.0)
                        .rounded(t.radius.md)
                        .hover_bg(c.hover)
                        .cursor(CursorStyle::Pointer)
                        .on_click(crate::Msg::from(
                            crate::block_msg::MiscBlockMsg::SvOcItemBase((i as u64) as usize),
                        ))
                        .children([
                            Icon::new(ic)
                                .size(13.5)
                                .color(if is_act { c.accent } else { c.text_muted })
                                .build(arena, t),
                            text_no_wrap(arena, txt),
                        ]);
                    if is_act {
                        row = row.bg(c.elevated).border(1.0, c.border);
                    }
                    kids.push(row.build(arena));
                }
                if show_handle {
                    kids.push(build_sidebar_resize_handle(
                        arena,
                        t,
                        SidebarSide::Left,
                        eayui_core::Action::from_id(rs.action),
                        rs.dragging,
                    ));
                }
                let mut panel = div()
                    .col()
                    .w(w)
                    .min_w(w)
                    .max_w(w)
                    .shrink_0()
                    .h_full()
                    .clip()
                    .opacity(opacity)
                    .p(12.0)
                    .gap(3.0)
                    .bg(c.surface);
                panel = if floating {
                    panel.border_sides(BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border_strong))
                } else {
                    panel.border_sides(BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border))
                };
                panel.children(kids).build(arena)
            };

        let (_, act_name, act_desc) = ITEMS[active];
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
                        icon_toggle_btn(
                            arena,
                            t,
                            IconKind::PanelLeft,
                            crate::Msg::Block(crate::BlockMsg::Misc(
                                crate::block_msg::MiscBlockMsg::SvOcToggle,
                            )),
                        ),
                        text_semibold(arena, act_name, c.text, 13.5),
                        Badge::new(if sv.oc_open {
                            "Visible"
                        } else {
                            "+244px Reclaimed"
                        })
                        .tone(if sv.oc_open {
                            BadgeTone::Neutral
                        } else {
                            BadgeTone::Success
                        })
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
                            "Push",
                            !sv.oc_overlay,
                            crate::Msg::Block(crate::BlockMsg::Misc(
                                crate::block_msg::MiscBlockMsg::SvOcModeBase(0),
                            )),
                        ),
                        pill_btn(
                            arena,
                            t,
                            "Overlay",
                            sv.oc_overlay,
                            crate::Msg::Block(crate::BlockMsg::Misc(
                                crate::block_msg::MiscBlockMsg::SvOcModeBase(1),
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
                text(arena, act_desc, c.text_muted, 13.0),
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .gap(10.0)
                    .children([
                        mini_metric(
                            arena,
                            t,
                            "Rail Width",
                            if sv.oc_open { "244 px" } else { "0 px" },
                            if overlay_mode {
                                "Overlay scrim"
                            } else {
                                "Push reflow"
                            },
                        ),
                        mini_metric(
                            arena,
                            t,
                            "Workspace Span",
                            if sv.oc_open && !overlay_mode {
                                "74%"
                            } else {
                                "100%"
                            },
                            "Full-bleed canvas",
                        ),
                        mini_metric(arena, t, "Transition", "Spring", "Zero layout jitter"),
                    ])
                    .build(arena),
                div()
                    .row()
                    .wrap()
                    .items_center()
                    .gap(8.0)
                    .children([Button::new(if sv.oc_open {
                        "Hide Offcanvas Sidebar"
                    } else {
                        "Reveal Offcanvas Sidebar"
                    })
                    .leading_icon(IconKind::PanelLeft)
                    .variant(ButtonVariant::Primary)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::from(crate::block_msg::MiscBlockMsg::SvOcToggle))
                    .build(arena, t)])
                    .build(arena),
            ])
            .build(arena);

        let main_col = div()
            .col()
            .grow(1.0)
            .min_w(0.0)
            .children([main_hdr, main_body])
            .build(arena);

        let open_t = arena
            .animate_spring(0x5356_4F43_0001, if sv.oc_open { 1.0 } else { 0.0 })
            .clamp(0.0, 1.0);
        let smooth_w = if rs.dragging {
            rs.width
        } else {
            arena.animate_spring(0x5356_4F43_0002, rs.width)
        };

        let shell = if overlay_mode {
            let mut layers = vec![
                div()
                    .row()
                    .w_full()
                    .min_h(410.0)
                    .child(main_col)
                    .build(arena),
            ];
            if open_t > 0.01 {
                let scrim = div()
                    .absolute()
                    .inset_all(0.0)
                    .z_index(10)
                    .bg(c.canvas.with_alpha(0.68 * open_t))
                    .cursor(CursorStyle::Pointer)
                    .on_click(crate::Msg::from(crate::block_msg::MiscBlockMsg::SvOcToggle))
                    .build(arena);
                let slide_x = -smooth_w * (1.0 - open_t);
                let drawer = div()
                    .absolute()
                    .inset(Some(0.0), None, Some(0.0), Some(slide_x))
                    .z_index(20)
                    .shadow_lg()
                    .child(build_rail(arena, smooth_w, open_t, true, open_t > 0.85))
                    .build(arena);
                layers.extend([scrim, drawer]);
            }
            div()
                .col()
                .w_full()
                .min_h(410.0)
                .bg(c.canvas)
                .border(1.0, c.border)
                .rounded(t.radius.lg)
                .clip()
                .children(layers)
                .build(arena)
        } else {
            let rail_w = smooth_w * open_t;
            let mut cols = Vec::with_capacity(2);
            if rail_w > 2.0 {
                cols.push(build_rail(
                    arena,
                    rail_w,
                    open_t,
                    false,
                    sv.oc_open && open_t > 0.85,
                ));
            }
            cols.push(main_col);
            div()
                .row()
                .w_full()
                .min_h(410.0)
                .bg(c.canvas)
                .border(1.0, c.border)
                .rounded(t.radius.lg)
                .clip()
                .children(cols)
                .build(arena)
        };

        self.block_frame(
            arena,
            BlockMeta {
                index: 25,
                slug: "sidebar-offcanvas",
                title: "Offcanvas Collapsible Sidebar",
                description: "Zero-width collapsible sidebar switching between Push reflow and Overlay Scrim modes.",
                code: "",
            },
            order,
            preview_w,
            max_w,
            shell,
        )
    }
}
