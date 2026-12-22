//! Headless test harness regression suite (#192).
//!
//! Covers click press/release matching (#172), touch tap/scroll/cancel (#170),
//! shortcuts without `Cmd/Ctrl+K -> F1` aliasing (#174), multi-window dirty
//! propagation (#180), typing, keyboard navigation, scrolling, and animation time.

use eayui_core::{
    AccessRole, Accessible, EayApp, EayTheme, InputEvent, Message, NodeId, PointerButton, Shortcut,
    TestHarness, TouchPhaseKind, UiArena, WindowKey, div, text,
};
use winit::keyboard::{ModifiersState, NamedKey};

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum Msg {
    Save,
    Cancel,
}
impl Message for Msg {}

struct DemoApp {
    theme: EayTheme,
    saved: usize,
    cancelled: usize,
    typed: String,
    named_keys: Vec<NamedKey>,
    char_keys: Vec<String>,
    closed_windows: Vec<WindowKey>,
    animated_x: f32,
}

impl Default for DemoApp {
    fn default() -> Self {
        Self {
            theme: EayTheme::dark(),
            saved: 0,
            cancelled: 0,
            typed: String::new(),
            named_keys: Vec::new(),
            char_keys: Vec::new(),
            closed_windows: Vec::new(),
            animated_x: 0.0,
        }
    }
}

impl EayApp for DemoApp {
    type Msg = Msg;

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Save => self.saved += 1,
            Msg::Cancel => self.cancelled += 1,
        }
    }

    fn on_text_input(&mut self, text: &str) {
        self.typed.push_str(text);
    }

    fn on_key_named(&mut self, key: NamedKey, _modifiers: ModifiersState) {
        self.named_keys.push(key);
    }

    fn on_key_char(&mut self, key: &str, _modifiers: ModifiersState) {
        self.char_keys.push(key.to_string());
    }

    fn on_window_closed(&mut self, window: WindowKey) {
        self.closed_windows.push(window);
    }

    fn on_frame(&mut self, arena: &mut UiArena, _theme: &EayTheme) {
        let target = if self.saved > 0 { 100.0 } else { 0.0 };
        self.animated_x = arena.animate_value(0xA11A_0001, target);
    }

    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        arena.on_shortcut(Shortcut::primary('s'), Msg::Save);

        let save_lbl = text(arena, "Save", theme.colors.text, 14.0);
        let save_btn = div()
            .w(120.0)
            .h(40.0)
            .on_click(Msg::Save)
            .accessible(Accessible::new(AccessRole::Button, "Save"))
            .child(save_lbl)
            .build(arena);

        let cancel_lbl = text(arena, "Cancel", theme.colors.text, 14.0);
        let cancel_btn = div()
            .w(120.0)
            .h(40.0)
            .on_click(Msg::Cancel)
            .accessible(Accessible::new(AccessRole::Button, "Cancel"))
            .child(cancel_lbl)
            .build(arena);

        let status_txt = if self.saved > 0 { "Saved" } else { "Idle" };
        let status_lbl = text(arena, status_txt, theme.colors.text, 14.0);
        let status = div()
            .h(24.0)
            .accessible(Accessible::new(AccessRole::Status, status_txt))
            .child(status_lbl)
            .build(arena);

        let tall = div().w(300.0).h(900.0).build(arena);
        let scroller = div()
            .col()
            .w(300.0)
            .h(200.0)
            .scroll_y(0x5C01_0001)
            .child(tall)
            .build(arena);

        div()
            .col()
            .w(400.0)
            .h(400.0)
            .gap(12.0)
            .children([save_btn, cancel_btn, status, scroller])
            .build(arena)
    }

    fn view_for_window(&self, _window: WindowKey, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let lbl = text(
            arena,
            format!("Saved: {}", self.saved),
            theme.colors.text,
            14.0,
        );
        div().w(200.0).h(100.0).child(lbl).build(arena)
    }
}

#[test]
fn click_by_label_queries_role_and_updates_app_state() {
    let mut h = TestHarness::new(DemoApp::default());
    assert_eq!(h.find_by_role(AccessRole::Button).len(), 2);
    assert!(
        h.find_by_role_and_label(AccessRole::Status, "Idle")
            .is_some()
    );

    assert!(h.click("Save"));
    assert_eq!(h.app().saved, 1);
    assert!(
        h.find_by_role_and_label(AccessRole::Status, "Saved")
            .is_some()
    );
}

