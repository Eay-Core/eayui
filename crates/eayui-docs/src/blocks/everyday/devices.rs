//! Device mockups: a studio for one device, one app on every screen, and two phones side by side.

use super::carousel::clock;
use super::device_screens::{lamps, player};
use super::*;
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, DeviceFinish, DeviceKind, DeviceMockup, DeviceTilt, Switch, ui,
};

pub(super) const FAMILY: Family = &[
    (
        entry(
            (71, "device-studio-3d", "Device Studio", "Device Studio"),
            (BlockCategory::DeviceMockups, "Studios"),
            "Ten devices, four metals, and an app that works inside each of them.",
            "The app is laid out as wide as on the real device and scaled to the screen, so a watch gets a watch page and a monitor gets a desk page. Move the pointer over the device to lean it.",
            &["device-mockup", "switch"],
        ),
        studio,
    ),
    (
        entry(
            (
                72,
                "device-showcase-trio",
                "Every Screen",
                "One App on Every Screen",
            ),
            (BlockCategory::DeviceMockups, "Showcases"),
            "Monitor, laptop, phone and watch, all showing the same lamps.",
            "Switch a lamp on one screen and it goes on everywhere. The picture is one drawing that scales with the page, so nothing slips out of place.",
            &["device-mockup"],
        ),
        every_screen,
    ),
    (
        entry(
            (
                73,
                "device-mobile-compare",
                "iPhone and Android",
                "iPhone and Android Side by Side",
            ),
            (BlockCategory::DeviceMockups, "Comparisons"),
            "Two phones that lean to each other and play the same song.",
            "Both show one state: pause the song on the left and it stops on the right. Good for checking a design on both.",
            &["device-mockup"],
        ),
        side_by_side,
    ),
];

const FINISHES: [(DeviceFinish, u32); 4] = [
    (DeviceFinish::Titanium, 0x9A958E),
    (DeviceFinish::SpaceBlack, 0x34373F),
    (DeviceFinish::Silver, 0xD8DCE3),
    (DeviceFinish::DesertGold, 0xCDA878),
];

/// Bottom and top of the wall, and the two lights on it.
const MOODS: [[u32; 4]; 6] = [
    [0x140F2D, 0x3A1D5C, 0xF0567A, 0x4F6BFF],
    [0x07202B, 0x0F4C5C, 0x2FD6B5, 0x5A7BFF],
    [0x2A1015, 0x6B2A2A, 0xFF9A4D, 0xC23BD1],
    [0x0D1B33, 0x234A8A, 0x63C7FF, 0xB07BFF],
    [0x10231A, 0x25573D, 0xC5E063, 0x2CC0C9],
    [0x1C1523, 0x5A2E52, 0xFFB86B, 0xF0567A],
];

/// A lit wall in the colours of `mood`, at least `height` tall, with `kids` in its middle.
pub(super) fn wall(
    arena: &mut UiArena,
    cx: &Cx,
    mood: usize,
    height: f32,
    kids: Vec<NodeId>,
) -> NodeId {
    let [floor, top, one, two] = MOODS[mood % MOODS.len()].map(Rgba::hex);
    let light = |arena: &mut UiArena, center: [f32; 2], color: Rgba| {
        let glow = Gradient::radial_at(center, 0.55, color.with_alpha(0.5), color.with_alpha(0.0));
        ui!(arena, cx.t => Container(absolute, inset_all: 0.0, bg_gradient: glow))
    };
    ui!(arena, cx.t =>
        Column(
            w_full,
            rounded: cx.t.radius.lg,
            clip,
            bg_gradient: Gradient::linear_stops(180.0, &[top, floor]),
            children: [
                light(arena, [0.2, 0.25], one),
                light(arena, [0.82, 0.7], two),
                Column(
                    w_full,
                    min_h: height,
                    items_center,
                    justify_center,
                    gap: 18.0,
                    px: if cx.narrow() { 8.0 } else { 24.0 },
                    py: 24.0,
                    children: [..kids],
                ),
            ],
        )
    )
}

