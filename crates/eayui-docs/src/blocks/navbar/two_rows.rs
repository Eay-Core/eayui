//! `Navbar -> Two rows` (`indices 220..=224`).

use super::links::{labels, nav_links};
use super::{
    ROUTES, bar, brand, flag, hairline, icon_btn, key, link, page_stub, pick, set, toggle,
};
use crate::DocsApp;
use eayui_components::{Button, ButtonVariant, ControlSize, Icon, IconKind, NavIndicator, ui};
use eayui_core::{CursorStyle, EayTheme, NodeId, UiArena, text_no_wrap};

/// Renders Two-rows navbar `index` at preview width `w`.
pub(super) fn render(app: &DocsApp, arena: &mut UiArena, index: usize, w: f32) -> NodeId {
    let t = &app.theme;
    let compact = w < 640.0;
    let kids = match index {
        220 => category_chips(arena, t, index),
        221 => settings_header(arena, t, index, compact),
        222 => stacked(arena, t, index, compact),
        223 => promo(arena, t, index, compact),
        _ => sub_nav(arena, t, index, compact),
    };
    ui!(arena, t =>
        Column(
            w_full,
            rounded: t.radius.lg,
            border: (1.0, t.colors.border),
            bg: t.colors.canvas,
            clip,
            children: [..kids],
        )
    )
}

fn category_chips(arena: &mut UiArena, t: &EayTheme, index: usize) -> Vec<NodeId> {
    const CHIPS: [(&str, u32); 8] = [
        ("All", 248),
        ("Design", 42),
        ("Engineering", 67),
        ("Marketing", 31),
        ("Sales", 28),
        ("Support", 19),
        ("Finance", 14),
        ("Remote", 47),
    ];
    let c = &t.colors;
    let active = pick(arena, index, 0, CHIPS.len(), 0);
    let header = ui!(arena, t =>
        Column(
            w_full,
            bg: c.surface,
            border_sides: hairline(t),
            children: [
                Row(
                    w_full,
                    px: 16.0,
                    pt: 12.0,
                    pb: 8.0,
                    child: Row(
                        w_full,
                        items_center,
                        justify_between,
                        gap: 12.0,
                        children: [
                            brand(arena, t, "Hireloop", IconKind::Briefcase),
                            Row(
                                items_center,
                                gap: 8.0,
                                grow: 1.0,
                                justify_center,
                                children: [
                                    Row(
                                        items_center,
                                        gap: 8.0,
                                        grow: 1.0,
                                        max_w: 420.0,
                                        px: 12.0,
                                        py: 7.0,
                                        rounded: t.radius.full,
                                        bg: c.canvas,
                                        border: (1.0, c.border),
                                        children: [
                                            Icon(IconKind::Search, size: 14.0, color: c.text_muted),
                                            Text(
                                                "Search roles, teams or cities",
                                                color: c.text_muted,
                                                size: 12.5,
                                                no_wrap,
                                            ),
                                        ],
                                    ),
                                    Row(
                                        px: 6.0,
                                        rounded: 4.0,
                                        border: (1.0, c.border),
                                        child: Text(
                                            "/",
                                            color: c.text_muted,
                                            size: 10.5,
                                            family: Mono,
                                        ),
                                    ),
                                ],
                            ),
                            Button(
                                "Post a job",
                                size: ControlSize::Sm,
                                variant: ButtonVariant::Primary,
                            ),
                        ],
                    ),
                ),
                Row(
                    w_full,
                    gap: 6.0,
                    px: 16.0,
                    pb: 10.0,
                    scroll_x: key(index, 30),
                    children: [
                        for (i, (label, count)) in CHIPS.iter().enumerate() {
                            let on = i == active;
                            Row(
                                items_center,
                                shrink_0,
                                gap: 6.0,
                                px: 12.0,
                                py: 5.0,
                                rounded: t.radius.full,
                                bg: if on { c.accent } else { c.surface },
                                border: (1.0, if on { c.accent } else { c.border }),
                                hover_bg: if on { c.accent_hover } else { c.hover },
                                cursor: CursorStyle::Pointer,
                                on_click: set(index, 0, i),
                                children: [
                                    Text(
                                        *label,
                                        color: if on { c.on_accent } else { c.text },
                                        size: 12.5,
                                        weight: Medium,
                                        no_wrap,
                                    ),
                                    Text(
                                        count.to_string(),
                                        color: if on { c.on_accent } else { c.text_muted },
                                        size: 10.5,
                                        family: Mono,
                                    ),
                                ],
                            )
                        }
                    ],
                ),
            ],
        )
    );
    let label = format!("{} open roles · {}", CHIPS[active].1, CHIPS[active].0);
    let cap = ui!(arena, t =>
        Row(
            px: 20.0,
            pt: 14.0,
            child: Text(&label, color: c.text_muted, size: 12.0, no_wrap),
        )
    );
    vec![header, cap, page_stub(arena, t, 120.0)]
}

