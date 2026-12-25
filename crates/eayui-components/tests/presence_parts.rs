//! A part inside `Presence` leaves when its exit animation has ended (#311).

use eayui_components::{AnimatePreset, Presence};
use eayui_core::{EayApp, EayTheme, Message, NodeId, TestHarness, UiArena, div, text};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Msg {
    Came,
    Left,
}
impl Message for Msg {}

#[derive(Default)]
struct App {
    theme: EayTheme,
    open: bool,
    log: Vec<Msg>,
}

impl EayApp for App {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        self.log.push(msg);
    }

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let dialog = Presence::new(7, self.open)
            .preset(AnimatePreset::Fade)
            .build(arena, |arena| {
                arena.scope("dialog", |arena| {
                    arena.on_appear(Msg::Came);
                    arena.on_disappear(Msg::Left);
                    text(arena, "dialog", theme.colors.text, 14.0)
                })
            });
        div().children(dialog).build(arena)
    }
}

#[test]
fn a_part_should_leave_after_its_exit_animation() {
    let mut h = TestHarness::new(App::default());
    h.app_mut().open = true;
    h.render();
    h.advance(2.0);
    assert_eq!(h.app().log, [Msg::Came]);

    h.app_mut().open = false;
    h.render();
    assert_eq!(h.texts(), ["dialog"]);
    assert_eq!(h.app().log, [Msg::Came], "it still fades out");
    h.advance(5.0);
    assert!(h.texts().is_empty());
    assert_eq!(h.app().log, [Msg::Came, Msg::Left]);
}