/// Round colour buttons for `slot`.
pub(super) fn swatches<'a>(
    arena: &mut UiArena,
    cx: &Cx,
    slot: u64,
    now: usize,
    colors: impl Iterator<Item = (&'a str, u32)>,
) -> NodeId {
    let c = &cx.t.colors;
    ui!(arena, cx.t =>
        Row(
            items_center,
            gap: 2.0,
            children: [
                for (k, (name, hex)) in colors.enumerate() {
                    Container(
                        p: 3.0,
                        rounded: 15.0,
                        border: (2.0, c.text.with_alpha(f32::from(k == now))),
                        cursor: CursorStyle::Pointer,
                        on_click: set(cx.i, slot, k),
                        accessible: Accessible::new(AccessRole::Button, name).selected(k == now),
                        child: Container(
                            w: 20.0,
                            h: 20.0,
                            rounded: 10.0,
                            bg: Rgba::hex(hex),
                            border: (1.0, c.border),
                        ),
                    )
                }
            ],
        )
    )
}

pub(super) fn finishes(arena: &mut UiArena, cx: &Cx, slot: u64, now: usize) -> NodeId {
    let colors = FINISHES.iter().map(|(f, hex)| (f.label(), *hex));
    swatches(arena, cx, slot, now, colors)
}

pub(super) fn finish(k: usize) -> DeviceFinish {
    FINISHES[k].0
}

/// Chips for `slot`.
pub(super) fn chips(
    arena: &mut UiArena,
    cx: &Cx,
    slot: u64,
    now: usize,
    labels: &[&str],
) -> NodeId {
    let kids = labels.iter().enumerate();
    ui!(arena, cx.t =>
        Row(
            wrap,
            w_full,
            items_center,
            gap: 6.0,
            children: [
                for (k, s) in kids {
                    chip(arena, cx.t, s, k == now, set(cx.i, slot, k))
                }
            ],
        )
    )
}

/// A drawing of `(width, height)` scaled to `k`, taking only the room it then needs.
pub(super) fn scaled(
    arena: &mut UiArena,
    (width, height): (f32, f32),
    k: f32,
    kids: Vec<NodeId>,
) -> NodeId {
    let (w, h) = (width * k, height * k);
    ui!(arena =>
        Container(
            w: w,
            h: h,
            shrink_0,
            child: Container(
                absolute,
                inset: (Some((h - height) * 0.5), None, None, Some((w - width) * 0.5)),
                w: width,
                h: height,
                scale: k,
                children: [..kids],
            ),
        )
    )
}

/// Width of the app on a device, and the size of the device in a studio `w` px wide.
fn fit(kind: DeviceKind, landscape: bool, w: f32) -> (f32, f32) {
    // Width of the body with the room it needs to lean.
    let (page, body, most) = match kind {
        DeviceKind::Iphone | DeviceKind::Android if landscape => (700.0, 600.0, 1.0),
        DeviceKind::Iphone | DeviceKind::Android => (340.0, 312.0, 0.88),
        DeviceKind::Foldable => (640.0, 520.0, 1.0),
        DeviceKind::Tablet if landscape => (760.0, 562.0, 1.1),
        DeviceKind::Tablet => (560.0, 406.0, 0.95),
        DeviceKind::Laptop => (820.0, 624.0, 1.0),
        DeviceKind::Monitor => (980.0, 652.0, 0.98),
        DeviceKind::Tv => (900.0, 736.0, 0.98),
        DeviceKind::Watch => (190.0, 262.0, 1.1),
        DeviceKind::RoundWatch => (200.0, 286.0, 1.1),
        DeviceKind::Handheld => (560.0, 722.0, 1.0),
    };
    (page, (w / body).min(most))
}

