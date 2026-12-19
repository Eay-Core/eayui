//! Prototype for the composable state model RFC (issue #111).
//!
//! One stateful widget (a counter with a step toggle) is placed on the page
//! twice, and the page shows the sum. The same app is wired four ways:
//!
//! ```bash
//! cargo run -p eayui-state-model -- today      # manual id ranges (current API)
//! cargo run -p eayui-state-model -- scoped     # option 1: scoped action namespaces
//! cargo run -p eayui-state-model -- typed      # option 2: typed messages
//! cargo run -p eayui-state-model -- component  # option 3: component trait
//! ```
//!
//! `engine_*.rs` is what `eayui-core` would provide; `app_*.rs` is what an
//! application author would write. Nothing here changes the engine.

mod app_component;
mod app_scoped;
mod app_today;
mod app_typed;
mod engine_component;
mod engine_scoped;
mod engine_typed;
mod shared;

use eayui_core::{Result, run_app};

fn main() -> Result<()> {
    match std::env::args().nth(1).as_deref() {
        Some("today") => run_app(app_today::App::new()),
        Some("typed") => run_app(app_typed::App::new()),
        Some("component") => run_app(app_component::App::new()),
        _ => run_app(app_scoped::App::new()),
    }
}

#[cfg(test)]
trait Counts {
    fn counts(&self) -> (i32, i32);
}

#[cfg(test)]
mod tests {
    use super::*;
    use eayui_core::{ActionId, EayApp, EayTheme, UiArena};

    /// Builds the page and returns the click ids on it, in tree order:
    /// `[+, -, step, reset]` for the first card, then for the second.
    fn click_ids(app: &impl EayApp) -> Vec<ActionId> {
        let mut arena = UiArena::default();
        app.view(&mut arena, &EayTheme::dark());
        arena.nodes.iter().filter_map(|n| n.on_click).collect()
    }

    /// Clicks through both cards and checks they keep separate state.
    fn two_counters_stay_independent(mut app: impl EayApp + Counts) {
        let ids = click_ids(&app);
        assert_eq!(ids.len(), 8, "four buttons per card");
        let mut unique = ids.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), 8, "every button has its own id");
        assert_eq!(ids, click_ids(&app), "ids are the same on the next frame");

        app.on_action(ids[0]); // apples +1
        app.on_action(ids[6]); // oranges: step 10
        let ids = click_ids(&app);
        app.on_action(ids[4]); // oranges +10
        app.on_action(ids[4]); // oranges +10
        app.on_action(ids[5]); // oranges -10
        assert_eq!(app.counts(), (1, 10));

        app.on_action(ids[3]); // apples reset
        assert_eq!(app.counts(), (0, 10));
        app.on_action(9_999_999); // an id nobody owns
        assert_eq!(app.counts(), (0, 10));
    }

    #[test]
    fn today() {
        two_counters_stay_independent(app_today::App::new());
    }

    #[test]
    fn scoped() {
        two_counters_stay_independent(app_scoped::App::new());
    }

    #[test]
    fn typed() {
        two_counters_stay_independent(app_typed::App::new());
    }

    #[test]
    fn component() {
        two_counters_stay_independent(app_component::App::new());
    }
}
