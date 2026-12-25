//! Device mockups that move: watch faces, and a phone that folds.

use std::f32::consts::{FRAC_PI_2, TAU};

use super::carousel::clock;
use super::devices::{chips, finish, finishes, swatches, wall};
use super::*;
use eayui_components::{DeviceKind, DeviceMockup, DeviceTilt, ui};
use eayui_core::{Canvas, CanvasPainter};

pub(super) const FAMILY: Family = &[
    (
        entry(
            (382, "watch-faces", "Watch Faces", "Watch Faces"),
            (BlockCategory::DeviceMockups, "Watches"),
            "Four faces on a square and a round watch, with six straps.",
            "The hands and the run follow a clock. Tap a watch for the next face. With reduced motion the second hand rests.",
            &["device-mockup", "canvas"],
        ),
        faces,
    ),
    (
        entry(
            (383, "folding-inbox", "Folding Inbox", "Inbox That Unfolds"),
            (BlockCategory::DeviceMockups, "Foldables"),
            "A phone that opens like a book, with room for the message beside the list.",
            "Closed, the list and the message take turns. Open, they share the screen. The message you were reading stays when you fold it.",
            &["device-mockup", "avatar"],
        ),
        inbox,
    ),
];

const STRAPS: [(&str, u32); 6] = [
    ("Midnight", 0x262931),
    ("Coral", 0xF0674F),
    ("Moss", 0x5F7A4C),
    ("Lake", 0x2F7FB8),
    ("Sand", 0xD9BE98),
    ("Plum", 0x7A3E6B),
];
const FACES: [&str; 4] = ["Regatta", "Rings", "Run", "Big Digits"];
const INK: Rgba = Rgba::rgba8(246, 247, 250, 255);
const DIM: Rgba = Rgba::rgba8(150, 156, 170, 255);

fn faces(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let now = pick(arena, cx.i, 0, FACES.len(), 0);
    let strap = pick(arena, cx.i, 1, STRAPS.len(), 1);
    let metal = pick(arena, cx.i, 2, 4, 2);
    let ran = 1_122.0 + clock(arena, cx, 4, 5_400.0);
    let room = cx.w - if cx.narrow() { 48.0 } else { 104.0 };
    // Two bodies side by side with the room they need to lean.
    let scale = (room / 572.0).min(1.2);
    let pair = ui!(arena, cx.t =>
        Row(
            items_center,
            gap: 0.0,
            children: [
                for (kind, page_w) in [(DeviceKind::Watch, 190.0), (DeviceKind::RoundWatch, 202.0)].into_iter() {
                    let round = kind == DeviceKind::RoundWatch;
                    let next = (now + 1) % FACES.len();
                    DeviceMockup(
                        kind,
                        Row(
                            w_full,
                            h_full,
                            items_center,
                            justify_center,
                            on_click: set(cx.i, 0, next),
                            accessible: Accessible::new(AccessRole::Button, "Next face"),
                            child: match now {
                                0 => regatta(arena, page_w, round),
                                1 => rings(arena, cx, page_w, round),
                                2 => run(arena, cx, ran),
                                _ => digits(arena, round),
                            },
                        ),
                        id: key(cx.i, 20 + u64::from(round)),
                        screen_width: page_w,
                        screen_bg: Rgba::hex(0x050609),
                        band: Rgba::hex(STRAPS[strap].1),
                        finish: finish(metal),
                        tilt: DeviceTilt::Interactive3d,
                        scale: scale,
                    )
                }
            ],
        )
    );
    let stage = wall(arena, cx, strap, 0.0, vec![pair]);

    let picks = chips(arena, cx, 0, now, &FACES);
    let tools = ui!(arena, cx.t =>
        Row(
            wrap,
            w_full,
            items_center,
            gap: 10.0,
            children: [
                Text("Strap", color: cx.t.colors.text_muted, size: 12.0),
                swatches(arena, cx, 1, strap, STRAPS.into_iter()),
                Text("Case", color: cx.t.colors.text_muted, size: 12.0),
                finishes(arena, cx, 2, metal),
                if now == 2 {
                    let label = if flag(arena, cx.i, 4, false) {
                        "Pause run"
                    } else {
                        "Start run"
                    };
                    let act = ui!(arena, cx.t =>
                        Button(
                            label,
                            variant: ButtonVariant::Primary,
                            size: ButtonSize::Sm,
                            on_click: toggle(cx.i, 4),
                        )
                    );
                    act
                }
            ],
        )
    );
    page(arena, cx, vec![picks, stage, tools])
}

