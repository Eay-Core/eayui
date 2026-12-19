//! Baseline: the current API. The app reserves a numeric range per counter by
//! hand and subtracts the base again in `on_action`.

use crate::shared::{Counter, CounterIds, counter_card, page};
use eayui_core::{ActionId, EayApp, EayTheme, NodeId, UiArena};

const APPLES_BASE: ActionId = 100;
const ORANGES_BASE: ActionId = 200;
const INC: ActionId = 0;
const DEC: ActionId = 1;
const BIG: ActionId = 2;
const RESET: ActionId = 3;

fn ids(base: ActionId) -> CounterIds {
    CounterIds {
        inc: base + INC,
        dec: base + DEC,
        big: base + BIG,
        reset: base + RESET,
    }
}

fn apply(counter: &mut Counter, local: ActionId) {
    match local {
        INC => counter.inc(),
        DEC => counter.dec(),
        BIG => counter.toggle_big(),
        RESET => counter.reset(),
        _ => {}
    }
}

pub struct App {
    theme: EayTheme,
    apples: Counter,
    oranges: Counter,
}

impl App {
    pub fn new() -> Self {
        Self {
            theme: EayTheme::dark(),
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
        "State model: today"
    }

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn on_action(&mut self, id: ActionId) {
        // The ranges must not overlap, and nothing checks that they do not.
        match id {
            APPLES_BASE..=103 => apply(&mut self.apples, id - APPLES_BASE),
            ORANGES_BASE..=203 => apply(&mut self.oranges, id - ORANGES_BASE),
            _ => {}
        }
    }

    fn view(&self, arena: &mut UiArena, t: &EayTheme) -> NodeId {
        let left = counter_card(arena, t, "Apples", &self.apples, &ids(APPLES_BASE));
        let right = counter_card(arena, t, "Oranges", &self.oranges, &ids(ORANGES_BASE));
        let total = self.apples.count + self.oranges.count;
        page(arena, t, "Today: manual id ranges", left, right, total)
    }
}
