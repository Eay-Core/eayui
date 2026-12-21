//! Accessibility metadata for interactive nodes, published to assistive technology.

use super::{NodeId, UiArena};

/// Role an interactive node presents to assistive technology.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessRole {
    /// Push button that activates its click action.
    Button,
    /// Editable text field.
    TextInput,
}

/// Semantic information published to assistive technology for one node.
///
/// Only nodes that carry a click [`ActionId`](super::ActionId) are published. That
/// action id is what keeps the node's accessibility identity stable across frames,
/// because the arena itself is rebuilt every frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Accessible {
    /// Role presented to the platform.
    pub role: AccessRole,
    /// Accessible name, normally the visible label.
    pub label: String,
    /// Current value of a text field. `None` hides the value (for example passwords).
    pub value: Option<String>,
    /// Whether the control is disabled.
    pub disabled: bool,
}

impl UiArena {
    /// Attaches accessibility metadata to `node`, replacing any previous value.
    pub fn set_accessible(&mut self, node: NodeId, info: Accessible) {
        if let Some(n) = self.nodes.get_mut(node) {
            n.accessible = Some(info);
        }
    }
}
