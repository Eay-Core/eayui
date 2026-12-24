//! Interactive renderers for `Sidebar -> Headers and sections` (`indices 69..=70`).

use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use crate::blocks::navbar::{ask, asked, flag, pick, put, set, toggle};
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon, IconKind, SidebarSide,
    build_sidebar_resize_handle, resolve_sidebar_resize, ui,
};
use eayui_core::{BorderSides, CursorStyle, NodeId, UiArena};

impl DocsApp {
    /// #69 `sidebar-section-badges` — Live unread counter badges cleared on click.
    pub(crate) fn render_block_sidebar_section_badges(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        // Opening a channel also reads it; `read` has one bit per channel.
        if let Some(i) = asked(arena, 69, 2, 5) {
            put(arena, 69, 0, i);
            let read = pick(arena, 69, 1, 32, 0);
            put(arena, 69, 1, read | (1 << i));
        }
        let current = pick(arena, 69, 0, 5, 0);
        let read = pick(arena, 69, 1, 32, 0);
        let mut counts = [12_u8, 4, 3, 7, 2];
        for (i, n) in counts.iter_mut().enumerate() {
            if read & (1 << i) != 0 {
                *n = 0;
            }
        }
        let preview_w = self.block_preview_width(arena, 69, max_w);
        let compact = preview_w < 540.0;

        const CHANNELS: [(&str, IconKind); 5] = [
            ("Inbox", IconKind::Inbox),
            ("Code Reviews", IconKind::Code),
            ("Runtime Alerts", IconKind::Bell),
            ("Support Queue", IconKind::MessageSquare),
            ("Release Notes", IconKind::Rocket),
        ];

        let total_unread: u16 = counts.iter().map(|&n| u16::from(n)).sum();

        let cur = CHANNELS[current.min(CHANNELS.len() - 1)].0;

        let body = ui!(arena, t =>
            Container(
                if compact { col } else { row },
                w_full,
                min_h: 320.0,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                clip,
                children: [
                    Column(
                        w: if compact { preview_w - 2.0 } else { 252.0 },
                        shrink_0,
                        p: 12.0,
                        gap: 8.0,
                        bg: c.surface,
                        border_sides: if compact {
                            BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border)
                        } else {
                            BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border)
                        },
                        children: [
                            Row(
                                w_full,
                                justify_between,
                                items_center,
                                pb: 6.0,
                                border_sides: BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border),
                                children: [
                                    Text(
                                        "Activity Feed",
                                        color: c.text,
                                        size: 13.0,
                                        weight: SemiBold,
                                    ),
                                    Badge(
                                        format!("{total_unread} unread"),
                                        tone: if total_unread == 0 {
                                            BadgeTone::Success
                                        } else {
                                            BadgeTone::Accent
                                        },
                                    ),
                                ],
                            ),
                            Column(
                                w_full,
                                gap: 3.0,
                                children: [
                                    for (i, &(name, ic)) in CHANNELS.iter().enumerate() {
                                        let active = current == i;
                                        let cnt = counts[i];
                                        Row(
                                            w_full,
                                            items_center,
                                            justify_between,
                                            px: 9.0,
                                            py: 7.5,
                                            rounded: t.radius.sm,
                                            bg: if active {
                                                c.elevated
                                            } else {
                                                c.canvas.with_alpha(0.0)
                                            },
                                            hover_bg: c.hover,
                                            cursor: CursorStyle::Pointer,
                                            on_click: ask(69, 2, i),
                                            children: [
                                                Row(
                                                    items_center,
                                                    gap: 8.0,
                                                    children: [
                                                        Icon(
                                                            ic,
                                                            size: 13.0,
                                                            color: if active {
                                                                c.accent
                                                            } else {
                                                                c.text_muted
                                                            },
                                                        ),
                                                        Text(
                                                            name,
                                                            color: if active { c.text } else { c.text_muted },
                                                            size: 12.0,
                                                            weight: Medium,
                                                            no_wrap,
                                                        ),
                                                    ],
                                                ),
                                                if cnt > 0 {
                                                    Badge(
                                                        format!("{cnt}"),
                                                        tone: if i == 2 {
                                                            BadgeTone::Warning
                                                        } else {
                                                            BadgeTone::Accent
                                                        },
                                                    )
                                                } else {
                                                    Icon(
                                                        IconKind::CheckCheck,
                                                        size: 12.0,
                                                        color: c.text_muted,
                                                    )
                                                }
                                            ],
                                        )
                                    }
                                ],
                            ),
                        ],
                    ),
                    Column(
                        grow: 1.0,
                        min_w: 0.0,
                        p: 20.0,
                        gap: 12.0,
                        children: [
                            Text(cur, color: c.text, size: 16.0, weight: SemiBold),
                            Text(
                                "Click any channel in the sidebar to mark its unread counter as read, or clear/restore every section badge below.",
                                color: c.text_muted,
                                size: 12.5,
                            ),
                            Row(
                                wrap,
                                gap: 8.0,
                                children: [
                                    Button(
                                        "Mark All Read",
                                        variant: ButtonVariant::Primary,
                                        size: ControlSize::Sm,
                                        on_click: set(69, 1, 0b1_1111),
                                    ),
                                    Button(
                                        "Restore Sample Badges",
                                        variant: ButtonVariant::Outline,
                                        size: ControlSize::Sm,
                                        on_click: set(69, 1, 0),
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
                index: 69,
                slug: "sidebar-section-badges",
                title: "Live Counter & Section Badges Sidebar",
            },
            order,
            preview_w,
            max_w,
            body,
        )
    }

    /// #70 `sidebar-sticky-cta` — Branded header, nav links & pinned bottom quota/upgrade card.
    pub(crate) fn render_block_sidebar_sticky_cta(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let current = pick(arena, 70, 0, 5, 0);
        let promo = flag(arena, 70, 1, true);
        let upgraded = flag(arena, 70, 2, false);
        let preview_w = self.block_preview_width(arena, 70, max_w);
        let compact = preview_w < 540.0;

        const ROUTES: [(&str, IconKind); 5] = [
            ("Overview", IconKind::Home),
            ("Deployments", IconKind::Rocket),
            ("GPU Metrics", IconKind::Activity),
            ("Team Seats", IconKind::Group),
            ("Settings", IconKind::Settings),
        ];

        let fill_ratio = arena
            .animate_spring(0x4853_5343_0001, if upgraded { 0.28 } else { 0.82 })
            .clamp(0.02, 0.98);

        let sc_rs = resolve_sidebar_resize(
            arena,
            0x4853_5343_512E,
            252.0,
            196.0,
            340.0,
            SidebarSide::Left,
            None,
        );

        let cur = ROUTES[current.min(ROUTES.len() - 1)].0;

        let body = ui!(arena, t =>
            Container(
                if compact { col } else { row },
                w_full,
                min_h: 360.0,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                clip,
                children: [
                    Column(
                        w: if compact { preview_w - 2.0 } else { sc_rs.width },
                        shrink_0,
                        clip,
                        p: 12.0,
                        gap: 14.0,
                        justify_between,
                        bg: c.surface,
                        border_sides: if compact {
                            BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border)
                        } else {
                            BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border)
                        },
                        children: [
                            Column(
                                w_full,
                                gap: 8.0,
                                children: [
                                    Row(
                                        w_full,
                                        items_center,
                                        justify_between,
                                        pb: 8.0,
                                        border_sides: BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border),
                                        children: [
                                            Row(
                                                items_center,
                                                gap: 7.0,
                                                children: [
                                                    Icon(
                                                        IconKind::Sparkles,
                                                        size: 15.0,
                                                        color: c.accent,
                                                    ),
                                                    Text(
                                                        "eayui cloud",
                                                        color: c.text,
                                                        size: 13.5,
                                                        weight: SemiBold,
                                                    ),
                                                ],
                                            ),
                                            Badge(
                                                if upgraded { "Pro" } else { "Free" },
                                                tone: if upgraded {
                                                    BadgeTone::Success
                                                } else {
                                                    BadgeTone::Neutral
                                                },
                                            ),
                                        ],
                                    ),
                                    Column(
                                        w_full,
                                        gap: 2.0,
                                        children: [
                                            for (i, &(name, ic)) in ROUTES.iter().enumerate() {
                                                let active = current == i;
                                                Row(
                                                    w_full,
                                                    items_center,
                                                    gap: 8.0,
                                                    px: 9.0,
                                                    py: 7.0,
                                                    rounded: t.radius.sm,
                                                    bg: if active {
                                                        c.elevated
                                                    } else {
                                                        c.canvas.with_alpha(0.0)
                                                    },
                                                    hover_bg: c.hover,
                                                    cursor: CursorStyle::Pointer,
                                                    on_click: set(70, 0, i),
                                                    children: [
                                                        Icon(
                                                            ic,
                                                            size: 13.0,
                                                            color: if active {
                                                                c.accent
                                                            } else {
                                                                c.text_muted
                                                            },
                                                        ),
                                                        Text(
                                                            name,
                                                            color: if active { c.text } else { c.text_muted },
                                                            size: 12.0,
                                                            weight: Medium,
                                                            no_wrap,
                                                        ),
                                                    ],
                                                )
                                            }
                                        ],
                                    ),
                                ],
                            ),
                            Column(
                                w_full,
                                gap: 6.0,
                                children: [
                                    if let Some(card) =
                                        arena.collapsible_box(0x4853_5343_0002, promo, |arena| {
                                            ui!(arena, t =>
                                                Column(
                                                    w_full,
                                                    gap: 8.0,
                                                    p: 12.0,
                                                    rounded: t.radius.md,
                                                    bg: c.elevated,
                                                    border: (1.0, c.border_strong),
                                                    children: [
                                                        Row(
                                                            w_full,
                                                            justify_between,
                                                            items_center,
                                                            children: [
                                                                Text(
                                                                    if upgraded {
                                                                        "Pro Active"
                                                                    } else {
                                                                        "82% Build Quota"
                                                                    },
                                                                    color: c.text,
                                                                    size: 12.0,
                                                                    weight: SemiBold,
                                                                ),
                                                                Row(
                                                                    p: 2.0,
                                                                    rounded: 4.0,
                                                                    hover_bg: c.hover,
                                                                    cursor: CursorStyle::Pointer,
                                                                    on_click: toggle(70, 1),
                                                                    child: Icon(
                                                                        IconKind::Close,
                                                                        size: 11.0,
                                                                        color: c.text_muted,
                                                                    ),
                                                                ),
                                                            ],
                                                        ),
                                                        Row(
                                                            w_full,
                                                            h: 5.0,
                                                            rounded: t.radius.full,
                                                            bg: c.canvas,
                                                            children: [
                                                                Container(
                                                                    grow: fill_ratio,
                                                                    basis: 0.0,
                                                                    h: 5.0,
                                                                    rounded: t.radius.full,
                                                                    bg: c.accent,
                                                                ),
                                                                Container(
                                                                    grow: 1.0 - fill_ratio,
                                                                    basis: 0.0,
                                                                    h: 5.0,
                                                                ),
                                                            ],
                                                        ),
                                                        Button(
                                                            if upgraded {
                                                                "Manage Pro Plan"
                                                            } else {
                                                                "Upgrade to Pro"
                                                            },
                                                            variant: if upgraded {
                                                                ButtonVariant::Outline
                                                            } else {
                                                                ButtonVariant::Primary
                                                            },
                                                            size: ControlSize::Sm,
                                                            full_width: true,
                                                            on_click: toggle(70, 2),
                                                        ),
                                                    ],
                                                )
                                            )
                                        })
                                    {
                                        card
                                    }
                                    if !promo {
                                        Button(
                                            "Restore Quota Card",
                                            variant: ButtonVariant::Ghost,
                                            size: ControlSize::Sm,
                                            full_width: true,
                                            on_click: toggle(70, 1),
                                        )
                                    }
                                ],
                            ),
                            if !compact {
                                build_sidebar_resize_handle(
                                    arena,
                                    t,
                                    SidebarSide::Left,
                                    eayui_core::Action::from_id(sc_rs.action),
                                    sc_rs.dragging,
                                )
                            }
                        ],
                    ),
                    Column(
                        grow: 1.0,
                        min_w: 0.0,
                        p: 20.0,
                        gap: 10.0,
                        children: [
                            Text(cur, color: c.text, size: 16.0, weight: SemiBold),
                            Text(
                                "The bottom quota and upgrade CTA stays pinned to the foot of the sidebar via Flexbox justify_between and can be dismissed or upgraded live.",
                                color: c.text_muted,
                                size: 12.5,
                            ),
                        ],
                    ),
                ],
            )
        );

        self.block_frame(
            arena,
            BlockMeta {
                index: 70,
                slug: "sidebar-sticky-cta",
                title: "Branded Header & Pinned Upgrade Card",
            },
            order,
            preview_w,
            max_w,
            body,
        )
    }
}
