//! Playing a `VinylRecord` and following a `LyricsView`.

use eayui_components::{LyricsMotion, LyricsView, VinylKind, VinylRecord};
use eayui_core::{
    AccessRole, EayApp, EayTheme, InputEvent, Message, NodeId, PointerButton, TestHarness, UiArena,
    div,
};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Msg {
    Toggle,
    Turn,
    Line(usize),
}
impl Message for Msg {}

const LINES: [(f32, &str); 8] = [
    (0.0, "one two three four"),
    (4.0, "five six"),
    (8.0, ""),
    (12.0, "seven"),
    (16.0, "eight"),
    (20.0, "nine"),
    (24.0, "ten"),
    (28.0, "eleven"),
];

struct Room {
    theme: EayTheme,
    playing: bool,
    by_hand: bool,
    progress: f32,
    at: f32,
}

impl EayApp for Room {
    type Msg = Msg;
    fn theme(&self) -> &EayTheme {
        &self.theme
    }
    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Toggle => self.playing = !self.playing,
            Msg::Line(k) => self.at = LINES[k].0,
            Msg::Turn => {}
        }
    }
    fn on_drag(&mut self, msg: Msg, ratio: f32, _: f32) {
        assert_eq!(msg, Msg::Turn);
        self.progress = ratio;
    }
    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let mut record = VinylRecord::new(self.playing)
            .size(200.0)
            .progress(self.progress)
            .on_toggle(Msg::Toggle);
        if self.by_hand {
            record = record.on_drag(Msg::Turn);
        }
        let record = record.build(arena, theme);
        let words = LyricsView::new(LINES, self.at)
            .height(160.0)
            .on_line(Msg::Line)
            .build(arena, theme);
        div().col().w(400.0).child(record).child(words).build(arena)
    }
}

fn room(by_hand: bool) -> TestHarness<Room> {
    let app = Room {
        theme: EayTheme::dark(),
        playing: false,
        by_hand,
        progress: 0.5,
        at: 0.0,
    };
    let mut h = TestHarness::with_size(app, 400.0, 400.0);
    h.render();
    h
}

/// Largest rotation anything is painted with: the label of the record.
fn turned(h: &TestHarness<Room>) -> f32 {
    let nodes = &h.arena().nodes;
    nodes.iter().map(|n| n.style.rotate_deg).fold(0.0, f32::max)
}

fn run(h: &mut TestHarness<Room>, seconds: f32) {
    for _ in 0..(seconds * 60.0) as usize {
        h.advance(1.0 / 60.0);
        h.render();
    }
}

#[test]
fn a_click_starts_it_and_it_runs_out_after_the_next() {
    let mut h = room(false);
    run(&mut h, 0.5);
    assert_eq!(turned(&h), 0.0);
    h.click_at(100.0, 60.0);
    assert!(h.app().playing);
    run(&mut h, 0.2);
    let slow = turned(&h);
    assert!(slow > 0.0 && slow < 0.2 * 200.0 * 0.5, "{slow}");
    h.click_at(100.0, 60.0);
    run(&mut h, 4.0);
    let end = turned(&h);
    run(&mut h, 1.0);
    assert!((turned(&h) - end).abs() < 0.5);
}

#[test]
fn a_hand_turns_it_through_the_song() {
    let mut h = room(true);
    h.send(InputEvent::PointerMove { x: 100.0, y: 20.0 });
    h.send(InputEvent::PointerDown {
        button: PointerButton::Left,
    });
    // A quarter turn clockwise, from the top to the right.
    for a in 1..=9 {
        let a = (a as f32 * 10.0).to_radians();
        let (x, y) = (100.0 + 80.0 * a.sin(), 100.0 - 80.0 * a.cos());
        h.send(InputEvent::PointerMove { x, y });
        h.render();
    }
    h.send(InputEvent::PointerUp {
        button: PointerButton::Left,
    });
    h.render();
    let on = h.app().progress - 0.5;
    assert!((on - 0.25 / 8.0).abs() < 0.002, "{on}");
    assert!((turned(&h) - 90.0).abs() < 4.0, "{}", turned(&h));
    assert!(!h.app().playing, "a turn is not a tap");
}

#[test]
fn a_tap_plays_it_also_when_it_can_be_turned() {
    let mut h = room(true);
    for (x, y) in [(100.0, 30.0), (230.0, 100.0)] {
        h.click_at(x, y);
        assert!(h.app().playing, "a click on {x}, {y}");
        h.touch_tap(x, y);
        assert!(!h.app().playing, "a finger on {x}, {y}");
    }
    assert!((h.app().progress - 0.5).abs() < 0.001);
    // Once around and back to where it began is no tap.
    h.touch_drag((100.0, 20.0), (180.0, 100.0));
    assert!(!h.app().playing);
}

