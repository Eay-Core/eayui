//! Builds the AccessKit tree for a window from its arena (native only).

use crate::element::{AUTO_ACTION, AccessRole, Accessible, ActionId, NodeId as ArenaNode, UiArena};
use accesskit::{
    Action as AkAction, Invalid, Node, NodeId, Role, Toggled, TreeId, TreeInfo, TreeUpdate,
};
use std::collections::HashSet;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// AccessKit id of the window root. Action ids never reach `u64::MAX`, because that
/// value is the reserved [`AUTO_ACTION`] sentinel.
pub(crate) const ROOT: NodeId = NodeId(u64::MAX);

/// High-bit tag for stable hashed ids of non-clickable accessible nodes (e.g. labels,
/// disabled controls, or groups). Kept distinct from `ROOT` (`u64::MAX`).
const SYNTHETIC_TAG: u64 = 0x8000_0000_0000_0000;

/// Stable AccessKit id for a published control, taken from its click or drag action.
pub(crate) fn node_id(action: ActionId) -> NodeId {
    NodeId(action)
}

/// Click action behind an AccessKit id, or `None` for the window root or synthetic nodes.
pub(crate) fn action_of(id: NodeId) -> Option<ActionId> {
    (id != ROOT && (id.0 & SYNTHETIC_TAG) == 0).then_some(id.0)
}

/// Builds a full tree update for the arena's current frame.
///
/// Walks the tree from [`UiArena::root_node`] in paint order, so only attached nodes
/// are published. Nodes without accessibility metadata are skipped, and a control that
/// appears twice is published once.
pub(crate) fn build_tree(arena: &UiArena, title: &str) -> TreeUpdate {
    let mut seen = HashSet::new();
    let mut children = Vec::new();
    let mut nodes = Vec::new();
    for (ordinal, index) in attached_nodes(arena).into_iter().enumerate() {
        let node = &arena.nodes[index];
        let Some(info) = &node.accessible else {
            continue;
        };
        let action = node.on_click.or(node.on_drag).filter(|&a| a != AUTO_ACTION);
        let id = match action {
            Some(a) => node_id(a),
            None => synthetic_id(info, ordinal),
        };
        if !seen.insert(id) {
            continue;
        }
        let clickable = node.on_click.is_some_and(|a| a != AUTO_ACTION);
        children.push(id);
        nodes.push((id, control_node(info, clickable)));
    }

    let mut window = Node::new(Role::Window);
    window.set_label(title);
    window.set_children(children);
    nodes.insert(0, (ROOT, window));

    let focus = arena
        .keyboard_focus_action
        .map(node_id)
        .filter(|id| seen.contains(id))
        .unwrap_or(ROOT);
    TreeUpdate {
        nodes,
        tree: Some(TreeInfo::new(ROOT)),
        tree_id: TreeId::ROOT,
        focus,
    }
}

/// Stable synthetic id for an accessible node without a click or drag action.
fn synthetic_id(info: &Accessible, ordinal: usize) -> NodeId {
    let mut hasher = DefaultHasher::new();
    info.role.hash(&mut hasher);
    info.label.hash(&mut hasher);
    ordinal.hash(&mut hasher);
    let raw = SYNTHETIC_TAG | (hasher.finish() & !SYNTHETIC_TAG);
    NodeId(if raw == u64::MAX { raw - 1 } else { raw })
}

/// Attached node indices in depth-first order from the root (empty before the first layout).
fn attached_nodes(arena: &UiArena) -> Vec<usize> {
    let mut order = Vec::new();
    let mut stack: Vec<ArenaNode> = arena.root_node.into_iter().collect();
    while let Some(index) = stack.pop() {
        order.push(index);
        stack.extend(arena.nodes[index].children.iter().rev().copied());
    }
    order
}

