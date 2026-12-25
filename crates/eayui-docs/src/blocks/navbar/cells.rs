//! `Navbar -> Cells and splits` (`indices 214..=219`).

use super::{ROUTES, bar, brand, flag, icon_btn, key, link, page_stub, pick, set, toggle};
use crate::DocsApp;

#[path = "cells_more.rs"]
mod more;
use eayui_components::{Button, ButtonVariant, ControlSize, Icon, IconKind, ui};
use eayui_core::{BorderSides, CursorStyle, EayTheme, NodeId, UiArena, text_no_wrap};
use more::{priority_plus, split_layout};

/// Renders Cells-and-splits navbar `index` at preview width `w`.
pub(super) fn render(app: &DocsApp, arena: &mut UiArena, index: usize, w: f32) -> NodeId {
    let t = &app.theme;
    let kids = match index {
        214 => centered_logo(arena, t, index, w),
        215 => density(arena, t, index, w),
        216 => contextual(arena, t, index),
        217 => icon_only(arena, t, index),
        218 => priority_plus(arena, t, index, w),
        _ => split_layout(arena, t, index, w),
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

/// Links bound to slot 0, offset by `base` so two halves share one active index.
fn links_from(
    arena: &mut UiArena,
    t: &EayTheme,
    index: usize,
    labels: &[&str],
    base: usize,
) -> Vec<NodeId> {
    let active = pick(arena, index, 0, 8, 0);
    labels
        .iter()
        .enumerate()
        .map(|(i, l)| link(arena, t, l, base + i == active, set(index, 0, base + i)))
        .collect()
}

fn centered_logo(arena: &mut UiArena, t: &EayTheme, index: usize, w: f32) -> Vec<NodeId> {
    let n = if w < 640.0 { 1 } else { 2 };
    let left = links_from(arena, t, index, &ROUTES[..n], 0);
    let right_links = links_from(arena, t, index, &ROUTES[2..2 + n], 2);
    let left = ui!(arena, t => Row(items_center, gap: 2.0, grow: 1.0, basis_0, children: [..left]));
    let b = brand(arena, t, "Verdant", IconKind::Globe);
    let cart = icon_btn(arena, t, IconKind::Search, None);
    let mut rk = right_links;
    rk.push(cart);
    let right = ui!(arena, t =>
        Row(items_center, justify_end, gap: 2.0, grow: 1.0, basis_0, children: [..rk])
    );
    let top = bar(arena, t, vec![left, b, right]);
    vec![top, page_stub(arena, t, 140.0)]
}

fn density(arena: &mut UiArena, t: &EayTheme, index: usize, w: f32) -> Vec<NodeId> {
    const TABS: [(&str, u32); 4] = [
        ("Issues", 24),
        ("Pull requests", 7),
        ("Reviews", 3),
        ("Releases", 0),
    ];
    let c = &t.colors;
    let compact_mode = pick(arena, index, 1, 2, 1) == 0;
    let d = arena
        .animate_spring(key(index, 2), if compact_mode { 1.0 } else { 0.0 })
        .clamp(0.0, 1.0);
    let lerp = |a: f32, b: f32| a + (b - a) * d;
    let fs = lerp(13.5, 12.0);
    let active = pick(arena, index, 0, TABS.len(), 0);
    let shown = if w < 640.0 { 2 } else { TABS.len() };
    let top = ui!(arena, t =>
        Row(
            w_full,
            px: 16.0,
            py: lerp(14.0, 6.0),
            bg: c.surface,
            border_sides: BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border),
            child: Row(
                w_full,
                items_center,
                justify_between,
                gap: 12.0,
                children: [
                    brand(arena, t, "Tally", IconKind::Activity),
                    Row(
                        items_center,
                        gap: 2.0,
                        children: [
                            for (i, (label, n)) in TABS[..shown].iter().enumerate() {
                                let on = i == active;
                                let l = if on {
                                    ui!(arena, t =>
                                        Text(*label, color: c.text, size: fs, weight: Medium)
                                    )
                                } else {
                                    ui!(arena, t => Text(*label, color: c.text_muted, size: fs))
                                };
                                Row(
                                    items_center,
                                    gap: lerp(6.0, 4.0),
                                    px: lerp(10.0, 6.0),
                                    py: lerp(7.0, 3.0),
                                    rounded: t.radius.sm,
                                    bg: if on { c.hover } else { c.surface.with_alpha(0.0) },
                                    hover_bg: c.hover,
                                    cursor: CursorStyle::Pointer,
                                    on_click: set(index, 0, i),
                                    children: [
                                        text_no_wrap(arena, l),
                                        Row(
                                            px: lerp(6.0, 4.0),
                                            rounded: 99.0,
                                            bg: c.hover,
                                            child: Text(
                                                n.to_string(),
                                                color: c.text_muted,
                                                size: fs - 2.5,
                                                family: Mono,
                                            ),
                                        ),
                                    ],
                                )
                            }
                        ],
                    ),
                    Row(
                        p: 2.0,
                        rounded: t.radius.md,
                        bg: c.elevated,
                        children: [
                            for (i, l) in ["Compact", "Comfortable"].iter().enumerate() {
                                let on = (i == 0) == compact_mode;
                                Row(
                                    px: 8.0,
                                    py: 3.0,
                                    rounded: t.radius.sm,
                                    cursor: CursorStyle::Pointer,
                                    on_click: set(index, 1, i),
                                    if on { bg: c.surface, border: (1.0, c.border) },
                                    child: Text(
                                        *l,
                                        color: if on { c.text } else { c.text_muted },
                                        size: 11.5,
                                        weight: Medium,
                                        no_wrap,
                                    ),
                                )
                            }
                        ],
                    ),
                ],
            ),
        )
    );

    // Rows below follow the same density, so the visible count changes live.
    let row_h = lerp(40.0, 28.0);
    let visible = (180.0 / row_h) as usize;
    let list = ui!(arena, t =>
        Column(
            w_full,
            children: [
                for i in 0..visible {
                    let bar_w = 140.0 + (i as f32 * 37.0) % 120.0;
                    Row(
                        w_full,
                        h: row_h,
                        items_center,
                        gap: 10.0,
                        px: 16.0,
                        border_sides: BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border),
                        children: [
                            Container(
                                w: 8.0,
                                h: 8.0,
                                rounded: 99.0,
                                bg: if i % 3 == 0 { c.success } else { c.border_strong },
                            ),
                            Container(w: bar_w, h: 8.0, rounded: 4.0, bg: c.elevated),
                        ],
                    )
                }
                Row(
                    px: 16.0,
                    py: 8.0,
                    child: Text(
                        format!("Showing {visible} of 24 rows"),
                        color: c.text_muted,
                        size: 11.5,
                    ),
                ),
            ],
        )
    );
    vec![top, list]
}

