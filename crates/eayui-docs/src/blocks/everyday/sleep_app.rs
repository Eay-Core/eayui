//! A phone page about last night, and the six nights before it.

use super::devices::wall;
use super::*;
use eayui_components::{DeviceKind, DeviceMockup, DeviceTilt, ui};
use eayui_core::auto_drag_action;

pub(super) const FAMILY: Family = &[(
    entry(
        (
            427,
            "mobile-sleep-week",
            "Sleep Week",
            "Seven Nights on a Phone",
        ),
        (BlockCategory::MobileViews, "Health"),
        "Tap a night, then slide a finger along it.",
        "The bars at the bottom are the week. The line above is one night, from light sleep down to deep. Slide along it to read what happened at three in the morning.",
        &["device-mockup", "icon"],
    ),
    sleep,
)];

const AWAKE: usize = 0;
const DREAM: usize = 1;
const LIGHT: usize = 2;
const DEEP: usize = 3;
const STAGES: [(&str, u32); 4] = [
    ("Awake", 0xF2A65A),
    ("Dreaming", 0xB79CFF),
    ("Light", 0x6F9BFF),
    ("Deep", 0x3F5BD9),
];
const DAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];
/// Minutes after midnight the night began (before midnight is below zero), and its pieces of
/// a quarter of an hour: `a`wake, d`r`eaming, `l`ight, `d`eep.
const NIGHTS: [(i32, &str); 7] = [
    (-45, "alllddddlllrrlllddddllrrrllllddlrrrla"),
    (-10, "aallllddddllrrllllddllarrrlllrrra"),
    (-75, "allddddddlllrrrllldddllrrrrlllldllrrrlla"),
    (25, "aaallllddllrraallllddlllrrla"),
    (60, "alllldddllrrrlllldlllrrrrllllrrrrlla"),
    (85, "aalllddddlllrrlllddlllrrrlllllrrrrrllla"),
    (-30, "allldddddllrrrllldddlllrrrllllddllrrrrla"),
];
/// Pieces the longest night can have.
const LONGEST: usize = 40;
const INK: Rgba = Rgba::rgba8(243, 244, 250, 255);
const DIM: Rgba = Rgba::rgba8(148, 153, 178, 255);
const PANEL: Rgba = Rgba::rgba8(26, 28, 46, 255);

fn stage(letter: u8) -> usize {
    match letter {
        b'a' => AWAKE,
        b'r' => DREAM,
        b'l' => LIGHT,
        _ => DEEP,
    }
}

/// Pieces of each stage in a night.
fn count(night: usize) -> [usize; 4] {
    let mut out = [0; 4];
    for letter in NIGHTS[night].1.bytes() {
        out[stage(letter)] += 1;
    }
    out
}

/// Pieces that were slept.
fn slept(night: usize) -> usize {
    count(night)[1..].iter().sum()
}

/// `n` quarters of an hour as `7 h 15`.
fn hours(n: usize) -> String {
    format!("{} h {:02}", n / 4, n % 4 * 15)
}

/// Clock time `minutes` after midnight.
fn time(minutes: i32) -> String {
    let m = minutes.rem_euclid(24 * 60);
    format!("{}:{:02}", m / 60, m % 60)
}

fn sleep(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let room = cx.w - if cx.narrow() { 48.0 } else { 104.0 };
    let app = app(arena, cx);
    let phone = ui!(arena, cx.t =>
        DeviceMockup(
            DeviceKind::Iphone,
            app,
            id: key(cx.i, 20),
            screen_width: 330.0,
            screen_bg: Rgba::hex(0x0E1020),
            finish: super::devices::finish(1),
            tilt: DeviceTilt::Flat,
            scale: (room / 330.0).min(1.0),
        )
    );
    let stage = wall(arena, cx, 3, 0.0, vec![phone]);
    page(arena, cx, vec![stage])
}

