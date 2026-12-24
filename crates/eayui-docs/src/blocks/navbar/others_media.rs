//! Players and clocks, App toolbars, Shops and services, Calls to action (`241..=244`).

use super::super::{bar, brand, flag, icon_btn, key, link, page_stub, pick, set, toggle};
use super::{dropdown, menu_row, meter};
use eayui_components::{Button, ButtonVariant, ControlSize, Icon, IconKind, ui};
use eayui_core::{CursorStyle, EayTheme, NodeId, UiArena, auto_drag_action, auto_step_action};

/// Formats seconds as `m:ss`.
fn clock(secs: u32) -> String {
    format!("{}:{:02}", secs / 60, secs % 60)
}

/// Round 30px control; `primary` fills it with the accent.
fn round_btn(
    arena: &mut UiArena,
    t: &EayTheme,
    icon: IconKind,
    primary: bool,
    action: impl Into<eayui_core::Action>,
) -> NodeId {
    let c = &t.colors;
    let col = if primary {
        c.on_accent
    } else {
        c.text_secondary
    };
    ui!(arena, t =>
        Row(
            items_center,
            justify_center,
            w: 30.0,
            h: 30.0,
            rounded: 99.0,
            cursor: CursorStyle::Pointer,
            on_click: action,
            if primary { bg: c.accent } else { hover_bg: c.hover },
            child: Icon(icon, size: 14.0, color: col),
        )
    )
}

pub(super) fn player(
    arena: &mut UiArena,
    t: &EayTheme,
    index: usize,
    compact: bool,
) -> Vec<NodeId> {
    const TRACKS: [(&str, &str, u32); 3] = [
        ("Low Tide", "Marrow Coast", 214),
        ("Paper Lanterns", "Ostra", 187),
        ("Night Bus", "Vela & June", 243),
    ];
    let c = &t.colors;
    let playing = flag(arena, index, 0, true);
    let rk = key(index, 1);
    let mut ratio = arena.auto_ratio(rk, 0.34);
    let mut cur = pick(arena, index, 2, TRACKS.len(), 0);
    let n = TRACKS.len();

    // Playback clock: advance the scrubber in real time and roll into the next track.
    let now = arena.elapsed_secs;
    let last = arena.auto_f32(key(index, 3), now);
    arena.set_auto_f32(key(index, 3), now);
    if playing && !arena.reduced_motion {
        arena.wants_continuous_frame = true;
        let dt = (now - last).clamp(0.0, 0.25);
        ratio += dt / TRACKS[cur].2 as f32;
        if ratio >= 1.0 {
            ratio = 0.0;
            cur = (cur + 1) % n;
            arena.set_auto_int(key(index, 2), cur as i64);
        }
        arena.set_auto_ratio(rk, ratio);
    }
    let (title, artist, len) = TRACKS[cur];
    let now = ui!(arena, t =>
        Row(
            items_center,
            gap: 10.0,
            children: [
                Row(
                    items_center,
                    justify_center,
                    w: 38.0,
                    h: 38.0,
                    shrink_0,
                    rounded: t.radius.sm,
                    bg_linear: (135.0, c.accent, c.danger),
                    child: Icon(IconKind::Music, size: 16.0, color: c.on_accent),
                ),
                Column(
                    gap: 2.0,
                    children: [
                        Text(title, color: c.text, size: 13.0, weight: SemiBold, no_wrap),
                        Text(artist, color: c.text_muted, size: 11.5, no_wrap),
                    ],
                ),
            ],
        )
    );
    let center = ui!(arena, t =>
        Column(
            items_center,
            gap: 4.0,
            children: [
                Row(
                    items_center,
                    gap: 6.0,
                    children: [
                        round_btn(
                            arena,
                            t,
                            IconKind::SkipBack,
                            false,
                            set(index, 2, (cur + n - 1) % n),
                        ),
                        round_btn(
                            arena,
                            t,
                            if playing {
                                IconKind::Pause
                            } else {
                                IconKind::Play
                            },
                            true,
                            toggle(index, 0),
                        ),
                        round_btn(
                            arena,
                            t,
                            IconKind::SkipForward,
                            false,
                            set(index, 2, (cur + 1) % n),
                        ),
                    ],
                ),
                Row(
                    items_center,
                    gap: 8.0,
                    w: if compact { 150.0 } else { 300.0 },
                    children: [
                        Text(
                            clock((ratio * len as f32) as u32),
                            color: c.text_muted,
                            size: 10.5,
                            family: Mono,
                        ),
                        Row(
                            items_center,
                            grow: 1.0,
                            h: 14.0,
                            cursor: CursorStyle::Pointer,
                            on_drag: eayui_core::Action::from_id(auto_drag_action(rk)),
                            children: [
                                // Scrubber: drag anywhere on the track to seek.
                                Container(
                                    h: 4.0,
                                    grow: ratio.max(0.001),
                                    rounded: 2.0,
                                    bg: c.accent,
                                ),
                                Container(w: 10.0, h: 10.0, rounded: 99.0, bg: c.text),
                                Container(
                                    h: 4.0,
                                    grow: (1.0 - ratio).max(0.001),
                                    rounded: 2.0,
                                    bg: c.elevated,
                                ),
                            ],
                        ),
                        Text(clock(len), color: c.text_muted, size: 10.5, family: Mono),
                    ],
                ),
            ],
        )
    );

    let mut kids = vec![now, center];
    if !compact {
        kids.push(ui!(arena, t =>
            Row(
                items_center,
                gap: 2.0,
                children: [
                    icon_btn(arena, t, IconKind::Heart, None),
                    icon_btn(arena, t, IconKind::Volume2, None),
                ],
            )
        ));
    }
    let top = bar(arena, t, kids);
    vec![top, page_stub(arena, t, 140.0)]
}

