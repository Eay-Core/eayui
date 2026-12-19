//! Option 3, engine side: a component trait.
//!
//! A [`Component`] bundles state, view, and update. The [`Components`] store
//! owns every mounted component by key and routes clicks back to the right
//! one, so the app writes no `on_action` code for them.

use crate::engine_typed::message_id;
use eayui_core::{ActionId, EayTheme, NodeId, UiArena};
use std::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::Hash;

/// A reusable unit of state, view, and update.
pub trait Component: 'static {
    /// What this component can be told to do.
    type Msg: Clone + Hash + 'static;
    /// Draws the component.
    fn view(&self, cx: &mut Cx<'_, Self::Msg>) -> NodeId;
    /// Applies one message.
    fn update(&mut self, msg: Self::Msg);
}

/// What a component's `view` gets to work with.
pub struct Cx<'a, M> {
    pub arena: &'a mut UiArena,
    pub theme: &'a EayTheme,
    key: u64,
    sent: &'a mut HashMap<ActionId, M>,
}

impl<M: Clone + Hash> Cx<'_, M> {
    /// Registers `msg` and returns the id to put on a node.
    pub fn send(&mut self, msg: M) -> ActionId {
        let id = message_id(&(self.key, &msg));
        self.sent.insert(id, msg);
        id
    }
}

struct Mounted<C: Component> {
    state: C,
    sent: HashMap<ActionId, C::Msg>,
}

trait Slot {
    fn dispatch(&mut self, id: ActionId) -> bool;
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

impl<C: Component> Slot for Mounted<C> {
    fn dispatch(&mut self, id: ActionId) -> bool {
        match self.sent.get(&id).cloned() {
            Some(msg) => {
                self.state.update(msg);
                true
            }
            None => false,
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// Every mounted component, by key.
#[derive(Default)]
pub struct Components {
    slots: RefCell<HashMap<u64, Box<dyn Slot>>>,
}

impl Components {
    /// Draws the component stored under `key`, creating it with `init` the
    /// first time. Components cannot be nested in this prototype.
    pub fn mount<C: Component>(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        key: u64,
        init: impl FnOnce() -> C,
    ) -> NodeId {
        let mut slots = self.slots.borrow_mut();
        let slot = slots.entry(key).or_insert_with(|| {
            Box::new(Mounted {
                state: init(),
                sent: HashMap::new(),
            })
        });
        let Some(mounted) = slot.as_any_mut().downcast_mut::<Mounted<C>>() else {
            panic!("component key {key} is already used by another component type");
        };
        mounted.sent.clear();
        let mut cx = Cx {
            arena,
            theme,
            key,
            sent: &mut mounted.sent,
        };
        mounted.state.view(&mut cx)
    }

    /// Reads the state of the component stored under `key`.
    pub fn read<C: Component, R>(&self, key: u64, f: impl FnOnce(&C) -> R) -> Option<R> {
        let slots = self.slots.borrow();
        let mounted = slots.get(&key)?.as_any().downcast_ref::<Mounted<C>>()?;
        Some(f(&mounted.state))
    }

    /// Routes a click to the component that owns it; returns whether one did.
    pub fn dispatch(&self, id: ActionId) -> bool {
        self.slots
            .borrow_mut()
            .values_mut()
            .any(|slot| slot.dispatch(id))
    }
}
