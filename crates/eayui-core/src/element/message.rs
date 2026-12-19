//! Typed messages: an app-defined value attached to a node instead of a
//! hand-picked number.
//!
//! A node still needs a stable [`ActionId`], because hover, press, focus, and
//! drag state are keyed by it across frames. The id of a message is the hash
//! of its type and value, so the same message gets the same id every frame
//! and nobody chooses numbers. The arena remembers which message each id
//! stands for during the frame; the runner hands it to
//! [`crate::EayApp::update`] when the node is activated.
//!
//! Id layout: `[16-bit tag][48-bit hash]`.

use super::{ActionId, UiArena};
use std::any::{Any, TypeId, type_name};
use std::hash::{DefaultHasher, Hash, Hasher};

const TAG_SHIFT: u32 = 48;
const TAG_MESSAGE: u64 = 0xA0E0;
const HASH_MASK: u64 = (1 << TAG_SHIFT) - 1;

/// A value that can be attached to a node as its event.
///
/// Derive `Clone, PartialEq, Eq, Hash` on an enum and mark it:
///
/// ```
/// use eayui_core::Message;
///
/// #[derive(Clone, PartialEq, Eq, Hash)]
/// enum Msg {
///     Save,
///     SelectRow(usize),
/// }
/// impl Message for Msg {}
/// ```
///
/// The marker is explicit (rather than implemented for every such type) so a
/// plain numeric [`ActionId`] is never mistaken for a message while both kinds
/// of event exist.
pub trait Message: Clone + Eq + Hash + 'static {}

/// The message type of an app that attaches no messages.
impl Message for () {}

/// What a node does when activated: a typed [`Message`] or a plain numeric
/// [`ActionId`]. Builder methods such as [`crate::DivBuilder::on_click`] take
/// `impl Into<Action>`, so either can be passed directly.
pub struct Action {
    id: ActionId,
    message: Option<Box<dyn StoredMessage>>,
}

impl Action {
    /// The id this action puts on its node.
    #[must_use]
    pub const fn id(&self) -> ActionId {
        self.id
    }
}

impl Clone for Action {
    fn clone(&self) -> Self {
        Self {
            id: self.id,
            message: self.message.as_ref().map(|m| m.boxed()),
        }
    }
}

impl std::fmt::Debug for Action {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let kind = self.message.as_ref().map_or("id", |m| m.type_name());
        write!(f, "Action({kind}, {:#x})", self.id)
    }
}

impl From<ActionId> for Action {
    fn from(id: ActionId) -> Self {
        Self { id, message: None }
    }
}

impl<M: Message> From<M> for Action {
    fn from(msg: M) -> Self {
        Self {
            id: message_id(&msg),
            message: Some(Box::new(msg)),
        }
    }
}

/// The [`ActionId`] of `msg`: the same message gives the same id every frame.
#[must_use]
pub fn message_id<M: Message>(msg: &M) -> ActionId {
    let mut hasher = DefaultHasher::new();
    TypeId::of::<M>().hash(&mut hasher);
    msg.hash(&mut hasher);
    (TAG_MESSAGE << TAG_SHIFT) | (hasher.finish() & HASH_MASK)
}

/// `true` when `action` was made by [`message_id`].
#[must_use]
pub const fn is_message_id(action: ActionId) -> bool {
    action >> TAG_SHIFT == TAG_MESSAGE
}

/// A stored message with its type erased, so [`UiArena`] needs no type parameter.
pub(crate) trait StoredMessage {
    fn as_any(&self) -> &dyn Any;
    fn same(&self, other: &dyn StoredMessage) -> bool;
    fn boxed(&self) -> Box<dyn StoredMessage>;
    fn type_name(&self) -> &'static str;
}

impl<M: Message> StoredMessage for M {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn boxed(&self) -> Box<dyn StoredMessage> {
        Box::new(self.clone())
    }

    fn type_name(&self) -> &'static str {
        type_name::<M>()
    }

    fn same(&self, other: &dyn StoredMessage) -> bool {
        other.as_any().downcast_ref::<M>() == Some(self)
    }
}

/// The message type an app receives, recorded so a message of another type
/// is reported when its node is built rather than when it is clicked.
#[derive(Clone, Copy)]
pub(crate) struct ExpectedMessage {
    type_id: TypeId,
    name: &'static str,
}

impl UiArena {
    /// Registers `msg` for this frame and returns the id to put on a node.
    ///
    /// Builders that take `impl Into<Action>` do this themselves; call it
    /// directly when an id is needed before the node is built, for example to
    /// ask [`Self::is_hovered`] about it.
    ///
    /// # Panics
    /// As [`Self::action`].
    pub fn message<M: Message>(&mut self, msg: M) -> ActionId {
        self.action(msg)
    }

    /// Resolves what a builder was given to the id for its node, registering
    /// the message for this frame when there is one.
    ///
    /// # Panics
    /// In debug builds, when the message is not the app's
    /// [`crate::EayApp::Msg`] (a child message was not wrapped in the app's
    /// message), or when two different messages hash to the same id.
    pub fn action(&mut self, action: impl Into<Action>) -> ActionId {
        let Action { id, message } = action.into();
        let Some(message) = message else {
            return id;
        };
        if let Some(expected) = self.expected_message {
            debug_assert!(
                expected.type_id == message.as_any().type_id(),
                "message of type `{}` was put on a node, but the app receives `{}`; \
                 wrap it in the app's message type",
                message.type_name(),
                expected.name,
            );
        }
        let previous = self.messages.insert(id, message);
        debug_assert!(
            previous.is_none_or(|p| self.messages[&id].same(p.as_ref())),
            "two different `{}` messages share one id",
            self.messages[&id].type_name(),
        );
        id
    }

