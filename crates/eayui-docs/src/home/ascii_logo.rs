//! The eayui brand mark as one large two-layer ASCII art piece (blue rings +
//! white letters) behind the Overview hero.
//!
//! Art generated from `assets/brand/eayui-1024.png` (4x4 supersampled cells:
//! white quadrants -> `#` or an edge glyph like `/ \ _ " [ ]`, blue -> ` .:-=+*`
//! by coverage). Both layers share the same
//! grid so they overlay exactly in a monospace font.

use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div, text_mono, text_no_wrap};

/// Ring layer, drawn in the accent tint.
const RINGS: [&str; 55] = [
    "                                                                                             ",
    "                                                                                             ",
    "                                                                                             ",
    "                                                                                             ",
    "                                                                                             ",
    "                                                                                             ",
    "                              ..                                ..                           ",
    "                          ......                                ......                       ",
    "                       .........                                .........                    ",
    "                    ............                                ............                 ",
    "                 .............                                    .............              ",
    "             .............    .:                                :.    .............          ",
    "          .............    :----                                ---:.    .............       ",
    "       .............    :-------                                -------:    .............    ",
    "     ............   .:----------                                ----------:.   ............  ",
    "    .........    .:---------:.                                    .:---------:.    ......... ",
    "   ........   :----------:.   .-:                               -.   .:----------:   ........",
    "   .......  .---------:.   :=+**+           ::::::::           +**+=:   .:---------.  .......",
    "   ......   -------:    :=*******+-     .-+=        =+-.     -+*******=-    :-------   ......",
    "   ......   ------.   =********+-:   :=+**-          -**+=:   :-+********=:  .------   ......",
    "   .......  ------   *******+-    :=*****-            :*****=:    -+*******   ------   ......",
    "   .......  ------  -******:   -+*******:              :*******+-   -******-  ------   ......",
    "   .......  ------  -*****=  :+*******+:                .+*******+:  =*****-  ------   ......",
    "   .......   -----  -*****:  =******-                      -******+  :*****-  -----   .......",
    "   ........   .:--  -*****:  +*****:                        :*****+  :*****-  --:.   ........",
    "    ..........      -*****:  =*****                          *****+  :*****-      .......... ",
    "     ............    -+***:  =****+                          +****+  :***+-    ............  ",
    "   .   .............    :=:  =***+                            +***+  :=:    .............   .",
    "   ....   ..............     =**+                              +**=     ..............   ....",
    "   ......     .............    -                                -    .............     ......",
    "   ......   :    .............                                    .............    :   ......",
    "   ......   ---:.   ..........                                    ..........   .:---   ......",
    "   ......   ------      .....                                      .....      ------   ......",
    "   ......   ------                      -:            :-                      ------   ......",
    "   ......   ------                     +***+-      :=***+                     ------   ......",
    "   ......   ------                   -+*******+==+*******+-                   ------   ......",
    "   ......   -------                    -=**************=-                    :------   ......",
    "   .......  :-------:.                    :=+******+=:                    .--------:  .......",
    "   .......   :----------:                    :----:                    :----------:   .......",
    "   .........   .:----------:.                                      .:----------:.   .........",
    "    ...........   .:----------:.                                .:----------:.   ........... ",
    "      ............    :-----------:                          .:---------::    ............   ",
    "        ..............   .:----------:                    :----------:.   ..............     ",
    "            .............   .:----------                ----------:.   .............         ",
    "               .............    :--------.            .--------:    .............            ",
    "                  .............    .:-----            -----:.    .............               ",
    "                      .............   .:--.           --:    .............                   ",
    "                         .............                    .............                      ",
    "                            .............              .............                         ",
    "                               ...........            ...........                            ",
    "                                   .......            .......                                ",
    "                                      ....            ....                                   ",
    "                                         .            .                                      ",
    "                                                                                             ",
    "                                                                                             ",
];