fn studio(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let t = cx.t;
    const TILTS: [DeviceTilt; 4] = [
        DeviceTilt::Interactive3d,
        DeviceTilt::AngleLeft,
        DeviceTilt::AngleRight,
        DeviceTilt::Flat,
    ];
    let k = pick(arena, cx.i, 0, DeviceKind::ALL.len(), 0);
    let metal = pick(arena, cx.i, 1, FINISHES.len(), 0);
    let tilt = pick(arena, cx.i, 2, TILTS.len(), 0);
    let turned = flag(arena, cx.i, 3, false);
    let shine = flag(arena, cx.i, 4, true);
    let folded = flag(arena, cx.i, 5, false);
    let kind = DeviceKind::ALL[k];
    let turns = matches!(
        kind,
        DeviceKind::Iphone | DeviceKind::Android | DeviceKind::Tablet
    );
    // A tablet lies, a phone stands, until it is turned.
    let landscape = turned != (kind == DeviceKind::Tablet);
    let room = cx.w - if cx.narrow() { 48.0 } else { 104.0 };
    let (page_w, scale) = fit(kind, landscape, room);

    let closed = kind == DeviceKind::Foldable && folded;
    let app = lamps(arena, cx, if closed { 288.0 } else { page_w }, kind);
    let device = ui!(arena, t =>
        AnimatedSwitcher(
            key(cx.i, 21),
            k as u64 + 1,
            DeviceMockup(
                kind,
                app,
                id: key(cx.i, 20),
                screen_width: page_w,
                finish: finish(metal),
                tilt: TILTS[tilt],
                landscape: landscape,
                folded: folded,
                show_reflection: shine,
                scale: scale,
            ),
            preset: AnimatePreset::Scale,
            motion: t.motion,
        )
    );
    let stage = wall(
        arena,
        cx,
        k,
        if cx.narrow() { 320.0 } else { 560.0 },
        vec![device],
    );

    let kinds = DeviceKind::ALL.map(DeviceKind::label);
    let kinds = chips(arena, cx, 0, k, &kinds);
    let tilts = TILTS.map(DeviceTilt::label);
    let tilts = tilts.iter().enumerate();
    let shine = Switch::new("Reflection", shine).on_click(toggle(cx.i, 4));
    let tools = ui!(arena, t =>
        Row(
            wrap,
            w_full,
            items_center,
            gap: 8.0,
            children: [
                finishes(arena, cx, 1, metal),
                for (n, s) in tilts {
                    chip(arena, t, s, n == tilt, set(cx.i, 2, n))
                }
                shine,
                if turns {
                    let act = ui!(arena, t =>
                        Button(
                            "Turn it",
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            on_click: toggle(cx.i, 3),
                        )
                    );
                    act
                }
                if kind == DeviceKind::Foldable {
                    let label = if folded { "Open it" } else { "Close it" };
                    let act = ui!(arena, t =>
                        Button(
                            label,
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            on_click: toggle(cx.i, 5),
                        )
                    );
                    act
                }
            ],
        )
    );
    page(arena, cx, vec![kinds, stage, tools])
}