fn settings_header(arena: &mut UiArena, t: &EayTheme, index: usize, compact: bool) -> Vec<NodeId> {
    const TABS: [&str; 5] = ["General", "Members", "Billing", "Security", "Integrations"];
    let c = &t.colors;
    let tabs = if compact { &TABS[..3] } else { &TABS[..] };
    let active = pick(arena, index, 0, tabs.len(), 0);
    // Slot 1: live "email digest" value; slot 2: last saved value. Dirty = they differ.
    let digest = flag(arena, index, 1, true);
    let saved = pick(arena, index, 2, 2, 1) == 1;
    let dirty = digest != saved;
    let header = ui!(arena, t =>
        Column(
            w_full,
            bg: c.surface,
            border_sides: hairline(t),
            children: [
                Row(
                    w_full,
                    px: 16.0,
                    pt: 12.0,
                    pb: 6.0,
                    bg: if dirty { c.warning.with_alpha(0.08) } else { c.surface },
                    child: Row(
                        w_full,
                        items_center,
                        justify_between,
                        gap: 12.0,
                        children: [
                            Row(
                                items_center,
                                gap: 10.0,
                                children: [
                                    brand(arena, t, "Ledgerly", IconKind::Settings),
                                    Text("/", color: c.border_strong, size: 16.0),
                                    Text(
                                        "Workspace settings",
                                        color: c.text,
                                        size: 13.5,
                                        weight: SemiBold,
                                        no_wrap,
                                    ),
                                ],
                            ),
                            if dirty {
                                // Discard flips the live value back; Save stores it. Either makes them equal.
                                Row(
                                    items_center,
                                    gap: 8.0,
                                    children: [
                                        Container(w: 7.0, h: 7.0, rounded: 99.0, bg: c.warning),
                                        Text(
                                            "Unsaved changes",
                                            color: c.text_muted,
                                            size: 12.0,
                                            no_wrap,
                                        ),
                                        Row(
                                            px: 10.0,
                                            py: 5.0,
                                            rounded: t.radius.sm,
                                            border: (1.0, c.border),
                                            hover_bg: c.hover,
                                            cursor: CursorStyle::Pointer,
                                            on_click: toggle(index, 1),
                                            child: Text(
                                                "Discard",
                                                color: c.text,
                                                size: 12.5,
                                                weight: Medium,
                                            ),
                                        ),
                                        Row(
                                            px: 12.0,
                                            py: 5.0,
                                            rounded: t.radius.sm,
                                            bg: c.accent,
                                            hover_bg: c.accent_hover,
                                            cursor: CursorStyle::Pointer,
                                            on_click: set(index, 2, usize::from(digest)),
                                            child: Text(
                                                "Save",
                                                color: c.on_accent,
                                                size: 12.5,
                                                weight: Medium,
                                            ),
                                        ),
                                    ],
                                )
                            } else {
                                Row(
                                    items_center,
                                    gap: 6.0,
                                    children: [
                                        Icon(IconKind::Check, size: 13.0, color: c.success),
                                        Text(
                                            "All changes saved",
                                            color: c.text_muted,
                                            size: 12.0,
                                            no_wrap,
                                        ),
                                    ],
                                )
                            }
                        ],
                    ),
                ),
                Row(
                    w_full,
                    px: 4.0,
                    child: nav_links(arena, t, index, labels(tabs), active, NavIndicator::Tab),
                ),
            ],
        )
    );

    // The setting that makes the header dirty.
    let knob_x = arena.animate_spring(key(index, 22), if digest { 16.0 } else { 2.0 });
    let body = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            child: Row(
                w_full,
                items_center,
                justify_between,
                p: 14.0,
                rounded: t.radius.md,
                border: (1.0, c.border),
                bg: c.surface,
                cursor: CursorStyle::Pointer,
                on_click: toggle(index, 1),
                children: [
                    Column(
                        gap: 2.0,
                        children: [
                            Text("Weekly email digest", color: c.text, size: 13.0, weight: Medium),
                            Text(
                                "Toggle it to see the unsaved-changes bar",
                                color: c.text_muted,
                                size: 12.0,
                                no_wrap,
                            ),
                        ],
                    ),
                    Container(
                        w: 34.0,
                        h: 20.0,
                        shrink_0,
                        rounded: 99.0,
                        bg: if digest { c.accent } else { c.border_strong },
                        child: Container(
                            absolute,
                            inset: (Some(2.0), None, None, Some(knob_x)),
                            w: 16.0,
                            h: 16.0,
                            rounded: 99.0,
                            bg: c.surface,
                        ),
                    ),
                ],
            ),
        )
    );
    vec![header, body, page_stub(arena, t, 90.0)]
}

