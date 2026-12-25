//! `Navbar -> Mobile and drawers` (`indices 225..=228`), each inside a phone-sized frame.

use super::{brand, flag, key, page_stub, pick, set, toggle};
use crate::DocsApp;
use eayui_components::{Button, ButtonVariant, ControlSize, Icon, IconKind, ui};
use eayui_core::{BorderSides, CursorStyle, EayTheme, NodeId, UiArena};

const PHONE_W: f32 = 360.0;
const PHONE_H: f32 = 560.0;
const DRAWER_W: f32 = 284.0;

/// Renders Mobile navbar `index`; the phone frame ignores preview width.
pub(super) fn render(app: &DocsApp, arena: &mut UiArena, index: usize, _w: f32) -> NodeId {
    let t = &app.theme;
    let c = &t.colors;
    // Slot 1: menu open. Starts open so the drawer is visible on first view.
    let open = flag(arena, index, 1, true);
    let slide = arena
        .animate_spring(key(index, 20), if open { 1.0 } else { 0.0 })
        .clamp(0.0, 1.0);

    let (name, icon) = match index {
        225 => ("Kestrel", IconKind::Compass),
        226 => ("Pantry", IconKind::Package),
        227 => ("Studio Vale", IconKind::Palette),
        _ => ("Meridian", IconKind::Layers),
    };
    ui!(arena, t =>
        Column(
            w_full,
            rounded: t.radius.lg,
            border: (1.0, c.border),
            bg: c.canvas,
            clip,
            children: [
                Row(
                    w_full,
                    justify_center,
                    py: 24.0,
                    child: Column(
                        w: PHONE_W,
                        h: PHONE_H,
                        shrink_0,
                        rounded: 30.0,
                        border: (6.0, c.border_strong),
                        bg: c.canvas,
                        clip,
                        shadow_lg,
                        children: [
                            Row(
                                w_full,
                                px: 16.0,
                                pt: 18.0,
                                pb: 10.0,
                                bg: c.surface,
                                border_sides: BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border),
                                child: Row(
                                    w_full,
                                    items_center,
                                    justify_between,
                                    gap: 12.0,
                                    children: [
                                        brand(arena, t, name, icon),
                                        round_btn(arena, t, IconKind::Menu, index),
                                    ],
                                ),
                            ),
                            page_stub(arena, t, 200.0),
                            if slide > 0.01 {
                                if index != 227 {
                                    Container(
                                        absolute,
                                        inset_all: 0.0,
                                        z_index: 10,
                                        bg: c.canvas.with_alpha(0.68 * slide),
                                        cursor: CursorStyle::Pointer,
                                        on_click: toggle(index, 1),
                                    )
                                }
                                let panel = match index {
                                    225 => slide_drawer(arena, t, index, slide),
                                    226 => bottom_sheet(arena, t, index, slide),
                                    227 => fullscreen(arena, t, index, slide),
                                    _ => accordion(arena, t, index, slide),
                                };
                                panel,
                            }
                        ],
                    ),
                ),
            ],
        )
    )
}

/// 32px rounded icon button that flips the menu-open flag.
fn round_btn(arena: &mut UiArena, t: &EayTheme, icon: IconKind, index: usize) -> NodeId {
    let c = &t.colors;
    ui!(arena, t =>
        Row(
            items_center,
            justify_center,
            w: 32.0,
            h: 32.0,
            shrink_0,
            rounded: t.radius.full,
            border: (1.0, c.border),
            hover_bg: c.hover,
            cursor: CursorStyle::Pointer,
            on_click: toggle(index, 1),
            child: Icon(icon, size: 16.0, color: c.text),
        )
    )
}

/// Icon + label row; active rows get the accent wash. Clicking sets slot 0 to `i`.
fn nav_row(
    arena: &mut UiArena,
    t: &EayTheme,
    index: usize,
    i: usize,
    (label, icon): (&str, IconKind),
    active: bool,
) -> NodeId {
    let c = &t.colors;
    let col = if active { c.accent } else { c.text_secondary };
    ui!(arena, t =>
        Row(
            w_full,
            items_center,
            gap: 10.0,
            px: 10.0,
            py: 8.0,
            rounded: t.radius.sm,
            bg: if active { c.accent_subtle } else { c.surface.with_alpha(0.0) },
            hover_bg: c.hover,
            cursor: CursorStyle::Pointer,
            on_click: set(index, 0, i),
            children: [
                Icon(icon, size: 15.0, color: col),
                if active {
                    Text(label, color: c.text, size: 13.5, weight: Medium)
                } else {
                    Text(label, color: c.text_secondary, size: 13.5)
                }
            ],
        )
    )
}

