//! Dragging a node out of the window (#273), as far as it goes without a real desktop.

use eayui_core::{
    DragOut, DragOutcome, EayApp, EayTheme, InputEvent, Message, NodeId, PointerButton,
    TestHarness, UiArena, div,
};

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum Msg {
    Open,
    File(u8),
}
impl Message for Msg {}

#[derive(Default)]
struct Shelf {
    theme: EayTheme,
    opened: usize,
    ended: Vec<(Msg, DragOutcome)>,
}

impl EayApp for Shelf {
    type Msg = Msg;

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn update(&mut self, _: Msg) {
        self.opened += 1;
    }

    fn on_drag_out(&mut self, source: Msg, outcome: DragOutcome) {
        self.ended.push((source, outcome));
    }

    fn view(&self, arena: &mut UiArena, _: &EayTheme) -> NodeId {
        let file = div().w(50.0).h(50.0).on_click(Msg::Open).build(arena);
        arena.drag_out(file, Msg::File(1), DragOut::files(["/tmp/a.txt"]));
        div().w(200.0).h(200.0).child(file).build(arena)
    }
}

/// Presses at (20, 20), moves and lets go.
fn drag(to: (f32, f32)) -> Shelf {
    let mut harness = TestHarness::with_size(Shelf::default(), 200.0, 200.0);
    let button = PointerButton::Left;
    harness.send(InputEvent::PointerMove { x: 20.0, y: 20.0 });
    harness.send(InputEvent::PointerDown { button });
    harness.send(InputEvent::PointerMove { x: to.0, y: to.1 });
    harness.send(InputEvent::PointerUp { button });
    // Moving on without the button starts nothing.
    harness.send(InputEvent::PointerMove { x: 90.0, y: 90.0 });
    std::mem::take(harness.app_mut())
}

#[test]
fn a_shaky_click_is_still_a_click() {
    let app = drag((22.0, 21.0));
    assert_eq!((app.opened, app.ended), (1, vec![]));
}

#[test]
fn a_drag_tells_whether_it_was_dropped_and_does_not_click() {
    let dropped = drag((-40.0, 20.0));
    assert_eq!(dropped.ended, [(Msg::File(1), DragOutcome::Dropped)]);
    // Back over the same node.
    let cancelled = drag((40.0, 40.0));
    assert_eq!(cancelled.ended, [(Msg::File(1), DragOutcome::Cancelled)]);
    assert_eq!(dropped.opened + cancelled.opened, 0);
}