fn stacked(arena: &mut UiArena, t: &EayTheme, index: usize, compact: bool) -> Vec<NodeId> {
    const LOCALES: [&str; 3] = ["EN", "DE", "JA"];
    let c = &t.colors;
    let locale = pick(arena, index, 1, LOCALES.len(), 0);
    let active = pick(arena, index, 0, 4, 0);
    let util = ui!(arena, t =>
        Row(
            w_full,
            px: 16.0,
            py: 6.0,
            bg: c.elevated,
            child: Row(
                w_full,
                items_center,
                justify_between,
                gap: 12.0,
                children: [
                    Row(
                        items_center,
                        gap: 16.0,
                        children: [
                            Row(
                                items_center,
                                gap: 5.0,
                                cursor: CursorStyle::Pointer,
                                on_click: set(index, 1, (locale + 1) % LOCALES.len()),
                                children: [
                                    Icon(IconKind::Globe, size: 12.0, color: c.text_muted),
                                    Text(
                                        LOCALES[locale],
                                        color: c.text_secondary,
                                        size: 11.0,
                                        family: Mono,
                                    ),
                                ],
                            ),
                            Text("Support", color: c.text_muted, size: 11.5, no_wrap),
                            if !compact {
                                Text("+1 555 0142", color: c.text_muted, size: 11.5, no_wrap)
                            }
                        ],
                    ),
                    Row(
                        items_center,
                        gap: 6.0,
                        children: [
                            Container(w: 6.0, h: 6.0, rounded: 99.0, bg: c.success),
                            Text("All systems normal", color: c.text_muted, size: 11.5, no_wrap),
                        ],
                    ),
                ],
            ),
        )
    );
    let nav = ui!(arena, t =>
        Row(
            items_center,
            gap: 2.0,
            children: [
                for (i, l) in ROUTES[..if compact { 3 } else { 4 }].iter().enumerate() {
                    link(arena, t, l, i == active, set(index, 0, i))
                }
            ],
        )
    );
    let b = brand(arena, t, "Harbor", IconKind::Shield);
    let go = ui!(arena, t =>
        Button("Get a quote", size: ControlSize::Sm, variant: ButtonVariant::Primary)
    );
    let main = bar(arena, t, vec![b, nav, go]);
    vec![util, main, page_stub(arena, t, 140.0)]
}