fn contextual(arena: &mut UiArena, t: &EayTheme, index: usize) -> Vec<NodeId> {
    const FILES: [&str; 5] = [
        "Q3 roadmap.pdf",
        "Brand guidelines.fig",
        "Onboarding script.md",
        "Invoice 0142.pdf",
        "Team photo.png",
    ];
    let c = &t.colors;
    let mask = pick(arena, index, 1, 32, 0);
    let count = mask.count_ones();

    let top = if count == 0 {
        let b = brand(arena, t, "Drawer", IconKind::Folder);
        let search = ui!(arena, t =>
            Row(
                items_center,
                gap: 8.0,
                px: 10.0,
                py: 6.0,
                w: 220.0,
                rounded: t.radius.md,
                bg: c.canvas,
                border: (1.0, c.border),
                children: [
                    Icon(IconKind::Search, size: 13.0, color: c.text_muted),
                    Text("Search files", color: c.text_muted, size: 12.5),
                ],
            )
        );
        let up = ui!(arena, t =>
            Button("Upload", size: ControlSize::Sm, variant: ButtonVariant::Primary)
        );
        bar(arena, t, vec![b, search, up])
    } else {
        ui!(arena, t =>
            Row(
                w_full,
                px: 16.0,
                py: 10.0,
                bg: c.accent_subtle,
                border_sides: BorderSides::only(0.0, 0.0, 1.0, 0.0, c.accent),
                child: Row(
                    w_full,
                    items_center,
                    justify_between,
                    gap: 12.0,
                    children: [
                        Row(
                            items_center,
                            gap: 8.0,
                            children: [
                                icon_btn(arena, t, IconKind::Close, Some(set(index, 1, 0))),
                                Text(
                                    format!("{count} selected"),
                                    color: c.text,
                                    size: 13.0,
                                    weight: SemiBold,
                                    no_wrap,
                                ),
                                link(arena, t, "Select all", false, set(index, 1, 31)),
                            ],
                        ),
                        Row(
                            items_center,
                            gap: 4.0,
                            children: [
                                icon_btn(arena, t, IconKind::Move, None),
                                icon_btn(arena, t, IconKind::Share2, None),
                                Button(
                                    "Delete",
                                    size: ControlSize::Sm,
                                    variant: ButtonVariant::Danger,
                                ),
                            ],
                        ),
                    ],
                ),
            )
        )
    };
    let list = ui!(arena, t =>
        Column(
            w_full,
            children: [
                for (i, name) in FILES.iter().enumerate() {
                    let on = mask & (1 << i) != 0;
                    let check = ui!(arena, t =>
                        Row(
                            items_center,
                            justify_center,
                            w: 16.0,
                            h: 16.0,
                            rounded: 4.0,
                            border: (1.0, if on { c.accent } else { c.border_strong }),
                            bg: if on { c.accent } else { c.surface.with_alpha(0.0) },
                            children: [
                                if on {
                                    Icon(IconKind::Check, size: 11.0, color: c.on_accent)
                                }
                            ],
                        )
                    );
                    Row(
                        w_full,
                        items_center,
                        gap: 12.0,
                        px: 16.0,
                        py: 9.0,
                        bg: if on { c.hover } else { c.canvas.with_alpha(0.0) },
                        hover_bg: c.hover,
                        border_sides: BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border),
                        cursor: CursorStyle::Pointer,
                        on_click: set(index, 1, mask ^ (1 << i)),
                        children: [
                            check,
                            Text(*name, color: c.text, size: 13.0),
                        ],
                    )
                }
            ],
        )
    );
    vec![top, list]
}

