//! Dialogs are as high as their content, and that content shows and scrolls when it is long.

use eayui_components::{AlertDialog, Modal, ModalDialog};
use eayui_core::{Action, EayApp, EayTheme, NodeId, TestHarness, UiArena, text};

#[derive(Clone, Copy, Debug)]
enum Kind {
    Alert,
    Modal,
    ModalDialog,
}

const KINDS: [Kind; 3] = [Kind::Alert, Kind::Modal, Kind::ModalDialog];

struct App(EayTheme, Kind, usize);

impl EayApp for App {
    type Msg = ();

    fn theme(&self) -> &EayTheme {
        &self.0
    }

    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let words = "This cannot be undone. ".repeat(self.2);
        let (cancel, ok) = (Action::from_id(1), Action::from_id(2));
        let mut label = |s: &str| text(arena, s.to_string(), theme.colors.text, 14.0);
        match self.1 {
            Kind::Alert => AlertDialog::new("Delete?", words, cancel, ok).build(arena, theme),
            Kind::Modal => {
                let (body, button) = (label(&words), label("Continue"));
                let modal = Modal::new("Delete?", cancel).child(body);
                modal.footer_action(button).build(arena, theme)
            }
            Kind::ModalDialog => {
                let (body, button) = (label(&words), label("Continue"));
                let modal = ModalDialog::new("Delete?", cancel).child(body);
                modal.footer_actions([button]).build(arena, theme)
            }
        }
    }
}

/// Height of the scroll box, how far it scrolls, and the lower edge of the button.
fn measure(kind: Kind, repeat: usize) -> (f32, f32, f32) {
    let mut h = TestHarness::with_size(App(EayTheme::dark(), kind, repeat), 700.0, 400.0);
    h.advance(2.0);
    let nodes = &h.arena().nodes;
    let body = nodes.iter().find(|n| n.style.scroll_id.is_some()).unwrap();
    let (height, scroll) = (body.computed_bounds.height, body.max_scroll_y);
    let button = h.node_bounds(h.find_by_label("Continue").unwrap()).unwrap();
    (height, scroll, button.y + button.height)
}

#[test]
fn a_dialog_should_show_its_content() {
    for kind in KINDS {
        let (height, scroll, _) = measure(kind, 1);
        assert!(height > 10.0, "{kind:?} {height}");
        assert!(scroll < 1.0, "{kind:?} scrolls a short text: {scroll}");
    }
}

#[test]
fn long_content_should_scroll_above_the_buttons() {
    for kind in KINDS {
        let (_, scroll, button) = measure(kind, 200);
        assert!(scroll > 100.0, "{kind:?} {scroll}");
        assert!(button <= 400.0, "{kind:?} {button}");
    }
}