fn promo(arena: &mut UiArena, t: &EayTheme, index: usize, compact: bool) -> Vec<NodeId> {
    const CODE: &str = "FIRSTLIGHT";
    let c = &t.colors;
    let dismissed = flag(arena, index, 1, false);
    let copied = pick(arena, index, 2, 2, 0) == 1;
    let active = pick(arena, index, 0, 4, 0);
    let mut kids = Vec::with_capacity(3);

    if dismissed {
        kids.push(ui!(arena, t =>
            Row(
                w_full,
                justify_center,
                py: 6.0,
                bg: c.elevated,
                cursor: CursorStyle::Pointer,
                on_click: toggle(index, 1),
                child: Text("Show promo again", color: c.accent, size: 12.0, weight: Medium),
            )
        ));
    } else {
        let copy_it = set(index, 2, 1);
        arena.copy_on_action(copy_it.id(), CODE);
        kids.push(ui!(arena, t =>
            Row(
                w_full,
                items_center,
                justify_between,
                px: 12.0,
                py: 6.0,
                bg_linear: (90.0, c.accent, c.info),
                children: [
                    Container(w: 22.0),
                    Row(
                        items_center,
                        gap: 8.0,
                        children: [
                            Icon(IconKind::Gift, size: 13.0, color: c.on_accent),
                            if !compact {
                                Text(
                                    "20% off your first order with",
                                    color: c.on_accent,
                                    size: 12.5,
                                    weight: Medium,
                                    no_wrap,
                                )
                            }
                            Row(
                                px: 8.0,
                                py: 2.0,
                                rounded: 4.0,
                                border: (1.0, c.on_accent.with_alpha(0.5)),
                                child: Text(CODE, color: c.on_accent, size: 11.5, family: Mono),
                            ),
                            Row(
                                items_center,
                                gap: 4.0,
                                px: 8.0,
                                py: 2.0,
                                rounded: 4.0,
                                bg: c.on_accent.with_alpha(0.15),
                                cursor: CursorStyle::Pointer,
                                on_click: copy_it,
                                children: [
                                    Icon(
                                        if copied { IconKind::Check } else { IconKind::Copy },
                                        size: 12.0,
                                        color: c.on_accent,
                                    ),
                                    Text(
                                        if copied { "Copied" } else { "Copy" },
                                        color: c.on_accent,
                                        size: 12.0,
                                        weight: Medium,
                                    ),
                                ],
                            ),
                        ],
                    ),
                    Row(
                        p: 4.0,
                        rounded: 4.0,
                        cursor: CursorStyle::Pointer,
                        on_click: toggle(index, 1),
                        child: Icon(IconKind::Close, size: 13.0, color: c.on_accent),
                    ),
                ],
            )
        ));
    }
    let nav = ui!(arena, t =>
        Row(
            items_center,
            gap: 2.0,
            children: [
                for (i, l) in ["New in", "Women", "Men", "Home"][..if compact { 2 } else { 4 }]
                    .iter()
                    .enumerate() {
                    link(arena, t, l, i == active, set(index, 0, i))
                }
            ],
        )
    );
    let b = brand(arena, t, "Marlow", IconKind::Store);
    let right = ui!(arena, t =>
        Row(
            items_center,
            gap: 2.0,
            children: [
                icon_btn(arena, t, IconKind::Search, None),
                icon_btn(arena, t, IconKind::Heart, None),
                icon_btn(arena, t, IconKind::ShoppingCart, None),
            ],
        )
    );
    kids.push(bar(arena, t, vec![b, nav, right]));
    kids.push(page_stub(arena, t, 140.0));
    kids
}

fn sub_nav(arena: &mut UiArena, t: &EayTheme, index: usize, compact: bool) -> Vec<NodeId> {
    const SECTIONS: [(&str, [&str; 4]); 4] = [
        (
            "Platform",
            ["Overview", "Runtime", "Storage", "Edge network"],
        ),
        (
            "Developers",
            ["Guides", "API reference", "SDKs", "Changelog"],
        ),
        (
            "Customers",
            ["Stories", "Case studies", "Partners", "Events"],
        ),
        ("Company", ["About", "Careers", "Press", "Contact"]),
    ];
    let c = &t.colors;
    let sec = pick(arena, index, 0, SECTIONS.len(), 0);
    let page = pick(arena, index, 1, 4, 0);
    let nav = ui!(arena, t =>
        Row(
            items_center,
            gap: 2.0,
            children: [
                for (i, (l, _)) in SECTIONS[..if compact { 3 } else { 4 }].iter().enumerate() {
                    link(arena, t, l, i == sec, set(index, 0, i))
                }
            ],
        )
    );
    let b = brand(arena, t, "Northbeam", IconKind::Activity);
    let go = ui!(arena, t =>
        Button("Sign up", size: ControlSize::Sm, variant: ButtonVariant::Primary)
    );
    let row1 = bar(arena, t, vec![b, nav, go]);
    let row2 = ui!(arena, t =>
        Row(
            w_full,
            items_center,
            gap: 8.0,
            px: 16.0,
            py: 6.0,
            bg: c.canvas,
            border_sides: hairline(t),
            children: [
                Text(SECTIONS[sec].0, color: c.text, size: 12.5, weight: SemiBold, no_wrap),
                Icon(IconKind::ChevronRight, size: 12.0, color: c.text_muted),
                Row(
                    items_center,
                    gap: 2.0,
                    scroll_x: key(index, 30),
                    children: [
                        for (i, p) in SECTIONS[sec].1.iter().enumerate() {
                            let on = i == page;
                            let lbl = if on { ui!(arena, t =>
                                Text(*p, color: c.accent, size: 12.5, weight: Medium)
                            ) } else { ui!(arena, t => Text(*p, color: c.text_muted, size: 12.5)) };
                            Row(
                                shrink_0,
                                px: 8.0,
                                py: 4.0,
                                rounded: t.radius.sm,
                                bg: if on { c.accent_subtle } else { c.canvas.with_alpha(0.0) },
                                hover_bg: c.hover,
                                cursor: CursorStyle::Pointer,
                                on_click: set(index, 1, i),
                                child: text_no_wrap(arena, lbl),
                            )
                        }
                    ],
                ),
            ],
        )
    );
    vec![row1, row2, page_stub(arena, t, 140.0)]
}