/// E-A-Y letter layer, drawn in the text colour.
const LETTERS: [&str; 55] = [
    "                                                                                             ",
    "                                               __                                            ",
    "                                           ._######_,                                        ",
    "                                        _/############_,                                     ",
    "                                    ._/########/\\########\\_,                                 ",
    "                                   /########\"\"    '\"\\########                                ",
    "                                   ######\"            \"\\#####                                ",
    "                                   #####[   _/####\\_     \"\"##                                ",
    "                                   #####\\_/##########\\_                                      ",
    "                                   ######################_,                                  ",
    "                                   #########/\"    \"\\########_                                ",
    "                                   ######/\"   ____   \"\\######                                ",
    "                                   #####[ ._/#######_,  '\"###                                ",
    "                                   ####################_,   \"                                ",
    "                                   ############\"\"#########\\_                                 ",
    "                                   ########/\"      \"\\########                                ",
    "                                   \"####\"\"            '\"#####                                ",
    "                                                         '\"\"`                                ",
    "                                                                                             ",
    "                                             .####,                                          ",
    "                                            .######,                                         ",
    "                                           /########\\                                        ",
    "                                          /##########\\                                       ",
    "                                         /#####/\\#####\\                                      ",
    "                                        /#####/  \\#####\\                                     ",
    "                                       /#####/    \\#####\\                                    ",
    "                                      /#####/      \\#####\\                                   ",
    "                                     /######________######\\,                                 ",
    "                                   .########################,                                ",
    "                                  .##########################,                               ",
    "                                 .######/\"            \"\\######,                              ",
    "                                .######/                \\######,                             ",
    "                               .######`                  '######,                            ",
    "                               #####/`                    '\\#####                            ",
    "                                '\"\"\"                        \"\"\"`                             ",
    "                            /#__                                __#\\                         ",
    "                           /#####\\_                          _/#####\\                        ",
    "                          '\\########\\_                    _/########/`                       ",
    "                             '\"#########_,            ._#########\"\"                          ",
    "                                '\"#########_,      ._#########\"`                             ",
    "                                    \"\\#######\\,  ._#######/\"                                 ",
    "                                       \"\\######__######/\"                                    ",
    "                                         '\\##########/`                                      ",
    "                                           \\########/                                        ",
    "                                            \\######/                                         ",
    "                                            '######`                                         ",
    "                                             ######                                          ",
    "                                             ######                                          ",
    "                                             ######                                          ",
    "                                             ######                                          ",
    "                                             ######                                          ",
    "                                             ######                                          ",
    "                                             ######                                          ",
    "                                             \"\\##/\"                                          ",
    "                                                                                             ",
];

/// Art width in columns (every row is padded to this).
const ART_W: usize = 93;

/// Seconds for the first-render assembly (centre settles first).
const ASSEMBLE_SECS: f32 = 1.9;
/// Seconds without pointer movement or scrolling before the idle shimmer.
const IDLE_SECS: f32 = 7.0;
/// Seconds one idle shimmer wave takes to cross the mark.
const RIPPLE_SECS: f32 = 1.8;
/// Lead time a cell spends as a flickering glyph before it settles.
const FLICKER_SECS: f32 = 0.45;
/// How often per second a row changes. Every change is a new text to shape.
const FLICKER_HZ: f32 = 14.0;

const RING_NOISE: &[u8] = b".:-=+*";
const LETTER_NOISE: &[u8] = b"#%/\\_[]";

/// Animation state of the mark at time `tau` since its current play started.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Play {
    /// First render: cells appear as noise, then settle, centre first.
    Assemble(f32),
    /// Idle: a band of noise sweeps outward over the settled mark.
    Ripple(f32),
    /// Fully settled.
    Still,
}

/// The animation as `row` shows it at `secs`, and its flicker frame. Rows change
/// [`FLICKER_HZ`] times per second and take turns, so no frame has to shape them all.
fn row_beat(play: Play, row: usize, secs: f32) -> (Play, u32) {
    let beat = secs * FLICKER_HZ + row as f32 * 0.618;
    let late = beat.fract() / FLICKER_HZ;
    let play = match play {
        Play::Assemble(tau) => Play::Assemble(tau - late),
        Play::Ripple(tau) => Play::Ripple(tau - late),
        Play::Still => Play::Still,
    };
    (play, beat as u32)
}