fn app(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let t = cx.t;
    let night = pick(arena, cx.i, 0, NIGHTS.len(), 6);
    let at = arena.auto_ratio(key(cx.i, 1), 0.42);
    let (began, pieces) = NIGHTS[night];
    let len = pieces.len();
    let here = ((at * len as f32) as usize).min(len - 1);
    let now = stage(pieces.as_bytes()[here]);
    let (name, hex) = STAGES[now];
    let mean = (0..7).map(slept).sum::<usize>() / 7;
    let own = slept(night);
    let note = match own.cmp(&mean) {
        std::cmp::Ordering::Greater => format!("{} more than usual", hours(own - mean)),
        std::cmp::Ordering::Less => format!("{} less than usual", hours(mean - own)),
        std::cmp::Ordering::Equal => "As long as usual".to_string(),
    };

    // One night: a bar for each stretch in one stage, on the height of that stage.
    const ROW: f32 = 34.0;
    let mut runs: Vec<(usize, bool, f32)> = Vec::new();
    for (k, letter) in pieces.bytes().enumerate() {
        let (s, on) = (stage(letter), k == here);
        match runs.last_mut().filter(|r| (r.0, r.1) == (s, on)) {
            Some(run) => run.2 += 1.0,
            None => runs.push((s, on, 1.0)),
        }
    }
    let mut line = Vec::new();
    for (s, on, long) in runs {
        let color = Rgba::hex(STAGES[s].1);
        line.push(ui!(arena, t =>
            Column(
                grow: long,
                basis_0,
                h_full,
                pt: s as f32 * ROW + 3.0,
                child: Container(w_full, h: ROW - 6.0, bg: if on { INK } else { color }),
            )
        ));
    }
    let chart = ui!(arena, t =>
        Row(
            w_full,
            h: ROW * 4.0,
            cursor: CursorStyle::Pointer,
            on_drag: Action::from_id(auto_drag_action(key(cx.i, 1))),
            accessible: Accessible::new(AccessRole::Slider, "Time of the night")
                .value(format!("{}, {name}", time(began + here as i32 * 15))),
            children: [..line],
        )
    );
    let reading = ui!(arena, t =>
        Row(
            w_full,
            items_center,
            justify_between,
            children: [
                Row(
                    items_center,
                    gap: 7.0,
                    children: [
                        Container(w: 9.0, h: 9.0, rounded: 5.0, bg: Rgba::hex(hex)),
                        Text(name, color: INK, size: 14.0, weight: SemiBold, no_wrap),
                    ],
                ),
                Text(
                    time(began + here as i32 * 15),
                    color: INK,
                    size: 14.0,
                    family: Mono,
                    no_wrap,
                ),
            ],
        )
    );
    let ends = ui!(arena, t =>
        Row(
            w_full,
            justify_between,
            children: [
                Text(time(began), color: DIM, size: 11.0, no_wrap),
                Text(time(began + len as i32 * 15), color: DIM, size: 11.0, no_wrap),
            ],
        )
    );
    let mut parts = Vec::new();
    for (s, n) in count(night).into_iter().enumerate().rev() {
        let (name, hex) = STAGES[s];
        parts.push(ui!(arena, t =>
            Column(
                grow: 1.0,
                basis_0,
                min_w: 0.0,
                gap: 5.0,
                children: [
                    Container(w: 18.0, h: 4.0, rounded: 2.0, bg: Rgba::hex(hex)),
                    Text(hours(n), color: INK, size: 12.5, weight: SemiBold, no_wrap),
                    Text(name, color: DIM, size: 11.0, no_wrap),
                ],
            )
        ));
    }

    let mut week = Vec::new();
    for (k, day) in DAYS.iter().enumerate() {
        let on = k == night;
        let high = slept(k) as f32 / LONGEST as f32 * 100.0;
        week.push(ui!(arena, t =>
            Column(
                grow: 1.0,
                basis_0,
                h: 126.0,
                items_center,
                justify_end,
                gap: 7.0,
                cursor: CursorStyle::Pointer,
                on_click: set(cx.i, 0, k),
                accessible: Accessible::new(
                    AccessRole::Button,
                    format!("{day}, {}", hours(slept(k))),
                )
                .selected(on),
                children: [
                    Container(
                        w: 20.0,
                        h: high,
                        rounded: 7.0,
                        bg: if on { Rgba::hex(0x8FB0FF) } else { Rgba::hex(0x343A5E) },
                    ),
                    Text(
                        &day[..1],
                        color: if on { INK } else { DIM },
                        size: 11.5,
                        weight: Medium,
                    ),
                ],
            )
        ));
    }
    ui!(arena, t =>
        Column(
            w_full,
            h_full,
            px: 20.0,
            pt: 24.0,
            pb: 28.0,
            gap: 18.0,
            children: [
                Column(
                    gap: 4.0,
                    children: [
                        Text(format!("Night to {}", DAYS[night]), color: DIM, size: 13.0),
                        Text(hours(own), color: INK, size: 38.0, weight: SemiBold, no_wrap),
                        Text(note, color: DIM, size: 13.0),
                    ],
                ),
                Column(
                    w_full,
                    p: 14.0,
                    gap: 12.0,
                    rounded: 20.0,
                    bg: PANEL,
                    children: [reading, chart, ends],
                ),
                Row(w_full, gap: 8.0, px: 4.0, children: [..parts]),
                Container(grow: 1.0),
                Row(w_full, p: 14.0, rounded: 20.0, bg: PANEL, children: [..week]),
            ],
        )
    )
}
