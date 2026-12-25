//! The apps inside the device mockups: lamps of a house, and a music player.

use super::wearables::arc;
use super::*;
use eayui_components::DeviceKind;
use eayui_components::ui;
use eayui_core::Canvas;

/// Name, icon, watts and light of each lamp.
const LAMPS: [(&str, IconKind, u32, u32); 6] = [
    ("Kitchen", IconKind::Utensils, 24, 0xFFB454),
    ("Table", IconKind::Lamp, 9, 0xFF8A5B),
    ("Hallway", IconKind::DoorOpen, 6, 0xF5D06F),
    ("Bedroom", IconKind::Bed, 7, 0xE07BB5),
    ("Desk", IconKind::LampDesk, 11, 0x6FB7F5),
    ("Garden", IconKind::Leaf, 18, 0x7FD08A),
];
/// The lamps that are on at the start, one bit for each.
pub(super) const START: i64 = 0b010_011;
const WEEK: [f32; 7] = [0.52, 0.68, 0.44, 0.8, 0.61, 1.0, 0.74];

/// The app for a screen `w` px wide. The lamps that are on are kept in slot 10.
pub(super) fn lamps(arena: &mut UiArena, cx: &Cx, w: f32, kind: DeviceKind) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let slot = key(cx.i, 10);
    let lit = arena.auto_int(slot, START, 0, 63);
    let on = lit.count_ones();
    let watts: u32 = LAMPS
        .iter()
        .enumerate()
        .filter(|(k, _)| lit & (1 << k) != 0)
        .map(|(_, l)| l.2)
        .sum();
    if matches!(kind, DeviceKind::Watch | DeviceKind::RoundWatch) {
        return wrist(arena, cx, (lit, on, watts), kind == DeviceKind::RoundWatch);
    }

    let wide = w >= 600.0;
    let sub = format!("{on} of 6 lamps on, {watts} watts");
    let columns = if w < 400.0 { 2 } else { 3 };
    // These screens are too low for the week, and a phone on its side has its camera at the left.
    let lying = wide && matches!(kind, DeviceKind::Iphone | DeviceKind::Android);
    let main = ui!(arena, t =>
        Column(
            grow: 1.0,
            basis_0,
            min_w: 0.0,
            gap: 16.0,
            p: if wide { 24.0 } else { 18.0 },
            pl: if lying { 58.0 } else if wide { 24.0 } else { 18.0 },
            children: [
                heading(arena, t, "Good evening", &sub, if wide { 24.0 } else { 22.0 }),
                Column(
                    w_full,
                    gap: 10.0,
                    children: [
                        for (r, line) in LAMPS.chunks(columns).enumerate() {
                            Row(
                                w_full,
                                items_center,
                                gap: 10.0,
                                children: [
                                    for (n, (name, icon, _, light)) in line.iter().enumerate() {
                                        let k = r * columns + n;
                                        let shines = lit & (1 << k) != 0;
                                        let glow = arena.animate_spring(
                                            key(cx.i, 11) ^ ((k as u64 + 1) << 40),
                                            f32::from(shines),
                                        );
                                        let glow = glow.clamp(0.0, 1.0);
                                        let light = Rgba::hex(*light);
                                        Column(
                                            grow: 1.0,
                                            basis_0,
                                            min_w: 0.0,
                                            h: if wide { 104.0 } else { 98.0 },
                                            justify_between,
                                            p: 13.0,
                                            rounded: 18.0,
                                            bg: c.surface,
                                            bg_gradient: Gradient::linear(
                                                160.0,
                                                c.surface.lerp(light, glow * 0.42),
                                                c.surface.lerp(light, glow * 0.08),
                                            ),
                                            border: (1.0, c.border.lerp(light, glow * 0.6)),
                                            cursor: CursorStyle::Pointer,
                                            press_scale: 0.96,
                                            on_click: set(cx.i, 10, (lit ^ (1 << k)) as usize),
                                            accessible: Accessible::new(AccessRole::Switch, *name)
                                                .checked(shines),
                                            children: [
                                                Icon(
                                                    *icon,
                                                    size: 20.0,
                                                    color: c.text_muted.lerp(light, glow),
                                                ),
                                                Column(
                                                    gap: 1.0,
                                                    children: [
                                                        Text(
                                                            *name,
                                                            color: c.text,
                                                            size: 14.0,
                                                            weight: SemiBold,
                                                        ),
                                                        Text(
                                                            if shines { "On" } else { "Off" },
                                                            color: c.text_muted,
                                                            size: 12.0,
                                                        ),
                                                    ],
                                                ),
                                            ],
                                        )
                                    }
                                ],
                            )
                        }
                    ],
                ),
                if !lying && kind != DeviceKind::Handheld {
                    usage(arena, cx, if wide { 92.0 } else { 74.0 })
                }
            ],
        )
    );
    if w < 800.0 {
        return ui!(arena, t => Row(w_full, h_full, child: main));
    }
    ui!(arena, t =>
        Row(
            w_full,
            h_full,
            children: [
                Column(
                    w: 176.0,
                    h_full,
                    shrink_0,
                    p: 18.0,
                    gap: 6.0,
                    bg: c.surface,
                    children: [
                        // On a desk there is room for the rooms at the side.
                        Text("Lantern", color: c.text, size: 16.0, weight: SemiBold),
                        for (k, (s, icon)) in [
                            ("Home", IconKind::Home),
                            ("Scenes", IconKind::Moon),
                            ("Usage", IconKind::Activity),
                            ("Settings", IconKind::Settings),
                        ]
                        .into_iter()
                        .enumerate() {
                            let color = if k == 0 { c.text } else { c.text_muted };
                            Row(
                                w_full,
                                items_center,
                                gap: 10.0,
                                px: 10.0,
                                py: 8.0,
                                rounded: 9.0,
                                if k == 0 { bg: c.elevated },
                                children: [
                                    Icon(icon, size: 16.0, color: color),
                                    Text(s, color: color, size: 13.5, weight: Medium),
                                ],
                            )
                        }
                    ],
                ),
                main,
            ],
        )
    )
}