fn icon_only(arena: &mut UiArena, t: &EayTheme, index: usize) -> Vec<NodeId> {
    const CELLS: [(&str, IconKind); 5] = [
        ("Home", IconKind::Home),
        ("Search", IconKind::Search),
        ("Inbox", IconKind::Inbox),
        ("Calendar", IconKind::Calendar),
        ("Settings", IconKind::Settings),
    ];
    let c = &t.colors;
    let active = pick(arena, index, 0, CELLS.len(), 0);
    let nav = ui!(arena, t =>
        Row(
            items_center,
            gap: 4.0,
            children: [
                for (i, (label, icon)) in CELLS.iter().enumerate() {
                    let on = i == active;
                    let k = key(index, 10 + i as u64);
                    let hovered = arena.pointer_in(k).is_some();
                    Row(
                        items_center,
                        justify_center,
                        w: 40.0,
                        h: 40.0,
                        rounded: t.radius.md,
                        bg: if on { c.accent_subtle } else { c.surface.with_alpha(0.0) },
                        hover_bg: c.hover,
                        track_bounds: k,
                        cursor: CursorStyle::Pointer,
                        on_click: set(index, 0, i),
                        children: [
                            Icon(
                                *icon,
                                size: 17.0,
                                color: if on { c.accent } else { c.text_secondary },
                            ),
                            // Inbox keeps an unread dot until it is opened.
                            if i == 2 && active != 2 {
                                Container(
                                    absolute,
                                    inset: (Some(8.0), Some(8.0), None, None),
                                    w: 7.0,
                                    h: 7.0,
                                    rounded: 99.0,
                                    bg: c.danger,
                                    border: (1.5, c.surface),
                                )
                            }
                            if hovered {
                                Row(
                                    absolute,
                                    inset: (Some(46.0), None, None, Some(0.0)),
                                    px: 8.0,
                                    py: 4.0,
                                    rounded: t.radius.sm,
                                    bg: c.elevated,
                                    border: (1.0, c.border),
                                    shadow_md,
                                    z_index: 30,
                                    child: Text(
                                        *label,
                                        color: c.text,
                                        size: 11.5,
                                        weight: Medium,
                                        no_wrap,
                                    ),
                                )
                            }
                        ],
                    )
                }
            ],
        )
    );
    let b = ui!(arena, t =>
        Row(
            items_center,
            justify_center,
            w: 32.0,
            h: 32.0,
            rounded: 9.0,
            bg: c.accent,
            child: Icon(IconKind::Zap, size: 16.0, color: c.on_accent),
        )
    );
    let avatar = ui!(arena, t =>
        Container(w: 30.0, h: 30.0, rounded: 99.0, bg_linear: (135.0, c.info, c.accent))
    );
    let top = bar(arena, t, vec![b, nav, avatar]);
    vec![top, page_stub(arena, t, 140.0)]
}
