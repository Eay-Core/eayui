//! Option 2, engine side: typed messages.
//!
//! Nodes still need a stable number, because hover, focus, and drag state are
//! keyed by [`ActionId`]. So the number is the hash of the message, and this
//! table remembers which message each number stands for.

use eayui_core::ActionId;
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