#[test]
fn press_and_release_on_different_buttons_does_not_activate_either() {
    // Regression for #172: sliding off a pressed button cancels the click.
    let mut h = TestHarness::new(DemoApp::default());
    let save_b = h
        .node_bounds(h.find_by_label("Save").unwrap())
        .expect("save bounds");
    let cancel_b = h
        .node_bounds(h.find_by_label("Cancel").unwrap())
        .expect("cancel bounds");

    h.send(InputEvent::PointerMove {
        x: save_b.x + 10.0,
        y: save_b.y + 10.0,
    });
    h.send(InputEvent::PointerDown {
        button: PointerButton::Left,
    });
    h.send(InputEvent::PointerMove {
        x: cancel_b.x + 10.0,
        y: cancel_b.y + 10.0,
    });
    h.send(InputEvent::PointerUp {
        button: PointerButton::Left,
    });
    assert_eq!(h.app().saved, 0);
    assert_eq!(h.app().cancelled, 0);
}

#[test]
fn touch_tap_activates_and_touch_drag_scrolls_without_activating() {
    // Regression for #170: tap within slop activates; drag past slop scrolls.
    let mut h = TestHarness::new(DemoApp::default());
    let save_b = h
        .node_bounds(h.find_by_label("Save").unwrap())
        .expect("save bounds");
    h.touch_tap(save_b.x + 10.0, save_b.y + 10.0);
    assert_eq!(h.app().saved, 1);

    // Drag inside the scroll container (y = 140..340) upward by 80px.
    h.touch_drag((50.0, 260.0), (50.0, 180.0));
    assert!(
        h.arena().scroll_offset(0x5C01_0001) > 0.0,
        "touch drag should scroll the container"
    );

    // Cancelled touch on Save must not activate.
    h.send(InputEvent::Touch {
        id: 2,
        phase: TouchPhaseKind::Started,
        x: save_b.x + 10.0,
        y: save_b.y + 10.0,
    });
    h.send(InputEvent::Touch {
        id: 2,
        phase: TouchPhaseKind::Cancelled,
        x: save_b.x + 10.0,
        y: save_b.y + 10.0,
    });
    assert_eq!(h.app().saved, 1);
}

#[test]
fn primary_shortcuts_work_and_cmd_k_does_not_alias_to_f1() {
    // Regression for #174: Cmd/Ctrl+K must reach on_key_char("k"), never NamedKey::F1.
    let mut h = TestHarness::new(DemoApp::default());
    let primary = if cfg!(target_os = "macos") {
        ModifiersState::SUPER
    } else {
        ModifiersState::CONTROL
    };

    h.press_shortcut("s", primary);
    assert_eq!(h.app().saved, 1, "Shortcut::primary('s') dispatches Save");

    h.press_shortcut("k", primary);
    assert_eq!(h.app().char_keys, vec!["k"]);
    assert!(
        !h.app().named_keys.contains(&NamedKey::F1),
        "Cmd/Ctrl+K must not alias to F1"
    );
}

#[test]
fn mutating_app_in_main_window_marks_secondary_window_dirty() {
    // Regression for #180: sibling windows must redraw when app state changes.
    let mut h = TestHarness::new(DemoApp::default());
    let win2 = h.open_window();
    assert!(!h.window_dirty(win2));

    assert!(h.click("Save"));
    assert!(
        h.window_dirty(win2),
        "secondary window must be marked dirty after main window mutates app"
    );

    h.render_window(win2);
    assert!(!h.window_dirty(win2));

    h.close_window(win2);
    assert_eq!(h.app().closed_windows, vec![win2]);
}

#[test]
fn typing_keyboard_nav_scrolling_and_time_advance_work() {
    let mut h = TestHarness::new(DemoApp::default());
    h.type_text("hello");
    assert_eq!(h.app().typed, "hello");

    h.press_key(NamedKey::Tab);
    h.press_key(NamedKey::Enter);
    assert_eq!(h.app().saved, 1, "Tab + Enter activates first button");

    h.scroll(50.0, 220.0, 0.0, -60.0);
    assert!(h.arena().scroll_offset(0x5C01_0001) > 0.0);

    h.advance(1.0);
    assert!(
        h.app().animated_x > 90.0,
        "animate_value should settle toward 100 after advancing 1s, got {}",
        h.app().animated_x
    );
}
