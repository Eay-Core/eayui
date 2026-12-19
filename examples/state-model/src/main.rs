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
//! cargo run -p eayui-state-model -- full       # option 2 with a slider, drag and drop, and a dialog
//! ```
//!
//! `engine_*.rs` is what `eayui-core` would provide; `app_*.rs` is what an
//! application author would write. Nothing here changes the engine.

mod app_component;
mod app_scoped;
mod app_today;
mod app_typed;
mod app_typed_full;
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
        Some("full") => run_app(app_typed_full::App::new()),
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

#[cfg(test)]
mod full_tests {
    use crate::app_typed_full::{App, CounterMsg, Fruit, Msg};
    use crate::engine_typed::message_id;
    use eayui_core::{ActionId, DragSession, EayApp, EayTheme, Rect, UiArena};

    /// The id the erased table gives an app message.
    fn id_of(msg: &Msg) -> ActionId {
        message_id(&(std::any::TypeId::of::<Msg>(), msg))
    }

    /// Builds one frame and returns the arena, as the runner would.
    fn frame(app: &App) -> UiArena {
        let mut arena = UiArena::default();
        app.view(&mut arena, &EayTheme::dark());
        arena
    }

    fn drop_of(source: ActionId, target: Option<ActionId>, dx: f32) -> DragSession {
        DragSession {
            source,
            source_bounds: Rect::default(),
            start: (0.0, 0.0),
            pos: (dx, 0.0),
            target,
            target_bounds: None,
        }
    }

    #[test]
    fn inline_ui_messages_with_data_reach_the_right_counter() {
        let mut app = App::new();
        let arena = frame(&app);
        let set_50 = id_of(&Msg::Counter(Fruit::Oranges, CounterMsg::Set(50)));
        assert!(arena.nodes.iter().any(|n| n.on_click == Some(set_50)));
        app.on_action(set_50);
        app.on_action(id_of(&Msg::Counter(Fruit::Apples, CounterMsg::Inc)));
        assert_eq!((app.apples, app.oranges), (21, 50));
    }

    #[test]
    fn slider_drag_carries_its_ratio() {
        let mut app = App::new();
        let arena = frame(&app);
        let slide = id_of(&Msg::Slide(Fruit::Oranges));
        assert!(arena.nodes.iter().any(|n| n.on_drag == Some(slide)));
        app.on_drag(slide, 0.42, 0.0);
        assert_eq!((app.apples, app.oranges), (20, 42));
    }

    #[test]
    fn drag_and_drop_moves_between_cards() {
        let mut app = App::new();
        let arena = frame(&app);
        let grab = id_of(&Msg::Grab(Fruit::Apples));
        let onto = id_of(&Msg::DropOn(Fruit::Oranges));
        assert!(arena.nodes.iter().any(|n| n.on_drag == Some(grab)));
        assert!(
            arena
                .nodes
                .iter()
                .any(|n| n.style.drop_target == Some(onto))
        );

        app.on_drop(drop_of(grab, Some(onto), 120.0));
        assert_eq!((app.apples, app.oranges), (15, 5));

        // A click without travel, a drop on nothing, and a drop on itself do nothing.
        app.on_drop(drop_of(grab, Some(onto), 1.0));
        app.on_drop(drop_of(grab, None, 120.0));
        let own = id_of(&Msg::DropOn(Fruit::Apples));
        app.on_drop(drop_of(grab, Some(own), 120.0));
        assert_eq!((app.apples, app.oranges), (15, 5));
    }

    #[test]
    fn dialog_at_the_root_opens_confirms_and_closes() {
        let mut app = App::new();
        let confirm = id_of(&Msg::ConfirmReset);
        // A message is only known once a frame has put it on a node.
        app.on_action(id_of(&Msg::AskReset));
        assert!(!app.dialog_open);

        let _ = frame(&app);
        app.on_action(id_of(&Msg::AskReset));
        assert!(app.dialog_open);
        let arena = frame(&app);
        assert!(arena.nodes.iter().any(|n| n.on_click == Some(confirm)));

        app.on_action(confirm);
        assert_eq!((app.apples, app.oranges, app.dialog_open), (0, 0, false));
    }

    /// Cost of turning messages into ids, the only per-node work this adds.
    #[test]
    fn ten_thousand_messages_per_frame_cost() {
        let table = crate::engine_typed::Messages::new();
        let start = std::time::Instant::now();
        for _ in 0..10 {
            for i in 0..10_000 {
                let _ = table.send(Msg::Counter(Fruit::Apples, CounterMsg::Set(i)));
            }
        }
        let per_frame = start.elapsed() / 10;
        println!("10k messages per frame: {per_frame:?}");
        assert!(per_frame.as_millis() < 50, "took {per_frame:?}");
    }

    /// With the type erased, a child message sent without being wrapped is
    /// reported as soon as the node is built, before anyone clicks it.
    #[test]
    fn erased_table_reports_an_unwrapped_child_message_at_build_time() {
        use crate::engine_typed::ErasedMessages;
        let table = ErasedMessages::for_app::<Msg>();
        let good = table.send(Msg::Counter(Fruit::Apples, CounterMsg::Inc));
        assert!(table.wrong_types().is_empty());
        assert!(table.get::<Msg>(good).is_some());

        let bad = table.send(CounterMsg::Inc); // forgot `Msg::Counter(..)`
        assert_eq!(table.wrong_types().len(), 1);
        assert!(table.get::<Msg>(bad).is_none());
        assert_ne!(good, bad);
    }

    /// The erased table adds one allocation per message.
    #[test]
    fn ten_thousand_erased_messages_per_frame_cost() {
        use crate::engine_typed::ErasedMessages;
        let table = ErasedMessages::for_app::<Msg>();
        let start = std::time::Instant::now();
        for _ in 0..10 {
            for i in 0..10_000 {
                let _ = table.send(Msg::Counter(Fruit::Apples, CounterMsg::Set(i)));
            }
        }
        let per_frame = start.elapsed() / 10;
        println!("10k erased messages per frame: {per_frame:?}");
        assert!(per_frame.as_millis() < 50, "took {per_frame:?}");
    }
}
