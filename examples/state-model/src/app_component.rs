//! Option 3, app side: a component trait.
//!
//! The counter owns its state and handles its own clicks. The app only says
//! where each one goes. To show the sum, the app has to ask the store for the
//! state, because it no longer holds it.

use crate::engine_component::{Component, Components, Cx};
use crate::shared::{Counter, CounterIds, counter_card, page};
use eayui_core::{ActionId, EayApp, EayTheme, NodeId, UiArena};

// ---- the reusable widget ---------------------------------------------------

#[derive(Clone, Hash)]
pub enum CounterMsg {
    Inc,
    Dec,
    ToggleBig,
    Reset,
}

pub struct CounterWidget {
    title: &'static str,
    counter: Counter,
}

impl CounterWidget {
    fn new(title: &'static str) -> Self {
        Self {
            title,
            counter: Counter::default(),
        }
    }
}

impl Component for CounterWidget {
    type Msg = CounterMsg;

    fn view(&self, cx: &mut Cx<'_, CounterMsg>) -> NodeId {
        let ids = CounterIds {
            inc: cx.send(CounterMsg::Inc),
            dec: cx.send(CounterMsg::Dec),
            big: cx.send(CounterMsg::ToggleBig),
            reset: cx.send(CounterMsg::Reset),
        };
        counter_card(cx.arena, cx.theme, self.title, &self.counter, &ids)
    }

    fn update(&mut self, msg: CounterMsg) {
        match msg {
            CounterMsg::Inc => self.counter.inc(),
            CounterMsg::Dec => self.counter.dec(),
            CounterMsg::ToggleBig => self.counter.toggle_big(),
            CounterMsg::Reset => self.counter.reset(),
        }
    }
}

// ---- the app ---------------------------------------------------------------

const APPLES: u64 = 1;
const ORANGES: u64 = 2;

pub struct App {
    theme: EayTheme,
    components: Components,
}

impl App {
    pub fn new() -> Self {
        Self {
            theme: EayTheme::dark(),
            components: Components::default(),
        }
    }

    fn count(&self, key: u64) -> i32 {
        self.components
            .read(key, |w: &CounterWidget| w.counter.count)
            .unwrap_or(0)
    }
}

#[cfg(test)]
impl crate::Counts for App {
    fn counts(&self) -> (i32, i32) {
        (self.count(APPLES), self.count(ORANGES))
    }
}

impl EayApp for App {
    type Msg = ();

    fn title(&self) -> &str {
        "State model: component"
    }

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn on_action(&mut self, id: ActionId) {
        // In the engine this call would live in the runner, not in the app.
        let _ = self.components.dispatch(id);
    }

    fn view(&self, arena: &mut UiArena, t: &EayTheme) -> NodeId {
        let c = &self.components;
        let left = c.mount(arena, t, APPLES, || CounterWidget::new("Apples"));
        let right = c.mount(arena, t, ORANGES, || CounterWidget::new("Oranges"));
        let total = self.count(APPLES) + self.count(ORANGES);
        page(arena, t, "Option 3: component trait", left, right, total)
    }
}