/// Small uppercase section caption.
fn caption(arena: &mut UiArena, t: &EayTheme, s: &str) -> NodeId {
    ui!(arena, t =>
        Row(
            px: 10.0,
            pt: 10.0,
            pb: 4.0,
            child: Text(s, color: t.colors.text_muted, size: 11.0, weight: Medium),
        )
    )
}

/// Drawer header: brand + close button.
fn drawer_head(arena: &mut UiArena, t: &EayTheme, index: usize, name: &str) -> NodeId {
    ui!(arena, t =>
        Row(
            w_full,
            px: 6.0,
            pb: 6.0,
            child: Row(
                w_full,
                items_center,
                justify_between,
                gap: 12.0,
                children: [
                    brand(arena, t, name, IconKind::Compass),
                    round_btn(arena, t, IconKind::Close, index),
                ],
            ),
        )
    )
}

fn slide_drawer(arena: &mut UiArena, t: &EayTheme, index: usize, slide: f32) -> NodeId {
    const WORK: [(&str, IconKind); 3] = [
        ("Home", IconKind::Home),
        ("Inbox", IconKind::Inbox),
        ("Calendar", IconKind::Calendar),
    ];
    const LIB: [(&str, IconKind); 2] = [
        ("Projects", IconKind::Folder),
        ("Saved", IconKind::Bookmark),
    ];
    let c = &t.colors;
    let active = pick(arena, index, 0, WORK.len() + LIB.len(), 0);

    ui!(arena, t =>
        Column(
            absolute,
            inset: (Some(0.0), None, Some(0.0), Some(-DRAWER_W * (1.0 - slide))),
            z_index: 20,
            w: DRAWER_W,
            p: 12.0,
            pt: 18.0,
            gap: 2.0,
            bg: c.surface,
            border_sides: BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border),
            shadow_lg,
            children: [
                drawer_head(arena, t, index, "Kestrel"),
                caption(arena, t, "WORKSPACE"),
                for (i, item) in WORK.iter().enumerate() {
                    nav_row(arena, t, index, i, *item, i == active)
                }
                caption(arena, t, "LIBRARY"),
                for (j, item) in LIB.iter().enumerate() {
                    let i = WORK.len() + j;
                    nav_row(arena, t, index, i, *item, i == active)
                }
                Container(grow: 1.0),
                Row(
                    w_full,
                    items_center,
                    gap: 10.0,
                    p: 10.0,
                    rounded: t.radius.md,
                    border: (1.0, c.border),
                    children: [
                        // Account footer.
                        Container(
                            w: 32.0,
                            h: 32.0,
                            shrink_0,
                            rounded: 99.0,
                            bg_linear: (135.0, c.accent, c.info),
                        ),
                        Column(
                            grow: 1.0,
                            min_w: 0.0,
                            children: [
                                Text("Rin Okafor", color: c.text, size: 13.0, weight: Medium),
                                Text("rin@kestrel.app", color: c.text_muted, size: 11.5),
                            ],
                        ),
                        Icon(IconKind::LogOut, size: 15.0, color: c.text_muted),
                    ],
                ),
            ],
        )
    )
}