#[test]
fn it_turns_by_hand_without_a_listener() {
    let mut h = room(false);
    h.touch_drag((100.0, 20.0), (180.0, 100.0));
    h.render();
    assert!((turned(&h) - 90.0).abs() < 1.0, "{}", turned(&h));
    assert!(!h.app().playing);
}

#[test]
fn every_kind_builds_bare_on_a_deck_and_in_a_sleeve() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    for kind in VinylKind::ALL {
        let cover = div().build(&mut arena);
        let front = div().build(&mut arena);
        let record = VinylRecord::new(true).kind(kind).progress(f32::NAN);
        record.clone().build(&mut arena, &theme);
        record.clone().deck(true).build(&mut arena, &theme);
        record.cover(cover).sleeve(front).build(&mut arena, &theme);
    }
}

#[test]
fn it_holds_still_with_reduced_motion() {
    let mut h = room(false);
    h.arena_mut().reduced_motion = true;
    h.click_at(100.0, 60.0);
    h.arena_mut().reduced_motion = true;
    h.render();
    assert_eq!(turned(&h), 0.0);
}

#[test]
fn the_line_that_is_sung_comes_to_the_middle() {
    let mut h = room(false);
    run(&mut h, 0.2);
    for line in [0, 3, 6] {
        h.app_mut().at = LINES[line].0 + 0.5;
        run(&mut h, 3.0);
        let node = h
            .find_by_role_and_label(AccessRole::Button, LINES[line].1)
            .expect("the line");
        let b = h.arena().nodes[node].computed_bounds;
        let off = b.y + b.height * 0.5 - 280.0;
        assert!(off.abs() < 1.5, "line {line} is off by {off}");
    }
}

#[test]
fn the_words_are_there_in_the_first_frame() {
    let h = room(false);
    let node = h
        .find_by_role_and_label(AccessRole::Button, LINES[0].1)
        .expect("the line");
    let b = h.arena().nodes[node].computed_bounds;
    assert!((b.y + b.height * 0.5 - 280.0).abs() < 12.0, "{b:?}");
    assert!(h.arena().nodes[node].style.opacity > 0.9);
}

#[test]
fn a_line_can_be_clicked() {
    let mut h = room(false);
    run(&mut h, 1.0);
    h.click_at(40.0, 320.0);
    assert!(h.app().at > 0.0);
}

/// Every text on screen with its opacity and colour, after `at` seconds of the song.
fn sung_at(motion: LyricsMotion, reduced: bool, at: f32) -> Vec<(String, f32, eayui_core::Rgba)> {
    let mut arena = UiArena::default();
    let theme = EayTheme::dark();
    let mut text = eayui_core::text::TextEngine::new();
    // More than once, as some of it is measured in the frame before.
    for _ in 0..3 {
        arena.clear();
        arena.reduced_motion = reduced;
        let song = [(0.0, "one two three"), (4.0, "four five")];
        let root = LyricsView::new(song, at)
            .motion(motion)
            .build(&mut arena, &theme);
        eayui_core::layout::compute_layout(&mut arena, root, 600.0, 400.0, &mut text).unwrap();
    }
    arena
        .nodes
        .iter()
        .filter_map(|n| match &n.kind {
            eayui_core::element::NodeKind::Text { content, color, .. } => {
                Some((content.clone(), n.effective_opacity, *color))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn every_motion_goes_with_the_song() {
    let ink = EayTheme::dark().colors.text;
    for motion in LyricsMotion::ALL {
        let start = sung_at(motion, false, 0.05);
        let end = sung_at(motion, false, 3.9);
        let lit = |all: &[(String, f32, eayui_core::Rgba)]| {
            all.iter().filter(|t| t.1 > 0.5 && t.2 == ink).count()
        };
        let (first, last) = (lit(&start), lit(&end));
        if motion == LyricsMotion::Line {
            assert_eq!((first, last), (3, 3));
        } else {
            assert!(first < last && last >= 2, "{motion:?}: {first} to {last}");
        }
        // The next line is a secret for some.
        let next = |all: &[(String, f32, eayui_core::Rgba)]| {
            all.iter().any(|t| t.0.starts_with('f') && t.1 > 0.0)
        };
        let secret = matches!(motion, LyricsMotion::Pop | LyricsMotion::Type);
        assert_eq!(next(&end), !secret, "{motion:?}");
        // Nothing is hidden or cut up with reduced motion.
        let calm = sung_at(motion, true, 0.05);
        assert_eq!((calm.len(), lit(&calm)), (5, 3), "{motion:?}");
    }
}
