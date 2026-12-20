//! Block #28 (`sidebar-peek-pin`): 58px icon rail that previews full labels in a
//! zero-reflow z-indexed `Peek` overlay or locks open inline with spring `Pin` push layout.

use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use crate::blocks::sidebar::variants::{icon_toggle_btn, mini_metric, pill_btn};
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon, IconKind, SidebarSide,
    build_sidebar_resize_handle, resolve_sidebar_resize,
};
use eayui_core::{
    BorderSides, CursorStyle, NodeId, UiArena, div, text, text_medium, text_mono, text_no_wrap,
    text_semibold,
};

const NAV_ITEMS: [(IconKind, &str, &str, &str); 6] = [
    (
        IconKind::Home,
        "Overview",
        "G H",
        "Live service status, deploy velocity, and active alerts.",
    ),
    (
        IconKind::Inbox,
        "Inbox",
        "G I",
        "6 unread engineering reviews and automated checks.",
    ),
    (
        IconKind::Code,
        "Repositories",
        "G R",
        "Pure-Rust workspace crates and WGSL shader modules.",
    ),
    (
        IconKind::Terminal,
        "Build Logs",
        "G B",
        "Incremental WASM release outputs and timing traces.",
    ),
    (
        IconKind::Database,
        "Storage",
        "G D",
        "Snapshots, replica health, and query latencies.",
    ),
    (
        IconKind::Settings,
        "Preferences",
        "G S",
        "Keybindings, theme tokens, and GPU frame pacing.",
    ),
];

impl DocsApp {
    /// Block #28: `sidebar-peek-pin` — Collapsed 58px icon rail with z-indexed Peek overlay & Pin lock.
    pub(crate) fn render_block_sidebar_peek_pin(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let ir = &self.blocks.ir;
        let preview_w = self.block_preview_width(arena, 28, max_w);
        let active = ir.pp_item % NAV_ITEMS.len();
        // On narrow viewports, treat Pinned as Peek overlay so workspace remains readable.
        let mode = if ir.pp_mode == 2 && preview_w < 540.0 {
            1
        } else {
            ir.pp_mode % 3
        };
        let is_peeking = mode == 1;
        let is_pinned = mode == 2;

        let build_nav_list = |arena: &mut UiArena, expanded: bool, show_pin_hdr: bool| {
            let mut kids = Vec::with_capacity(NAV_ITEMS.len() + 1);
            let hdr_row = if expanded {
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .px(6.0)
                    .pb(10.0)
                    .children([
                        div()
                            .row()
                            .items_center()
                            .gap(8.0)
                            .children([
                                Icon::new(IconKind::Compass)
                                    .size(16.0)
                                    .color(c.accent)
                                    .build(arena, t),
                                text_semibold(arena, "Vortex IDE", c.text, 13.0),
                            ])
                            .build(arena),
                        icon_toggle_btn(
                            arena,
                            t,
                            if show_pin_hdr {
                                if is_pinned {
                                    IconKind::Lock
                                } else {
                                    IconKind::Pin
                                }
                            } else {
                                IconKind::Pin
                            },
                            crate::Msg::Block(crate::BlockMsg::Misc(
                                crate::block_msg::MiscBlockMsg::IrPpTogglePin,
                            )),
                        ),
                    ])
                    .build(arena)
            } else {
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_center()
                    .pb(10.0)
                    .child(
                        div()
                            .row()
                            .w(34.0)
                            .h(34.0)
                            .items_center()
                            .justify_center()
                            .rounded(t.radius.md)
                            .hover_bg(c.hover)
                            .cursor(CursorStyle::Pointer)
                            .on_click(crate::Msg::from(
                                crate::block_msg::MiscBlockMsg::IrPpTogglePeek,
                            ))
                            .child(
                                Icon::new(IconKind::Compass)
                                    .size(16.0)
                                    .color(c.accent)
                                    .build(arena, t),
                            )
                            .build(arena),
                    )
                    .build(arena)
            };
            kids.push(hdr_row);

            for (i, &(ic, lbl, chord, _)) in NAV_ITEMS.iter().enumerate() {
                let is_act = i == active;
                let mut inner = vec![
                    Icon::new(ic)
                        .size(14.5)
                        .color(if is_act { c.accent } else { c.text_muted })
                        .build(arena, t),
                ];
                if expanded {
                    let txt = if is_act {
                        text_medium(arena, lbl, c.text, 12.5)
                    } else {
                        text(arena, lbl, c.text_secondary, 12.5)
                    };
                    inner.push(
                        div()
                            .row()
                            .grow(1.0)
                            .min_w(0.0)
                            .items_center()
                            .justify_between()
                            .children([
                                text_no_wrap(arena, txt),
                                text_mono(arena, chord, c.text_muted, 9.5),
                            ])
                            .build(arena),
                    );
                }
                let mut row = div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_center()
                    .gap(9.0)
                    .px(if expanded { 9.0 } else { 0.0 })
                    .py(8.0)
                    .rounded(t.radius.md)
                    .hover_bg(c.hover)
                    .cursor(CursorStyle::Pointer)
                    .on_click(crate::Msg::from(
                        crate::block_msg::MiscBlockMsg::IrPpItemBase((i as u64) as usize),
                    ))
                    .children(inner);
                if expanded {
                    row = row.justify_start();
                }
                if is_act {
                    row = row.bg(c.elevated).border(1.0, c.border);
                }
                kids.push(row.build(arena));
            }
            kids
        };

        // Inline rail smoothly animates between 58px (Collapsed / Peeking) and resizable Pinned width
        let rs = resolve_sidebar_resize(
            arena,
            0x4952_5050_512E,
            232.0,
            188.0,
            320.0,
            SidebarSide::Left,
            None,
        );
        let pin_t = arena
            .animate_spring(0x4952_5050_0001, if is_pinned { 1.0 } else { 0.0 })
            .clamp(0.0, 1.0);
        let smooth_pin_w = if rs.dragging {
            rs.width
        } else {
            arena.animate_spring(0x4952_5050_0003, rs.width)
        };
        let inline_w = 58.0 + (smooth_pin_w - 58.0) * pin_t;
        let show_inline_labels = pin_t > 0.35;
        let mut inline_kids = build_nav_list(arena, show_inline_labels, is_pinned);
        if is_pinned && pin_t > 0.85 {
            inline_kids.push(build_sidebar_resize_handle(
                arena,
                t,
                SidebarSide::Left,
                eayui_core::Action::from_id(rs.action),
                rs.dragging,
            ));
        }
        let inline_rail = div()
            .col()
            .w(inline_w)
            .min_w(inline_w)
            .max_w(inline_w)
            .shrink_0()
            .clip()
            .p(10.0)
            .gap(3.0)
            .bg(c.surface)
            .border_sides(BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border))
            .children(inline_kids)
            .build(arena);

