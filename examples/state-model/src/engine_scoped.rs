//! Option 1, engine side: scoped action namespaces.
//!
//! A [`Scope`] is a named place in the UI. Ids made inside it are local
//! (`0`, `1`, `2`, …); the scope turns them into globally unique ids and can
//! tell whether an incoming id belongs to it.
//!
//! Id layout: `[16-bit tag][32-bit scope hash][16-bit local id]`.

use eayui_core::ActionId;
use std::hash::{DefaultHasher, Hash, Hasher};

const TAG: u64 = 0x5C0E;

/// A named place in the UI tree.
#[derive(Clone, Copy)]
pub struct Scope {
    path: u32,
}

impl Scope {
    /// The top-level scope.
    pub const fn root() -> Self {
        Self { path: 0 }
    }

    /// A scope nested inside this one, named by `key`.
    pub fn child(&self, key: impl Hash) -> Self {
        let mut h = DefaultHasher::new();
        self.path.hash(&mut h);
        key.hash(&mut h);
        let v = h.finish();
        Self {
            path: (v ^ (v >> 32)) as u32,
        }
    }

    /// The global id for local id `local` inside this scope.
    pub const fn action(&self, local: u16) -> ActionId {
        (TAG << 48) | ((self.path as u64) << 16) | local as u64
    }

    /// The local id, when `action` was made by this scope.
    pub const fn local(&self, action: ActionId) -> Option<u16> {
        if action >> 16 == (TAG << 32) | self.path as u64 {
            Some(action as u16)
        } else {
            None
        }
    }
}