pub(super) fn app_toolbar(
    arena: &mut UiArena,
    t: &EayTheme,
    index: usize,
    compact: bool,
) -> Vec<NodeId> {
    const MENUS: [&str; 4] = ["File", "Edit", "View", "Insert"];
    const FILE_ITEMS: [(&str, IconKind); 3] = [
        ("New document", IconKind::FileText),
        ("Open recent", IconKind::Clock),
        ("Export PDF", IconKind::Download),
    ];
    let c = &t.colors;
    let open = flag(arena, index, 0, false);
    let zk = key(index, 4);
    let zoom = arena.auto_int(zk, 100, 50, 200);
    let left = ui!(arena, t =>
        Row(
            items_center,
            gap: 10.0,
            children: [
                Row(
                    items_center,
                    gap: 8.0,
                    children: [
                        Icon(IconKind::FileText, size: 16.0, color: c.accent),
                        Text("Q3 Roadmap", color: c.text, size: 13.0, weight: SemiBold, no_wrap),
                    ],
                ),
                Row(
                    items_center,
                    gap: 0.0,
                    children: [
                        // Only "File" opens a menu; the others are plain links in this demo.
                        for (i, m) in MENUS.iter().enumerate().take(if compact { 2 } else { 4 }) {
                            if i == 0 {
                                let trig = link(arena, t, m, open, toggle(index, 0));
                                let items: Vec<NodeId> = FILE_ITEMS
                                    .iter()
                                    .map(|(l, ic)| {
                                        menu_row(arena, t, l, Some(*ic), false, toggle(index, 0))
                                    })
                                    .collect();
                                dropdown(arena, t, trig, open, items, 180.0)
                            } else {
                                link(arena, t, m, false, toggle(index, 0))
                            }
                        }
                    ],
                ),
            ],
        )
    );
    let right = ui!(arena, t =>
        Row(
            items_center,
            gap: 8.0,
            children: [
                Row(
                    gap: 2.0,
                    p: 2.0,
                    rounded: t.radius.md,
                    border: (1.0, c.border),
                    children: [
                        for (slot, ic) in [
                            (1u64, IconKind::Bold),
                            (2, IconKind::Italic),
                            (3, IconKind::Underline),
                        ] {
                            let on = flag(arena, index, slot, slot == 1);
                            Row(
                                items_center,
                                justify_center,
                                w: 28.0,
                                h: 28.0,
                                rounded: t.radius.sm,
                                bg: if on { c.accent_subtle } else { c.surface.with_alpha(0.0) },
                                hover_bg: c.hover,
                                cursor: CursorStyle::Pointer,
                                on_click: toggle(index, slot),
                                child: Icon(
                                    ic,
                                    size: 14.0,
                                    color: if on { c.accent } else { c.text_secondary },
                                ),
                            )
                        }
                    ],
                ),
                if !compact {
                    Row(
                        items_center,
                        gap: 0.0,
                        children: [
                            icon_btn(
                                arena,
                                t,
                                IconKind::Minus,
                                Some(eayui_core::Action::from_id(auto_step_action(zk, -10))),
                            ),
                            Row(
                                w: 38.0,
                                justify_center,
                                child: Text(
                                    format!("{zoom}%"),
                                    color: c.text_secondary,
                                    size: 11.0,
                                    family: Mono,
                                ),
                            ),
                            icon_btn(
                                arena,
                                t,
                                IconKind::Plus,
                                Some(eayui_core::Action::from_id(auto_step_action(zk, 10))),
                            ),
                        ],
                    )
                }
                Button("Share", size: ControlSize::Sm, variant: ButtonVariant::Primary),
            ],
        )
    );
    let top = bar(arena, t, vec![left, right]);
    vec![top, page_stub(arena, t, 160.0)]
}

