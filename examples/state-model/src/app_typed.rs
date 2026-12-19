//! Option 2, app side: typed messages (Elm style).
//!
//! The counter speaks in [`CounterMsg`]. The app wraps it in its own [`Msg`]
//! to say which counter it came from. There are no numbers to keep apart.

use crate::engine_typed::Messages;
use crate::shared::{Counter, CounterIds, counter_card, page};
use eayui_core::{ActionId, EayApp, EayTheme, NodeId, UiArena};

// ---- the reusable widget ---------------------------------------------------

#[derive(Clone, PartialEq, Eq, Hash)]
pub enum CounterMsg {
    Inc,
    Dec,
    ToggleBig,
    Reset,
}

/// `send` turns a counter message into the id for a node; the caller decides
/// how (this is the "map" step for child components).
fn counter_view(
    arena: &mut UiArena,
    t: &EayTheme,
    title: &str,
    counter: &Counter,
    send: impl Fn(CounterMsg) -> ActionId,
) -> NodeId {
    let ids = CounterIds {
        inc: send(CounterMsg::Inc),
        dec: send(CounterMsg::Dec),
        big: send(CounterMsg::ToggleBig),
        reset: send(CounterMsg::Reset),
    };
    counter_card(arena, t, title, counter, &ids)
}

fn counter_update(counter: &mut Counter, msg: CounterMsg) {
    // Forgetting a case here is a compile error.
    match msg {
        CounterMsg::Inc => counter.inc(),
        CounterMsg::Dec => counter.dec(),
        CounterMsg::ToggleBig => counter.toggle_big(),
        CounterMsg::Reset => counter.reset(),
    }
}

// ---- the app ---------------------------------------------------------------

#[derive(Clone, PartialEq, Eq, Hash)]
enum Msg {
    Apples(CounterMsg),
    Oranges(CounterMsg),
}

pub struct App {
    theme: EayTheme,
    messages: Messages<Msg>,
    apples: Counter,
    oranges: Counter,
}

impl App {
    pub fn new() -> Self {
        Self {
            theme: EayTheme::dark(),
            messages: Messages::new(),
            apples: Counter::default(),
            oranges: Counter::default(),
        }
    }
}

#[cfg(test)]
impl crate::Counts for App {
    fn counts(&self) -> (i32, i32) {
        (self.apples.count, self.oranges.count)
    }
}

impl EayApp for App {
    type Msg = ();

    fn title(&self) -> &str {
        "State model: typed"
    }

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn on_action(&mut self, id: ActionId) {
        match self.messages.get(id) {
            Some(Msg::Apples(m)) => counter_update(&mut self.apples, m),
            Some(Msg::Oranges(m)) => counter_update(&mut self.oranges, m),
            None => {}
        }
    }

    fn view(&self, arena: &mut UiArena, t: &EayTheme) -> NodeId {
        let m = &self.messages;
        let left = counter_view(arena, t, "Apples", &self.apples, |c| m.send(Msg::Apples(c)));
        let right = counter_view(arena, t, "Oranges", &self.oranges, |c| {
            m.send(Msg::Oranges(c))
        });
        let total = self.apples.count + self.oranges.count;
        page(arena, t, "Option 2: typed messages", left, right, total)
    }
}
