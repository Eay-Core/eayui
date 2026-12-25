//! Desktop widgets for `glass-01` (clock, weather, music, calendar,
//! reminders). Each one is a liquid-glass card whose state lives in arena
//! auto-state, so the block is fully interactive without app handlers.

use eayui_components::{AnimatePreset, AnimatedSwitcher, Icon, IconKind, LiquidGlass, ui};
use eayui_core::{
    CursorStyle, EayTheme, FontWeight, Gradient, NodeId, Rgba, UiArena, auto_set_action,
    auto_step_action, auto_toggle_action,
};

pub(super) const WHITE: Rgba = Rgba::rgba8(255, 255, 255, 255);
pub(super) const SOFT: Rgba = Rgba::rgba8(255, 255, 255, 170);
pub(super) const FAINT: Rgba = Rgba::rgba8(255, 255, 255, 90);
pub(super) const GLASS: LiquidGlass = LiquidGlass::REGULAR.dark(true);
pub(super) const THICK: LiquidGlass = LiquidGlass::THICK.dark(true);
pub(super) const CLEAR: LiquidGlass = LiquidGlass::CLEAR.dark(true);

/// Auto-state keys (32-bit) for the whole block.
pub(super) const K: u64 = 0x6C51_0000;
pub(super) const OPEN: u64 = K + 1;
pub(super) const PLAYING: u64 = K + 2;
pub(super) const CITY: u64 = K + 3;
pub(super) const NOTIF_HIDDEN: u64 = K + 4;
pub(super) const FOCUS: u64 = K + 5;
pub(super) const WIFI: u64 = K + 6;
pub(super) const BLUETOOTH: u64 = K + 7;
pub(super) const BRIGHT: u64 = K + 8;
pub(super) const VOLUME: u64 = K + 9;
pub(super) const TRACK: u64 = K + 0x0A;
pub(super) const REMIND: u64 = K + 0x10;
/// Float state (not action-addressed, so any u64 works).
pub(super) const PROGRESS: u64 = 0x6C51_F000_0000_0001;
pub(super) const LAST_T: u64 = 0x6C51_F000_0000_0002;
pub(super) const SEEN: u64 = 0x6C51_F000_0000_0003;
const LAST_TRACK: u64 = 0x6C51_F000_0000_0004;

/// `(title, artist)` of the playlist; skip buttons step through it.
pub(super) const TRACKS: [(&str, &str); 4] = [
    ("Golden Hour", "Dune Atlas"),
    ("Low Tide", "Marlowe"),
    ("Glass Garden", "Kiri & The Sea"),
    ("Slow Orbit", "Northbound"),
];

/// Dock app index of Messages and Music (`OPEN` stores index + 1).
pub(super) const APP_MESSAGES: u16 = 1;
pub(super) const APP_MUSIC: u16 = 2;
pub(super) const APP_CALENDAR: u16 = 3;
pub(super) const APP_SETTINGS: u16 = 6;

/// Opens app `app` (or closes it when it is already open).
pub(super) fn open_action(arena: &mut UiArena, app: u16) -> u64 {
    let open = arena.auto_int(OPEN, 0, 0, 16) as u16;
    auto_set_action(OPEN, if open == app + 1 { 0 } else { app + 1 })
}

pub(super) fn clock_widget(arena: &mut UiArena, theme: &EayTheme, s: f32) -> NodeId {
    let day = ui!(arena, theme => Text("THURSDAY", color: WHITE, size: 11.0, weight: SemiBold));
    let time = ui!(arena, theme => Text("9:41", color: WHITE, size: 46.0, weight: Bold));
    let date = ui!(arena, theme => Text("17 December", color: SOFT, size: 13.0));
    let alarm = ui!(arena, theme =>
        Row(
            items_center,
            gap: 6.0,
            children: [
                Icon(IconKind::Clock, size: 12.0, color: SOFT),
                Text("Alarm 06:30", color: SOFT, size: 11.5),
            ],
        )
    );
    ui!(arena =>
        Column(
            w: s,
            h: s,
            shrink_0,
            p: 16.0,
            gap: 6.0,
            rounded: 26.0,
            liquid_glass: GLASS,
            justify_between,
            children: [day, time, date, alarm],
        )
    )
}