        let (_, act_name, act_chord, act_desc) = NAV_ITEMS[active];
        let mode_pills: Vec<NodeId> = ["Collapsed", "Peek", "Pinned"]
            .iter()
            .enumerate()
            .map(|(i, &lbl)| {
                pill_btn(
                    arena,
                    t,
                    lbl,
                    mode == i,
                    crate::Msg::Block(crate::BlockMsg::Misc(
                        crate::block_msg::MiscBlockMsg::IrPpModeBase((i as u64) as usize),
                    )),
                )
            })
            .collect();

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
                        text_semibold(arena, act_name, c.text, 13.5),
                        Badge::new(match mode {
                            1 => "Peeking · Overlay",
                            2 => "Pinned · 232px",
                            _ => "Icon Rail · 58px",
                        })
                        .tone(if mode == 2 {
                            BadgeTone::Success
                        } else {
                            BadgeTone::Accent
                        })
                        .build(arena, t),
                    ])
                    .build(arena),
                div()
                    .row()
                    .wrap()
                    .gap(4.0)
                    .children(mode_pills)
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
                text(arena, act_desc, c.text_muted, 12.5),
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .gap(10.0)
                    .children([
                        mini_metric(
                            arena,
                            t,
                            "Layout Shift",
                            if is_pinned { "Spring Push" } else { "0 px" },
                            if is_peeking {
                                "Floating z-index(20)"
                            } else {
                                "Stationary canvas"
                            },
                        ),
                        mini_metric(
                            arena,
                            t,
                            "Rail Width",
                            if is_pinned { "232 px" } else { "58 px" },
                            if is_peeking {
                                "Overlay 232 px"
                            } else {
                                "Inline rail"
                            },
                        ),
                        mini_metric(arena, t, "Shortcut", act_chord, act_name),
                    ])
                    .build(arena),
                div()
                    .row()
                    .wrap()
                    .gap(8.0)
                    .children([
                        Button::new(if is_peeking {
                            "Dismiss Peek"
                        } else {
                            "Peek Labels"
                        })
                        .leading_icon(IconKind::PanelLeft)
                        .variant(ButtonVariant::Outline)
                        .size(ControlSize::Sm)
                        .on_click(crate::Msg::from(
                            crate::block_msg::MiscBlockMsg::IrPpTogglePeek,
                        ))
                        .build(arena, t),
                        Button::new(if is_pinned { "Unpin Rail" } else { "Pin Open" })
                            .leading_icon(if is_pinned {
                                IconKind::Unlock
                            } else {
                                IconKind::Pin
                            })
                            .variant(ButtonVariant::Primary)
                            .size(ControlSize::Sm)
                            .on_click(crate::Msg::from(
                                crate::block_msg::MiscBlockMsg::IrPpTogglePin,
                            ))
                            .build(arena, t),
                    ])
                    .build(arena),
            ])
            .build(arena);

        let base_row = div()
            .row()
            .w_full()
            .min_h(420.0)
            .children([
                inline_rail,
                div()
                    .col()
                    .grow(1.0)
                    .min_w(0.0)
                    .children([main_hdr, main_body])
                    .build(arena),
            ])
            .build(arena);

        let peek_t = arena
            .animate_spring(0x4952_5050_0002, if is_peeking { 1.0 } else { 0.0 })
            .clamp(0.0, 1.0);
        let mut layers = vec![base_row];
        if peek_t > 0.01 {
            let scrim = div()
                .absolute()
                .inset_all(0.0)
                .z_index(10)
                .bg(c.canvas.with_alpha(0.55 * peek_t))
                .cursor(CursorStyle::Pointer)
                .on_click(crate::Msg::from(
                    crate::block_msg::MiscBlockMsg::IrPpTogglePeek,
                ))
                .build(arena);
            let slide_x = -232.0 * (1.0 - peek_t);
            let peek_panel = div()
                .absolute()
                .inset(Some(0.0), None, Some(0.0), Some(slide_x))
                .z_index(20)
                .w(232.0)
                .h_full()
                .opacity(peek_t)
                .p(10.0)
                .gap(3.0)
                .bg(c.surface)
                .border_sides(BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border_strong))
                .shadow_lg()
                .children(build_nav_list(arena, true, true))
                .build(arena);
            layers.extend([scrim, peek_panel]);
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
                index: 28,
                slug: "sidebar-peek-pin",
                title: "Peek & Pin Icon-Rail Sidebar",
                description: "Collapsed 58px icon rail with zero-reflow z-indexed Peek overlay and spring Pin lock.",
                code: "",
            },
            order,
            preview_w,
            max_w,
            shell,
        )
    }
}
