//! Desktop widgets for `glass-01` (clock, weather, music, calendar,
//! reminders). Each one is a liquid-glass card whose state lives in arena
//! auto-state, so the block is fully interactive without app handlers.

use eayui_components::{AnimatePreset, AnimatedSwitcher, Icon, IconKind, LiquidGlass};
use eayui_core::{
    CursorStyle, DivBuilder, EayTheme, FontWeight, Gradient, NodeId, Rgba, UiArena,
    auto_set_action, auto_step_action, auto_toggle_action, div, text, text_weighted,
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

pub(super) fn icon(arena: &mut UiArena, theme: &EayTheme, kind: IconKind, size: f32) -> NodeId {
    Icon::new(kind).size(size).color(WHITE).build(arena, theme)
}

pub(super) fn label(
    arena: &mut UiArena,
    s: impl Into<String>,
    size: f32,
    weight: FontWeight,
) -> NodeId {
    text_weighted(arena, s, WHITE, size, weight)
}

/// A liquid-glass widget card of the given size.
pub(super) fn card(w: f32, h: f32) -> DivBuilder {
    div()
        .col()
        .w(w)
        .h(h)
        .shrink_0()
        .p(16.0)
        .gap(6.0)
        .rounded(26.0)
        .liquid_glass(GLASS)
}

/// Opens app `app` (or closes it when it is already open).
pub(super) fn open_action(arena: &mut UiArena, app: u16) -> u64 {
    let open = arena.auto_int(OPEN, 0, 0, 16) as u16;
    auto_set_action(OPEN, if open == app + 1 { 0 } else { app + 1 })
}

pub(super) fn clock_widget(arena: &mut UiArena, theme: &EayTheme, s: f32) -> NodeId {
    let day = label(arena, "THURSDAY", 11.0, FontWeight::SemiBold);
    let time = label(arena, "9:41", 46.0, FontWeight::Bold);
    let date = text(arena, "17 December", SOFT, 13.0);
    let alarm = div()
        .row()
        .items_center()
        .gap(6.0)
        .children([
            Icon::new(IconKind::Clock)
                .size(12.0)
                .color(SOFT)
                .build(arena, theme),
            text(arena, "Alarm 06:30", SOFT, 11.5),
        ])
        .build(arena);
    card(s, s)
        .justify_between()
        .children([day, time, date, alarm])
        .build(arena)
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
    let head = div()
        .row()
        .items_center()
        .gap(4.0)
        .children([
            label(arena, city, 13.0, FontWeight::SemiBold),
            Icon::new(IconKind::MapPin)
                .size(11.0)
                .color(SOFT)
                .build(arena, theme),
        ])
        .build(arena);
    let deg = label(arena, format!("{anim_temp}°"), 40.0, FontWeight::Medium);
    let glyph = icon(arena, theme, kind, 20.0);
    let c = text(arena, cond, WHITE, 12.0);
    let range = text(arena, format!("H:{hi}°  L:{lo}°"), SOFT, 11.5);
    let meta = AnimatedSwitcher::new(
        0x6C51_C002,
        i as u64,
        div()
            .col()
            .gap(3.0)
            .children([glyph, c, range])
            .build(arena),
    )
    .preset(AnimatePreset::Fade)
    .motion(theme.motion)
    .build(arena);
    card(s, s)
        .justify_between()
        .cursor(CursorStyle::Pointer)
        .hover_bg(WHITE.with_alpha(0.06))
        .on_click(eayui_core::Action::from_id(next))
        .children([head, deg, meta])
        .build(arena)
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
    div()
        .w(d)
        .h(d)
        .shrink_0()
        .rounded(d * 0.18)
        .bg_gradient(Gradient::linear_stops(
            150.0,
            &[
                Rgba::hex(0xC2A27A),
                Rgba::hex(0x6B4F3A),
                Rgba::hex(0x2B2320),
            ],
        ))
        .row()
        .items_center()
        .justify_center()
        .child(icon(arena, theme, IconKind::Music, d * 0.36))
        .build(arena)
}

fn equalizer(arena: &mut UiArena, playing: bool) -> NodeId {
    let t = arena.elapsed_secs;
    let bars: Vec<NodeId> = (0..4)
        .map(|i| {
            let k = 1.7 + i as f32 * 0.9;
            let h = if playing {
                5.0 + 9.0 * (0.5 + 0.5 * (t * k * 3.0).sin())
            } else {
                4.0
            };
            div().w(3.0).h(h).rounded(1.5).bg(SOFT).build(arena)
        })
        .collect();
    div()
        .row()
        .h(16.0)
        .items_end()
        .gap(2.0)
        .children(bars)
        .build(arena)
}

/// Play/pause + progress row, shared by the widget and the Music window.
pub(super) fn transport(arena: &mut UiArena, theme: &EayTheme, w: f32) -> NodeId {
    let (playing, p) = track_progress(arena);
    let fill = div().w(w * p).h(4.0).rounded(2.0).bg(WHITE).build(arena);
    let bar = div()
        .w(w)
        .h(4.0)
        .rounded(2.0)
        .bg(FAINT)
        .child(fill)
        .build(arena);
    let times = div()
        .row()
        .w(w)
        .justify_between()
        .children([
            text(arena, time_label(214.0 * p), SOFT, 10.5),
            text(
                arena,
                format!("-{}", time_label(214.0 * (1.0 - p))),
                SOFT,
                10.5,
            ),
        ])
        .build(arena);
    let btn = |arena: &mut UiArena, kind, d: f32, action| {
        let g = icon(arena, theme, kind, d * 0.44);
        div()
            .w(d)
            .h(d)
            .rounded(d / 2.0)
            .row()
            .items_center()
            .justify_center()
            .cursor(CursorStyle::Pointer)
            .hover_bg(WHITE.with_alpha(0.12))
            .on_click(eayui_core::Action::from_id(action))
            .child(g)
            .build(arena)
    };
    let back = btn(arena, IconKind::SkipBack, 34.0, auto_step_action(TRACK, -1));
    let play_kind = if playing {
        IconKind::Pause
    } else {
        IconKind::Play
    };
    let play = btn(arena, play_kind, 44.0, auto_toggle_action(PLAYING));
    let fwd = btn(
        arena,
        IconKind::SkipForward,
        34.0,
        auto_step_action(TRACK, 1),
    );
    let eq = equalizer(arena, playing);
    let buttons = div()
        .row()
        .w(w)
        .items_center()
        .justify_between()
        .children([eq, back, play, fwd])
        .build(arena);
    div()
        .col()
        .gap(6.0)
        .children([bar, times, buttons])
        .build(arena)
}

pub(super) fn music_widget(arena: &mut UiArena, theme: &EayTheme, w: f32, h: f32) -> NodeId {
    let art = album_art(arena, theme, h - 32.0);
    let track_idx = arena.auto_int(TRACK, 0, 0, TRACKS.len() as i64 - 1) as usize;
    let (name, by) = TRACKS[track_idx];
    let title = label(arena, name, 15.0, FontWeight::SemiBold);
    let artist = text(arena, by, SOFT, 12.5);
    let info_raw = div().col().gap(2.0).children([title, artist]).build(arena);
    let info = AnimatedSwitcher::new(0x6C51_C010, track_idx as u64, info_raw)
        .preset(AnimatePreset::SlideUp)
        .distance(8.0)
        .motion(theme.motion)
        .build(arena);
    let tw = (w - (h - 32.0) - 48.0).max(120.0);
    let tr = transport(arena, theme, tw);
    let right = div()
        .col()
        .grow(1.0)
        .h_full()
        .justify_between()
        .children([info, tr])
        .build(arena);
    card(w, h)
        .row()
        .gap(16.0)
        .children([art, right])
        .build(arena)
}

/// Day-of-month grid for December 2026 (1 Dec is a Tuesday), today = 17.
pub(super) fn month_grid(arena: &mut UiArena, cell: f32, font: f32) -> NodeId {
    let mut rows = Vec::new();
    let head: Vec<NodeId> = ["S", "M", "T", "W", "T", "F", "S"]
        .iter()
        .map(|d| {
            let t = text(arena, *d, SOFT, font * 0.9);
            div().w(cell).row().justify_center().child(t).build(arena)
        })
        .collect();
    rows.push(div().row().children(head).build(arena));
    let mut day = 1 - 2_i32;
    while day <= 31 {
        let cells: Vec<NodeId> = (0..7)
            .map(|_| {
                let d = day;
                day += 1;
                let mut cellb = div().w(cell).h(cell).row().items_center().justify_center();
                if (1..=31).contains(&d) {
                    let today = d == 17;
                    if today {
                        cellb = cellb.rounded(cell / 2.0).bg(Rgba::hex(0xFF453A));
                    }
                    let col = if today { WHITE } else { WHITE.with_alpha(0.86) };
                    let wgt = if today {
                        FontWeight::Bold
                    } else {
                        FontWeight::Regular
                    };
                    cellb = cellb.child(text_weighted(arena, d.to_string(), col, font, wgt));
                }
                cellb.build(arena)
            })
            .collect();
        rows.push(div().row().children(cells).build(arena));
    }
    div().col().gap(1.0).children(rows).build(arena)
}

pub(super) fn calendar_widget(arena: &mut UiArena, s: f32) -> NodeId {
    let head = text_weighted(
        arena,
        "DECEMBER",
        Rgba::hex(0xFF6961),
        11.0,
        FontWeight::Bold,
    );
    let grid = month_grid(arena, (s - 32.0) / 7.0, 10.0);
    let open = open_action(arena, APP_CALENDAR);
    card(s, s)
        .p(14.0)
        .cursor(CursorStyle::Pointer)
        .on_click(eayui_core::Action::from_id(open))
        .children([head, grid])
        .build(arena)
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
        let check_icon = div()
            .opacity(on_t.clamp(0.0, 1.0))
            .scale(0.55 + 0.45 * on_t)
            .child(
                Icon::new(IconKind::Check)
                    .size(10.0)
                    .color(WHITE)
                    .build(arena, theme),
            )
            .build(arena);
        let mark = div()
            .w(16.0)
            .h(16.0)
            .rounded(8.0)
            .bg(Rgba::hex(0xFF9F0A).with_alpha(on_t.clamp(0.0, 1.0)))
            .border(1.5, SOFT.lerp(Rgba::hex(0xFF9F0A), on_t))
            .row()
            .items_center()
            .justify_center()
            .child(check_icon)
            .build(arena);
        let t = text(arena, *item, WHITE.lerp(FAINT, on_t), 12.0);
        rows.push(
            div()
                .row()
                .items_center()
                .gap(8.0)
                .py(2.0)
                .cursor(CursorStyle::Pointer)
                .on_click(eayui_core::Action::from_id(auto_toggle_action(key)))
                .children([mark, t])
                .build(arena),
        );
    }
    let head = div()
        .row()
        .w_full()
        .justify_between()
        .children([
            text_weighted(
                arena,
                "Reminders",
                Rgba::hex(0xFF9F0A),
                13.0,
                FontWeight::Bold,
            ),
            text(arena, format!("{done}/{}", REMINDERS.len()), SOFT, 12.0),
        ])
        .build(arena);
    let mut kids = vec![head];
    kids.extend(rows);
    card(s, s).gap(5.0).children(kids).build(arena)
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
