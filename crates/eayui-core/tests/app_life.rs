//! What the app hears about its own life: closing (#307), and being left and seen again (#308).

use eayui_core::{
    AppHandle, AppPhase, EayApp, EayTheme, Message, NodeId, TestHarness, UiArena, WindowKey, div,
    text,
};

#[derive(Default)]
struct Editor {
    theme: EayTheme,
    handle: Option<AppHandle>,
    unsaved: bool,
    asking: Option<WindowKey>,
    asked: Vec<WindowKey>,
    closed: Vec<WindowKey>,
    exits: usize,
    phases: Vec<AppPhase>,
    thumbnails: usize,
}

#[derive(Clone, PartialEq, Eq, Hash)]
enum Msg {
    Discard,
}

impl Message for Msg {}

impl EayApp for Editor {
    type Msg = Msg;

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn on_start(&mut self, handle: AppHandle) {
        self.handle = Some(handle);
    }

    fn on_close_requested(&mut self, window: WindowKey) -> bool {
        self.asked.push(window);
        self.asking = self.unsaved.then_some(window);
        !self.unsaved
    }

    fn on_exit(&mut self) {
        self.exits += 1;
    }

    fn on_phase_changed(&mut self, phase: AppPhase) {
        self.phases.push(phase);
    }

    fn on_low_memory(&mut self) {
        self.thumbnails = 0;
    }

    fn on_window_closed(&mut self, window: WindowKey) {
        self.closed.push(window);
    }

    fn update(&mut self, Msg::Discard: Msg) {
        if let (Some(handle), Some(window)) = (&self.handle, self.asking.take()) {
            handle.close_window(window);
        }
    }

    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let mut page = div().w(200.0).h(100.0);
        if self.asking.is_some() {
            let label = text(arena, "Discard", theme.colors.text, 14.0);
            let button = div().w(100.0).h(40.0).on_click(Msg::Discard).child(label);
            page = page.child(button.build(arena));
        }
        page.build(arena)
    }
}

fn editor(unsaved: bool) -> TestHarness<Editor> {
    let mut h = TestHarness::new(Editor {
        unsaved,
        ..Editor::default()
    });
    let handle = h.handle();
    h.app_mut().on_start(handle);
    h
}

#[test]
fn closing_the_main_window_should_end_the_app_once() {
    let mut h = editor(false);
    assert!(h.request_close(WindowKey::MAIN));
    assert!(h.exited());
    assert!(!h.request_close(WindowKey::MAIN), "it is gone already");
    h.close_window(WindowKey::MAIN);
    assert_eq!((h.app().asked.len(), h.app().exits), (1, 1));
}

#[test]
fn a_refused_close_should_leave_the_window_until_the_app_closes_it() {
    let mut h = editor(true);
    assert!(!h.request_close(WindowKey::MAIN));
    assert!(!h.exited());
    assert_eq!(h.app().exits, 0);

    assert!(h.click("Discard"), "the question is on screen");
    assert!(h.exited());
    assert_eq!(h.app().asked.len(), 1, "closing it itself does not ask");
    assert_eq!(h.app().exits, 1);
}

#[test]
fn a_second_window_should_be_asked_about_by_its_key() {
    let mut h = editor(true);
    let second = h.open_window();
    assert!(!h.request_close(second));
    assert!(h.app().closed.is_empty());

    h.app_mut().unsaved = false;
    assert!(h.request_close(second));
    assert_eq!(h.app().asked, [second, second]);
    assert_eq!(h.app().closed, [second]);
    assert!(!h.exited());
    assert!(!h.request_close(second), "it is gone already");
}

#[test]
fn the_app_should_hear_that_it_is_left_and_that_memory_is_short() {
    let mut h = editor(false);
    assert!(h.app().phases.is_empty(), "it starts in use");
    h.set_phase(AppPhase::Background);
    h.set_phase(AppPhase::Active);
    assert_eq!(h.app().phases, [AppPhase::Background, AppPhase::Active]);

    h.app_mut().thumbnails = 9;
    h.low_memory();
    assert_eq!(h.app().thumbnails, 0);
}
