//! Block #23 (`sidebar-floating`): Detached floating rounded card sidebar with
//! configurable elevation (`Subtle`, `Elevated`, `Glass`) and icon-rail collapse.

use super::{icon_toggle_btn, mini_metric, pill_btn};
use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use eayui_components::{
    Badge, BadgeTone, Icon, IconKind, SidebarSide, build_sidebar_resize_handle,
    resolve_sidebar_resize,
};
use eayui_core::{
    BorderSides, CursorStyle, LiquidGlass, NodeId, UiArena, div, text, text_medium, text_no_wrap,
    text_semibold,
};

impl DocsApp {
    /// Block #23: `sidebar-floating` — Detached floating rounded card sidebar.
    pub(crate) fn render_block_sidebar_floating(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let sv = &self.blocks.sv;
        let preview_w = self.block_preview_width(arena, 23, max_w);
        let collapsed = sv.fl_collapsed || preview_w < 540.0;
        let active = sv.fl_item % 6;
        let elev = sv.fl_elev % 3;

        const ITEMS: [(IconKind, &str, &str, &str); 6] = [
            (
                IconKind::LayoutDashboard,
                "Overview",
                "99.98%",
                "All edge PoPs healthy across 24 regions.",
            ),
            (
                IconKind::Rocket,
                "Releases",
                "v0.18.0",
                "12 artifacts promoted to production in 42s.",
            ),
            (
                IconKind::Layers,
                "Deployments",
                "18 live",
                "Zero-downtime blue/green rollout active.",
            ),
            (
                IconKind::Activity,
                "Telemetry",
                "0.42 ms",
                "P99 SDF frame time under budget on WebGL2.",
            ),
            (
                IconKind::Group,
                "Team",
                "14 seats",
                "4 engineers online in the current sprint.",
            ),
            (
                IconKind::CreditCard,
                "Billing",
                "$148/mo",
                "Next invoice scheduled for Jan 1, 2027.",
            ),
        ];

        let rs = resolve_sidebar_resize(
            arena,
            0x5356_464C_512E,
            224.0,
            180.0,
            320.0,
            SidebarSide::Left,
            None,
        );
        let expand_t = arena
            .animate_spring(0x5356_464C_0001, if collapsed { 0.0 } else { 1.0 })
            .clamp(0.0, 1.0);
        let smooth_exp_w = if rs.dragging {
            rs.width
        } else {
            arena.animate_spring(0x5356_464C_0002, rs.width)
        };
        let rail_w = 60.0 + (smooth_exp_w - 60.0) * expand_t;
        let label_alpha = ((expand_t - 0.25) / 0.65).clamp(0.0, 1.0);
        let show_labels = label_alpha > 0.02;

        let mut nav_nodes = Vec::with_capacity(ITEMS.len() + 2);
        let mut brand_kids = vec![
            Icon::new(IconKind::Sparkles)
                .size(16.0)
                .color(c.accent)
                .build(arena, t),
        ];
        if show_labels {
            brand_kids.push(
                div()
                    .row()
                    .opacity(label_alpha)
                    .child(text_semibold(arena, "Orbit Cloud", c.text, 13.0))
                    .build(arena),
            );
        }
        let hdr_brand = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(6.0)
            .pb(10.0)
            .child(
                div()
                    .row()
                    .items_center()
                    .gap(8.0)
                    .children(brand_kids)
                    .build(arena),
            )
            .build(arena);
        nav_nodes.push(hdr_brand);

        for (i, &(ic, lbl, _, _)) in ITEMS.iter().enumerate() {
            let is_act = i == active;
            let mut kids = vec![
                Icon::new(ic)
                    .size(14.0)
                    .color(if is_act { c.accent } else { c.text_muted })
                    .build(arena, t),
            ];
            if show_labels {
                let txt = if is_act {
                    text_medium(arena, lbl, c.text, 12.5)
                } else {
                    text(arena, lbl, c.text_secondary, 12.5)
                };
                kids.push(
                    div()
                        .row()
                        .opacity(label_alpha)
                        .child(text_no_wrap(arena, txt))
                        .build(arena),
                );
            }
            let mut row = div()
                .row()
                .w_full()
                .items_center()
                .justify_center()
                .gap(9.0)
                .px(if show_labels { 10.0 * label_alpha } else { 0.0 })
                .py(7.5)
                .rounded(t.radius.md)
                .hover_bg(c.hover)
                .cursor(CursorStyle::Pointer)
                .on_click(crate::Msg::from(
                    crate::block_msg::MiscBlockMsg::SvFlItemBase((i as u64) as usize),
                ))
                .children(kids);
            if show_labels {
                row = row.justify_start();
            }
            if is_act {
                row = row.bg(c.elevated).border(1.0, c.border);
            }
            nav_nodes.push(row.build(arena));
        }
        if !collapsed && expand_t > 0.85 {
            nav_nodes.push(build_sidebar_resize_handle(
                arena,
                t,
                SidebarSide::Left,
                eayui_core::Action::from_id(rs.action),
                rs.dragging,
            ));
        }

        let mut rail_builder = div()
            .col()
            .w(rail_w)
            .min_w(rail_w)
            .max_w(rail_w)
            .shrink_0()
            .clip()
            .p(10.0)
            .gap(3.0)
            .rounded(14.0)
            .bg(c.surface)
            .border(1.0, if elev == 1 { c.border_strong } else { c.border })
            .children(nav_nodes);
        if elev == 1 {
            rail_builder = rail_builder.shadow_lg();
        } else if elev == 2 {
            rail_builder = rail_builder.liquid_glass(LiquidGlass::REGULAR);
        }
        let floating_rail = rail_builder.build(arena);

        let elev_pills: Vec<NodeId> = ["Subtle", "Elevated", "Glass"]
            .iter()
            .enumerate()
            .map(|(i, &lbl)| {
                pill_btn(
                    arena,
                    t,
                    lbl,
                    elev == i,
                    crate::Msg::Block(crate::BlockMsg::Misc(
                        crate::block_msg::MiscBlockMsg::SvFlElevBase((i as u64) as usize),
                    )),
                )
            })
            .collect();

        let (_, act_name, act_metric, act_desc) = ITEMS[active];
        let main_hdr = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(8.0)
            .pb(12.0)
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
                                crate::block_msg::MiscBlockMsg::SvFlCollapse,
                            )),
                        ),
                        text_semibold(arena, act_name, c.text, 14.0),
                        Badge::new("Floating")
                            .tone(BadgeTone::Accent)
                            .build(arena, t),
                    ])
                    .build(arena),
                div()
                    .row()
                    .wrap()
                    .gap(4.0)
                    .children(elev_pills)
                    .build(arena),
            ])
            .build(arena);

        let stat_row = div()
            .row()
            .wrap()
            .w_full()
            .gap(10.0)
            .children([
                mini_metric(arena, t, "Active Section", act_metric, act_name),
                mini_metric(arena, t, "Outer Gutter", "12 px", "Detached from edge"),
                mini_metric(
                    arena,
                    t,
                    "Elevation",
                    ["Subtle", "Shadow Lg", "Liquid Glass"][elev],
                    "GPU SDF pass",
                ),
            ])
            .build(arena);

        let detail_card = div()
            .col()
            .w_full()
            .gap(6.0)
            .p(16.0)
            .rounded(t.radius.lg)
            .bg(c.surface.with_alpha(0.6))
            .border(1.0, c.border)
            .children([
                text_semibold(arena, format!("{act_name} — Floating Shell"), c.text, 13.5),
                text(arena, act_desc, c.text_muted, 12.5),
            ])
            .build(arena);

        let main_pane = div()
            .col()
            .grow(1.0)
            .min_w(0.0)
            .gap(14.0)
            .p(8.0)
            .children([main_hdr, stat_row, detail_card])
            .build(arena);

        let shell = div()
            .row()
            .w_full()
            .min_h(420.0)
            .p(12.0)
            .gap(14.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([floating_rail, main_pane])
            .build(arena);

        self.block_frame(
            arena,
            BlockMeta {
                index: 23,
                slug: "sidebar-floating",
                title: "Floating Sidebar Variant",
                description: "Detached rounded sidebar card suspended in an outer gutter with elevation & Liquid Glass presets.",
                code: "",
            },
            order,
            preview_w,
            max_w,
            shell,
        )
    }
}
