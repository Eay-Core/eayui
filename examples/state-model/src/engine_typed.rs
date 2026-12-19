//! Option 2, engine side: typed messages.
//!
//! Nodes still need a stable number, because hover, focus, and drag state are
//! keyed by [`ActionId`]. So the number is the hash of the message, and this
//! table remembers which message each number stands for.

use eayui_core::ActionId;
use std::any::{Any, TypeId, type_name};
use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

const TAG: u64 = 0x7E5D;

/// The id a message hashes to. The same message gives the same id every frame.
pub fn message_id(msg: &impl Hash) -> ActionId {
    let mut h = DefaultHasher::new();
    msg.hash(&mut h);
    (TAG << 48) | (h.finish() & 0xFFFF_FFFF_FFFF)
}

/// The messages attached to nodes, by id.
pub struct Messages<M> {
    by_id: RefCell<HashMap<ActionId, M>>,
}

impl<M: Hash + Clone + Eq> Messages<M> {
    pub fn new() -> Self {
        Self {
            by_id: RefCell::new(HashMap::new()),
        }
    }

    /// Registers `msg` and returns the id to put on a node.
    pub fn send(&self, msg: M) -> ActionId {
        let id = message_id(&msg);
        let previous = self.by_id.borrow_mut().insert(id, msg.clone());
        // Two different messages hashing to one id would misroute clicks.
        debug_assert!(previous.is_none_or(|p| p == msg), "message id collision");
        id
    }

    /// The message behind `id`, if a node carried it.
    pub fn get(&self, id: ActionId) -> Option<M> {
        self.by_id.borrow().get(&id).cloned()
    }
}

/// The same table with the message type erased, as `UiArena` would hold it:
/// the arena and every component builder stay free of a type parameter.
///
/// The price is that a message of the wrong type is not a compile error. It
/// is caught here instead, when the node is built, not when it is clicked.
pub struct ErasedMessages {
    expected: TypeId,
    expected_name: &'static str,
    by_id: RefCell<HashMap<ActionId, Box<dyn Any>>>,
    wrong: RefCell<Vec<&'static str>>,
}

impl ErasedMessages {
    /// A table for an app whose message type is `M`.
    pub fn for_app<M: 'static>() -> Self {
        Self {
            expected: TypeId::of::<M>(),
            expected_name: type_name::<M>(),
            by_id: RefCell::new(HashMap::new()),
            wrong: RefCell::new(Vec::new()),
        }
    }

    /// Registers `msg` and returns the id to put on a node.
    pub fn send<M: Hash + Clone + 'static>(&self, msg: M) -> ActionId {
        if TypeId::of::<M>() != self.expected {
            self.wrong.borrow_mut().push(type_name::<M>());
        }
        let id = message_id(&(TypeId::of::<M>(), &msg));
        self.by_id.borrow_mut().insert(id, Box::new(msg));
        id
    }

    /// The message behind `id`, if a node carried one of type `M`.
    pub fn get<M: Clone + 'static>(&self, id: ActionId) -> Option<M> {
        self.by_id.borrow().get(&id)?.downcast_ref::<M>().cloned()
    }

    /// Message types seen this frame that the app cannot receive.
    pub fn wrong_types(&self) -> Vec<String> {
        self.wrong
            .borrow()
            .iter()
            .map(|got| format!("got {got}, the app receives {}", self.expected_name))
            .collect()
    }
}
