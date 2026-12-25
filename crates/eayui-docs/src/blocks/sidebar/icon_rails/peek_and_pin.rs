//! Block #28 (`sidebar-peek-pin`): 58px icon rail that previews full labels in a
//! zero-reflow z-indexed `Peek` overlay or locks open inline with spring `Pin` push layout.

use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use crate::blocks::navbar::{ask, asked, pick, put, set};
use crate::blocks::sidebar::variants::{icon_toggle_btn, mini_metric, pill_btn};
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon, IconKind, SidebarSide,
    build_sidebar_resize_handle, resolve_sidebar_resize, ui,
};
use eayui_core::{BorderSides, CursorStyle, NodeId, UiArena, text_no_wrap};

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
        // A choice in the peeked rail closes it again.
        if let Some(page) = asked(arena, 28, 2, 6) {
            put(arena, 28, 1, page);
            if pick(arena, 28, 0, 3, 1) == 1 {
                put(arena, 28, 0, 0);
            }
        }
        // 0 is collapsed, 1 peeking, 2 pinned.
        let rail = pick(arena, 28, 0, 3, 1);
        let page = pick(arena, 28, 1, 6, 0);
        let preview_w = self.block_preview_width(arena, 28, max_w);
        let active = page % NAV_ITEMS.len();
        // On narrow viewports, treat Pinned as Peek overlay so workspace remains readable.
        let mode = if rail == 2 && preview_w < 540.0 {
            1
        } else {
            rail % 3
        };
        let is_peeking = mode == 1;
        let is_pinned = mode == 2;

        let build_nav_list = |arena: &mut UiArena, expanded: bool, show_pin_hdr: bool| {
            let mut kids = Vec::with_capacity(NAV_ITEMS.len() + 1);
            let hdr_row = if expanded {
                ui!(arena, t =>
                    Row(
                        w_full,
                        items_center,
                        justify_between,
                        px: 6.0,
                        pb: 10.0,
                        children: [
                            Row(
                                items_center,
                                gap: 8.0,
                                children: [
                                    Icon(IconKind::Compass, size: 16.0, color: c.accent),
                                    Text("Vortex IDE", color: c.text, size: 13.0, weight: SemiBold),
                                ],
                            ),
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
                                set(28, 0, if rail == 2 { 0 } else { 2 }),
                            ),
                        ],
                    )
                )
            } else {
                ui!(arena, t =>
                    Row(
                        w_full,
                        items_center,
                        justify_center,
                        pb: 10.0,
                        child: Row(
                            w: 34.0,
                            h: 34.0,
                            items_center,
                            justify_center,
                            rounded: t.radius.md,
                            hover_bg: c.hover,
                            cursor: CursorStyle::Pointer,
                            on_click: set(28, 0, usize::from(rail != 1)),
                            child: Icon(IconKind::Compass, size: 16.0, color: c.accent),
                        ),
                    )
                )
            };
            kids.push(hdr_row);

            for (i, &(ic, lbl, chord, _)) in NAV_ITEMS.iter().enumerate() {
                let is_act = i == active;
                kids.push(ui!(arena, t =>
                    Row(
                        w_full,
                        items_center,
                        justify_center,
                        gap: 9.0,
                        px: if expanded { 9.0 } else { 0.0 },
                        py: 8.0,
                        rounded: t.radius.md,
                        hover_bg: c.hover,
                        cursor: CursorStyle::Pointer,
                        on_click: ask(28, 2, i),
                        if expanded { justify_start },
                        if is_act { bg: c.elevated, border: (1.0, c.border) },
                        children: [
                            Icon(
                                ic,
                                size: 14.5,
                                color: if is_act { c.accent } else { c.text_muted },
                            ),
                            if expanded {
                                let txt = if is_act {
                                    ui!(arena, t =>
                                        Text(lbl, color: c.text, size: 12.5, weight: Medium)
                                    )
                                } else {
                                    ui!(arena, t => Text(lbl, color: c.text_secondary, size: 12.5))
                                };
                                Row(
                                    grow: 1.0,
                                    min_w: 0.0,
                                    items_center,
                                    justify_between,
                                    children: [
                                        text_no_wrap(arena, txt),
                                        Text(chord, color: c.text_muted, size: 9.5, family: Mono),
                                    ],
                                )
                            }
                        ],
                    )
                ));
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

        let (_, act_name, act_chord, act_desc) = NAV_ITEMS[active];

        let peek_t = arena
            .animate_spring(0x4952_5050_0002, if is_peeking { 1.0 } else { 0.0 })
            .clamp(0.0, 1.0);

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
                                w: inline_w,
                                min_w: inline_w,
                                max_w: inline_w,
                                shrink_0,
                                clip,
                                p: 10.0,
                                gap: 3.0,
                                bg: c.surface,
                                border_sides: BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border),
                                children: [..inline_kids],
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
                                                        act_name,
                                                        color: c.text,
                                                        size: 13.5,
                                                        weight: SemiBold,
                                                    ),
                                                    Badge(
                                                        match mode {
                                                            1 => "Peeking · Overlay",
                                                            2 => "Pinned · 232px",
                                                            _ => "Icon Rail · 58px",
                                                        },
                                                        tone: if mode == 2 {
                                                            BadgeTone::Success
                                                        } else {
                                                            BadgeTone::Accent
                                                        },
                                                    ),
                                                ],
                                            ),
                                            Row(
                                                wrap,
                                                gap: 4.0,
                                                children: [
                                                    for (i, &lbl) in ["Collapsed", "Peek", "Pinned"]
                                                        .iter()
                                                        .enumerate()
                                                    {
                                                        pill_btn(
                                                            arena,
                                                            t,
                                                            lbl,
                                                            mode == i,
                                                            set(28, 0, i),
                                                        )
                                                    }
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
                                            Text(act_desc, color: c.text_muted, size: 12.5),
                                            Row(
                                                wrap,
                                                w_full,
                                                gap: 10.0,
                                                children: [
                                                    mini_metric(
                                                        arena,
                                                        t,
                                                        "Layout Shift",
                                                        if is_pinned {
                                                            "Spring Push"
                                                        } else {
                                                            "0 px"
                                                        },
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
                                                    mini_metric(
                                                        arena, t, "Shortcut", act_chord, act_name,
                                                    ),
                                                ],
                                            ),
                                            Row(
                                                wrap,
                                                gap: 8.0,
                                                children: [
                                                    Button(
                                                        if is_peeking {
                                                            "Dismiss Peek"
                                                        } else {
                                                            "Peek Labels"
                                                        },
                                                        leading_icon: IconKind::PanelLeft,
                                                        variant: ButtonVariant::Outline,
                                                        size: ControlSize::Sm,
                                                        on_click: set(28, 0, usize::from(rail != 1)),
                                                    ),
                                                    Button(
                                                        if is_pinned {
                                                            "Unpin Rail"
                                                        } else {
                                                            "Pin Open"
                                                        },
                                                        leading_icon: if is_pinned {
                                                            IconKind::Unlock
                                                        } else {
                                                            IconKind::Pin
                                                        },
                                                        variant: ButtonVariant::Primary,
                                                        size: ControlSize::Sm,
                                                        on_click: set(28, 0, if rail == 2 { 0 } else { 2 }),
                                                    ),
                                                ],
                                            ),
                                        ],
                                    ),
                                ],
                            ),
                        ],
                    ),
                    if peek_t > 0.01 {
                        let scrim = ui!(arena, t =>
                            Container(
                                absolute,
                                inset_all: 0.0,
                                z_index: 10,
                                bg: c.canvas.with_alpha(0.55 * peek_t),
                                cursor: CursorStyle::Pointer,
                                on_click: set(28, 0, usize::from(rail != 1)),
                            )
                        );
                        let slide_x = -232.0 * (1.0 - peek_t);
                        let peek_panel = ui!(arena, t =>
                            Container(
                                absolute,
                                inset: (Some(0.0), None, Some(0.0), Some(slide_x)),
                                z_index: 20,
                                w: 232.0,
                                h_full,
                                opacity: peek_t,
                                p: 10.0,
                                gap: 3.0,
                                bg: c.surface,
                                border_sides: BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border_strong),
                                shadow_lg,
                                children: [
                                    ..build_nav_list(arena, true, true),
                                ],
                            )
                        );
                        scrim,
                        peek_panel,
                    }
                ],
            )
        );

        self.block_frame(
            arena,
            BlockMeta {
                index: 28,
                slug: "sidebar-peek-pin",
                title: "Peek & Pin Icon-Rail Sidebar",
            },
            order,
            preview_w,
            max_w,
            shell,
        )
    }
}
