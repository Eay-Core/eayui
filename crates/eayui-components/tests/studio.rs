//! Using the fader, the key, the tape, the flip board, the card and the meter.

use eayui_components::{BankCard, CassetteTape, FlipBoard, HardwareFader, Keycap, VuKind, VuMeter};
use eayui_core::{
    AccessRole, EayApp, EayTheme, InputEvent, Message, NodeId, PointerButton, TestHarness, UiArena,
    div, element::NodeKind,
};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Msg {
    Slide,
    Press,
    Play,
    Flip,
}
impl Message for Msg {}

struct Desk {
    theme: EayTheme,
    show: Show,
    level: f32,
    presses: u32,
    on: bool,
    board: &'static str,
}

#[derive(Clone, Copy)]
enum Show {
    Fader,
    Key,
    Tape,
    Board,
    Card,
    Meter,
}

impl EayApp for Desk {
    type Msg = Msg;
    fn theme(&self) -> &EayTheme {
        &self.theme
    }
    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Press => self.presses += 1,
            Msg::Play | Msg::Flip => self.on = !self.on,
            Msg::Slide => {}
        }
    }
    fn on_drag(&mut self, msg: Msg, ratio: f32, _: f32) {
        assert_eq!(msg, Msg::Slide);
        self.level = ratio;
    }
    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let shown = match self.show {
            Show::Fader => HardwareFader::new(self.level)
                .range(0.0, 1.0)
                .length(200.0)
                .on_drag(Msg::Slide)
                .build(arena, theme),
            Show::Key => Keycap::new("A").on_press(Msg::Press).build(arena, theme),
            Show::Tape => CassetteTape::new(self.on)
                .title("Tides")
                .on_toggle(Msg::Play)
                .build(arena, theme),
            Show::Board => FlipBoard::new(self.board).build(arena, theme),
            Show::Card => BankCard::new("4242", "Ada")
                .flipped(self.on)
                .on_flip(Msg::Flip)
                .build(arena, theme),
            Show::Meter => VuMeter::new(self.level)
                .kind(VuKind::Ladder)
                .build(arena, theme),
        };
        div().row().child(shown).build(arena)
    }
}

fn desk(show: Show) -> TestHarness<Desk> {
    let app = Desk {
        theme: EayTheme::dark(),
        show,
        level: 0.5,
        presses: 0,
        on: false,
        board: "12:45",
    };
    let mut h = TestHarness::with_size(app, 400.0, 400.0);
    h.render();
    h
}

fn run(h: &mut TestHarness<Desk>, seconds: f32) {
    for _ in 0..(seconds * 60.0) as usize {
        h.advance(1.0 / 60.0);
        h.render();
    }
}

fn words(h: &TestHarness<Desk>) -> Vec<String> {
    let nodes = h.arena().nodes.iter();
    nodes
        .filter_map(|n| match &n.kind {
            NodeKind::Text { content, .. } => Some(content.to_string()),
            _ => None,
        })
        .collect()
}

#[test]
fn a_fader_follows_the_hand_up_from_where_it_is_held() {
    let mut h = desk(Show::Fader);
    h.send(InputEvent::PointerMove { x: 30.0, y: 200.0 });
    let button = PointerButton::Left;
    h.send(InputEvent::PointerDown { button });
    h.render();
    assert_eq!(h.app().level, 0.5, "taking hold does not move it");
    h.send(InputEvent::PointerMove { x: 30.0, y: 160.0 });
    assert!((h.app().level - 0.7).abs() < 0.01, "{}", h.app().level);
    h.send(InputEvent::PointerMove { x: 90.0, y: 160.0 });
    assert!((h.app().level - 0.7).abs() < 0.01, "sideways does nothing");
    h.send(InputEvent::PointerMove { x: 30.0, y: 0.0 });
    assert_eq!(h.app().level, 1.0);
    h.send(InputEvent::PointerUp { button });
}

#[test]
fn a_key_reports_a_press() {
    let mut h = desk(Show::Key);
    h.click_at(28.0, 28.0);
    h.render();
    assert_eq!(h.app().presses, 1);
}

#[test]
fn a_tap_plays_the_tape() {
    let mut h = desk(Show::Tape);
    let is =
        |h: &TestHarness<Desk>, name| h.find_by_role_and_label(AccessRole::Button, name).is_some();
    assert!(is(&h, "Play Tides"));
    h.click_at(140.0, 80.0);
    h.render();
    assert!(h.app().on && is(&h, "Stop Tides"));
}

#[test]
fn only_letters_that_differ_fall_over() {
    let mut h = desk(Show::Board);
    assert_eq!(words(&h).len(), 8, "two halves of four letters");
    h.app_mut().board = "12:46";
    h.render();
    run(&mut h, 0.3);
    let shown = words(&h);
    assert!(shown.iter().any(|w| w == "5") && shown.iter().any(|w| w == "6"));
    assert_eq!(shown.iter().filter(|w| *w == "4").count(), 2, "it stays");
    run(&mut h, 1.0);
    let shown = words(&h);
    assert_eq!(shown.len(), 8);
    assert!(!shown.iter().any(|w| w == "5"), "the old one is gone");
}

#[test]
fn a_card_turns_over_to_its_code() {
    let mut h = desk(Show::Card);
    let code = |h: &TestHarness<Desk>| words(h).iter().any(|w| w == "Security code");
    assert!(!code(&h));
    h.click_at(150.0, 100.0);
    h.render();
    run(&mut h, 2.0);
    assert!(code(&h));
    let number = words(&h).iter().any(|w| w.contains("4242"));
    assert!(!number, "the front is out of sight");
}

#[test]
fn a_meter_says_its_level() {
    let h = desk(Show::Meter);
    let mut nodes = h.arena().nodes.iter();
    let info = nodes.find_map(|n| n.accessible.as_ref());
    assert_eq!(info.map(|a| a.role), Some(AccessRole::Progress));
}
