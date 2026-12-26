//! What a finger does on nodes that can be dragged: from a card it scrolls the page until it
//! rests on it, and a slider follows it at once.

use eayui_core::{
    DropEvent, EayApp, EayTheme, InputEvent, Message, NodeId, TestHarness, TouchPhaseKind, UiArena,
    div,
};

const SCROLL: u64 = 0x5C01_0001;

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum Msg {
    Card,
    Button,
    Slider,
}
impl Message for Msg {}

struct Board {
    theme: EayTheme,
    clicks: usize,
    drags: Vec<Msg>,
    moved: Vec<(f32, f32)>,
}

impl EayApp for Board {
    type Msg = Msg;

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn update(&mut self, msg: Msg) {
        assert_eq!(msg, Msg::Button);
        self.clicks += 1;
    }

    fn on_drag(&mut self, msg: Msg, _x: f32, _y: f32) {
        self.drags.push(msg);
    }

    fn on_drop(&mut self, drop: DropEvent<Msg>) {
        self.moved.push(drop.session.delta());
    }

    fn view(&self, arena: &mut UiArena, _theme: &EayTheme) -> NodeId {
        let button = div().w(40.0).h(40.0).on_click(Msg::Button).build(arena);
        let card = div().w(200.0).h(100.0).shrink_0().on_drag(Msg::Card);
        let card = card.drag_after_hold().child(button).build(arena);
        let slider = div().w(200.0).h(40.0).shrink_0().on_drag(Msg::Slider);
        let slider = slider.build(arena);
        let rest = div().w(200.0).h(900.0).shrink_0().build(arena);
        let page = div().col().w(200.0).h(300.0).scroll_y(SCROLL);
        page.children([card, slider, rest]).build(arena)
    }
}

fn board() -> TestHarness<Board> {
    TestHarness::new(Board {
        theme: EayTheme::dark(),
        clicks: 0,
        drags: Vec::new(),
        moved: Vec::new(),
    })
}

fn touch(h: &mut TestHarness<Board>, phase: TouchPhaseKind, x: f32, y: f32) {
    h.send(InputEvent::Touch { id: 1, phase, x, y });
}

#[test]
fn a_swipe_on_a_card_scrolls_the_page() {
    let mut h = board();
    touch(&mut h, TouchPhaseKind::Started, 100.0, 80.0);
    touch(&mut h, TouchPhaseKind::Moved, 100.0, 40.0);
    // Resting later in the same swipe does not lift the card any more.
    h.advance(1.0);
    touch(&mut h, TouchPhaseKind::Moved, 100.0, 20.0);
    touch(&mut h, TouchPhaseKind::Ended, 100.0, 20.0);
    assert_eq!(h.arena().scroll_offset(SCROLL), 60.0);
    assert!(h.app().drags.is_empty() && h.app().moved.is_empty());
}

#[test]
fn a_finger_that_rests_lifts_the_card_and_moves_it() {
    let mut h = board();
    touch(&mut h, TouchPhaseKind::Started, 100.0, 80.0);
    h.advance(0.2);
    assert!(h.arena().dragging(Msg::Card).is_none());
    h.advance(0.2);
    assert!(h.arena().dragging(Msg::Card).is_some(), "lifted in place");
    touch(&mut h, TouchPhaseKind::Moved, 130.0, 40.0);
    touch(&mut h, TouchPhaseKind::Ended, 130.0, 40.0);
    assert_eq!(h.app().moved, [(30.0, -40.0)]);
    assert_eq!(h.arena().scroll_offset(SCROLL), 0.0);
    assert!(h.arena().active_drag().is_none());
}

#[test]
fn a_tap_on_a_button_in_a_card_clicks_it_and_a_long_hold_does_not() {
    let mut h = board();
    h.touch_tap(20.0, 20.0);
    h.advance(1.0);
    assert_eq!(h.app().clicks, 1);
    assert!(h.app().drags.is_empty(), "the finger was gone in time");
    touch(&mut h, TouchPhaseKind::Started, 20.0, 20.0);
    h.advance(0.5);
    touch(&mut h, TouchPhaseKind::Ended, 20.0, 20.0);
    assert_eq!(h.app().clicks, 1);
}

#[test]
fn a_slider_follows_a_finger_at_once() {
    let mut h = board();
    touch(&mut h, TouchPhaseKind::Started, 100.0, 120.0);
    assert_eq!(h.app().drags, [Msg::Slider]);
    touch(&mut h, TouchPhaseKind::Moved, 150.0, 120.0);
    assert_eq!(h.app().drags.len(), 2);
}