/// Part of a ring from the top, `full` of the way round, with `(radius, thickness)`.
pub(super) fn arc(
    p: &mut CanvasPainter,
    at: (f32, f32),
    (r, thick): (f32, f32),
    full: f32,
    color: Rgba,
) {
    p.arc(at, r, r - thick, -FRAC_PI_2, TAU * full, color);
}

/// A point `r` from `(x, y)` at `turn` of a full circle, starting at the top.
fn on_dial((x, y): (f32, f32), r: f32, turn: f32) -> (f32, f32) {
    let a = turn * TAU;
    (x + r * a.sin(), y - r * a.cos())
}

fn hand(p: &mut CanvasPainter, at: (f32, f32), turn: f32, reach: (f32, f32), w: f32, c: Rgba) {
    p.line(on_dial(at, reach.0, turn), on_dial(at, reach.1, turn), w, c);
}

/// A sailing watch: hands, a small dial for the battery and the tide.
fn regatta(arena: &mut UiArena, w: f32, round: bool) -> NodeId {
    // Nine past ten, and the seconds run.
    let secs = if arena.reduced_motion {
        32.0
    } else {
        arena.wants_continuous_frame = true;
        32.0 + arena.elapsed_secs
    };
    let minutes = 9.0 + secs / 60.0;
    let hours = 10.0 + minutes / 60.0;
    let (orange, sea) = (Rgba::hex(0xFF7A45), Rgba::hex(0x3FC1C9));
    let h = if round { w } else { w * 1.21 };
    let dial = Canvas::new(w, h).paint(move |p| {
        let mid = (w * 0.5, h * 0.5);
        // On the square watch the marks follow the edge of the screen.
        let edge = |turn: f32| {
            if round {
                return w * 0.5 - 4.0;
            }
            let a = turn * TAU;
            let (x, y) = (a.sin().abs().max(1e-4), a.cos().abs().max(1e-4));
            let corner = 1.0 - 0.13 * (2.0 * a).sin().abs();
            ((w * 0.5 - 7.0) / x).min((h * 0.5 - 7.0) / y).min(w * 0.72) * corner
        };
        for k in 0..60 {
            let turn = k as f32 / 60.0;
            let r = edge(turn);
            let (len, thick, color) = if k % 5 == 0 {
                (13.0, 3.0, INK)
            } else {
                (6.0, 1.2, DIM.with_alpha(0.7))
            };
            hand(p, mid, turn, (r - len, r), thick, color);
        }
        for (dx, full, color) in [(-0.19, 0.72, sea), (0.19, 0.41, orange)] {
            let at = (mid.0 + dx * w, mid.1 + h * 0.13);
            arc(p, at, (17.0, 4.0), 1.0, Rgba::rgba8(255, 255, 255, 34));
            arc(p, at, (17.0, 4.0), full, color);
        }
        hand(p, mid, hours / 12.0, (0.0, w * 0.25), 7.0, INK);
        hand(p, mid, minutes / 60.0, (0.0, w * 0.37), 5.0, INK);
        hand(p, mid, secs / 60.0, (-18.0, w * 0.42), 2.0, orange);
        arc(p, mid, (6.0, 6.0), 1.0, orange);
    });
    dial.build(arena)
}

/// Three goals of the day around the time.
fn rings(arena: &mut UiArena, cx: &Cx, w: f32, round: bool) -> NodeId {
    let d = w - if round { 8.0 } else { 18.0 };
    let grown = arena.animate_spring(key(cx.i, 12), 1.0).clamp(0.0, 1.0);
    let goals = [(0.82, 0xFF5D73), (0.64, 0xB6E34B), (0.91, 0x4CC9F0)];
    let ring = Canvas::new(d, d).paint(move |p| {
        let mid = (d * 0.5, d * 0.5);
        for (k, (full, color)) in goals.into_iter().enumerate() {
            let ring = (d * 0.5 - 1.0 - k as f32 * 16.0, 13.0);
            let color = Rgba::hex(color);
            arc(p, mid, ring, 1.0, color.with_alpha(0.2));
            arc(p, mid, ring, full * grown, color);
        }
    });
    ui!(arena, cx.t =>
        Row(
            w: d,
            h: d,
            items_center,
            justify_center,
            children: [
                ring.style(|d| d.absolute().inset_all(0.0)),
                Column(
                    items_center,
                    children: [
                        Text("10:09", color: INK, size: 21.0, weight: SemiBold),
                        Text("8,214", color: DIM, size: 12.0, weight: Medium),
                    ],
                ),
            ],
        )
    )
}

