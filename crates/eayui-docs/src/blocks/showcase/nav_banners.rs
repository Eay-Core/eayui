//! Navigation & chrome showcase blocks #40–#44:
//! - `Navbar`: `navbar-saas` (#40), `navbar-floating` (#41)
//! - `Banner`: `banner-announcement` (#42), `banner-cookie` (#43)
//! - `Footer`: `footer-minimal` (#44)

use super::{act_tab, act_toggle, sc_pill, sc_switch_row};
use crate::DocsApp;
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon,
    IconKind,
};
use eayui_core::{
    BorderSides, CursorStyle, LiquidGlass, NodeId, UiArena, div, text, text_medium, text_mono,
    text_no_wrap, text_semibold,
};

impl DocsApp {
    /// #40 `navbar-saas` — SaaS top navigation bar with active underline, search trigger & bell toggle.
    pub(super) fn render_sc_navbar_saas(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 40, max_w);
        let route = self.blocks.sc.tab(40) % 4;
        let unread = self.blocks.sc.is_on(40, 0);

        const ROUTES: [&str; 4] = ["Overview", "Deployments", "Analytics", "Settings"];
        let nav_links: Vec<NodeId> = ROUTES
            .iter()
            .enumerate()
            .map(|(i, &lbl)| {
                let act = i == route;
                let act_t = arena.animate_spring(0xA40_0000 + i as u64, if act { 1.0 } else { 0.0 });
                let txt = if act {
                    text_semibold(arena, lbl, c.text, 12.5)
                } else {
                    text(arena, lbl, c.text_muted.lerp(c.text, act_t), 12.5)
                };
                div()
                    .row()
                    .px(10.0)
                    .py(6.0)
                    .rounded(t.radius.sm)
                    .hover_bg(c.hover)
                    .cursor(CursorStyle::Pointer)
                    .on_click(act_tab(40, i))
                    .border_sides(BorderSides::only(
                        0.0,
                        0.0,
                        (2.0 * act_t).max(0.0),
                        0.0,
                        c.accent.with_alpha(act_t),
                    ))
                    .child(text_no_wrap(arena, txt))
                    .build(arena)
            })
            .collect();

