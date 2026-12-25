//! Turning a `HardwareKnob` and tipping a `HardwareSwitch` with a pointer.

use eayui_components::{HardwareKnob, HardwareSwitch, KnobScale, SwitchKind};
use eayui_core::{
    AccessRole, EayApp, EayTheme, InputEvent, Message, NodeId, PointerButton, TestHarness, UiArena,
    div,
};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Msg {
    Turn,
    Flip,
}
impl Message for Msg {}

struct Desk {
    theme: EayTheme,
    ratio: f32,
    heard: Vec<f32>,
    on: bool,
    endless: bool,
}

impl EayApp for Desk {
    type Msg = Msg;
    fn theme(&self) -> &EayTheme {
        &self.theme
    }
    fn update(&mut self, msg: Msg) {
        if msg == Msg::Flip {
            self.on = !self.on;
        }
    }
    fn on_drag(&mut self, msg: Msg, ratio: f32, _: f32) {
        assert_eq!(msg, Msg::Turn);
        self.ratio = ratio;
        self.heard.push(ratio);
    }
    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let knob = HardwareKnob::new(self.ratio * 10.0)
            .range(0.0, 10.0)
            .steps(10)
            .scale(KnobScale::None)
            .endless(self.endless)
            .on_drag(Msg::Turn)
            .build(arena, theme);
        let lever = HardwareSwitch::new("Power", self.on)
            .kind(SwitchKind::Lever)
            .on_click(Msg::Flip)
            .build(arena, theme);
        div()
            .row()
            .gap(40.0)
            .p(40.0)
            .child(knob)
            .child(lever)
            .build(arena)
    }
}

fn desk(endless: bool) -> TestHarness<Desk> {
    let mut h = TestHarness::with_size(
        Desk {
            theme: EayTheme::dark(),
            ratio: 0.5,
            heard: Vec::new(),
            on: false,
            endless,
        },
        600.0,
        300.0,
    );
    h.render();
    h
}

/// Middle of the only node with `role`.
fn middle(h: &TestHarness<Desk>, role: AccessRole) -> (f32, f32) {
    let b = h.node_bounds(h.find_by_role(role)[0]).unwrap();
    (b.x + b.width * 0.5, b.y + b.height * 0.5)
}

fn down(h: &mut TestHarness<Desk>, (x, y): (f32, f32)) {
    h.send(InputEvent::PointerMove { x, y });
    let button = PointerButton::Left;
    h.send(InputEvent::PointerDown { button });
}

fn up(h: &mut TestHarness<Desk>) {
    let button = PointerButton::Left;
    h.send(InputEvent::PointerUp { button });
}

/// Takes the knob at `from` degrees and leads it round to `to`.
fn turn(h: &mut TestHarness<Desk>, from: f32, to: f32) {
    let (cx, cy) = middle(h, AccessRole::Slider);
    let at = |deg: f32| {
        let a = deg.to_radians();
        (cx + 36.0 * a.cos(), cy + 36.0 * a.sin())
    };
    down(h, at(from));
    for i in 1..=40 {
        let (x, y) = at(from + (to - from) * i as f32 / 40.0);
        h.send(InputEvent::PointerMove { x, y });
    }
    up(h);
}

#[test]
fn a_knob_turns_with_the_pointer_and_clicks_through_its_steps() {
    let mut h = desk(false);
    // Taking hold of it anywhere does not move it.
    turn(&mut h, 200.0, 200.0);
    assert_eq!(h.app().ratio, 0.5);
    // Three of ten steps on 270 degrees.
    turn(&mut h, 200.0, 281.0);
    assert!((h.app().ratio - 0.8).abs() < 1e-4, "{}", h.app().ratio);
    for r in &h.app().heard {
        assert!((r * 10.0 - (r * 10.0).round()).abs() < 1e-3, "{r}");
    }
    // Twice round goes to the end and stays there.
    turn(&mut h, 0.0, 720.0);
    assert_eq!(h.app().ratio, 1.0);
}

#[test]
fn an_endless_knob_passes_its_highest_value() {
    let mut h = desk(true);
    turn(&mut h, 0.0, 216.0);
    assert!((h.app().ratio - 0.1).abs() < 1e-4, "{}", h.app().ratio);
}

#[test]
fn arrow_keys_turn_a_knob_by_one_step() {
    let h = desk(false);
    let dial = &h.arena().nodes[h.find_by_role(AccessRole::Slider)[0]];
    let spec = h.arena().adjust_spec(dial.on_drag.unwrap()).unwrap();
    assert_eq!((spec.ratio, spec.step), (0.5, 0.1));
}

#[test]
fn a_lever_goes_over_by_a_click_or_a_pull_past_the_middle() {
    let mut h = desk(false);
    let (x, y) = middle(&h, AccessRole::Switch);
    h.click_at(x, y);
    assert!(h.app().on);
    let mut pull = |by: f32| {
        down(&mut h, (x, y));
        h.send(InputEvent::PointerMove { x, y: y + by });
        up(&mut h);
        h.app().on
    };
    assert!(pull(12.0), "a short pull falls back");
    assert!(pull(-40.0), "it is up already");
    assert!(!pull(40.0));
}

#[test]
fn a_knob_does_not_sway_while_the_hand_circles_it() {
    let mut h = desk(false);
    let (cx, cy) = middle(&h, AccessRole::Slider);
    // The wall, the shadow and the top: all but what turns.
    let parts = |h: &TestHarness<Desk>| {
        let dial = h.find_by_role(AccessRole::Slider)[0];
        let drawing = h.arena().nodes[dial].children[0];
        let layers = &h.arena().nodes[drawing].children;
        layers
            .iter()
            .map(|&n| h.node_bounds(n).unwrap())
            .map(|b| (b.x, b.y))
            .collect::<Vec<_>>()
    };
    h.send(InputEvent::PointerMove {
        x: cx + 36.0,
        y: cy,
    });
    h.advance(1.0);
    down(&mut h, (cx + 36.0, cy));
    h.advance(1.0);
    let before = parts(&h);
    for (x, y) in [(cx, cy + 36.0), (cx - 36.0, cy), (cx, cy - 36.0)] {
        h.send(InputEvent::PointerMove { x, y });
        h.advance(0.5);
        assert_eq!(parts(&h), before);
    }
    // Let go, it looks at the pointer again.
    up(&mut h);
    h.advance(1.0);
    assert_ne!(parts(&h), before);
}
