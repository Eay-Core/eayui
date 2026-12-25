//! Hands pointer and keyboard activations to the app.
//!
//! A node carries a typed message (see [`UiArena::message`]). Messages go to
//! [`EayApp::update`] and the drag callbacks. An id that is not a message
//! (arena-owned auto-state, or a node not built this frame) is ignored here:
//! the arena handles its own ids before the app sees an event.

use super::EayApp;
#[cfg(feature = "devtools")]
use crate::devtools::EventKind;
use crate::element::{ActionId, DragSession, DropEvent, UiArena};
use std::any::Any;

/// Delivers a click, keyboard activation, or right-click. Returns `true` if a message ran.
pub(super) fn action<A: EayApp>(app: &mut A, arena: &UiArena, action: ActionId) -> bool {
    if let Some(msg) = arena.message_for::<A::Msg>(action) {
        #[cfg(feature = "devtools")]
        arena.log_event(EventKind::Message, action);
        app.update(msg);
        return true;
    }
    #[cfg(feature = "devtools")]
    arena.log_event(EventKind::Ignored, action);
    false
}

/// Delivers one step of a drag with the pointer ratio inside the node.
/// Returns `true` if a message ran.
pub(super) fn drag<A: EayApp>(
    app: &mut A,
    arena: &UiArena,
    action: ActionId,
    rx: f32,
    ry: f32,
) -> bool {
    if let Some(msg) = arena.message_for::<A::Msg>(action) {
        #[cfg(feature = "devtools")]
        arena.log_event(EventKind::Drag, action);
        app.on_drag(msg, rx, ry);
        return true;
    }
    false
}

/// Delivers the end of a drag: the drop (when there was one), then the drag end.
/// Returns `true` if a message ran.
pub(super) fn drag_end<A: EayApp>(
    app: &mut A,
    arena: &UiArena,
    action: ActionId,
    drop: Option<DragSession>,
) -> bool {
    let Some(msg) = arena.message_for::<A::Msg>(action) else {
        return false;
    };
    #[cfg(feature = "devtools")]
    arena.log_event(EventKind::DragEnd, action);
    if let Some(session) = drop {
        let target = session.target.and_then(|id| arena.message_for(id));
        app.on_drop(DropEvent {
            source: msg.clone(),
            target,
            session,
        });
    }
    app.on_drag_end(msg);
    true
}

/// Delivers the messages of parts of the view that came or left (#311). Returns `true` if there
/// were any.
pub(super) fn parts<A: EayApp>(app: &mut A, messages: Vec<Box<dyn Any>>) -> bool {
    let any = !messages.is_empty();
    for message in messages {
        match message.downcast::<A::Msg>() {
            Ok(msg) => app.update(*msg),
            Err(_) => debug_assert!(
                false,
                "`on_appear` or `on_disappear` got a message that is not the app's `EayApp::Msg`; \
                 wrap it in that type"
            ),
        }
    }
    any
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::element::{NodeId, Rect, message_id};
    use crate::theme::EayTheme;

    #[derive(Clone, PartialEq, Eq, Hash, Debug)]
    enum Msg {
        Save,
        Grab(u8),
        Slot(u8),
    }
    impl crate::Message for Msg {}

    #[derive(Debug, PartialEq)]
    enum Seen {
        Update(Msg),
        Drag(Msg, f32),
        Drop(Msg, Option<Msg>),
        DragEnd(Msg),
    }

    struct App {
        theme: EayTheme,
        seen: Vec<Seen>,
    }

    impl EayApp for App {
        type Msg = Msg;

        fn theme(&self) -> &EayTheme {
            &self.theme
        }
        fn update(&mut self, msg: Msg) {
            self.seen.push(Seen::Update(msg));
        }
        fn on_drag(&mut self, msg: Msg, rx: f32, _ry: f32) {
            self.seen.push(Seen::Drag(msg, rx));
        }
        fn on_drop(&mut self, drop: DropEvent<Msg>) {
            self.seen.push(Seen::Drop(drop.source, drop.target));
        }
        fn on_drag_end(&mut self, msg: Msg) {
            self.seen.push(Seen::DragEnd(msg));
        }
        fn view(&self, arena: &mut UiArena, _theme: &EayTheme) -> NodeId {
            crate::div().build(arena)
        }
    }

    fn app() -> App {
        App {
            theme: EayTheme::dark(),
            seen: Vec::new(),
        }
    }

    fn session(source: ActionId, target: Option<ActionId>) -> DragSession {
        DragSession {
            source,
            source_bounds: Rect::default(),
            start: (0.0, 0.0),
            pos: (40.0, 0.0),
            target,
            target_bounds: None,
        }
    }

    #[test]
    fn a_message_goes_to_update() {
        let (mut app, mut arena) = (app(), UiArena::default());
        let save = arena.message(Msg::Save);
        assert!(action(&mut app, &arena, save));
        assert_eq!(app.seen, [Seen::Update(Msg::Save)]);
    }

    #[test]
    fn an_id_that_is_not_a_message_reaches_nobody() {
        let (mut app, arena) = (app(), UiArena::default());
        assert!(!action(&mut app, &arena, 42));
        assert!(!drag(&mut app, &arena, 42, 0.5, 0.0));
        assert!(!drag_end(&mut app, &arena, 42, Some(session(42, None))));
        assert!(app.seen.is_empty());
    }

    #[test]
    fn a_message_whose_node_is_gone_reaches_nobody() {
        let (mut app, mut arena) = (app(), UiArena::default());
        let save = arena.message(Msg::Save);
        arena.clear();
        action(&mut app, &arena, save);
        drag(&mut app, &arena, save, 0.5, 0.0);
        drag_end(&mut app, &arena, save, Some(session(save, None)));
        assert!(app.seen.is_empty());
    }

    #[test]
    fn a_drag_carries_its_ratio_with_the_message() {
        let (mut app, mut arena) = (app(), UiArena::default());
        let grab = arena.message(Msg::Grab(1));
        drag(&mut app, &arena, grab, 0.25, 0.0);
        assert_eq!(app.seen, [Seen::Drag(Msg::Grab(1), 0.25)]);
    }

    #[test]
    fn a_drop_resolves_source_and_target_then_ends_the_drag() {
        let (mut app, mut arena) = (app(), UiArena::default());
        let grab = arena.message(Msg::Grab(1));
        let slot = arena.message(Msg::Slot(2));
        drag_end(&mut app, &arena, grab, Some(session(grab, Some(slot))));
        // Dropped on a target that carries no message, then released with no drop.
        drag_end(&mut app, &arena, grab, Some(session(grab, Some(7))));
        drag_end(&mut app, &arena, grab, None);
        assert_eq!(
            app.seen,
            [
                Seen::Drop(Msg::Grab(1), Some(Msg::Slot(2))),
                Seen::DragEnd(Msg::Grab(1)),
                Seen::Drop(Msg::Grab(1), None),
                Seen::DragEnd(Msg::Grab(1)),
                Seen::DragEnd(Msg::Grab(1)),
            ]
        );
    }

    #[test]
    fn message_ids_are_not_plain_ids() {
        assert_ne!(message_id(&Msg::Save), 5);
    }
}
