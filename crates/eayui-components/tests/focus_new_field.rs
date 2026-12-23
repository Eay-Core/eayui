//! Focusing a text field that appears in the same frame, such as the one in a dialog (#286).

use eayui_components::{Button, Modal, TextInput};
use eayui_core::{EayApp, EayTheme, Message, NodeId, TestHarness, UiArena, div};

const NAME: u64 = 7;

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum Msg {
    Open,
    Close,
}
impl Message for Msg {}

struct App {
    theme: EayTheme,
    open: bool,
    /// The dialog has no field when this is off.
    has_field: bool,
    focus_name: bool,
    name: String,
    typed_outside: String,
}

impl EayApp for App {
    type Msg = Msg;

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn update(&mut self, msg: Msg) {
        self.open = msg == Msg::Open;
        self.focus_name = self.open;
    }

    fn on_frame(&mut self, arena: &mut UiArena, _theme: &EayTheme) {
        if std::mem::take(&mut self.focus_name) {
            arena.focus_auto_field(NAME);
        }
    }

    fn on_field_change(&mut self, _id: u64, text: &str) {
        self.name = text.to_string();
    }

    fn on_text_input(&mut self, text: &str) {
        self.typed_outside.push_str(text);
    }

    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let mut page = vec![Button::new("Open").on_click(Msg::Open).build(arena, theme)];
        if self.open {
            let body = if self.has_field {
                TextInput::new(self.name.as_str())
                    .field_id(NAME)
                    .build(arena, theme)
            } else {
                div().build(arena)
            };
            page.push(
                Modal::new("New project", Msg::Close)
                    .child(body)
                    .build(arena, theme),
            );
        }
        div().col().children(page).build(arena)
    }
}

fn harness(has_field: bool) -> TestHarness<App> {
    TestHarness::new(App {
        theme: EayTheme::dark(),
        open: false,
        has_field,
        focus_name: false,
        name: String::new(),
        typed_outside: String::new(),
    })
}

#[test]
fn dialog_field_takes_typing_without_a_click() {
    let mut h = harness(true);
    assert!(h.click("Open"));
    h.type_text("eay");
    assert_eq!(h.app().name, "eay");
}

#[test]
fn unused_focus_request_does_not_steal_focus_later() {
    let mut h = harness(false);
    assert!(h.click("Open"));
    h.render();
    h.render();
    h.app_mut().has_field = true;
    h.render();
    h.type_text("eay");
    assert_eq!(h.app().name, "");
    assert_eq!(h.arena().focused_auto_field(), None);
}