/// A run in progress, `ran` seconds in.
fn run(arena: &mut UiArena, cx: &Cx, ran: f32) -> NodeId {
    let lime = Rgba::hex(0xC9F24B);
    let secs = ran as u32;
    let time = format!("{:02}:{:02}", secs / 60, secs % 60);
    let beat = 148 + (secs / 4 % 5);
    ui!(arena, cx.t =>
        Column(
            items_center,
            gap: 3.0,
            children: [
                Row(
                    items_center,
                    gap: 6.0,
                    children: [
                        Icon(IconKind::Footprints, size: 16.0, color: lime),
                        Text("Harbour loop", color: lime, size: 13.0, weight: Medium),
                    ],
                ),
                Text(time, color: INK, size: 44.0, weight: SemiBold),
                // 5:24 for a kilometre.
                Text(format!("{:.2} km", ran / 324.0), color: INK, size: 19.0, weight: SemiBold),
                Row(
                    items_center,
                    gap: 5.0,
                    children: [
                        Icon(IconKind::Heart, size: 14.0, color: Rgba::hex(0xFF5D73)),
                        Text(format!("{beat}   5:24 /km"), color: DIM, size: 13.0, weight: Medium),
                    ],
                ),
            ],
        )
    )
}

fn digits(arena: &mut UiArena, round: bool) -> NodeId {
    let size = if round { 78.0 } else { 98.0 };
    let line = |arena: &mut UiArena, s: &str, color: u32| {
        // Digits have no parts below the line, so the rows can sit close.

        ui!(arena =>
            Row(
                h: size * 0.86,
                items_center,
                child: Text(s, color: Rgba::hex(color), size: size, weight: SemiBold),
            )
        )
    };
    ui!(arena =>
        Column(items_center, children: [line(arena, "10", 0xFFB86B), line(arena, "09", 0xFF6F91)])
    )
}

/// Sender, subject, message and time.
const MAIL: [(&str, &str, &str, &str); 5] = [
    (
        "Ines Falk",
        "The kiln is free on Friday",
        "I moved the glaze test, so the big kiln is yours from eight. Bring the tall vases first, they need the lower shelf. I leave the key with Tom.",
        "9:52",
    ),
    (
        "Tom Aker",
        "Two boxes for the market",
        "The van has room for two more boxes. If you pack them tonight I can take them at six. Please write the price on the bottom of each cup.",
        "9:20",
    ),
    (
        "Sana Rao",
        "Photos from the workshop",
        "Eleven good ones, and one where everybody blinks. Pick three for the poster and I print them on Monday.",
        "Tue",
    ),
    (
        "Harbour Print",
        "Your labels are ready",
        "400 labels on uncoated paper, ready at the counter until Saturday. Bring this message with you.",
        "Tue",
    ),
    (
        "Lena Voss",
        "Tea next week?",
        "I am in town from Wednesday. The small place at the bridge has its garden open again.",
        "Mon",
    ),
];

fn inbox(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let folded = flag(arena, cx.i, 0, false);
    // 0 is the list, the rest are messages.
    let read = pick(arena, cx.i, 1, MAIL.len() + 1, 1);
    let metal = pick(arena, cx.i, 2, 4, 1);
    // Closed, the outer screen shows this much of the 560 px page.
    let outer = 251.0;
    let room = cx.w - if cx.narrow() { 48.0 } else { 104.0 };
    let device = ui!(arena, cx.t =>
        DeviceMockup(
            DeviceKind::Foldable,
            Row(
                w_full,
                h_full,
                children: [
                    if !folded || read == 0 {
                        mail_list(arena, cx, if folded { outer } else { 280.0 }, read)
                    }
                    if !folded || read > 0 {
                        let width = if folded { outer } else { 280.0 };
                        message(arena, cx, width, read, folded)
                    }
                ],
            ),
            id: key(cx.i, 20),
            screen_width: 560.0,
            folded: folded,
            finish: finish(metal),
            tilt: DeviceTilt::Interactive3d,
            scale: (room / 520.0).min(1.1),
        )
    );
    let tall = if cx.narrow() { 330.0 } else { 570.0 };
    let stage = wall(arena, cx, 1, tall, vec![device]);
    let label = if folded { "Unfold" } else { "Fold" };
    let tools = ui!(arena, cx.t =>
        Row(
            wrap,
            w_full,
            items_center,
            gap: 12.0,
            children: [
                Button(
                    label,
                    variant: ButtonVariant::Primary,
                    size: ButtonSize::Sm,
                    on_click: toggle(cx.i, 0),
                ),
                finishes(arena, cx, 2, metal),
            ],
        )
    );
    page(arena, cx, vec![stage, tools])
}