/// The week as bars, today in colour.
fn usage(arena: &mut UiArena, cx: &Cx, height: f32) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    ui!(arena, t =>
        Column(
            w_full,
            gap: 10.0,
            p: 14.0,
            rounded: 18.0,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    gap: 12.0,
                    children: [
                        Text("This week", color: c.text, size: 13.0, weight: Medium),
                        Text("4.1 kWh", color: c.text_muted, size: 11.0, family: Mono, no_wrap),
                    ],
                ),
                Row(
                    w_full,
                    h: height,
                    items_end,
                    gap: 8.0,
                    children: [
                        for (k, v) in WEEK.iter().enumerate() {
                            let today = k == WEEK.len() - 1;
                            Column(
                                grow: 1.0,
                                basis_0,
                                items_center,
                                gap: 4.0,
                                children: [
                                    Container(
                                        w_full,
                                        h: (height - 18.0) * v,
                                        rounded: 5.0,
                                        bg: if today { Rgba::hex(0xFFB454) } else { c.elevated },
                                    ),
                                    Text(
                                        ["F", "S", "S", "M", "T", "W", "T"][k],
                                        color: c.text_muted,
                                        size: 10.0,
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

/// The app on a watch: a ring for the lamps that are on, and a tap that switches all.
fn wrist(arena: &mut UiArena, cx: &Cx, (lit, on, watts): (i64, u32, u32), round: bool) -> NodeId {
    let c = &cx.t.colors;
    let full = arena.animate_spring(key(cx.i, 12), on as f32 / 6.0);
    let full = full.clamp(0.0, 1.0);
    let d = if round { 168.0 } else { 158.0 };
    let warm = Rgba::hex(0xFFB454);
    let rail = c.elevated;
    let ring = Canvas::new(d, d).paint(move |p| {
        let at = (d * 0.5, d * 0.5);
        arc(p, at, (d * 0.5, 11.0), 1.0, rail);
        if full > 0.01 {
            arc(p, at, (d * 0.5, 11.0), full, warm);
        }
    });
    ui!(arena, cx.t =>
        Column(
            w_full,
            h_full,
            items_center,
            justify_center,
            gap: 8.0,
            children: [
                if !round {
                    let name = ui!(arena, cx.t =>
                        Text("Lantern", color: warm, size: 14.0, weight: Medium)
                    );
                    let time = ui!(arena, cx.t =>
                        Text("10:09", color: c.text, size: 14.0, weight: Medium)
                    );
                    Container(
                        w_full,
                        px: 26.0,
                        child: Row(
                            w_full,
                            items_center,
                            justify_between,
                            gap: 12.0,
                            children: [name, time],
                        ),
                    )
                }
                Row(
                    w: d,
                    h: d,
                    items_center,
                    justify_center,
                    press_scale: 0.96,
                    cursor: CursorStyle::Pointer,
                    on_click: set(cx.i, 10, if lit == 0 { 63 } else { 0 }),
                    accessible: Accessible::new(AccessRole::Button, "Switch all lamps"),
                    children: [
                        ring.style(|d| d.absolute().inset_all(0.0)),
                        Column(
                            items_center,
                            children: [
                                Text(format!("{on}"), color: c.text, size: 46.0, weight: SemiBold),
                                Text(format!("on, {watts} W"), color: c.text_muted, size: 14.0),
                            ],
                        ),
                    ],
                ),
            ],
        )
    )
}

/// The song at `at` seconds. Slot 2 is the clock that moves it.
pub(super) fn player(arena: &mut UiArena, cx: &Cx, at: f32) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let plays = flag(arena, cx.i, 2, false);
    let done = (at / 214.0).clamp(0.001, 0.999);
    let part = |arena: &mut UiArena, grow: f32, color: Rgba| {
        ui!(arena, t =>
            Container(grow: grow, basis_0, h_full, bg: color)
        )
    };
    let time = |s: f32| format!("{}:{:02}", s as u32 / 60, s as u32 % 60);
    let icon = if plays {
        IconKind::Pause
    } else {
        IconKind::Play
    };
    ui!(arena, t =>
        Column(
            w_full,
            h_full,
            justify_center,
            p: 22.0,
            gap: 18.0,
            children: [
                scenery(arena, 6, 292.0, 22.0),
                heading(arena, t, "Lights on the Harbour", "Maren Oak", 21.0),
                Row(
                    w_full,
                    h: 5.0,
                    rounded: 2.5,
                    clip,
                    children: [
                        part(arena, done, c.text),
                        part(arena, 1.0 - done, c.elevated),
                    ],
                ),
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    gap: 12.0,
                    children: [
                        Text(time(at), color: c.text_muted, size: 11.0, family: Mono, no_wrap),
                        Text("3:34", color: c.text_muted, size: 11.0, family: Mono, no_wrap),
                    ],
                ),
                Row(
                    w_full,
                    items_center,
                    justify_center,
                    gap: 20.0,
                    children: [
                        for (icon, side) in [
                            (IconKind::SkipBack, 24.0),
                            (icon, 28.0),
                            (IconKind::SkipForward, 24.0),
                        ] {
                            let main = side > 26.0;
                            let color = if main { c.on_accent } else { c.text };
                            let size = if main { 66.0 } else { 48.0 };
                            let label = if plays { "Pause" } else { "Play" };
                            Row(
                                w: size,
                                h: size,
                                items_center,
                                justify_center,
                                rounded: size * 0.5,
                                if main {
                                    bg: c.accent,
                                    press_scale: 0.92,
                                    cursor: CursorStyle::Pointer,
                                    on_click: toggle(cx.i, 2),
                                    accessible: Accessible::new(AccessRole::Button, label),
                                },
                                child: Icon(icon, size: side, color: color),
                            )
                        }
                    ],
                ),
            ],
        )
    )
}
