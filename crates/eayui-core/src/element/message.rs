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
/// Implemented for every `Clone + Eq + Hash + 'static` type; derive those on
/// an enum and it is a message.
pub trait Message: Clone + Eq + Hash + 'static {}

impl<T: Clone + Eq + Hash + 'static> Message for T {}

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
}

impl<M: Message> StoredMessage for M {
    fn as_any(&self) -> &dyn Any {
        self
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
    /// Registers `msg` for this frame and returns the id to put on a node
    /// (`on_click`, `on_drag`, `drop_target`, …).
    ///
    /// # Panics
    /// In debug builds, when `M` is not the app's [`crate::EayApp::Msg`]
    /// (a child message was not wrapped in the app's message), or when two
    /// different messages hash to the same id.
    pub fn message<M: Message>(&mut self, msg: M) -> ActionId {
        if let Some(expected) = self.expected_message {
            debug_assert!(
                expected.type_id == TypeId::of::<M>(),
                "message of type `{}` was put on a node, but the app receives `{}`; \
                 wrap it in the app's message type",
                type_name::<M>(),
                expected.name,
            );
        }
        let id = message_id(&msg);
        let previous = self.messages.insert(id, Box::new(msg));
        debug_assert!(
            previous.is_none_or(|p| self.messages[&id].same(p.as_ref())),
            "two different `{}` messages share one id",
            type_name::<M>(),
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

    #[derive(Clone, PartialEq, Eq, Hash, Debug)]
    enum Other {
        Save,
    }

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
    fn the_expected_type_is_accepted() {
        let mut arena = UiArena::default();
        arena.expect_message_type::<Msg>();
        let id = arena.message(Msg::Save);
        assert_eq!(arena.message_for::<Msg>(id), Some(Msg::Save));
    }
}
