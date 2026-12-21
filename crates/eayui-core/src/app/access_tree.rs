//! Builds the AccessKit tree for a window from its arena (native only).

use crate::element::{AUTO_ACTION, AccessRole, Accessible, ActionId, NodeId as ArenaNode, UiArena};
use accesskit::{Action as AkAction, Node, NodeId, Role, TreeId, TreeInfo, TreeUpdate};
use std::collections::HashSet;

/// AccessKit id of the window root. Action ids never reach `u64::MAX`, because that
/// value is the reserved [`AUTO_ACTION`] sentinel.
pub(crate) const ROOT: NodeId = NodeId(u64::MAX);

/// Stable AccessKit id for a published control, taken from its click action.
pub(crate) fn node_id(action: ActionId) -> NodeId {
    NodeId(action)
}

/// Click action behind an AccessKit id, or `None` for the window root.
pub(crate) fn action_of(id: NodeId) -> Option<ActionId> {
    (id != ROOT).then_some(id.0)
}

/// Builds a full tree update for the arena's current frame.
///
/// Walks the tree from [`UiArena::root_node`] in paint order, so only attached nodes
/// are published. Nodes without a click action or accessibility metadata are skipped,
/// and a control that appears twice is published once.
pub(crate) fn build_tree(arena: &UiArena, title: &str) -> TreeUpdate {
    let mut seen = HashSet::new();
    let mut children = Vec::new();
    let mut nodes = Vec::new();
    for index in attached_nodes(arena) {
        let node = &arena.nodes[index];
        let (Some(info), Some(action)) = (&node.accessible, node.on_click) else {
            continue;
        };
        if action == AUTO_ACTION || !seen.insert(action) {
            continue;
        }
        children.push(node_id(action));
        nodes.push((node_id(action), control_node(info)));
    }

    let mut window = Node::new(Role::Window);
    window.set_label(title);
    window.set_children(children);
    nodes.insert(0, (ROOT, window));

    let focus = arena
        .keyboard_focus_action
        .filter(|action| seen.contains(action))
        .map_or(ROOT, node_id);
    TreeUpdate {
        nodes,
        tree: Some(TreeInfo::new(ROOT)),
        tree_id: TreeId::ROOT,
        focus,
    }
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

/// AccessKit node for one control, with the actions it accepts.
fn control_node(info: &Accessible) -> Node {
    let role = match info.role {
        AccessRole::Button => Role::Button,
        AccessRole::TextInput => Role::TextInput,
    };
    let mut node = Node::new(role);
    node.set_label(info.label.as_str());
    if let Some(value) = &info.value {
        node.set_value(value.as_str());
    }
    if info.disabled {
        node.set_disabled();
    }
    node.add_action(AkAction::Focus);
    if info.role == AccessRole::Button {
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
        let save = div().on_click(Action::from_id(7)).build(&mut arena);
        arena.set_accessible(
            save,
            Accessible {
                role: AccessRole::Button,
                label: "Save".into(),
                value: None,
                disabled: false,
            },
        );
        let email = div().on_click(Action::from_id(9)).build(&mut arena);
        arena.set_accessible(
            email,
            Accessible {
                role: AccessRole::TextInput,
                label: "Email".into(),
                value: Some("a@b.c".into()),
                disabled: false,
            },
        );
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
        assert!(!email.supports_action(AkAction::Click));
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
        let orphan = div().on_click(Action::from_id(11)).build(&mut arena);
        arena.set_accessible(
            orphan,
            Accessible {
                role: AccessRole::Button,
                label: "Hidden".into(),
                value: None,
                disabled: false,
            },
        );
        assert_eq!(build_tree(&arena, "A").nodes.len(), 3);
    }
}
