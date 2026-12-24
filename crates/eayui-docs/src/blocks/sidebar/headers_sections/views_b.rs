//! Interactive renderers for `Sidebar -> Headers and sections` (`indices 69..=70`).

use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use crate::blocks::navbar::{ask, asked, flag, pick, put, set, toggle};
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon, IconKind, SidebarSide,
    build_sidebar_resize_handle, resolve_sidebar_resize,
};
use eayui_core::{
    BorderSides, CursorStyle, NodeId, UiArena, div, text, text_medium, text_no_wrap, text_semibold,
};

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
        let rows: Vec<NodeId> = CHANNELS
            .iter()
            .enumerate()
            .map(|(i, &(name, ic))| {
                let active = current == i;
                let cnt = counts[i];
                let lbl = text_medium(
                    arena,
                    name,
                    if active { c.text } else { c.text_muted },
                    12.0,
                );
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .px(9.0)
                    .py(7.5)
                    .rounded(t.radius.sm)
                    .bg(if active {
                        c.elevated
                    } else {
                        c.canvas.with_alpha(0.0)
                    })
                    .hover_bg(c.hover)
                    .cursor(CursorStyle::Pointer)
                    .on_click(ask(69, 2, i))
                    .children([
                        div()
                            .row()
                            .items_center()
                            .gap(8.0)
                            .children([
                                Icon::new(ic)
                                    .size(13.0)
                                    .color(if active { c.accent } else { c.text_muted })
                                    .build(arena, t),
                                text_no_wrap(arena, lbl),
                            ])
                            .build(arena),
                        if cnt > 0 {
                            Badge::new(format!("{cnt}"))
                                .tone(if i == 2 {
                                    BadgeTone::Warning
                                } else {
                                    BadgeTone::Accent
                                })
                                .build(arena, t)
                        } else {
                            Icon::new(IconKind::CheckCheck)
                                .size(12.0)
                                .color(c.text_muted)
                                .build(arena, t)
                        },
                    ])
                    .build(arena)
            })
            .collect();

        let sidebar = div()
            .col()
            .w(if compact { preview_w - 2.0 } else { 252.0 })
            .shrink_0()
            .p(12.0)
            .gap(8.0)
            .bg(c.surface)
            .border_sides(if compact {
                BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border)
            } else {
                BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border)
            })
            .children([
                div()
                    .row()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .pb(6.0)
                    .border_sides(BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border))
                    .children([
                        text_semibold(arena, "Activity Feed", c.text, 13.0),
                        Badge::new(format!("{total_unread} unread"))
                            .tone(if total_unread == 0 {
                                BadgeTone::Success
                            } else {
                                BadgeTone::Accent
                            })
                            .build(arena, t),
                    ])
                    .build(arena),
                div().col().w_full().gap(3.0).children(rows).build(arena),
            ])
            .build(arena);

        let cur = CHANNELS[current.min(CHANNELS.len() - 1)].0;
        let canvas = div()
            .col()
            .grow(1.0)
            .min_w(0.0)
            .p(20.0)
            .gap(12.0)
            .children([
                text_semibold(arena, cur, c.text, 16.0),
                text(
                    arena,
                    "Click any channel in the sidebar to mark its unread counter as read, or clear/restore every section badge below.",
                    c.text_muted,
                    12.5,
                ),
                div()
                    .row()
                    .wrap()
                    .gap(8.0)
                    .children([
                        Button::new("Mark All Read")
                            .variant(ButtonVariant::Primary)
                            .size(ControlSize::Sm)
                            .on_click(set(69, 1, 0b1_1111))
                            .build(arena, t),
                        Button::new("Restore Sample Badges")
                            .variant(ButtonVariant::Outline)
                            .size(ControlSize::Sm)
                            .on_click(set(69, 1, 0))
                            .build(arena, t),
                    ])
                    .build(arena),
            ])
            .build(arena);

        let body = if compact { div().col() } else { div().row() }
            .w_full()
            .min_h(320.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .clip()
            .children([sidebar, canvas])
            .build(arena);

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

        let nav_rows: Vec<NodeId> = ROUTES
            .iter()
            .enumerate()
            .map(|(i, &(name, ic))| {
                let active = current == i;
                let lbl = text_medium(
                    arena,
                    name,
                    if active { c.text } else { c.text_muted },
                    12.0,
                );
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .gap(8.0)
                    .px(9.0)
                    .py(7.0)
                    .rounded(t.radius.sm)
                    .bg(if active {
                        c.elevated
                    } else {
                        c.canvas.with_alpha(0.0)
                    })
                    .hover_bg(c.hover)
                    .cursor(CursorStyle::Pointer)
                    .on_click(set(70, 0, i))
                    .children([
                        Icon::new(ic)
                            .size(13.0)
                            .color(if active { c.accent } else { c.text_muted })
                            .build(arena, t),
                        text_no_wrap(arena, lbl),
                    ])
                    .build(arena)
            })
            .collect();

        let top_part = div()
            .col()
            .w_full()
            .gap(8.0)
            .children([
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .pb(8.0)
                    .border_sides(BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border))
                    .children([
                        div()
                            .row()
                            .items_center()
                            .gap(7.0)
                            .children([
                                Icon::new(IconKind::Sparkles)
                                    .size(15.0)
                                    .color(c.accent)
                                    .build(arena, t),
                                text_semibold(arena, "eayui cloud", c.text, 13.5),
                            ])
                            .build(arena),
                        Badge::new(if upgraded { "Pro" } else { "Free" })
                            .tone(if upgraded {
                                BadgeTone::Success
                            } else {
                                BadgeTone::Neutral
                            })
                            .build(arena, t),
                    ])
                    .build(arena),
                div()
                    .col()
                    .w_full()
                    .gap(2.0)
                    .children(nav_rows)
                    .build(arena),
            ])
            .build(arena);

        let fill_ratio = arena
            .animate_spring(0x4853_5343_0001, if upgraded { 0.28 } else { 0.82 })
            .clamp(0.02, 0.98);
        let mut foot_kids: Vec<NodeId> = Vec::with_capacity(2);
        if let Some(card) = arena.collapsible_box(0x4853_5343_0002, promo, |arena| {
            div()
                .col()
                .w_full()
                .gap(8.0)
                .p(12.0)
                .rounded(t.radius.md)
                .bg(c.elevated)
                .border(1.0, c.border_strong)
                .children([
                    div()
                        .row()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .children([
                            text_semibold(
                                arena,
                                if upgraded {
                                    "Pro Active"
                                } else {
                                    "82% Build Quota"
                                },
                                c.text,
                                12.0,
                            ),
                            div()
                                .row()
                                .p(2.0)
                                .rounded(4.0)
                                .hover_bg(c.hover)
                                .cursor(CursorStyle::Pointer)
                                .on_click(toggle(70, 1))
                                .child(
                                    Icon::new(IconKind::Close)
                                        .size(11.0)
                                        .color(c.text_muted)
                                        .build(arena, t),
                                )
                                .build(arena),
                        ])
                        .build(arena),
                    div()
                        .row()
                        .w_full()
                        .h(5.0)
                        .rounded(t.radius.full)
                        .bg(c.canvas)
                        .children([
                            div()
                                .grow(fill_ratio)
                                .basis(0.0)
                                .h(5.0)
                                .rounded(t.radius.full)
                                .bg(c.accent)
                                .build(arena),
                            div().grow(1.0 - fill_ratio).basis(0.0).h(5.0).build(arena),
                        ])
                        .build(arena),
                    Button::new(if upgraded {
                        "Manage Pro Plan"
                    } else {
                        "Upgrade to Pro"
                    })
                    .variant(if upgraded {
                        ButtonVariant::Outline
                    } else {
                        ButtonVariant::Primary
                    })
                    .size(ControlSize::Sm)
                    .full_width(true)
                    .on_click(toggle(70, 2))
                    .build(arena, t),
                ])
                .build(arena)
        }) {
            foot_kids.push(card);
        }
        if !promo {
            foot_kids.push(
                Button::new("Restore Quota Card")
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm)
                    .full_width(true)
                    .on_click(toggle(70, 1))
                    .build(arena, t),
            );
        }
        let promo = div()
            .col()
            .w_full()
            .gap(6.0)
            .children(foot_kids)
            .build(arena);

        let sc_rs = resolve_sidebar_resize(
            arena,
            0x4853_5343_512E,
            252.0,
            196.0,
            340.0,
            SidebarSide::Left,
            None,
        );
        let mut sb_kids = vec![top_part, promo];
        if !compact {
            sb_kids.push(build_sidebar_resize_handle(
                arena,
                t,
                SidebarSide::Left,
                eayui_core::Action::from_id(sc_rs.action),
                sc_rs.dragging,
            ));
        }

        let sidebar = div()
            .col()
            .w(if compact {
                preview_w - 2.0
            } else {
                sc_rs.width
            })
            .shrink_0()
            .clip()
            .p(12.0)
            .gap(14.0)
            .justify_between()
            .bg(c.surface)
            .border_sides(if compact {
                BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border)
            } else {
                BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border)
            })
            .children(sb_kids)
            .build(arena);

        let cur = ROUTES[current.min(ROUTES.len() - 1)].0;
        let canvas = div()
            .col()
            .grow(1.0)
            .min_w(0.0)
            .p(20.0)
            .gap(10.0)
            .children([
                text_semibold(arena, cur, c.text, 16.0),
                text(
                    arena,
                    "The bottom quota and upgrade CTA stays pinned to the foot of the sidebar via Flexbox justify_between and can be dismissed or upgraded live.",
                    c.text_muted,
                    12.5,
                ),
            ])
            .build(arena);

        let body = if compact { div().col() } else { div().row() }
            .w_full()
            .min_h(360.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .clip()
            .children([sidebar, canvas])
            .build(arena);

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
