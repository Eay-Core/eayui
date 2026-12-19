//! Option 1, app side: scoped action namespaces.
//!
//! The counter only knows its local ids `0..=3`. The app names each use
//! ("apples", "oranges") instead of reserving a numeric range.

use crate::engine_scoped::Scope;
use crate::shared::{Counter, CounterIds, counter_card, page};
use eayui_core::{ActionId, EayApp, EayTheme, NodeId, UiArena};

// ---- the reusable widget ---------------------------------------------------

const INC: u16 = 0;
const DEC: u16 = 1;
const BIG: u16 = 2;
const RESET: u16 = 3;

fn counter_view(
    arena: &mut UiArena,
    t: &EayTheme,
    title: &str,
    counter: &Counter,
    scope: Scope,
) -> NodeId {
    let ids = CounterIds {
        inc: scope.action(INC),
        dec: scope.action(DEC),
        big: scope.action(BIG),
        reset: scope.action(RESET),
    };
    counter_card(arena, t, title, counter, &ids)
}

/// Applies `action` when it belongs to `scope`; returns whether it did.
fn counter_update(counter: &mut Counter, scope: Scope, action: ActionId) -> bool {
    match scope.local(action) {
        Some(INC) => counter.inc(),
        Some(DEC) => counter.dec(),
        Some(BIG) => counter.toggle_big(),
        Some(RESET) => counter.reset(),
        // A local id with no meaning still compiles: the ids are numbers.
        _ => return false,
    }
    true
}

// ---- the app ---------------------------------------------------------------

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
        "State model: scoped"
    }

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn on_action(&mut self, id: ActionId) {
        let root = Scope::root();
        let _ = counter_update(&mut self.apples, root.child("apples"), id)
            || counter_update(&mut self.oranges, root.child("oranges"), id);
    }

    fn view(&self, arena: &mut UiArena, t: &EayTheme) -> NodeId {
        let root = Scope::root();
        let left = counter_view(arena, t, "Apples", &self.apples, root.child("apples"));
        let right = counter_view(arena, t, "Oranges", &self.oranges, root.child("oranges"));
        let total = self.apples.count + self.oranges.count;
        page(arena, t, "Option 1: scoped namespaces", left, right, total)
    }
}