const CITIES: [(&str, i32, IconKind, &str, i32, i32); 4] = [
    ("Bandung", 21, IconKind::CloudSun, "Partly cloudy", 26, 17),
    ("Tokyo", 8, IconKind::Cloud, "Overcast", 11, 4),
    ("Reykjavik", -3, IconKind::Snowflake, "Light snow", 0, -6),
    ("Bali", 29, IconKind::Sun, "Sunny", 31, 25),
];

pub(super) fn weather_widget(arena: &mut UiArena, theme: &EayTheme, s: f32) -> NodeId {
    let i = arena.auto_int(CITY, 0, 0, CITIES.len() as i64 - 1) as usize;
    let (city, temp, kind, cond, hi, lo) = CITIES[i];
    let anim_temp = arena.animate_spring(0x6C51_C001, temp as f32).round() as i32;
    let next = auto_set_action(CITY, ((i + 1) % CITIES.len()) as u16);
    let head = ui!(arena, theme =>
        Row(
            items_center,
            gap: 4.0,
            children: [
                Text(city, color: WHITE, size: 13.0, weight: SemiBold),
                Icon(IconKind::MapPin, size: 11.0, color: SOFT),
            ],
        )
    );
    let deg = ui!(arena, theme =>
        Text(format!("{anim_temp}°"), color: WHITE, size: 40.0, weight: Medium)
    );
    let meta = ui!(arena, theme =>
        AnimatedSwitcher(
            0x6C51_C002,
            i as u64,
            Column(
                gap: 3.0,
                children: [
                    Icon(kind, size: 20.0, color: WHITE),
                    Text(cond, color: WHITE, size: 12.0),
                    Text(format!("H:{hi}°  L:{lo}°"), color: SOFT, size: 11.5),
                ],
            ),
            preset: AnimatePreset::Fade,
            motion: theme.motion,
        )
    );
    ui!(arena =>
        Column(
            w: s,
            h: s,
            shrink_0,
            p: 16.0,
            gap: 6.0,
            rounded: 26.0,
            liquid_glass: GLASS,
            justify_between,
            cursor: CursorStyle::Pointer,
            hover_bg: WHITE.with_alpha(0.06),
            on_click: eayui_core::Action::from_id(next),
            children: [head, deg, meta],
        )
    )
}

/// Advances the shared track position while playing; returns `0..1`.
pub(super) fn track_progress(arena: &mut UiArena) -> (bool, f32) {
    let playing = arena.auto_bool(PLAYING, false);
    let track = arena.auto_int(TRACK, 0, 0, TRACKS.len() as i64 - 1) as f32;
    if arena.auto_f32(LAST_TRACK, track) != track {
        arena.set_auto_f32(LAST_TRACK, track);
        arena.set_auto_f32(PROGRESS, 0.0);
    }
    let now = arena.elapsed_secs;
    let last = arena.auto_f32(LAST_T, now);
    arena.set_auto_f32(LAST_T, now);
    let mut p = arena.auto_f32(PROGRESS, 0.34);
    if playing && !arena.reduced_motion {
        p = (p + (now - last).clamp(0.0, 0.1) / 214.0).fract();
        arena.set_auto_f32(PROGRESS, p);
        // shortcut: redraws every frame while music plays; throttle if GPU cost shows.
        arena.wants_continuous_frame = true;
    }
    (playing, p)
}