fn bottom_sheet(arena: &mut UiArena, t: &EayTheme, index: usize, slide: f32) -> NodeId {
    const QUICK: [(&str, IconKind); 3] = [
        ("New list", IconKind::Plus),
        ("Search", IconKind::Search),
        ("Deals", IconKind::Percent),
    ];
    const LINKS: [(&str, IconKind); 6] = [
        ("Home", IconKind::Home),
        ("Orders", IconKind::Package),
        ("Favourites", IconKind::Heart),
        ("Stores", IconKind::MapPin),
        ("Rewards", IconKind::Gift),
        ("Settings", IconKind::Settings),
    ];
    const SHEET_H: f32 = 360.0;
    let c = &t.colors;
    let active = pick(arena, index, 0, LINKS.len(), 0);

    ui!(arena, t =>
        Column(
            absolute,
            inset: (None, Some(0.0), Some(-SHEET_H * (1.0 - slide)), Some(0.0)),
            z_index: 20,
            h: SHEET_H,
            px: 16.0,
            pt: 10.0,
            pb: 16.0,
            gap: 12.0,
            rounded_t: 22.0,
            bg: c.surface,
            border_sides: BorderSides::only(1.0, 0.0, 0.0, 0.0, c.border),
            shadow_lg,
            children: [
                Row(
                    w_full,
                    justify_center,
                    pb: 6.0,
                    cursor: CursorStyle::Pointer,
                    on_click: toggle(index, 1),
                    child: Container(w: 40.0, h: 4.0, rounded: 2.0, bg: c.border_strong),
                ),
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    gap: 12.0,
                    children: [
                        Text("Menu", color: c.text, size: 15.0, weight: SemiBold),
                        round_btn(arena, t, IconKind::Close, index),
                    ],
                ),
                Row(
                    w_full,
                    gap: 8.0,
                    children: [
                        for (label, icon) in &QUICK {
                            Column(
                                grow: 1.0,
                                basis_0,
                                items_center,
                                gap: 6.0,
                                py: 10.0,
                                rounded: t.radius.md,
                                bg: c.accent,
                                hover_bg: c.accent_hover,
                                cursor: CursorStyle::Pointer,
                                children: [
                                    Icon(*icon, size: 16.0, color: c.on_accent),
                                    Text(
                                        *label,
                                        color: c.on_accent,
                                        size: 12.0,
                                        weight: Medium,
                                        no_wrap,
                                    ),
                                ],
                            )
                        }
                    ],
                ),
                Row(
                    wrap,
                    w_full,
                    gap: 8.0,
                    justify_between,
                    children: [
                        for (i, (label, icon)) in LINKS.iter().enumerate() {
                            let on = i == active;
                            Column(
                                w: 98.0,
                                items_center,
                                gap: 6.0,
                                py: 12.0,
                                rounded: t.radius.md,
                                border: (1.0, if on { c.accent } else { c.border }),
                                bg: if on { c.accent_subtle } else { c.surface },
                                hover_bg: c.hover,
                                cursor: CursorStyle::Pointer,
                                on_click: set(index, 0, i),
                                children: [
                                    Icon(
                                        *icon,
                                        size: 18.0,
                                        color: if on { c.accent } else { c.text_secondary },
                                    ),
                                    Text(
                                        *label,
                                        color: if on { c.text } else { c.text_muted },
                                        size: 11.5,
                                        no_wrap,
                                    ),
                                ],
                            )
                        }
                    ],
                ),
            ],
        )
    )
}

fn fullscreen(arena: &mut UiArena, t: &EayTheme, index: usize, slide: f32) -> NodeId {
    const LINKS: [&str; 5] = ["Work", "Studio", "Journal", "Shop", "Contact"];
    let c = &t.colors;
    let active = pick(arena, index, 0, LINKS.len(), 0);

    ui!(arena, t =>
        Column(
            absolute,
            inset_all: 0.0,
            z_index: 20,
            px: 20.0,
            pt: 18.0,
            pb: 20.0,
            bg: c.surface,
            opacity: slide,
            children: [
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    gap: 12.0,
                    children: [
                        brand(arena, t, "Studio Vale", IconKind::Palette),
                        round_btn(arena, t, IconKind::Close, index),
                    ],
                ),
                Container(h: 18.0),
                for (i, l) in LINKS.iter().enumerate() {
                    // Each link lands a little after the previous one.
                    let ti = (slide * 1.6 - i as f32 * 0.14).clamp(0.0, 1.0);
                    let on = i == active;
                    Row(
                        w_full,
                        items_center,
                        gap: 14.0,
                        py: 6.0,
                        opacity: ti,
                        translate: (0.0, (1.0 - ti) * 18.0),
                        cursor: CursorStyle::Pointer,
                        on_click: set(index, 0, i),
                        children: [
                            Text(format!("0{}", i + 1), color: c.text_muted, size: 12.0),
                            Text(
                                *l,
                                color: if on { c.accent } else { c.text },
                                size: 30.0,
                                weight: SemiBold,
                                no_wrap,
                            ),
                        ],
                    )
                }
                Container(grow: 1.0),
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    gap: 12.0,
                    children: [
                        Text("hello@studiovale.co", color: c.text_muted, size: 12.5),
                        Button(
                            "Start a project",
                            size: ControlSize::Sm,
                            variant: ButtonVariant::Primary,
                        ),
                    ],
                ),
            ],
        )
    )
}

