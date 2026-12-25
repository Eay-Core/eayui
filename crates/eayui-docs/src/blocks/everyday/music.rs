//! Music: a player that follows the words, and a library with a small player under it.

use super::carousel::clock;
use super::chat::round;
use super::*;
use eayui_components::{LyricsMotion, LyricsView, VinylRecord, ui};
use eayui_core::auto_drag_action;

pub(super) const FAMILY: Family = &[
    (
        entry(
            (
                346,
                "music-now-playing",
                "Now Playing",
                "Now Playing with Lyrics",
            ),
            (BlockCategory::Music, "Players"),
            "Cover, controls and the words, which move along with the song.",
            "Tap a line to sing it again from there. The bar can be tapped too, and the song stops at its end.",
            &["icon"],
        ),
        playing,
    ),
    (
        entry(
            (
                347,
                "music-library",
                "Library",
                "Library with a Mini Player",
            ),
            (BlockCategory::Music, "Libraries"),
            "Songs filtered by mood, with the one that plays in a bar below.",
            "Tap a song to play it. The bars next to it dance only while the music runs.",
            &["icon"],
        ),
        library,
    ),
    (
        entry(
            (
                403,
                "music-turntable",
                "Turntable",
                "Turntable with Running Lyrics",
            ),
            (BlockCategory::Music, "Players"),
            "A record that spins under its arm, next to the words of the song.",
            "Turn the record by hand to look for a place, or tap a line to hear it again. The record runs out when the music stops.",
            &["vinyl-record", "lyrics-view", "icon"],
        ),
        turntable,
    ),
];

const LINES: [(f32, &str); 6] = [
    (0.0, "Leave the kettle on for me"),
    (5.0, "I am one more hill away"),
    (10.0, "All the windows on the sea"),
    (15.0, "turn to copper, turn to grey"),
    (20.0, "Leave the kettle on for me"),
    (25.0, "I was never going to stay away"),
];
const SONG: f32 = 32.0;
/// Pieces of the bar that can be tapped.
const TICKS: usize = 32;

pub(super) fn time(seconds: f32) -> String {
    format!("{}:{:02}", seconds as u32 / 60, seconds as u32 % 60)
}

/// Thin bar filled up to `share`.
pub(super) fn line(arena: &mut UiArena, t: &EayTheme, share: f32) -> NodeId {
    let part = |arena: &mut UiArena, grow: f32, color: Rgba| {
        ui!(arena, t =>
            Container(grow: grow, basis_0, h_full, bg: color)
        )
    };
    ui!(arena, t =>
        Row(
            w_full,
            h: 4.0,
            rounded: 2.0,
            clip,
            children: [
                part(arena, share, t.colors.accent),
                part(arena, 1.0 - share, t.colors.border),
            ],
        )
    )
}

pub(super) fn play_button(arena: &mut UiArena, cx: &Cx, slot: u64) -> NodeId {
    let c = &cx.t.colors;
    let look = if flag(arena, cx.i, slot, false) {
        (IconKind::Pause, "Pause")
    } else {
        (IconKind::Play, "Play")
    };
    round(
        arena,
        cx.t,
        look,
        (c.on_accent, c.accent),
        toggle(cx.i, slot),
    )
}

