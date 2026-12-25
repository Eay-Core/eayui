//! Messages and frames at a later time (#309).

use eayui_core::{AppHandle, EayApp, EayTheme, Message, NodeId, Task, TestHarness, UiArena};
use std::cell::Cell;
use std::time::Duration;

const SEC: Duration = Duration::from_secs(1);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Msg {
    Tick,
    Late,
    Stop,
}
impl Message for Msg {}

#[derive(Default)]
struct Clock {
    theme: EayTheme,
    timer: Task,
    got: Vec<Msg>,
    frames: Cell<u32>,
    shown: Cell<u64>,
    ticking: bool,
}

impl EayApp for Clock {
    type Msg = Msg;

    fn on_start(&mut self, handle: AppHandle) {
        self.timer = handle.dispatch_every(SEC, Msg::Tick);
        handle.dispatch_after(SEC * 5 / 2, Msg::Late);
    }

    fn update(&mut self, msg: Msg) {
        if msg == Msg::Stop {
            self.timer.cancel();
        }
        self.got.push(msg);
    }

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        self.frames.set(self.frames.get() + 1);
        self.shown.set(arena.now.as_secs());
        if self.ticking {
            arena.redraw_after(SEC * 30);
            arena.redraw_after(SEC);
        }
        eayui_core::text(arena, "clock", theme.colors.text, 14.0)
    }
}

#[test]
fn messages_should_arrive_in_order_and_stop_when_cancelled() {
    let mut h = TestHarness::new(Clock::default());
    let handle = h.handle();
    h.app_mut().on_start(handle.clone());
    h.advance(0.9);
    assert!(h.app().got.is_empty());
    h.advance(2.2);
    assert_eq!(h.app().got, [Msg::Tick, Msg::Tick, Msg::Late, Msg::Tick]);

    // Both are due at once, and the first one cancels the second.
    h.app_mut().got.clear();
    h.app().timer.cancel();
    handle.dispatch_after(SEC / 2, Msg::Stop);
    let timer = handle.dispatch_after(SEC / 2, Msg::Tick);
    h.app_mut().timer = timer;
    h.advance(10.0);
    assert_eq!(h.app().got, [Msg::Stop]);
}

#[test]
fn a_view_should_get_the_earliest_frame_it_asked_for_and_no_more() {
    let mut h = TestHarness::new(Clock {
        ticking: true,
        ..Clock::default()
    });
    h.app().frames.set(0);
    h.advance(3.5);
    assert_eq!(h.app().shown.get(), 3);
    assert_eq!(h.app().frames.get(), 4, "one a second, and one at the end");
    assert!(!h.arena().wants_continuous_frame);
}
