//! Hands pointer and keyboard activations to the app.
//!
//! A node either carries a typed message (see [`UiArena::message`]) or a plain
//! numeric [`ActionId`]. Messages go to [`EayApp::update`] and the `*_msg`
//! callbacks; plain ids go to [`EayApp::on_action`] and its siblings. A
//! message id whose node was not built this frame is dropped.

use super::EayApp;
use crate::element::{ActionId, DragSession, DropEvent, UiArena, is_message_id};

/// Delivers a click, keyboard activation, or right-click.
pub(super) fn action<A: EayApp>(app: &mut A, arena: &UiArena, action: ActionId) {
    match arena.message_for::<A::Msg>(action) {
        Some(msg) => app.update(msg),
        None if is_message_id(action) => {}
        None => app.on_action(action),
    }
}

/// Delivers one step of a drag with the pointer ratio inside the node.
pub(super) fn drag<A: EayApp>(app: &mut A, arena: &UiArena, action: ActionId, rx: f32, ry: f32) {
    match arena.message_for::<A::Msg>(action) {
        Some(msg) => app.on_drag_msg(msg, rx, ry),
        None if is_message_id(action) => {}
        None => app.on_drag(action, rx, ry),
    }
}

/// Delivers the end of a drag: the drop (when there was one), then the drag end.
pub(super) fn drag_end<A: EayApp>(
    app: &mut A,
    arena: &UiArena,
    action: ActionId,
    drop: Option<DragSession>,
) {
    let msg = arena.message_for::<A::Msg>(action);
    let stale = msg.is_none() && is_message_id(action);
    if let Some(session) = drop {
        match msg.clone() {
            Some(source) => app.on_drop_msg(DropEvent {
                source,
                target: session.target.and_then(|id| arena.message_for(id)),
                session,
            }),
            None if stale => {}
            None => app.on_drop(session),
        }
    }
    match msg {
        Some(msg) => app.on_drag_end_msg(msg),
        None if stale => {}
        None => app.on_drag_end(action),
    }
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
        Action(ActionId),
        Drag(Msg, f32),
        DragPlain(ActionId),
        Drop(Msg, Option<Msg>),
        DropPlain(ActionId),
        DragEnd(Msg),
        DragEndPlain(ActionId),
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
        fn on_action(&mut self, id: ActionId) {
            self.seen.push(Seen::Action(id));
        }
        fn on_drag_msg(&mut self, msg: Msg, rx: f32, _ry: f32) {
            self.seen.push(Seen::Drag(msg, rx));
        }
        fn on_drag(&mut self, id: ActionId, _rx: f32, _ry: f32) {
            self.seen.push(Seen::DragPlain(id));
        }
        fn on_drop_msg(&mut self, drop: DropEvent<Msg>) {
            self.seen.push(Seen::Drop(drop.source, drop.target));
        }
        fn on_drop(&mut self, drop: DragSession) {
            self.seen.push(Seen::DropPlain(drop.source));
        }
        fn on_drag_end_msg(&mut self, msg: Msg) {
            self.seen.push(Seen::DragEnd(msg));
        }
        fn on_drag_end(&mut self, id: ActionId) {
            self.seen.push(Seen::DragEndPlain(id));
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
    fn a_message_goes_to_update_and_a_plain_id_to_on_action() {
        let (mut app, mut arena) = (app(), UiArena::default());
        let save = arena.message(Msg::Save);
        action(&mut app, &arena, save);
        action(&mut app, &arena, 42);
        assert_eq!(app.seen, [Seen::Update(Msg::Save), Seen::Action(42)]);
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
        drag(&mut app, &arena, 9, 0.25, 0.0);
        assert_eq!(
            app.seen,
            [Seen::Drag(Msg::Grab(1), 0.25), Seen::DragPlain(9)]
        );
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
    fn a_plain_drag_keeps_the_numeric_callbacks() {
        let (mut app, arena) = (app(), UiArena::default());
        drag_end(&mut app, &arena, 5, Some(session(5, None)));
        assert_eq!(app.seen, [Seen::DropPlain(5), Seen::DragEndPlain(5)]);
        assert_ne!(message_id(&Msg::Save), 5);
    }
}