pub(super) fn storefront(
    arena: &mut UiArena,
    t: &EayTheme,
    index: usize,
    compact: bool,
) -> Vec<NodeId> {
    const CATS: [&str; 4] = ["Pantry", "Bakery", "Produce", "Gifts"];
    const ITEMS: [(&str, &str); 3] = [
        ("Olive oil 500ml", "€12"),
        ("Sourdough loaf", "€6"),
        ("Fig jam", "€8"),
    ];
    let c = &t.colors;
    let cat = pick(arena, index, 0, CATS.len(), 0);
    let liked = flag(arena, index, 1, false);
    let ck = key(index, 2);
    let cart = arena.auto_int(ck, 2, 0, 99);
    let strip = ui!(arena, t =>
        Row(
            w_full,
            justify_between,
            px: 16.0,
            py: 5.0,
            bg: c.elevated,
            children: [
                Row(
                    items_center,
                    gap: 6.0,
                    children: [
                        // Utility strip with the delivery location.
                        Icon(IconKind::MapPin, size: 12.0, color: c.text_muted),
                        Text("Deliver to · Lisbon 1100", color: c.text_muted, size: 11.5, no_wrap),
                    ],
                ),
                Text("Free delivery over €40", color: c.text_muted, size: 11.5, no_wrap),
            ],
        )
    );
    let right = ui!(arena, t =>
        Row(
            items_center,
            gap: 4.0,
            children: [
                icon_btn(arena, t, IconKind::Search, None),
                Row(
                    items_center,
                    justify_center,
                    w: 30.0,
                    h: 30.0,
                    rounded: t.radius.sm,
                    hover_bg: c.hover,
                    cursor: CursorStyle::Pointer,
                    on_click: toggle(index, 1),
                    child: Icon(
                        IconKind::Heart,
                        size: 15.0,
                        color: if liked { c.danger } else { c.text_secondary },
                    ),
                ),
                Row(
                    items_center,
                    gap: 6.0,
                    px: 10.0,
                    py: 6.0,
                    rounded: t.radius.full,
                    bg: c.accent,
                    children: [
                        Icon(IconKind::ShoppingCart, size: 14.0, color: c.on_accent),
                        Text(cart.to_string(), color: c.on_accent, size: 11.0, family: Mono),
                    ],
                ),
            ],
        )
    );
    let left = ui!(arena, t =>
        Row(
            items_center,
            gap: 14.0,
            children: [
                brand(arena, t, "Basil & Co", IconKind::Store),
                Row(
                    items_center,
                    gap: 2.0,
                    children: [
                        for (i, l) in CATS.iter().enumerate().take(if compact { 2 } else { 4 }) {
                            link(arena, t, l, i == cat, set(index, 0, i))
                        }
                    ],
                ),
            ],
        )
    );
    let main = bar(arena, t, vec![left, right]);
    let grid = ui!(arena, t =>
        Row(
            w_full,
            gap: 10.0,
            p: 16.0,
            children: [
                // Products: "Add" bumps the cart counter in the header.
                for (name, price) in &ITEMS {
                    Column(
                        grow: 1.0,
                        basis_0,
                        gap: 6.0,
                        p: 10.0,
                        rounded: t.radius.md,
                        border: (1.0, c.border),
                        bg: c.surface,
                        children: [
                            Container(w_full, h: 54.0, rounded: t.radius.sm, bg: c.elevated),
                            Text(*name, color: c.text, size: 12.5, weight: Medium, no_wrap),
                            Text(*price, color: c.text_muted, size: 11.5, family: Mono),
                            Button(
                                "Add to cart",
                                size: ControlSize::Sm,
                                variant: ButtonVariant::Outline,
                                on_click: eayui_core::Action::from_id(auto_step_action(ck, 1)),
                            ),
                        ],
                    )
                }
            ],
        )
    );
    vec![strip, main, grid]
}

