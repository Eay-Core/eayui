//! Typed messages: an app-defined value attached to a node instead of a
//! hand-picked number.
//!
//! A node still needs a stable [`ActionId`], because hover, press, focus, and
//! drag state are keyed by it across frames. The id of a message is the hash
//! of its type and value, so the same message gets the same id every frame
//! and nobody chooses numbers.
//!
//! Builders take `impl Into<Action>`. Converting a message into an [`Action`]
//! yields its id and sets the message aside in a per-thread staging table, so
//! builders keep storing a plain `Copy` id and need no access to the arena.
//! When the frame has been built, the runner moves the staged messages into
//! the arena ([`UiArena::adopt_staged_messages`]); the arena hands a message
//! back to [`crate::EayApp::update`] when its node is activated.
//!
//! Id layout: `[16-bit tag][48-bit hash]`.

use super::{ActionId, UiArena};
use std::any::{Any, TypeId, type_name};
use std::cell::RefCell;
use std::collections::HashMap;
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Action(ActionId);

impl Action {
    /// The id this action puts on its node.
    #[must_use]
    pub const fn id(self) -> ActionId {
        self.0
    }
}

impl From<ActionId> for Action {
    fn from(id: ActionId) -> Self {
        Self(id)
    }
}

impl<M: Message> From<M> for Action {
    fn from(msg: M) -> Self {
        let id = message_id(&msg);
        STAGED.with_borrow_mut(|staged| match staged.get(&id) {
            Some(existing) => debug_assert!(
                existing.as_any().downcast_ref::<M>() == Some(&msg),
                "two different `{}` messages share one id",
                type_name::<M>(),
            ),
            None => {
                staged.insert(id, Box::new(msg));
            }
        });
        Self(id)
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
    fn type_name(&self) -> &'static str;
}

impl<M: Message> StoredMessage for M {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn type_name(&self) -> &'static str {
        type_name::<M>()
    }
}

pub(crate) type MessageTable = HashMap<ActionId, Box<dyn StoredMessage>>;

thread_local! {
    /// Messages turned into an [`Action`] since the last [`UiArena::clear`] on
    /// this thread and not yet adopted by an arena.
    static STAGED: RefCell<MessageTable> = RefCell::new(MessageTable::new());
}

/// Empties the staging table (start of a frame).
pub(crate) fn clear_staged_messages() {
    STAGED.with_borrow_mut(MessageTable::clear);
}

/// The message type an app receives, recorded so a message of another type
/// is reported when the frame is built rather than when it is clicked.
#[derive(Clone, Copy)]
pub(crate) struct ExpectedMessage {
    type_id: TypeId,
    name: &'static str,
}

impl UiArena {
    /// The id of `msg`, for code that needs one outside a builder: for example
    /// to ask [`Self::is_hovered`] about a node, or to pass to a component
    /// that takes a plain [`ActionId`].
    pub fn message<M: Message>(&mut self, msg: M) -> ActionId {
        Action::from(msg).id()
    }

    /// The message behind `action` this frame, when it is an `M`.
    #[must_use]
    pub fn message_for<M: Message>(&self, action: ActionId) -> Option<M> {
        if !is_message_id(action) {
            return None;
        }
        let find = |table: &MessageTable| {
            table
                .get(&action)
                .and_then(|m| m.as_any().downcast_ref::<M>().cloned())
        };
        find(&self.messages).or_else(|| STAGED.with_borrow(find))
    }