fn mail_list(arena: &mut UiArena, cx: &Cx, width: f32, read: usize) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    ui!(arena, t =>
        Column(
            w: width,
            h_full,
            shrink_0,
            px: 10.0,
            py: 14.0,
            gap: 4.0,
            children: [
                Container(
                    px: 8.0,
                    child: Text("Inbox", color: c.text, size: 22.0, weight: SemiBold),
                ),
                for (k, (who, subject, _, when)) in MAIL.iter().enumerate() {
                    let name = ui!(arena, t =>
                        Text(*who, color: c.text, size: 14.0, weight: Medium)
                    );
                    let when = ui!(arena, t => Text(*when, color: c.text_muted, size: 11.0));
                    let on = read == k + 1;
                    Row(
                        w_full,
                        items_center,
                        gap: 11.0,
                        px: 8.0,
                        py: 10.0,
                        rounded: 13.0,
                        clip,
                        hover_bg: c.hover,
                        cursor: CursorStyle::Pointer,
                        on_click: set(cx.i, 1, k + 1),
                        accessible: Accessible::new(AccessRole::Button, *who).selected(on),
                        if on { bg: c.elevated },
                        children: [
                            Avatar(*who, custom_size: 36.0),
                            Column(
                                grow: 1.0,
                                basis_0,
                                min_w: 0.0,
                                gap: 2.0,
                                children: [
                                    Row(
                                        w_full,
                                        items_center,
                                        justify_between,
                                        gap: 12.0,
                                        children: [name, when],
                                    ),
                                    Text(*subject, color: c.text_secondary, size: 12.5, no_wrap),
                                ],
                            ),
                        ],
                    )
                }
            ],
        )
    )
}

/// Message `read`, always `width` wide: the screen covers what does not fit yet.
fn message(arena: &mut UiArena, cx: &Cx, width: f32, read: usize, folded: bool) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    ui!(arena, t =>
        Row(
            grow: 1.0,
            basis_0,
            min_w: 0.0,
            h_full,
            clip,
            bg: c.surface,
            child: Column(
                w: width,
                h_full,
                shrink_0,
                p: 20.0,
                gap: 16.0,
                children: [
                    if folded {
                        let icon = Icon::new(IconKind::ArrowLeft).size(18.0).color(c.text);
                        Row(
                            items_center,
                            gap: 6.0,
                            py: 4.0,
                            cursor: CursorStyle::Pointer,
                            on_click: set(cx.i, 1, 0),
                            accessible: Accessible::new(AccessRole::Button, "Back to the inbox"),
                            children: [
                                icon,
                                Text("Inbox", color: c.text, size: 14.0, weight: Medium),
                            ],
                        )
                    }
                    if let Some((who, subject, words, when)) = read.checked_sub(1).map(|k| MAIL[k]) {
                        let title = ui!(arena, t =>
                            Text(subject, color: c.text, size: 20.0, weight: SemiBold)
                        );
                        let from = ui!(arena, t =>
                            Row(
                                w_full,
                                items_center,
                                gap: 10.0,
                                children: [
                                    Avatar(who, custom_size: 34.0),
                                    two_lines(arena, t, who, when),
                                ],
                            )
                        );
                        let words = ui!(arena, t =>
                            Text(words, color: c.text_secondary, size: 14.5)
                        );
                        title,
                        from,
                        words,
                    } else {
                        Text("Pick a message to read it here.", color: c.text_muted, size: 12.0)
                    }
                ],
            ),
        )
    )
}