fn time_label(secs: f32) -> String {
    let s = secs as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

pub(super) fn album_art(arena: &mut UiArena, theme: &EayTheme, d: f32) -> NodeId {
    ui!(arena, theme =>
        Row(
            w: d,
            h: d,
            shrink_0,
            rounded: d * 0.18,
            bg_gradient: Gradient::linear_stops(
                150.0,
                &[
                    Rgba::hex(0xC2A27A),
                    Rgba::hex(0x6B4F3A),
                    Rgba::hex(0x2B2320),
                ],
            ),
            items_center,
            justify_center,
            child: Icon(IconKind::Music, size: d * 0.36, color: WHITE),
        )
    )
}

fn equalizer(arena: &mut UiArena, playing: bool) -> NodeId {
    let t = arena.elapsed_secs;
    ui!(arena =>
        Row(
            h: 16.0,
            items_end,
            gap: 2.0,
            children: [
                for i in 0..4 {
                    let k = 1.7 + i as f32 * 0.9;
                    let h = if playing {
                        5.0 + 9.0 * (0.5 + 0.5 * (t * k * 3.0).sin())
                    } else {
                        4.0
                    };
                    Container(w: 3.0, h: h, rounded: 1.5, bg: SOFT)
                }
            ],
        )
    )
}

/// Play/pause + progress row, shared by the widget and the Music window.
pub(super) fn transport(arena: &mut UiArena, theme: &EayTheme, w: f32) -> NodeId {
    let (playing, p) = track_progress(arena);
    let btn = |arena: &mut UiArena, kind, d: f32, action| {
        ui!(arena, theme =>
            Row(
                w: d,
                h: d,
                rounded: d / 2.0,
                items_center,
                justify_center,
                cursor: CursorStyle::Pointer,
                hover_bg: WHITE.with_alpha(0.12),
                on_click: eayui_core::Action::from_id(action),
                child: Icon(kind, size: d * 0.44, color: WHITE),
            )
        )
    };
    let play_kind = if playing {
        IconKind::Pause
    } else {
        IconKind::Play
    };
    ui!(arena, theme =>
        Column(
            gap: 6.0,
            children: [
                Container(
                    w: w,
                    h: 4.0,
                    rounded: 2.0,
                    bg: FAINT,
                    child: Container(w: w * p, h: 4.0, rounded: 2.0, bg: WHITE),
                ),
                Row(
                    w: w,
                    justify_between,
                    children: [
                        Text(time_label(214.0 * p), color: SOFT, size: 10.5),
                        Text(
                            format!("-{}", time_label(214.0 * (1.0 - p))),
                            color: SOFT,
                            size: 10.5,
                        ),
                    ],
                ),
                Row(
                    w: w,
                    items_center,
                    justify_between,
                    children: [
                        equalizer(arena, playing),
                        btn(arena, IconKind::SkipBack, 34.0, auto_step_action(TRACK, -1)),
                        btn(arena, play_kind, 44.0, auto_toggle_action(PLAYING)),
                        btn(arena, IconKind::SkipForward, 34.0, auto_step_action(TRACK, 1)),
                    ],
                ),
            ],
        )
    )
}

pub(super) fn music_widget(arena: &mut UiArena, theme: &EayTheme, w: f32, h: f32) -> NodeId {
    let art = album_art(arena, theme, h - 32.0);
    let track_idx = arena.auto_int(TRACK, 0, 0, TRACKS.len() as i64 - 1) as usize;
    let (name, by) = TRACKS[track_idx];
    let tw = (w - (h - 32.0) - 48.0).max(120.0);
    let right = ui!(arena, theme =>
        Column(
            grow: 1.0,
            h_full,
            justify_between,
            children: [
                AnimatedSwitcher(
                    0x6C51_C010,
                    track_idx as u64,
                    Column(
                        gap: 2.0,
                        children: [
                            Text(name, color: WHITE, size: 15.0, weight: SemiBold),
                            Text(by, color: SOFT, size: 12.5),
                        ],
                    ),
                    preset: AnimatePreset::SlideUp,
                    distance: 8.0,
                    motion: theme.motion,
                ),
                transport(arena, theme, tw),
            ],
        )
    );
    ui!(arena =>
        Row(
            w: w,
            h: h,
            shrink_0,
            p: 16.0,
            gap: 16.0,
            rounded: 26.0,
            liquid_glass: GLASS,
            children: [art, right],
        )
    )
}

/// Day-of-month grid for December 2026 (1 Dec is a Tuesday), today = 17.
pub(super) fn month_grid(arena: &mut UiArena, cell: f32, font: f32) -> NodeId {
    let mut rows = Vec::new();
    rows.push(ui!(arena =>
        Row(
            children: [
                for d in ["S", "M", "T", "W", "T", "F", "S"].iter() {
                    Row(
                        w: cell,
                        justify_center,
                        child: Text(*d, color: SOFT, size: font * 0.9),
                    )
                }
            ],
        )
    ));
    let mut day = 1 - 2_i32;
    while day <= 31 {
        let cells: Vec<NodeId> = (0..7)
            .map(|_| {
                let d = day;
                day += 1;
                let today = d == 17;
                ui!(arena =>
                    Row(
                        w: cell,
                        h: cell,
                        items_center,
                        justify_center,
                        if today { rounded: cell / 2.0, bg: Rgba::hex(0xFF453A) },
                        children: [
                            if (1..=31).contains(&d) {
                                Text(
                                    d.to_string(),
                                    color: if today { WHITE } else { WHITE.with_alpha(0.86) },
                                    size: font,
                                    weight: if today {
                                        FontWeight::Bold
                                    } else {
                                        FontWeight::Regular
                                    },
                                )
                            }
                        ],
                    )
                )
            })
            .collect();
        rows.push(ui!(arena => Row(children: [..cells])));
    }
    ui!(arena => Column(gap: 1.0, children: [..rows]))
}

pub(super) fn calendar_widget(arena: &mut UiArena, s: f32) -> NodeId {
    let head = ui!(arena => Text("DECEMBER", color: Rgba::hex(0xFF6961), size: 11.0, weight: Bold));
    let grid = month_grid(arena, (s - 32.0) / 7.0, 10.0);
    let open = open_action(arena, APP_CALENDAR);
    ui!(arena =>
        Column(
            w: s,
            h: s,
            shrink_0,
            p: 14.0,
            gap: 6.0,
            rounded: 26.0,
            liquid_glass: GLASS,
            cursor: CursorStyle::Pointer,
            on_click: eayui_core::Action::from_id(open),
            children: [head, grid],
        )
    )
}

const REMINDERS: [&str; 4] = [
    "Ship v0.18",
    "Glass playground",
    "Review PR #42",
    "Water plants",
];

pub(super) fn reminders_widget(arena: &mut UiArena, theme: &EayTheme, s: f32) -> NodeId {
    let mut done = 0;
    let mut rows = Vec::new();
    for (i, item) in REMINDERS.iter().enumerate() {
        let key = REMIND + i as u64;
        let on = arena.auto_bool(key, i == 0);
        let on_t = arena.animate_spring(0x6C51_C100 + i as u64, if on { 1.0 } else { 0.0 });
        done += usize::from(on);
        rows.push(ui!(arena, theme =>
            Row(
                items_center,
                gap: 8.0,
                py: 2.0,
                cursor: CursorStyle::Pointer,
                on_click: eayui_core::Action::from_id(auto_toggle_action(key)),
                children: [
                    Row(
                        w: 16.0,
                        h: 16.0,
                        rounded: 8.0,
                        bg: Rgba::hex(0xFF9F0A).with_alpha(on_t.clamp(0.0, 1.0)),
                        border: (1.5, SOFT.lerp(Rgba::hex(0xFF9F0A), on_t)),
                        items_center,
                        justify_center,
                        child: Container(
                            opacity: on_t.clamp(0.0, 1.0),
                            scale: 0.55 + 0.45 * on_t,
                            child: Icon(IconKind::Check, size: 10.0, color: WHITE),
                        ),
                    ),
                    Text(*item, color: WHITE.lerp(FAINT, on_t), size: 12.0),
                ],
            )
        ));
    }
    let head = ui!(arena, theme =>
        Row(
            w_full,
            justify_between,
            children: [
                Text("Reminders", color: Rgba::hex(0xFF9F0A), size: 13.0, weight: Bold),
                Text(format!("{done}/{}", REMINDERS.len()), color: SOFT, size: 12.0),
            ],
        )
    );
    ui!(arena =>
        Column(
            w: s,
            h: s,
            shrink_0,
            p: 16.0,
            gap: 5.0,
            rounded: 26.0,
            liquid_glass: GLASS,
            children: [head, ..rows],
        )
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn music_should_only_advance_while_playing() {
        let mut arena = UiArena::default();
        let (_, p0) = track_progress(&mut arena);
        arena.elapsed_secs += 0.05;
        assert_eq!(track_progress(&mut arena).1, p0);
        assert!(arena.auto_state_action(auto_toggle_action(PLAYING)));
        arena.elapsed_secs += 0.05;
        let (playing, p1) = track_progress(&mut arena);
        assert!(playing && p1 > p0);
    }

    #[test]
    fn open_action_should_toggle_the_same_app_closed() {
        let mut arena = UiArena::default();
        let a = open_action(&mut arena, APP_MUSIC);
        assert!(arena.auto_state_action(a));
        assert_eq!(arena.auto_int(OPEN, 0, 0, 16), i64::from(APP_MUSIC) + 1);
        let b = open_action(&mut arena, APP_MUSIC);
        assert!(arena.auto_state_action(b));
        assert_eq!(arena.auto_int(OPEN, 0, 0, 16), 0);
    }
}