pub(super) fn cta(arena: &mut UiArena, t: &EayTheme, index: usize, compact: bool) -> Vec<NodeId> {
    let c = &t.colors;
    let hidden = flag(arena, index, 0, false);
    let b = brand(arena, t, "Larkspur", IconKind::Rocket);
    let mut kids = vec![b];
    if !compact {
        kids.push(ui!(arena, t =>
            Row(
                items_center,
                gap: 2.0,
                children: [
                    for (i, l) in ["Dashboard", "Reports", "Team"].iter().enumerate() {
                        link(arena, t, l, i == 0, toggle(index, 1))
                    }
                ],
            )
        ));
    }
    kids.push(ui!(arena, t =>
        Row(
            items_center,
            gap: 6.0,
            children: [
                if hidden {
                    link(arena, t, "Show trial", false, toggle(index, 0))
                } else {
                    let panel = ui!(arena, t =>
                        Row(
                            items_center,
                            gap: 12.0,
                            pl: 12.0,
                            pr: 4.0,
                            py: 4.0,
                            rounded: t.radius.full,
                            bg: c.warning.with_alpha(0.08),
                            border: (1.0, c.warning.with_alpha(0.35)),
                            children: [
                                Column(
                                    gap: 4.0,
                                    children: [
                                        Row(
                                            items_center,
                                            gap: 6.0,
                                            children: [
                                                Icon(IconKind::Clock, size: 13.0, color: c.warning),
                                                Text(
                                                    "9 days left",
                                                    color: c.text,
                                                    size: 12.5,
                                                    weight: Medium,
                                                    no_wrap,
                                                ),
                                            ],
                                        ),
                                        meter(
                                            arena,
                                            t,
                                            if compact { 80.0 } else { 120.0 },
                                            5.0 / 14.0,
                                            c.warning,
                                        ),
                                    ],
                                ),
                                Button(
                                    "Upgrade",
                                    size: ControlSize::Sm,
                                    variant: ButtonVariant::Primary,
                                ),
                                icon_btn(arena, t, IconKind::Close, Some(toggle(index, 0))),
                            ],
                        )
                    );
                    panel
                }
            ],
        )
    ));
    let top = bar(arena, t, kids);
    vec![top, page_stub(arena, t, 150.0)]
}