/// Cheap integer hash for per-cell randomness.
fn hash(a: u32, b: u32) -> u32 {
    let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^ (h >> 12)
}

/// When cell `(row, col)` settles, `0..~1.45` s: by distance from the centre
/// plus jitter, so the mark grows outward with a ragged edge.
fn settle_at(row: usize, col: usize) -> f32 {
    let dx = (col as f32 / ART_W as f32 - 0.5) * 2.0;
    let dy = (row as f32 / RINGS.len() as f32 - 0.5) * 2.0;
    let d = (dx * dx + dy * dy).sqrt() / std::f32::consts::SQRT_2;
    let jitter = (hash(row as u32, col as u32) % 1000) as f32 / 1000.0;
    d * 1.05 + jitter * 0.4
}

/// One row of `layer` as it looks during `play`. `tick` picks the flicker frame.
fn animated_row(layer: &[&str], noise: &[u8], row: usize, play: Play, tick: u32) -> String {
    let line = layer[row];
    if play == Play::Still {
        return line.to_string();
    }
    line.bytes()
        .enumerate()
        .map(|(col, ch)| {
            if ch == b' ' {
                return ' ';
            }
            let d = settle_at(row, col);
            let flicker = match play {
                Play::Assemble(tau) if tau < d - FLICKER_SECS => return ' ',
                Play::Assemble(tau) => tau < d,
                Play::Ripple(tau) => (tau - d).abs() < 0.11,
                Play::Still => false,
            };
            if flicker {
                noise[hash(row as u32 * 131 + col as u32, tick) as usize % noise.len()] as char
            } else {
                ch as char
            }
        })
        .collect()
}

/// Picks the current [`Play`]: assembles on first render (and on each
/// `generation` bump), then shimmers after [`IDLE_SECS`] without input.
// shortcut: idle is only noticed while frames are drawn (Overview's live cards
// keep them coming); add a timed-wake API to the runner if that changes.
fn current_play(arena: &mut UiArena, generation: u64, scroll_y: f32) -> Play {
    const K: u64 = 0x4153_4349_0000_0000;
    if arena.reduced_motion {
        return Play::Still;
    }
    let now = arena.elapsed_secs;
    let start = arena.auto_f32(K ^ 1 ^ (generation << 8), now);
    // Any pointer move or scroll counts as activity.
    let (px, py) = arena.pointer.pos.unwrap_or((-1.0, -1.0));
    let sig = px + py * 3.1 + scroll_y * 7.7;
    let last_sig = arena.auto_f32(K ^ 2, sig);
    let mut last_active = arena.auto_f32(K ^ 3, now);
    if (sig - last_sig).abs() > 0.5 {
        arena.set_auto_f32(K ^ 2, sig);
        last_active = now;
    }
    let mut ripple_at = arena.auto_f32(K ^ 4, f32::MAX);
    if now - last_active > IDLE_SECS && now - start > ASSEMBLE_SECS {
        ripple_at = now;
        // Treat the shimmer as activity, so it repeats every IDLE_SECS while idle.
        last_active = now;
        arena.set_auto_f32(K ^ 4, ripple_at);
    }
    arena.set_auto_f32(K ^ 3, last_active);

    let play = if now - start < ASSEMBLE_SECS {
        Play::Assemble(now - start)
    } else if now - ripple_at < RIPPLE_SECS {
        Play::Ripple(now - ripple_at)
    } else {
        Play::Still
    };
    if play != Play::Still {
        arena.wants_continuous_frame = true;
    }
    play
}

