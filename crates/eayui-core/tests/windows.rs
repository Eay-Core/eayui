//! What an app hears about its windows (#313).

use eayui_core::{EayApp, EayTheme, NodeId, TestHarness, UiArena, WindowChange, WindowKey, text};

#[derive(Default)]
struct App {
    theme: EayTheme,
    log: Vec<(bool, WindowChange)>,
    closed: usize,
    drawn: Vec<WindowKey>,
}

impl EayApp for App {
    type Msg = ();

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn on_window_change(&mut self, window: WindowKey, change: WindowChange) {
        self.log.push((window.is_main(), change));
    }

    fn on_frame(&mut self, arena: &mut UiArena, _: &EayTheme) {
        self.drawn.push(arena.window);
    }

    fn on_window_closed(&mut self, _: WindowKey) {
        self.closed += 1;
    }

    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let says = format!("{} {}", arena.viewport_width, arena.window_focused);
        text(arena, says, theme.colors.text, 14.0)
    }
}

#[test]
fn the_app_should_hear_what_happens_to_each_window() {
    let mut h = TestHarness::new(App::default());
    let side = h.open_window();
    assert!(h.app().drawn.contains(&side), "a frame says its window");
    let smaller = WindowChange::Resized {
        width: 640.0,
        height: 480.0,
    };
    h.change_window(WindowKey::MAIN, smaller.clone());
    h.change_window(WindowKey::MAIN, WindowChange::Focused(false));
    assert_eq!(h.texts(), ["640 false"]);
    h.change_window(WindowKey::MAIN, WindowChange::Focused(true));
    assert_eq!(h.texts(), ["640 true"], "the size stays");
    h.change_window(side, WindowChange::Moved { x: 5.0, y: 6.0 });

    let expected = [
        (false, WindowChange::Opened),
        (true, smaller),
        (true, WindowChange::Focused(false)),
        (true, WindowChange::Focused(true)),
        (false, WindowChange::Moved { x: 5.0, y: 6.0 }),
    ];
    assert_eq!(h.app().log, expected);
}

#[test]
fn a_window_that_cannot_open_should_say_why_and_be_gone() {
    let mut h = TestHarness::new(App::default());
    let side = h.open_window();
    let why = WindowChange::OpenFailed("no GPU".into());
    h.change_window(side, why.clone());
    assert_eq!(h.app().log.last(), Some(&(false, why)));
    assert_eq!(h.app().closed, 1);
    h.change_window(side, WindowChange::Focused(true));
    assert_eq!(h.app().log.len(), 2, "nothing more about it");
}
