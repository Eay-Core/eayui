//! Builds the AccessKit tree for a window from its arena (native only).

use crate::element::{
    AUTO_ACTION, AccessRole, AccessSort, Accessible, ActionId, NodeId as ArenaNode, UiArena,
};
use accesskit::{
    Action as AkAction, AriaCurrent, Invalid, Live, Node, NodeId, Role, SortDirection, Toggled,
    TreeId, TreeInfo, TreeUpdate,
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
/// are published. Accessible nodes keep their nesting: a node's published children are
/// its nearest accessible descendants, so menus expose items and tab lists expose tabs.
/// Nodes without accessibility metadata are transparent. A control that appears twice
/// is published once. While a modal dialog is attached, only the topmost one is
/// published, so content behind it is unreachable.
pub(crate) fn build_tree(arena: &UiArena, title: &str) -> TreeUpdate {
    let mut builder = TreeBuilder {
        arena,
        seen: HashSet::new(),
        nodes: Vec::new(),
        ordinal: 0,
    };
    let top_level = match topmost_modal(arena) {
        Some(modal) => builder.walk(modal),
        None => arena
            .root_node
            .map(|root| builder.walk(root))
            .unwrap_or_default(),
    };

    let mut window = Node::new(Role::Window);
    window.set_label(title);
    window.set_children(top_level);
    let mut nodes = vec![(ROOT, window)];
    nodes.append(&mut builder.nodes);

    let focus = arena
        .keyboard_focus_action
        .map(node_id)
        .filter(|id| builder.seen.contains(id))
        .unwrap_or(ROOT);
    TreeUpdate {
        nodes,
        tree: Some(TreeInfo::new(ROOT)),
        tree_id: TreeId::ROOT,
        focus,
    }
}

/// Accumulates published nodes while walking the arena depth-first.
struct TreeBuilder<'a> {
    arena: &'a UiArena,
    seen: HashSet<NodeId>,
    nodes: Vec<(NodeId, Node)>,
    ordinal: usize,
}

impl TreeBuilder<'_> {
    /// Publishes the accessible nodes under `index` and returns the ids that should
    /// become children of the nearest accessible ancestor.
    fn walk(&mut self, index: ArenaNode) -> Vec<NodeId> {
        let arena = self.arena;
        let node = &arena.nodes[index];
        let Some(info) = &node.accessible else {
            return node
                .children
                .iter()
                .flat_map(|&child| self.walk(child))
                .collect();
        };
        let action = node.on_click.or(node.on_drag).filter(|&a| a != AUTO_ACTION);
        let id = match action {
            Some(a) => node_id(a),
            None => synthetic_id(info, self.ordinal),
        };
        self.ordinal += 1;
        if !self.seen.insert(id) {
            return Vec::new();
        }
        let clickable = node.on_click.is_some_and(|a| a != AUTO_ACTION);
        let children: Vec<NodeId> = node
            .children
            .iter()
            .flat_map(|&child| self.walk(child))
            .collect();
        let mut published = control_node(info, clickable);
        published.set_children(children);
        self.nodes.push((id, published));
        vec![id]
    }
}