    /// The message registered under `action` this frame, when it is an `M`.
    #[must_use]
    pub fn message_for<M: Message>(&self, action: ActionId) -> Option<M> {
        self.messages
            .get(&action)?
            .as_any()
            .downcast_ref::<M>()
            .cloned()
    }

    /// Records the app's message type (called once by the runner).
    pub(crate) fn expect_message_type<M: Message>(&mut self) {
        self.expected_message = Some(ExpectedMessage {
            type_id: TypeId::of::<M>(),
            name: type_name::<M>(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, PartialEq, Eq, Hash, Debug)]
    enum Msg {
        Save,
        Select(usize),
    }
    impl Message for Msg {}

    #[derive(Clone, PartialEq, Eq, Hash, Debug)]
    enum Other {
        Save,
    }
    impl Message for Other {}

    #[test]
    fn ids_are_stable_distinct_and_tagged() {
        let save = message_id(&Msg::Save);
        assert_eq!(save, message_id(&Msg::Save));
        assert_ne!(save, message_id(&Msg::Select(0)));
        assert_ne!(message_id(&Msg::Select(0)), message_id(&Msg::Select(1)));
        // Same variant name and shape in another type is a different message.
        assert_ne!(save, message_id(&Other::Save));
        assert!(is_message_id(save));
        assert!(!is_message_id(7));
        assert!(!is_message_id(crate::auto_toggle_action(3)));
    }

    #[test]
    fn a_registered_message_is_found_until_the_frame_is_cleared() {
        let mut arena = UiArena::default();
        let id = arena.message(Msg::Select(7));
        assert_eq!(arena.message_for::<Msg>(id), Some(Msg::Select(7)));
        // Registering the same message again is fine and gives the same id.
        assert_eq!(arena.message(Msg::Select(7)), id);
        // Asking for another type finds nothing.
        assert_eq!(arena.message_for::<Other>(id), None);
        assert_eq!(arena.message_for::<Msg>(message_id(&Msg::Save)), None);

        arena.clear();
        assert_eq!(arena.message_for::<Msg>(id), None);
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "wrap it in the app's message type")]
    fn a_message_of_the_wrong_type_is_reported_when_built() {
        let mut arena = UiArena::default();
        arena.expect_message_type::<Msg>();
        let _ = arena.message(Other::Save);
    }

    #[test]
    fn an_action_is_a_message_or_a_plain_id() {
        let mut arena = UiArena::default();
        // A plain id passes through and registers nothing.
        assert_eq!(arena.action(42), 42);
        assert!(arena.messages.is_empty());
        assert!(!is_message_id(Action::from(42).id()));

        let id = arena.action(Msg::Select(3));
        assert_eq!(id, message_id(&Msg::Select(3)));
        assert_eq!(arena.message_for::<Msg>(id), Some(Msg::Select(3)));

        // A cloned action registers the same message.
        let action = Action::from(Msg::Save);
        let copy = action.clone();
        assert_eq!(arena.action(action), arena.action(copy));
        assert_eq!(arena.messages.len(), 2);
    }

    #[test]
    fn a_div_registers_its_messages_when_built() {
        let mut arena = UiArena::default();
        let builder = crate::div()
            .on_click(Msg::Save)
            .on_drag(Msg::Select(1))
            .on_context_menu(Msg::Select(2))
            .drop_target(Msg::Select(3));
        // Nothing is registered until the node exists.
        assert!(arena.messages.is_empty());

        let node = builder.build(&mut arena);
        let n = &arena.nodes[node];
        assert_eq!(n.on_click, Some(message_id(&Msg::Save)));
        assert_eq!(n.on_drag, Some(message_id(&Msg::Select(1))));
        assert_eq!(n.on_context_menu, Some(message_id(&Msg::Select(2))));
        assert_eq!(n.style.drop_target, Some(message_id(&Msg::Select(3))));
        for (id, msg) in [
            (n.on_click, Msg::Save),
            (n.on_drag, Msg::Select(1)),
            (n.on_context_menu, Msg::Select(2)),
            (n.style.drop_target, Msg::Select(3)),
        ] {
            assert_eq!(id.and_then(|id| arena.message_for::<Msg>(id)), Some(msg));
        }

        // Plain ids still work and register nothing.
        let plain = crate::div().on_click(7).drop_target(8).build(&mut arena);
        assert_eq!(arena.nodes[plain].on_click, Some(7));
        assert_eq!(arena.nodes[plain].style.drop_target, Some(8));
        assert_eq!(arena.messages.len(), 4);
    }

    #[test]
    fn the_expected_type_is_accepted() {
        let mut arena = UiArena::default();
        arena.expect_message_type::<Msg>();
        let id = arena.message(Msg::Save);
        assert_eq!(arena.message_for::<Msg>(id), Some(Msg::Save));
    }
}