    /// Takes over the messages staged while this frame was built. Called by
    /// the runner after `view`, so they stay with this arena when another
    /// arena on the same thread starts its own frame.
    ///
    /// # Panics
    /// In debug builds, when a staged message is not the app's
    /// [`crate::EayApp::Msg`]: a child message was put on a node without
    /// being wrapped in the app's message type.
    pub(crate) fn adopt_staged_messages(&mut self) {
        let staged = STAGED.with_borrow_mut(std::mem::take);
        if let Some(expected) = self.expected_message {
            for message in staged.values() {
                debug_assert!(
                    message.as_any().type_id() == expected.type_id,
                    "message of type `{}` was put on a node, but the app receives `{}`; \
                     wrap it in the app's message type",
                    message.type_name(),
                    expected.name,
                );
            }
        }
        self.messages.extend(staged);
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
    fn an_action_is_a_message_or_a_plain_id() {
        let mut arena = UiArena::default();
        arena.clear();
        // A plain id passes through and stages nothing.
        assert_eq!(Action::from(42).id(), 42);
        assert_eq!(arena.message_for::<Msg>(42), None);

        let action = Action::from(Msg::Select(3));
        assert_eq!(action.id(), message_id(&Msg::Select(3)));
        assert_eq!(action, Action::from(Msg::Select(3)));
        assert_eq!(arena.message(Msg::Select(3)), action.id());
        assert_eq!(arena.message_for::<Msg>(action.id()), Some(Msg::Select(3)));
        // Asking for another type, or for a message nobody made, finds nothing.
        assert_eq!(arena.message_for::<Other>(action.id()), None);
        assert_eq!(arena.message_for::<Msg>(message_id(&Msg::Save)), None);
    }

    #[test]
    fn a_message_lasts_until_the_next_frame_starts() {
        let mut arena = UiArena::default();
        arena.clear();
        let id = Action::from(Msg::Select(7)).id();
        // Found while staged, and after the arena adopts it.
        assert_eq!(arena.message_for::<Msg>(id), Some(Msg::Select(7)));
        arena.adopt_staged_messages();
        assert_eq!(arena.message_for::<Msg>(id), Some(Msg::Select(7)));

        arena.clear();
        assert_eq!(arena.message_for::<Msg>(id), None);
    }

    #[test]
    fn an_adopted_message_survives_another_arena_starting_its_frame() {
        let (mut first, mut second) = (UiArena::default(), UiArena::default());
        first.clear();
        let id = Action::from(Msg::Save).id();
        first.adopt_staged_messages();

        second.clear();
        let _ = Action::from(Msg::Select(1));
        second.adopt_staged_messages();
        assert_eq!(first.message_for::<Msg>(id), Some(Msg::Save));
        assert_eq!(second.message_for::<Msg>(id), None);
    }

    #[test]
    fn a_div_carries_the_ids_of_its_messages() {
        let mut arena = UiArena::default();
        arena.clear();
        let node = crate::div()
            .on_click(Msg::Save)
            .on_drag(Msg::Select(1))
            .on_context_menu(Msg::Select(2))
            .drop_target(Msg::Select(3))
            .build(&mut arena);
        let n = &arena.nodes[node];
        for (id, msg) in [
            (n.on_click, Msg::Save),
            (n.on_drag, Msg::Select(1)),
            (n.on_context_menu, Msg::Select(2)),
            (n.style.drop_target, Msg::Select(3)),
        ] {
            assert_eq!(id, Some(message_id(&msg)));
            assert_eq!(id.and_then(|id| arena.message_for::<Msg>(id)), Some(msg));
        }

        // Plain ids still work.
        let plain = crate::div().on_click(7).drop_target(8).build(&mut arena);
        assert_eq!(arena.nodes[plain].on_click, Some(7));
        assert_eq!(arena.nodes[plain].style.drop_target, Some(8));
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "wrap it in the app's message type")]
    fn a_message_of_the_wrong_type_is_reported_when_the_frame_is_built() {
        let mut arena = UiArena::default();
        arena.clear();
        arena.expect_message_type::<Msg>();
        let _ = Action::from(Other::Save);
        arena.adopt_staged_messages();
    }

    #[test]
    fn the_expected_type_is_accepted() {
        let mut arena = UiArena::default();
        arena.clear();
        arena.expect_message_type::<Msg>();
        let id = arena.message(Msg::Save);
        arena.adopt_staged_messages();
        assert_eq!(arena.message_for::<Msg>(id), Some(Msg::Save));
    }
}
