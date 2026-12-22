//! Extra accessibility actions: text fields, sliders, spin buttons (#185).

use crate::element::{AccessRole, Accessible, ActionId, NodeId as ArenaNode, UiArena};
use accesskit::{Action as AkAction, Node};

/// Adds Click / SetValue for text fields and Increment / Decrement for range controls.
pub(super) fn add_edit_actions(node: &mut Node, info: &Accessible) {
    if info.disabled {
        return;
    }
    if matches!(
        info.role,
        AccessRole::TextInput | AccessRole::MultilineTextInput
    ) {
        // Screen readers focus, activate and fill text fields.
        node.add_action(AkAction::Click);
        node.add_action(AkAction::SetValue);
    }
    if matches!(info.role, AccessRole::Slider | AccessRole::SpinButton) {
        node.add_action(AkAction::Increment);
        node.add_action(AkAction::Decrement);
    }
}

/// Stable published id for a spin button without its own action: the increment
/// button's click action, so Increment / Decrement requests reach the runner (#185).
pub(super) fn spin_publish_action(
    arena: &UiArena,
    index: ArenaNode,
    role: AccessRole,
) -> Option<ActionId> {
    if role != AccessRole::SpinButton {
        return None;
    }
    let mut stack: Vec<ArenaNode> = arena.nodes[index].children.clone();
    while let Some(i) = stack.pop() {
        let n = &arena.nodes[i];
        if n.accessible
            .as_ref()
            .is_some_and(|a| a.label == "Increment")
            && let Some(act) = n.on_click
        {
            return Some(act);
        }
        stack.extend(n.children.iter().rev().copied());
    }
    None
}
