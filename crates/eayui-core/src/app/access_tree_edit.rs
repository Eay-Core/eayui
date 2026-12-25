//! Extra accessibility actions: text fields, sliders, spin buttons (#185).

use crate::element::{AccessRole, Accessible, ActionId, NodeId as ArenaNode, UiArena};
use accesskit::{Action as AkAction, Node};

/// Adds Click / SetValue for text fields, Increment / Decrement for range controls and Expand /
/// Collapse for controls that open something.
pub(super) fn add_edit_actions(node: &mut Node, info: &Accessible, clickable: bool) {
    if info.disabled || info.read_only {
        return;
    }
    if clickable && let Some(expanded) = info.expanded {
        node.add_action(if expanded {
            AkAction::Collapse
        } else {
            AkAction::Expand
        });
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

/// Whether a request to expand (or collapse) the control of `action` has to click it. The click
/// toggles, so a request for the state it already has must do nothing (#106).
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn expand_clicks(arena: &UiArena, action: ActionId, expand: bool) -> bool {
    arena
        .nodes
        .iter()
        .filter(|node| node.on_click == Some(action))
        .find_map(|node| node.accessible.as_ref()?.expanded)
        .is_some_and(|expanded| expanded != expand)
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