/// AccessKit node for one control, with its semantic state and supported actions.
fn control_node(info: &Accessible, clickable: bool) -> Node {
    let role = match info.role {
        AccessRole::Button => Role::Button,
        AccessRole::TextInput => Role::TextInput,
        AccessRole::MultilineTextInput => Role::MultilineTextInput,
        AccessRole::CheckBox => Role::CheckBox,
        AccessRole::Switch => Role::Switch,
        AccessRole::RadioButton => Role::RadioButton,
        AccessRole::ComboBox => Role::ComboBox,
        AccessRole::ListBoxOption => Role::ListBoxOption,
        AccessRole::Slider => Role::Slider,
        AccessRole::SpinButton => Role::SpinButton,
        AccessRole::Group => Role::Group,
        AccessRole::Label => Role::Label,
        AccessRole::Region => Role::Region,
    };
    let mut node = Node::new(role);
    if !info.label.is_empty() {
        node.set_label(info.label.as_str());
    }
    if let Some(value) = &info.value {
        node.set_value(value.as_str());
    }
    if info.disabled {
        node.set_disabled();
    }
    if let Some(checked) = info.checked {
        node.set_toggled(if checked {
            Toggled::True
        } else {
            Toggled::False
        });
    }
    if let Some(expanded) = info.expanded {
        node.set_expanded(expanded);
    }
    if let Some(selected) = info.selected {
        node.set_selected(selected);
    }
    if info.invalid {
        node.set_invalid(Invalid::True);
    }
    if let Some(v) = info.numeric_value {
        node.set_numeric_value(v);
    }
    if let Some(min) = info.min_numeric_value {
        node.set_min_numeric_value(min);
    }
    if let Some(max) = info.max_numeric_value {
        node.set_max_numeric_value(max);
    }
    if !info.disabled && !matches!(info.role, AccessRole::Label | AccessRole::Group) {
        node.add_action(AkAction::Focus);
    }
    if clickable
        && !info.disabled
        && matches!(
            info.role,
            AccessRole::Button
                | AccessRole::CheckBox
                | AccessRole::Switch
                | AccessRole::RadioButton
                | AccessRole::ComboBox
                | AccessRole::ListBoxOption
        )
    {
        node.add_action(AkAction::Click);
    }
    node
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::element::{Action, div};

    fn sample_arena() -> UiArena {
        let mut arena = UiArena::default();
        let save = div()
            .on_click(Action::from_id(7))
            .accessible(Accessible::new(AccessRole::Button, "Save"))
            .build(&mut arena);
        let email = div()
            .on_click(Action::from_id(9))
            .accessible(
                Accessible::new(AccessRole::TextInput, "Email")
                    .value("a@b.c")
                    .invalid(true),
            )
            .build(&mut arena);
        let root = div().child(save).child(email).build(&mut arena);
        arena.root_node = Some(root);
        arena
    }

    #[test]
    fn tree_publishes_each_control_with_its_action_id() {
        let update = build_tree(&sample_arena(), "Account");
        assert_eq!(update.nodes.len(), 3);
        assert_eq!(update.nodes[0].0, ROOT);
        let save = update
            .nodes
            .iter()
            .find(|(id, _)| *id == NodeId(7))
            .map(|(_, n)| n)
            .expect("button published");
        assert_eq!(save.role(), Role::Button);
        assert_eq!(save.label(), Some("Save"));
        assert!(save.supports_action(AkAction::Click));
        let email = update
            .nodes
            .iter()
            .find(|(id, _)| *id == NodeId(9))
            .map(|(_, n)| n)
            .expect("text input published");
        assert_eq!(email.role(), Role::TextInput);
        assert_eq!(email.value(), Some("a@b.c"));
        assert_eq!(email.invalid(), Some(Invalid::True));
        assert!(!email.supports_action(AkAction::Click));
    }

    #[test]
    fn tree_publishes_checked_expanded_selected_and_numeric_range() {
        let mut arena = UiArena::default();
        let cb = div()
            .on_click(Action::from_id(1))
            .accessible(Accessible::new(AccessRole::CheckBox, "Agree").checked(true))
            .build(&mut arena);
        let combo = div()
            .on_click(Action::from_id(2))
            .accessible(
                Accessible::new(AccessRole::ComboBox, "Region")
                    .value("US")
                    .expanded(true),
            )
            .build(&mut arena);
        let slider = div()
            .on_drag(Action::from_id(3))
            .accessible(
                Accessible::new(AccessRole::Slider, "Volume")
                    .value("50%")
                    .numeric_range(50.0, 0.0, 100.0),
            )
            .build(&mut arena);
        let disabled_btn = div()
            .accessible(Accessible::new(AccessRole::Button, "Submit").disabled(true))
            .build(&mut arena);
        let root = div()
            .child(cb)
            .child(combo)
            .child(slider)
            .child(disabled_btn)
            .build(&mut arena);
        arena.root_node = Some(root);

        let update = build_tree(&arena, "Form");
        assert_eq!(update.nodes.len(), 5);
        let find = |id: u64| {
            update
                .nodes
                .iter()
                .find(|(nid, _)| *nid == NodeId(id))
                .map(|(_, n)| n)
                .unwrap()
        };
        assert_eq!(find(1).toggled(), Some(Toggled::True));
        assert_eq!(find(2).is_expanded(), Some(true));
        assert_eq!(find(3).numeric_value(), Some(50.0));
        assert_eq!(find(3).min_numeric_value(), Some(0.0));
        assert_eq!(find(3).max_numeric_value(), Some(100.0));
        let disabled = update
            .nodes
            .iter()
            .find(|(_, n)| n.label() == Some("Submit"))
            .map(|(_, n)| n)
            .expect("disabled button published");
        assert!(disabled.is_disabled());
        assert!(!disabled.supports_action(AkAction::Click));
    }

    #[test]
    fn identity_is_stable_across_rebuilt_arenas() {
        let first: Vec<NodeId> = build_tree(&sample_arena(), "A")
            .nodes
            .iter()
            .map(|(id, _)| *id)
            .collect();
        let second: Vec<NodeId> = build_tree(&sample_arena(), "A")
            .nodes
            .iter()
            .map(|(id, _)| *id)
            .collect();
        assert_eq!(first, second);
    }

    #[test]
    fn keyboard_focus_maps_to_the_focused_control() {
        let mut arena = sample_arena();
        assert_eq!(build_tree(&arena, "A").focus, ROOT);
        arena.keyboard_focus_action = Some(9);
        assert_eq!(build_tree(&arena, "A").focus, NodeId(9));
        arena.keyboard_focus_action = Some(404);
        assert_eq!(build_tree(&arena, "A").focus, ROOT);
    }

    #[test]
    fn unattached_nodes_are_not_published() {
        let mut arena = sample_arena();
        let orphan = div()
            .on_click(Action::from_id(11))
            .accessible(Accessible::new(AccessRole::Button, "Hidden"))
            .build(&mut arena);
        let _ = orphan;
        assert_eq!(build_tree(&arena, "A").nodes.len(), 3);
    }
}
