//! Navigation & chrome showcase blocks #40–#44:
//! - `Navbar`: `navbar-saas` (#40), `navbar-floating` (#41)
//! - `Banner`: `banner-announcement` (#42), `banner-cookie` (#43)
//! - `Footer`: `footer-minimal` (#44)

use super::{act_tab, act_toggle, is_on, sc_pill, tab};
use crate::DocsApp;
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon,
    IconKind, Switch, ui,
};
use eayui_core::{BorderSides, CursorStyle, LiquidGlass, NodeId, UiArena, text_no_wrap};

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
        let route = tab(arena, 40) % 4;
        let unread = is_on(arena, 40, 0);

        const ROUTES: [&str; 4] = ["Overview", "Deployments", "Analytics", "Settings"];

        let body = ui!(arena, t =>
            Column(
                w_full,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                clip,
                children: [
                    Row(
                        wrap,
                        w_full,
                        items_center,
                        justify_between,
                        gap: 10.0,
                        px: 16.0,
                        py: 10.0,
                        bg: c.surface,
                        border_sides: BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border),
                        children: [
                            Row(
                                items_center,
                                gap: 12.0,
                                children: [
                                    Row(
                                        items_center,
                                        gap: 6.0,
                                        children: [
                                            Icon(IconKind::Zap, size: 15.0, color: c.accent),
                                            Text(
                                                "Orbit",
                                                color: c.text,
                                                size: 13.5,
                                                weight: SemiBold,
                                            ),
                                        ],
                                    ),
                                    Row(
                                        wrap,
                                        gap: 2.0,
                                        children: [
                                            for (i, &lbl) in ROUTES.iter().enumerate() {
                                                let act = i == route;
                                                let act_t = arena.animate_spring(
                                                    0xA40_0000 + i as u64,
                                                    if act { 1.0 } else { 0.0 },
                                                );
                                                let txt = if act {
                                                    ui!(arena, t =>
                                                        Text(
                                                            lbl,
                                                            color: c.text,
                                                            size: 12.5,
                                                            weight: SemiBold,
                                                        )
                                                    )
                                                } else {
                                                    ui!(arena, t =>
                                                        Text(
                                                            lbl,
                                                            color: c.text_muted.lerp(c.text, act_t),
                                                            size: 12.5,
                                                        )
                                                    )
                                                };
                                                Row(
                                                    px: 10.0,
                                                    py: 6.0,
                                                    rounded: t.radius.sm,
                                                    hover_bg: c.hover,
                                                    cursor: CursorStyle::Pointer,
                                                    on_click: act_tab(40, i),
                                                    border_sides: BorderSides::only(
                                                        0.0,
                                                        0.0,
                                                        (2.0 * act_t).max(0.0),
                                                        0.0,
                                                        c.accent.with_alpha(act_t),
                                                    ),
                                                    child: text_no_wrap(arena, txt),
                                                )
                                            }
                                        ],
                                    ),
                                ],
                            ),
                            Row(
                                items_center,
                                gap: 8.0,
                                children: [
                                    Row(
                                        items_center,
                                        gap: 8.0,
                                        px: 10.0,
                                        py: 5.0,
                                        rounded: t.radius.md,
                                        bg: c.canvas,
                                        border: (1.0, c.border),
                                        children: [
                                            Text("Search...", color: c.text_muted, size: 11.5),
                                            Text(
                                                "⌘K",
                                                color: c.text_muted,
                                                size: 10.0,
                                                family: Mono,
                                            ),
                                        ],
                                    ),
                                    Row(
                                        items_center,
                                        gap: 4.0,
                                        px: 8.0,
                                        py: 5.0,
                                        rounded: t.radius.sm,
                                        border: (1.0, c.border),
                                        hover_bg: c.elevated,
                                        cursor: CursorStyle::Pointer,
                                        on_click: act_toggle(40, 0),
                                        children: [
                                            Icon(
                                                IconKind::Bell,
                                                size: 13.5,
                                                color: if unread { c.accent } else { c.text_muted },
                                            ),
                                            Text(
                                                if unread { "3" } else { "0" },
                                                color: c.text_muted,
                                                size: 10.0,
                                                family: Mono,
                                            ),
                                        ],
                                    ),
                                ],
                            ),
                        ],
                    ),
                    {
                        {
                            let panel = ui!(arena, t =>
                                Column(
                                    w_full,
                                    p: 20.0,
                                    gap: 6.0,
                                    children: [
                                        Text(
                                            format!("Active Route: {}", ROUTES[route]),
                                            color: c.text,
                                            size: 14.5,
                                            weight: SemiBold,
                                        ),
                                        Text(
                                            if unread {
                                                "3 unread deployment notifications waiting — click the bell icon to mark all read."
                                            } else {
                                                "All notifications cleared."
                                            },
                                            color: c.text_muted,
                                            size: 12.5,
                                        ),
                                    ],
                                )
                            );
                            ui!(arena, t =>
                                AnimatedSwitcher(
                                    0xA40_0100,
                                    route as u64,
                                    panel,
                                    preset: AnimatePreset::SlideUp,
                                    distance: 8.0,
                                    motion: t.motion,
                                )
                            )
                        }
                    },
                ],
            )
        );

        self.sc_wrap(
            arena,
            40,
            "navbar-saas",
            "SaaS Top Navigation",
            order,
            preview_w,
            max_w,
            body,
        )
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
        let style = tab(arena, 41) % 3;

        let body = ui!(arena, t =>
            Column(
                w_full,
                items_center,
                gap: 18.0,
                p: 24.0,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                children: [
                    Row(
                        wrap,
                        items_center,
                        gap: 12.0,
                        px: 16.0,
                        py: 8.0,
                        rounded: t.radius.full,
                        bg: c.surface,
                        border: (1.0, c.border_strong),
                        if style == 1 {
                            shadow_lg,
                        } else if style == 2 { liquid_glass: LiquidGlass::REGULAR },
                        children: [
                            Text("eayui", color: c.text, size: 13.0, weight: SemiBold),
                            Row(
                                wrap,
                                gap: 2.0,
                                children: [
                                    for (i, &lbl) in ["Features", "Blocks", "Pricing", "Docs"].iter().enumerate() {
                                        Row(
                                            px: 9.0,
                                            py: 5.0,
                                            rounded: t.radius.full,
                                            hover_bg: c.hover,
                                            cursor: CursorStyle::Pointer,
                                            on_click: act_toggle(41, i as u8),
                                            child: Text(
                                                lbl,
                                                color: c.text_secondary,
                                                size: 12.0,
                                                weight: Medium,
                                                no_wrap,
                                            ),
                                        )
                                    }
                                ],
                            ),
                            Button(
                                "Sign In",
                                variant: ButtonVariant::Primary,
                                size: ControlSize::Sm,
                                on_click: act_tab(41, (style + 1) % 3),
                            ),
                        ],
                    ),
                    Row(
                        wrap,
                        gap: 6.0,
                        children: [
                            for (i, &lbl) in ["Surface", "Elevated Shadow", "Liquid Glass"]
                                .iter()
                                .enumerate()
                            {
                                sc_pill(arena, t, lbl, style == i, act_tab(41, i))
                            }
                        ],
                    ),
                ],
            )
        );

        self.sc_wrap(
            arena,
            41,
            "navbar-floating",
            "Floating Pill Navbar",
            order,
            preview_w,
            max_w,
            body,
        )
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
        let style = tab(arena, 42) % 3;
        let dismissed = is_on(arena, 42, 1);

        let active_box = arena.collapsible_box(0xA42_0001, !dismissed, |arena| {
            ui!(arena, t =>
                Row(
                    wrap,
                    w_full,
                    items_center,
                    justify_between,
                    gap: 10.0,
                    px: 16.0,
                    py: 11.0,
                    rounded: t.radius.md,
                    bg: if style == 0 { c.accent.with_alpha(0.16) } else { c.surface },
                    border: (1.0, if style == 0 { c.accent } else { c.border_strong }),
                    if style == 2 { liquid_glass: LiquidGlass::REGULAR },
                    children: [
                        Row(
                            wrap,
                            items_center,
                            gap: 8.0,
                            children: [
                                Badge("v0.18.0", tone: BadgeTone::Accent),
                                Text(
                                    "28 alphabetical block categories are now live in pure Rust.",
                                    color: c.text,
                                    size: 12.5,
                                    weight: Medium,
                                ),
                            ],
                        ),
                        Row(
                            items_center,
                            gap: 6.0,
                            children: [
                                Button(
                                    "Read Changelog",
                                    variant: ButtonVariant::Outline,
                                    size: ControlSize::Sm,
                                    on_click: act_tab(42, (style + 1) % 3),
                                ),
                                Row(
                                    p: 5.0,
                                    rounded: t.radius.sm,
                                    hover_bg: c.hover,
                                    cursor: CursorStyle::Pointer,
                                    on_click: act_toggle(42, 1),
                                    child: Icon(IconKind::Close, size: 13.0, color: c.text_muted),
                                ),
                            ],
                        ),
                    ],
                )
            )
        });
        let restored_box = arena.collapsible_box(0xA42_0002, dismissed, |arena| {
            ui!(arena, t =>
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    p: 14.0,
                    rounded: t.radius.md,
                    bg: c.surface,
                    border: (1.0, c.border),
                    children: [
                        Text("Announcement banner dismissed.", color: c.text_muted, size: 12.5),
                        Button(
                            "Restore Banner",
                            variant: ButtonVariant::Outline,
                            size: ControlSize::Sm,
                            on_click: act_toggle(42, 1),
                        ),
                    ],
                )
            )
        });

        let body = ui!(arena, t =>
            Column(
                w_full,
                gap: 14.0,
                p: 20.0,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                children: [
                    Column(w_full, children: [..active_box.into_iter().chain(restored_box)]),
                    Row(
                        wrap,
                        gap: 6.0,
                        children: [
                            for (i, &lbl) in ["Accent", "Surface", "Liquid Glass"].iter().enumerate() {
                                sc_pill(arena, t, lbl, style == i, act_tab(42, i))
                            }
                        ],
                    ),
                ],
            )
        );

        self.sc_wrap(
            arena,
            42,
            "banner-announcement",
            "Release Announcement Banner",
            order,
            preview_w,
            max_w,
            body,
        )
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
        let analytics = is_on(arena, 43, 0);
        let marketing = is_on(arena, 43, 1);
        let saved = is_on(arena, 43, 2);

        let body = ui!(arena, t =>
            Column(
                w_full,
                gap: 12.0,
                p: 20.0,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                children: [
                    Row(
                        w_full,
                        justify_between,
                        items_center,
                        children: [
                            Text(
                                "Privacy & Telemetry Preferences",
                                color: c.text,
                                size: 15.0,
                                weight: SemiBold,
                            ),
                            Badge(
                                if saved { "Preferences Saved" } else { "Action Needed" },
                                tone: if saved { BadgeTone::Success } else { BadgeTone::Neutral },
                            ),
                        ],
                    ),
                    Switch(
                        "Performance Analytics",
                        analytics,
                        description: "Measure anonymous GPU frame times and WASM boot speed.",
                        card: true,
                        full_width: true,
                        on_click: act_toggle(43, 0),
                    ),
                    Switch(
                        "Release Announcements",
                        marketing,
                        description: "Show subtle in-app banners for major eayui updates.",
                        card: true,
                        full_width: true,
                        on_click: act_toggle(43, 1),
                    ),
                    Row(
                        wrap,
                        justify_between,
                        items_center,
                        gap: 8.0,
                        pt: 4.0,
                        children: [
                            Text(
                                "Essential storage stays enabled for theme & layout state.",
                                color: c.text_muted,
                                size: 11.5,
                            ),
                            Button(
                                if saved { "Update Consent" } else { "Save Preferences" },
                                variant: ButtonVariant::Primary,
                                size: ControlSize::Sm,
                                on_click: act_toggle(43, 2),
                            ),
                        ],
                    ),
                ],
            )
        );

        self.sc_wrap(
            arena,
            43,
            "banner-cookie",
            "Cookie & Consent Bar",
            order,
            preview_w,
            max_w,
            body,
        )
    }
}