fn every_screen(arena: &mut UiArena, cx: &Cx) -> NodeId {
    const SCENES: [(&str, i64); 4] = [
        ("Dinner", 0b000_111),
        ("Reading", 0b010_001),
        ("All on", 0b111_111),
        ("Good night", 0),
    ];
    let metal = pick(arena, cx.i, 1, FINISHES.len(), 1);
    if let Some(k) = asked(arena, cx.i, 2, SCENES.len()) {
        arena.set_auto_int(key(cx.i, 10), SCENES[k].1);
    }
    let lit = arena.auto_int(key(cx.i, 10), super::device_screens::START, 0, 63);

    // Everything is placed on a sheet of this size.
    let sheet = (980.0, 590.0);
    let spots = [
        (
            DeviceKind::Monitor,
            DeviceTilt::Flat,
            1.0,
            980.0,
            (164.0, 0.0),
        ),
        (
            DeviceKind::Laptop,
            DeviceTilt::AngleRight,
            0.66,
            820.0,
            (-4.0, 320.0),
        ),
        (
            DeviceKind::Iphone,
            DeviceTilt::AngleLeft,
            0.62,
            340.0,
            (706.0, 208.0),
        ),
        (
            DeviceKind::Watch,
            DeviceTilt::AngleLeft,
            0.54,
            190.0,
            (850.0, 356.0),
        ),
    ];
    let mut kids = Vec::new();
    for (n, (kind, tilt, scale, page_w, (x, y))) in spots.into_iter().enumerate() {
        let app = lamps(arena, cx, page_w, kind);
        kids.push(ui!(arena, cx.t =>
            Container(
                absolute,
                inset: (Some(y), None, None, Some(x)),
                // Texts of one level are painted last, so each device needs its own.
                z_index: n as i32 + 1,
                child: DeviceMockup(
                    kind,
                    app,
                    id: key(cx.i, 20 + n as u64),
                    screen_width: page_w,
                    finish: finish(metal),
                    tilt: tilt,
                    scale: scale,
                ),
            )
        ));
    }
    let room = cx.w - if cx.narrow() { 48.0 } else { 104.0 };
    let drawing = scaled(arena, sheet, (room / sheet.0).min(1.0), kids);
    let stage = wall(arena, cx, 3, 0.0, vec![drawing]);

    let title = heading(
        arena,
        cx.t,
        "Your lamps, on every screen",
        "Tap a lamp on any device, or pick a scene",
        21.0,
    );
    let tools = ui!(arena, cx.t =>
        Row(
            wrap,
            w_full,
            items_center,
            gap: 8.0,
            children: [
                for (k, (s, mask)) in SCENES.iter().enumerate() {
                    chip(arena, cx.t, s, *mask == lit, set(cx.i, 2, k + 1))
                }
                finishes(arena, cx, 1, metal),
            ],
        )
    );
    page(arena, cx, vec![title, stage, tools])
}

fn side_by_side(arena: &mut UiArena, cx: &Cx) -> NodeId {
    const ANGLES: [(&str, DeviceTilt, DeviceTilt); 3] = [
        ("Facing", DeviceTilt::AngleRight, DeviceTilt::AngleLeft),
        (
            "Follow the pointer",
            DeviceTilt::Interactive3d,
            DeviceTilt::Interactive3d,
        ),
        ("Flat", DeviceTilt::Flat, DeviceTilt::Flat),
    ];
    let angle = pick(arena, cx.i, 0, ANGLES.len(), 0);
    let view = pick(arena, cx.i, 1, 2, 0);
    let at = clock(arena, cx, 2, 214.0);
    let (_, left, right) = ANGLES[angle];
    let room = cx.w - if cx.narrow() { 48.0 } else { 104.0 };
    let scale = (room / if cx.narrow() { 312.0 } else { 700.0 }).min(0.92);
    let duo = ui!(arena, cx.t =>
        Row(
            wrap,
            w_full,
            items_center,
            justify_center,
            gap: 20.0,
            children: [
                for (n, (kind, tilt, metal)) in [
                    (DeviceKind::Iphone, left, 3),
                    (DeviceKind::Android, right, 1),
                ]
                .into_iter()
                .enumerate() {
                    let app = if view == 0 {
                        player(arena, cx, at)
                    } else {
                        lamps(arena, cx, 340.0, kind)
                    };
                    DeviceMockup(
                        kind,
                        app,
                        id: key(cx.i, 20 + n as u64),
                        screen_width: 340.0,
                        finish: finish(metal),
                        tilt: tilt,
                        scale: scale,
                    )
                }
            ],
        )
    );
    let stage = wall(arena, cx, 0, 0.0, vec![duo]);
    let angles = ANGLES.map(|a| a.0);
    let angles = chips(arena, cx, 0, angle, &angles);
    let views = chips(arena, cx, 1, view, &["Music", "Lamps"]);
    page(arena, cx, vec![views, stage, angles])
}