/// Topmost attached modal dialog, if any. Later nodes in paint order draw on top.
fn topmost_modal(arena: &UiArena) -> Option<ArenaNode> {
    attached_nodes(arena).into_iter().rev().find(|&index| {
        arena.nodes[index]
            .accessible
            .as_ref()
            .is_some_and(|info| info.modal)
    })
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
        AccessRole::Dialog => Role::Dialog,
        AccessRole::AlertDialog => Role::AlertDialog,
        AccessRole::Alert => Role::Alert,
        AccessRole::Status => Role::Status,
        AccessRole::Tooltip => Role::Tooltip,
        AccessRole::Menu => Role::Menu,
        AccessRole::MenuBar => Role::MenuBar,
        AccessRole::MenuItem => Role::MenuItem,
        AccessRole::Tab => Role::Tab,
        AccessRole::TabList => Role::TabList,
        AccessRole::TabPanel => Role::TabPanel,
        AccessRole::Tree => Role::Tree,
        AccessRole::TreeItem => Role::TreeItem,
        AccessRole::Link => Role::Link,
        AccessRole::Navigation => Role::Navigation,
        AccessRole::Toolbar => Role::Toolbar,
        AccessRole::Image => Role::Image,
        AccessRole::Table => Role::Table,
        AccessRole::Row => Role::Row,
        AccessRole::ColumnHeader => Role::ColumnHeader,
        AccessRole::Cell => Role::Cell,
        AccessRole::List => Role::List,
        AccessRole::ListItem => Role::ListItem,
        AccessRole::Progress => Role::ProgressIndicator,
        AccessRole::Article => Role::Article,
        AccessRole::Figure => Role::Figure,
    };
    let mut node = Node::new(role);
    if !info.label.is_empty() {
        node.set_label(info.label.as_str());
    }
    if let Some(description) = &info.description {
        node.set_description(description.as_str());
    }
    if let Some(sort) = info.sort {
        node.set_sort_direction(match sort {
            AccessSort::Ascending => SortDirection::Ascending,
            AccessSort::Descending => SortDirection::Descending,
        });
    }
    if info.modal {
        node.set_modal();
    }
    if info.live {
        node.set_live(Live::Polite);
    }
    if info.current {
        node.set_aria_current(AriaCurrent::True);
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
    if !info.disabled && !is_structural(info.role) {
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
                | AccessRole::Tab
                | AccessRole::MenuItem
                | AccessRole::TreeItem
                | AccessRole::Link
                | AccessRole::ColumnHeader
                | AccessRole::ListItem
        )
    {
        node.add_action(AkAction::Click);
    }
    node
}