/// One large ASCII brand mark: right of the hero on wide screens, centred
/// behind it on narrow ones. It assembles itself on first render (and on each
/// `generation` bump) and shimmers when the page is idle. `shift` is the
/// scroll parallax offset.
pub(super) fn ascii_logo_field(
    arena: &mut UiArena,
    theme: &EayTheme,
    vw: f32,
    tint: Rgba,
    shift: f32,
    generation: u64,
) -> NodeId {
    let c = &theme.colors;
    let dark = theme.is_dark();
    let wide = vw >= 920.0;
    let font = if wide { 9.5 } else { 7.0 };
    // On a narrow screen it stands behind the headline, which must stay readable.
    let faint = if wide { 1.0 } else { 0.4 };
    let ring_ink = tint.with_alpha(faint * if dark { 0.30 } else { 0.34 });
    let letter_ink = c
        .text_muted
        .with_alpha(faint * if dark { 0.30 } else { 0.36 });
    // Mono advance is ~0.6em.
    let art_w = ART_W as f32 * font * 0.6;
    let left = if wide {
        (vw * 0.5).max(vw.min(1360.0) * 0.5 + vw * 0.5 - art_w - 40.0)
    } else {
        (vw - art_w) * 0.5
    };
    let top = if wide { 40.0 } else { 120.0 } - shift;
    let play = current_play(arena, generation, shift);
    let secs = arena.elapsed_secs;
    let mut layers = Vec::with_capacity(2);
    for (layer, noise, ink) in [
        (&RINGS[..], RING_NOISE, ring_ink),
        (&LETTERS[..], LETTER_NOISE, letter_ink),
    ] {
        let lines: Vec<NodeId> = (0..layer.len())
            .map(|r| {
                let (play, tick) = row_beat(play, r, secs);
                let raw = text_mono(arena, animated_row(layer, noise, r, play, tick), ink, font);
                text_no_wrap(arena, raw)
            })
            .collect();
        layers.push(
            div()
                .col()
                .absolute()
                .inset(Some(top), None, None, Some(left))
                .children(lines)
                .build(arena),
        );
    }
    div()
        .absolute()
        .inset_all(0.0)
        .clip()
        .children(layers)
        .build(arena)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assembly_should_start_blank_and_end_as_the_art() {
        let mid = RINGS.len() / 2;
        let blank = animated_row(&LETTERS, LETTER_NOISE, mid, Play::Assemble(0.0), 0);
        let far_cell_blank = blank
            .bytes()
            .zip(LETTERS[mid].bytes())
            .any(|(a, b)| a == b' ' && b != b' ');
        assert!(far_cell_blank);
        let done = animated_row(
            &LETTERS,
            LETTER_NOISE,
            mid,
            Play::Assemble(ASSEMBLE_SECS),
            0,
        );
        assert_eq!(done, LETTERS[mid]);
        assert_eq!(
            animated_row(&RINGS, RING_NOISE, mid, Play::Still, 3),
            RINGS[mid]
        );
    }

    #[test]
    fn a_frame_should_change_only_some_of_the_rows() {
        let rows = |secs: f32| -> Vec<String> {
            (0..RINGS.len())
                .map(|r| {
                    let (play, tick) = row_beat(Play::Assemble(secs), r, secs);
                    animated_row(&RINGS, RING_NOISE, r, play, tick)
                })
                .collect()
        };
        for frame in 1..110 {
            let (before, after) = (rows((frame - 1) as f32 / 60.0), rows(frame as f32 / 60.0));
            let changed = before.iter().zip(&after).filter(|(a, b)| a != b).count();
            assert!(changed <= 20, "{changed} rows in frame {frame}");
        }
    }

    #[test]
    fn every_cell_should_settle_before_assembly_ends() {
        for r in 0..RINGS.len() {
            for c in 0..ART_W {
                assert!(settle_at(r, c) < ASSEMBLE_SECS);
            }
        }
    }

    #[test]
    fn layers_should_share_one_grid() {
        assert_eq!(RINGS.len(), LETTERS.len());
        for (r, l) in RINGS.iter().zip(LETTERS) {
            assert_eq!(r.len(), ART_W);
            assert_eq!(l.len(), ART_W);
            // A cell is never inked in both layers.
            assert!(
                r.bytes()
                    .zip(l.bytes())
                    .all(|(a, b)| a == b' ' || b == b' ')
            );
        }
    }
}