fn playing(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    if let Some(tick) = asked(arena, cx.i, 6, TICKS) {
        arena.set_auto_f32(key(cx.i, 1), tick as f32 * SONG / TICKS as f32);
    }
    let at = clock(arena, cx, 0, SONG);
    let loved = flag(arena, cx.i, 7, true);
    let now = LINES.iter().rposition(|l| l.0 <= at).unwrap_or(0);

    let cover = scenery(arena, 2, 250.0, t.radius.lg);
    let title = ui!(arena, t =>
        Row(
            w_full,
            items_center,
            gap: 10.0,
            children: [
                two_lines(arena, t, "Copper Windows", "Marta & the Tides"),
                round(
                    arena,
                    t,
                    (IconKind::Heart, "Love this song"),
                    if loved {
                        (c.danger, c.danger.with_alpha(0.14))
                    } else {
                        (c.text_muted, c.elevated)
                    },
                    toggle(cx.i, 7),
                ),
            ],
        )
    );
    let (done, left) = (
        ui!(arena, t =>
            Text(time(at), color: c.text_muted, size: 11.0, family: Mono, no_wrap)
        ),
        ui!(arena, t =>
            Text(
                format!("-{}", time(SONG - at)),
                color: c.text_muted,
                size: 11.0,
                family: Mono,
                no_wrap,
            )
        ),
    );
    let tick_of = |k: usize| (LINES[k].0 / SONG * TICKS as f32) as usize + 1;
    let quiet = (c.text, c.elevated);
    let player = ui!(arena, t =>
        Column(
            w_full,
            gap: 6.0,
            children: [
                Row(
                    w_full,
                    h: 20.0,
                    items_center,
                    children: [
                        line(arena, t, at / SONG),
                        Row(
                            absolute,
                            inset_all: 0.0,
                            children: [
                                for k in 0..TICKS {
                                    Container(
                                        grow: 1.0,
                                        h_full,
                                        cursor: CursorStyle::Pointer,
                                        on_click: set(cx.i, 6, k + 1),
                                        tab_stop: (false,),
                                    )
                                }
                            ],
                        ),
                    ],
                ),
                Row(w_full, items_center, justify_between, gap: 12.0, children: [done, left]),
                Row(
                    w_full,
                    justify_center,
                    child: Row(
                        items_center,
                        gap: 14.0,
                        children: [
                            round(
                                arena,
                                t,
                                (IconKind::SkipBack, "Line before"),
                                quiet,
                                set(cx.i, 6, tick_of(now.saturating_sub(1))),
                            ),
                            play_button(arena, cx, 0),
                            round(
                                arena,
                                t,
                                (IconKind::SkipForward, "Next line"),
                                quiet,
                                set(cx.i, 6, tick_of((now + 1).min(LINES.len() - 1))),
                            ),
                        ],
                    ),
                ),
            ],
        )
    );
    let words = ui!(arena, t =>
        Column(
            w_full,
            gap: 4.0,
            children: [
                Text("LYRICS", color: c.text_muted, size: 11.0, family: Mono, no_wrap),
                for (k, (_, s)) in LINES.iter().enumerate() {
                    let near = arena.animate_spring(key(cx.i, 8 + k as u64), f32::from(k == now));
                    let color = c.text_muted.with_alpha(0.55).lerp(c.text, near.clamp(0.0, 1.0));
                    Container(
                        w_full,
                        py: 4.0,
                        cursor: CursorStyle::Pointer,
                        on_click: set(cx.i, 6, tick_of(k)),
                        child: Text(*s, color: color, size: 18.0, weight: SemiBold),
                    )
                }
            ],
        )
    );
    let body = split(
        arena,
        cx,
        (vec![cover, title, player], 1.0),
        (vec![words], 1.1),
    );
    page(arena, cx, vec![body])
}

const MOODS: [&str; 4] = ["All", "Calm", "Bright", "Late"];
/// Title, artist, seconds, mood, colours.
const SONGS: [(&str, &str, f32, usize, usize); 6] = [
    ("Copper Windows", "Marta & the Tides", 32.0, 1, 2),
    ("Second Breakfast", "Olive Row", 27.0, 2, 4),
    ("Night Bus 14", "Kade Sol", 41.0, 3, 6),
    ("Paper Boats", "Ines Moreau", 36.0, 1, 3),
    ("Corner Shop Disco", "The Till Girls", 29.0, 2, 7),
    ("Last Train, Blue Seat", "Kade Sol", 44.0, 3, 0),
];