fn accordion(arena: &mut UiArena, t: &EayTheme, index: usize, slide: f32) -> NodeId {
    const SECTIONS: [(&str, IconKind, [&str; 3]); 4] = [
        (
            "Products",
            IconKind::Layers,
            ["Analytics", "Pipelines", "Warehouse"],
        ),
        (
            "Solutions",
            IconKind::Briefcase,
            ["Retail", "Fintech", "Healthcare"],
        ),
        (
            "Resources",
            IconKind::BookOpen,
            ["Docs", "Guides", "Webinars"],
        ),
        ("Company", IconKind::Users, ["About", "Careers", "Press"]),
    ];
    let c = &t.colors;
    // Slot 2: expanded section + 1 (0 = all collapsed); slot 0: active leaf.
    let open_sec = pick(arena, index, 2, SECTIONS.len() + 1, 1);
    let leaf = pick(arena, index, 0, SECTIONS.len() * 3, 0);

    ui!(arena, t =>
        Column(
            absolute,
            inset: (Some(0.0), Some(-DRAWER_W * (1.0 - slide)), Some(0.0), None),
            z_index: 20,
            w: DRAWER_W,
            p: 12.0,
            pt: 18.0,
            gap: 2.0,
            bg: c.surface,
            border_sides: BorderSides::only(0.0, 0.0, 0.0, 1.0, c.border),
            shadow_lg,
            children: [
                drawer_head(arena, t, index, "Meridian"),
                for (s, (label, icon, pages)) in SECTIONS.iter().enumerate() {
                    let is_open = open_sec == s + 1;
                    Row(
                        w_full,
                        px: 10.0,
                        py: 10.0,
                        rounded: t.radius.sm,
                        hover_bg: c.hover,
                        cursor: CursorStyle::Pointer,
                        on_click: set(index, 2, if is_open { 0 } else { s + 1 }),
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
                                        Icon(*icon, size: 15.0, color: c.text_secondary),
                                        Text(*label, color: c.text, size: 13.5, weight: Medium),
                                    ],
                                ),
                                Icon(
                                    if is_open {
                                        IconKind::ChevronDown
                                    } else {
                                        IconKind::ChevronRight
                                    },
                                    size: 14.0,
                                    color: c.text_muted,
                                ),
                            ],
                        ),
                    ),
                    if is_open {
                        Column(
                            w_full,
                            ml: 20.0,
                            pl: 8.0,
                            border_sides: BorderSides::only(0.0, 0.0, 0.0, 1.0, c.border),
                            children: [
                                for (p, page) in pages.iter().enumerate() {
                                    let i = s * 3 + p;
                                    let on = i == leaf;
                                    Row(
                                        w_full,
                                        px: 10.0,
                                        py: 7.0,
                                        rounded: t.radius.sm,
                                        hover_bg: c.hover,
                                        cursor: CursorStyle::Pointer,
                                        on_click: set(index, 0, i),
                                        child: if on {
                                            Text(
                                                *page,
                                                color: c.accent,
                                                size: 13.0,
                                                weight: Medium,
                                            )
                                        } else {
                                            Text(*page, color: c.text_muted, size: 13.0)
                                        },
                                    )
                                }
                            ],
                        )
                    }
                }
                Container(grow: 1.0),
                Row(
                    items_center,
                    gap: 8.0,
                    children: [
                        Button("Sign in", size: ControlSize::Sm, variant: ButtonVariant::Outline),
                        Button(
                            "Get a demo",
                            size: ControlSize::Sm,
                            variant: ButtonVariant::Primary,
                        ),
                    ],
                ),
            ],
        )
    )
}