        let bar = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(10.0)
            .px(16.0)
            .py(10.0)
            .bg(c.surface)
            .border_sides(BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border))
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(12.0)
                    .children([
                        div()
                            .row()
                            .items_center()
                            .gap(6.0)
                            .children([
                                Icon::new(IconKind::Zap).size(15.0).color(c.accent).build(arena, t),
                                text_semibold(arena, "Orbit", c.text, 13.5),
                            ])
                            .build(arena),
                        div().row().wrap().gap(2.0).children(nav_links).build(arena),
                    ])
                    .build(arena),
                div()
                    .row()
                    .items_center()
                    .gap(8.0)
                    .children([
                        div()
                            .row()
                            .items_center()
                            .gap(8.0)
                            .px(10.0)
                            .py(5.0)
                            .rounded(t.radius.md)
                            .bg(c.canvas)
                            .border(1.0, c.border)
                            .children([
                                text(arena, "Search...", c.text_muted, 11.5),
                                text_mono(arena, "⌘K", c.text_muted, 10.0),
                            ])
                            .build(arena),
                        div()
                            .row()
                            .items_center()
                            .gap(4.0)
                            .px(8.0)
                            .py(5.0)
                            .rounded(t.radius.sm)
                            .border(1.0, c.border)
                            .hover_bg(c.elevated)
                            .cursor(CursorStyle::Pointer)
                            .on_click(act_toggle(40, 0))
                            .children([
                                Icon::new(IconKind::Bell)
                                    .size(13.5)
                                    .color(if unread { c.accent } else { c.text_muted })
                                    .build(arena, t),
                                text_mono(arena, if unread { "3" } else { "0" }, c.text_muted, 10.0),
                            ])
                            .build(arena),
                    ])
                    .build(arena),
            ])
            .build(arena);

        let body = div()
            .col()
            .w_full()
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .clip()
            .children([
                bar,
                {
                    let panel = div()
                        .col()
                        .w_full()
                        .p(20.0)
                        .gap(6.0)
                        .children([
                            text_semibold(arena, format!("Active Route: {}", ROUTES[route]), c.text, 14.5),
                            text(
                                arena,
                                if unread {
                                    "3 unread deployment notifications waiting — click the bell icon to mark all read."
                                } else {
                                    "All notifications cleared."
                                },
                                c.text_muted,
                                12.5,
                            ),
                        ])
                        .build(arena);
                    AnimatedSwitcher::new(0xA40_0100, route as u64, panel)
                        .preset(AnimatePreset::SlideUp)
                        .distance(8.0)
                        .motion(t.motion)
                        .build(arena)
                },
            ])
            .build(arena);

        self.sc_wrap(arena, 40, "navbar-saas", "SaaS Top Navigation", order, preview_w, max_w, body)
    }

    /// #41 `navbar-floating` — Detached centered pill navbar switching Solid / Elevated / Liquid Glass.
    pub(super) fn render_sc_navbar_floating(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 41, max_w);
        let style = self.blocks.sc.tab(41) % 3;

        let links: Vec<NodeId> = ["Features", "Blocks", "Pricing", "Docs"]
            .iter()
            .enumerate()
            .map(|(i, &lbl)| {
                let lbl_n = text_medium(arena, lbl, c.text_secondary, 12.0);
                div()
                    .row()
                    .px(9.0)
                    .py(5.0)
                    .rounded(t.radius.full)
                    .hover_bg(c.hover)
                    .cursor(CursorStyle::Pointer)
                    .on_click(act_toggle(41, i as u8))
                    .child(text_no_wrap(arena, lbl_n))
                    .build(arena)
            })
            .collect();

        let mut pill = div()
            .row()
            .wrap()
            .items_center()
            .gap(12.0)
            .px(16.0)
            .py(8.0)
            .rounded(t.radius.full)
            .bg(c.surface)
            .border(1.0, c.border_strong)
            .children([
                text_semibold(arena, "eayui", c.text, 13.0),
                div().row().wrap().gap(2.0).children(links).build(arena),
                Button::new("Sign In")
                    .variant(ButtonVariant::Primary)
                    .size(ControlSize::Sm)
                    .on_click(act_tab(41, (style + 1) % 3))
                    .build(arena, t),
            ]);
        if style == 1 {
            pill = pill.shadow_lg();
        } else if style == 2 {
            pill = pill.liquid_glass(LiquidGlass::REGULAR);
        }

        let style_pills: Vec<NodeId> = ["Surface", "Elevated Shadow", "Liquid Glass"]
            .iter()
            .enumerate()
            .map(|(i, &lbl)| sc_pill(arena, t, lbl, style == i, act_tab(41, i)))
            .collect();

        let body = div()
            .col()
            .w_full()
            .items_center()
            .gap(18.0)
            .p(24.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                pill.build(arena),
                div().row().wrap().gap(6.0).children(style_pills).build(arena),
            ])
            .build(arena);

        self.sc_wrap(arena, 41, "navbar-floating", "Floating Pill Navbar", order, preview_w, max_w, body)
    }

    /// #42 `banner-announcement` — Dismissible release banner with 4 visual styles.
    pub(super) fn render_sc_banner_announcement(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 42, max_w);
        let style = self.blocks.sc.tab(42) % 3;
        let dismissed = self.blocks.sc.is_on(42, 1);

        let pills: Vec<NodeId> = ["Accent", "Surface", "Liquid Glass"]
            .iter()
            .enumerate()
            .map(|(i, &lbl)| sc_pill(arena, t, lbl, style == i, act_tab(42, i)))
            .collect();

        let active_box = arena.collapsible_box(0xA42_0001, !dismissed, |arena| {
            let mut active_b = div()
                .row()
                .wrap()
                .w_full()
                .items_center()
                .justify_between()
                .gap(10.0)
                .px(16.0)
                .py(11.0)
                .rounded(t.radius.md)
                .bg(if style == 0 { c.accent.with_alpha(0.16) } else { c.surface })
                .border(1.0, if style == 0 { c.accent } else { c.border_strong })
                .children([
                    div()
                        .row()
                        .wrap()
                        .items_center()
                        .gap(8.0)
                        .children([
                            Badge::new("v0.18.0").tone(BadgeTone::Accent).build(arena, t),
                            text_medium(arena, "28 alphabetical block categories are now live in pure Rust.", c.text, 12.5),
                        ])
                        .build(arena),
                    div()
                        .row()
                        .items_center()
                        .gap(6.0)
                        .children([
                            Button::new("Read Changelog")
                                .variant(ButtonVariant::Outline)
                                .size(ControlSize::Sm)
                                .on_click(act_tab(42, (style + 1) % 3))
                                .build(arena, t),
                            div()
                                .row()
                                .p(5.0)
                                .rounded(t.radius.sm)
                                .hover_bg(c.hover)
                                .cursor(CursorStyle::Pointer)
                                .on_click(act_toggle(42, 1))
                                .child(Icon::new(IconKind::Close).size(13.0).color(c.text_muted).build(arena, t))
                                .build(arena),
                        ])
                        .build(arena),
                ]);
            if style == 2 {
                active_b = active_b.liquid_glass(LiquidGlass::REGULAR);
            }
            active_b.build(arena)
        });
        let restored_box = arena.collapsible_box(0xA42_0002, dismissed, |arena| {
            div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .p(14.0)
                .rounded(t.radius.md)
                .bg(c.surface)
                .border(1.0, c.border)
                .children([
                    text(arena, "Announcement banner dismissed.", c.text_muted, 12.5),
                    Button::new("Restore Banner")
                        .variant(ButtonVariant::Outline)
                        .size(ControlSize::Sm)
                        .on_click(act_toggle(42, 1))
                        .build(arena, t),
                ])
                .build(arena)
        });
        let banner = div()
            .col()
            .w_full()
            .children(active_box.into_iter().chain(restored_box))
            .build(arena);

        let body = div()
            .col()
            .w_full()
            .gap(14.0)
            .p(20.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                banner,
                div().row().wrap().gap(6.0).children(pills).build(arena),
            ])
            .build(arena);

        self.sc_wrap(arena, 42, "banner-announcement", "Release Announcement Banner", order, preview_w, max_w, body)
    }

    /// #43 `banner-cookie` — Privacy & cookie consent bar with toggleable categories.
    pub(super) fn render_sc_banner_cookie(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 43, max_w);
        let analytics = self.blocks.sc.is_on(43, 0);
        let marketing = self.blocks.sc.is_on(43, 1);
        let saved = self.blocks.sc.is_on(43, 2);

        let body = div()
            .col()
            .w_full()
            .gap(12.0)
            .p(20.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                div()
                    .row()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .children([
                        text_semibold(arena, "Privacy & Telemetry Preferences", c.text, 15.0),
                        Badge::new(if saved { "Preferences Saved" } else { "Action Needed" })
                            .tone(if saved { BadgeTone::Success } else { BadgeTone::Neutral })
                            .build(arena, t),
                    ])
                    .build(arena),
                sc_switch_row(
                    arena,
                    t,
                    "Performance Analytics",
                    "Measure anonymous GPU frame times and WASM boot speed.",
                    analytics,
                    act_toggle(43, 0),
                ),
                sc_switch_row(
                    arena,
                    t,
                    "Release Announcements",
                    "Show subtle in-app banners for major eayui updates.",
                    marketing,
                    act_toggle(43, 1),
                ),
                div()
                    .row()
                    .wrap()
                    .justify_between()
                    .items_center()
                    .gap(8.0)
                    .pt(4.0)
                    .children([
                        text(arena, "Essential storage stays enabled for theme & layout state.", c.text_muted, 11.5),
                        Button::new(if saved { "Update Consent" } else { "Save Preferences" })
                            .variant(ButtonVariant::Primary)
                            .size(ControlSize::Sm)
                            .on_click(act_toggle(43, 2))
                            .build(arena, t),
                    ])
                    .build(arena),
            ])
            .build(arena);

        self.sc_wrap(arena, 43, "banner-cookie", "Cookie & Consent Bar", order, preview_w, max_w, body)
    }

    /// #44 `footer-minimal` — Minimal centered footer with live status indicator & locale switcher.
    pub(super) fn render_sc_footer_minimal(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 44, max_w);
        let locale = self.blocks.sc.tab(44) % 3;

        let links: Vec<NodeId> = ["Docs", "Components", "Blocks", "Changelog", "GitHub", "Security"]
            .iter()
            .map(|&lbl| text_medium(arena, lbl, c.text_secondary, 12.0))
            .collect();

        let locales: Vec<NodeId> = ["EN", "ID", "JP"]
            .iter()
            .enumerate()
            .map(|(i, &lbl)| sc_pill(arena, t, lbl, locale == i, act_tab(44, i)))
            .collect();

        let body = div()
            .col()
            .w_full()
            .items_center()
            .gap(16.0)
            .p(24.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(8.0)
                    .children([
                        text_semibold(arena, "eayui", c.text, 14.5),
                        Badge::new("All GPU Systems Operational").tone(BadgeTone::Success).build(arena, t),
                    ])
                    .build(arena),
                div().row().wrap().justify_center().gap(16.0).children(links).build(arena),
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .gap(10.0)
                    .pt(12.0)
                    .border_sides(BorderSides::only(1.0, 0.0, 0.0, 0.0, c.border))
                    .children([
                        text(arena, "© 2026 Eay-Core. MIT / Apache-2.0.", c.text_muted, 11.5),
                        div().row().gap(4.0).children(locales).build(arena),
                    ])
                    .build(arena),
            ])
            .build(arena);

        self.sc_wrap(arena, 44, "footer-minimal", "Minimal Centered Footer", order, preview_w, max_w, body)
    }
}