fn library(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let mood = pick(arena, cx.i, 6, MOODS.len(), 0);
    let song = pick(arena, cx.i, 7, SONGS.len(), 0);
    // A new song starts from its beginning and plays.
    let last = arena.auto_int(key(cx.i, 8), song as i64, 0, 99) as usize;
    if last != song {
        arena.auto_state_action(set(cx.i, 8, song).id());
        arena.set_auto_f32(key(cx.i, 1), 0.0);
        if !flag(arena, cx.i, 0, false) {
            arena.auto_state_action(toggle(cx.i, 0).id());
        }
    }
    let at = clock(arena, cx, 0, SONGS[song].2);
    let runs = flag(arena, cx.i, 0, false);

    let title = heading(arena, t, "Your songs", "Six kept, two new this week", 21.0);
    let moods = ui!(arena, t =>
        Row(
            wrap,
            w_full,
            items_center,
            gap: 6.0,
            children: [
                for (k, m) in MOODS.iter().enumerate() {
                    chip(arena, t, m, k == mood, set(cx.i, 6, k))
                }
            ],
        )
    );
    let mut list = Vec::new();
    for (k, (name, artist, secs, kind, seed)) in SONGS.iter().enumerate() {
        if mood != 0 && mood != *kind {
            continue;
        }
        let on = k == song;
        let art = ui!(arena, t =>
            Container(
                w: 40.0,
                shrink_0,
                child: scenery(arena, *seed, 40.0, 8.0),
            )
        );
        let words = two_lines(arena, t, name, artist);
        let mut kids = vec![art, words];
        if on {
            let bars = ui!(arena, t =>
                Row(
                    h: 16.0,
                    items_end,
                    gap: 2.0,
                    children: [
                        for b in 0..4 {
                            let beat =
                                (arena.elapsed_secs * (5.0 + b as f32) + b as f32 * 1.7).sin();
                            let h = if runs { 9.0 + 6.0 * beat } else { 4.0 };
                            Container(w: 3.0, h: h, rounded: 1.5, bg: c.accent)
                        }
                    ],
                )
            );
            kids.push(bars);
        }
        kids.push(ui!(arena, t =>
            Text(time(*secs), color: c.text_muted, size: 11.0, family: Mono, no_wrap)
        ));
        list.push(choice(arena, t, (name, on), kids, set(cx.i, 7, k)));
    }
    let list = ui!(arena, t => Column(w_full, gap: 6.0, children: [..list]));

    let (name, artist, secs, _, seed) = SONGS[song];
    let mini = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 12.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                Row(
                    w_full,
                    items_center,
                    gap: 12.0,
                    children: [
                        Container(
                            w: 44.0,
                            shrink_0,
                            child: scenery(arena, seed, 44.0, 10.0),
                        ),
                        two_lines(arena, t, name, artist),
                        if !cx.narrow() {
                            Text(
                                format!("{} of {}", time(at), time(secs)),
                                color: c.text_muted,
                                size: 11.0,
                                family: Mono,
                                no_wrap,
                            )
                        }
                        play_button(arena, cx, 0),
                        round(
                            arena,
                            t,
                            (IconKind::SkipForward, "Next song"),
                            (c.text, c.elevated),
                            set(cx.i, 7, (song + 1) % SONGS.len()),
                        ),
                    ],
                ),
                line(arena, t, at / secs),
            ],
        )
    );
    page(arena, cx, vec![title, moods, list, mini])
}

fn turntable(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    if let Some(k) = asked(arena, cx.i, 6, LINES.len()) {
        arena.set_auto_f32(key(cx.i, 1), LINES[k].0);
    }
    // A hand on the record moves the song.
    let turned = arena.auto_ratio(key(cx.i, 7), 0.0);
    if (turned - arena.auto_f32(key(cx.i, 8), 0.0)).abs() > f32::EPSILON {
        arena.set_auto_f32(key(cx.i, 8), turned);
        arena.set_auto_f32(key(cx.i, 1), turned * SONG);
    }
    let at = clock(arena, cx, 0, SONG);
    let runs = flag(arena, cx.i, 0, false);
    let now = LINES.iter().rposition(|l| l.0 <= at).unwrap_or(0);

    // The deck and the arm need two fifths more width than the record.
    let room = if cx.narrow() { cx.w } else { cx.w * 0.5 };
    let size = ((room - 60.0) / 1.42).clamp(150.0, 270.0);
    let cover = scenery(arena, 2, size * 0.36, 0.0);
    let deck = ui!(arena, t =>
        Row(
            w_full,
            justify_center,
            child: VinylRecord(
                runs,
                size: size,
                deck: true,
                progress: at / SONG,
                cover: cover,
                label: "Copper Windows",
                on_toggle: toggle(cx.i, 0),
                on_drag: Action::from_id(auto_drag_action(key(cx.i, 7))),
            ),
        )
    );
    let quiet = (c.text, c.elevated);
    let bar = ui!(arena, t =>
        Column(
            w_full,
            gap: 14.0,
            children: [
                Row(
                    w_full,
                    items_center,
                    gap: 10.0,
                    children: [
                        two_lines(arena, t, "Copper Windows", "Marta & the Tides"),
                        round(
                            arena,
                            t,
                            (IconKind::SkipBack, "Line before"),
                            quiet,
                            set(cx.i, 6, now.saturating_sub(1) + 1),
                        ),
                        play_button(arena, cx, 0),
                        round(
                            arena,
                            t,
                            (IconKind::SkipForward, "Next line"),
                            quiet,
                            set(cx.i, 6, (now + 1).min(LINES.len() - 1) + 1),
                        ),
                    ],
                ),
                line(arena, t, at / SONG),
            ],
        )
    );
    let tall = if cx.narrow() { 220.0 } else { 340.0 };
    let words = ui!(arena, t =>
        LyricsView(
            LINES,
            at,
            height: tall,
            motion: LyricsMotion::Sweep,
            on_line: |k| set(cx.i, 6, k + 1),
        )
    );
    let body = split(arena, cx, (vec![deck, bar], 1.0), (vec![words], 1.0));
    page(arena, cx, vec![body])
}