/// Roles that group or announce content but never take keyboard focus.
const fn is_structural(role: AccessRole) -> bool {
    matches!(
        role,
        AccessRole::Label
            | AccessRole::Group
            | AccessRole::Alert
            | AccessRole::Status
            | AccessRole::Tooltip
            | AccessRole::Dialog
            | AccessRole::AlertDialog
            | AccessRole::Menu
            | AccessRole::MenuBar
            | AccessRole::Tree
            | AccessRole::TabList
            | AccessRole::TabPanel
            | AccessRole::Navigation
            | AccessRole::Toolbar
            | AccessRole::Image
            | AccessRole::Table
            | AccessRole::Row
            | AccessRole::Cell
            | AccessRole::List
            | AccessRole::Progress
            | AccessRole::Article
            | AccessRole::Figure
    )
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

    #[test]
    fn menu_publishes_its_items_as_children() {
        let mut arena = UiArena::default();
        let item = div()
            .on_click(Action::from_id(21))
            .accessible(Accessible::new(AccessRole::MenuItem, "Copy"))
            .build(&mut arena);
        let menu = div()
            .accessible(Accessible::new(AccessRole::Menu, "Edit"))
            .child(item)
            .build(&mut arena);
        arena.root_node = Some(menu);

        let update = build_tree(&arena, "A");
        let (menu_id, menu_node) = update
            .nodes
            .iter()
            .find(|(_, n)| n.role() == Role::Menu)
            .expect("menu published");
        assert_eq!(menu_node.children(), &[NodeId(21)]);
        assert_eq!(update.nodes[0].1.children(), &[*menu_id]);
        let (_, item_node) = update
            .nodes
            .iter()
            .find(|(id, _)| *id == NodeId(21))
            .expect("item published");
        assert_eq!(item_node.role(), Role::MenuItem);
        assert!(item_node.supports_action(AkAction::Click));
    }

    #[test]
    fn modal_dialog_hides_content_behind_it() {
        let mut arena = sample_arena();
        let dialog = div()
            .on_click(Action::from_id(30))
            .accessible(Accessible::new(AccessRole::AlertDialog, "Delete?").modal(true))
            .build(&mut arena);
        let root = arena.root_node.expect("root");
        arena.nodes[root].children.push(dialog);

        let update = build_tree(&arena, "A");
        assert!(
            update
                .nodes
                .iter()
                .all(|(id, _)| *id != NodeId(7) && *id != NodeId(9))
        );
        let (_, window) = &update.nodes[0];
        assert_eq!(window.children(), &[NodeId(30)]);
        let (_, dialog_node) = update
            .nodes
            .iter()
            .find(|(id, _)| *id == NodeId(30))
            .expect("dialog published");
        assert_eq!(dialog_node.role(), Role::AlertDialog);
        assert!(dialog_node.is_modal());
    }

    #[test]
    fn live_current_and_tab_states_are_published() {
        let mut arena = UiArena::default();
        let toast = div()
            .accessible(Accessible::new(AccessRole::Alert, "Saved").live(true))
            .build(&mut arena);
        let link = div()
            .on_click(Action::from_id(40))
            .accessible(Accessible::new(AccessRole::Link, "Home").current(true))
            .build(&mut arena);
        let tab = div()
            .on_click(Action::from_id(41))
            .accessible(Accessible::new(AccessRole::Tab, "Billing").selected(true))
            .build(&mut arena);
        let root = div().child(toast).child(link).child(tab).build(&mut arena);
        arena.root_node = Some(root);

        let update = build_tree(&arena, "A");
        let find = |id: u64| {
            update
                .nodes
                .iter()
                .find(|(nid, _)| *nid == NodeId(id))
                .map(|(_, n)| n)
                .unwrap()
        };
        let link_node = find(40);
        assert_eq!(link_node.role(), Role::Link);
        assert_eq!(link_node.aria_current(), Some(AriaCurrent::True));
        assert_eq!(find(41).role(), Role::Tab);
        assert_eq!(find(41).is_selected(), Some(true));
        assert!(find(41).supports_action(AkAction::Click));
        let alert = update
            .nodes
            .iter()
            .find(|(_, n)| n.role() == Role::Alert)
            .map(|(_, n)| n)
            .expect("alert published");
        assert_eq!(alert.live(), Some(Live::Polite));
        assert!(!alert.supports_action(AkAction::Focus));
    }

    #[test]
    fn table_publishes_rows_headers_sort_state_and_chart_summary() {
        let mut arena = UiArena::default();
        let header = div()
            .on_click(Action::from_id(50))
            .accessible(
                Accessible::new(AccessRole::ColumnHeader, "Name").sort(AccessSort::Ascending),
            )
            .build(&mut arena);
        let cell = div()
            .accessible(Accessible::new(AccessRole::Cell, "Alpha"))
            .build(&mut arena);
        let row = div()
            .accessible(Accessible::new(AccessRole::Row, "Row 1"))
            .child(cell)
            .build(&mut arena);
        let table = div()
            .accessible(Accessible::new(AccessRole::Table, "Projects"))
            .child(header)
            .child(row)
            .build(&mut arena);
        let chart = div()
            .accessible(
                Accessible::new(AccessRole::Image, "Revenue")
                    .description("Revenue rose from 10 to 30 over 3 months."),
            )
            .build(&mut arena);
        let root = div().child(table).child(chart).build(&mut arena);
        arena.root_node = Some(root);

        let update = build_tree(&arena, "A");
        let find_role = |role: Role| {
            update
                .nodes
                .iter()
                .find(|(_, n)| n.role() == role)
                .map(|(id, n)| (*id, n))
                .unwrap_or_else(|| panic!("{role:?} published"))
        };
        let (table_id, table_node) = find_role(Role::Table);
        let (row_id, row_node) = find_role(Role::Row);
        let (cell_id, _) = find_role(Role::Cell);
        assert_eq!(table_node.children().len(), 2);
        assert!(table_node.children().contains(&row_id));
        assert_eq!(row_node.children(), &[cell_id]);
        let (_, header_node) = find_role(Role::ColumnHeader);
        assert_eq!(header_node.sort_direction(), Some(SortDirection::Ascending));
        assert!(header_node.supports_action(AkAction::Click));
        let (_, chart_node) = find_role(Role::Image);
        assert_eq!(
            chart_node.description(),
            Some("Revenue rose from 10 to 30 over 3 months.")
        );
        assert_ne!(table_id, row_id);
    }
}
