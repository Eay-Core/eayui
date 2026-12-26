//! Builds the AccessKit tree for a window from its arena (shared by the native adapter and the web mirror).

use crate::element::{
    AUTO_ACTION, AccessRole, AccessSort, Accessible, ActionId, NodeId as ArenaNode, NodeKind,
    UiArena, UiNode,
};
use crate::renderer::backdrop::transformed_aabb;
use accesskit::{
    Action as AkAction, Affine, AriaCurrent, Invalid, Live, Node, NodeId, Point, Rect, Role,
    SortDirection, Toggled, TreeId, TreeInfo, TreeUpdate,
};
use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};

pub(crate) const ROOT: NodeId = NodeId(u64::MAX);

/// Top 16 bits of the hashed ids of accessible nodes without an action (labels, disabled
/// controls, groups). Message and built-in state ids have their own tags in the same place, so
/// a single tag bit would also match them.
const SYNTHETIC_TAG: u64 = 0xA0EE;
const TAG_SHIFT: u32 = 48;

/// Stable AccessKit id for a published control, taken from its click or drag action.
pub(crate) fn node_id(action: ActionId) -> NodeId {
    NodeId(action)
}

/// Click action behind an AccessKit id, or `None` for the window root or synthetic nodes.
pub(crate) fn action_of(id: NodeId) -> Option<ActionId> {
    (id != ROOT && id.0 >> TAG_SHIFT != SYNTHETIC_TAG).then_some(id.0)
}

/// Builds a full tree update for the arena's current frame.
///
/// Walks the tree from [`UiArena::root_node`] in paint order. Accessible nodes keep
/// their nesting (children are the nearest accessible descendants) and nodes without
/// metadata are transparent, except for text that no control around it already names.
/// While a modal is attached only the topmost one is published.
pub(crate) fn build_tree(arena: &UiArena, title: &str) -> TreeUpdate {
    let mut builder = TreeBuilder {
        arena,
        seen: HashSet::new(),
        nodes: Vec::new(),
        places: Vec::new(),
        ordinal: 0,
        texts: HashMap::new(),
    };
    let top_level = match topmost_modal(arena) {
        Some(modal) => builder.walk(modal, Some("")),
        None => arena
            .root_node
            .map(|root| builder.walk(root, Some("")))
            .unwrap_or_default(),
    };

    builder.set_bounds();

    let mut window = Node::new(Role::Window);
    window.set_label(title);
    // AccessKit wants physical pixels; the arena has logical ones.
    window.set_transform(Affine::scale(f64::from(arena.scale_factor)));
    window.set_bounds(viewport(arena));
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
    /// Where each entry of `nodes` is on screen.
    places: Vec<Place>,
    ordinal: usize,
    /// How often each text was published. Texts have their own count, or a new one would change the
    /// id of every group and message after it.
    texts: HashMap<&'a str, usize>,
}

struct Place {
    /// `None` when the control is scrolled or clipped away.
    rect: Option<Rect>,
    layer: i32,
    clickable: bool,
}

impl<'a> TreeBuilder<'a> {
    /// Publishes the accessible nodes under `index` and returns the ids that should
    /// become children of the nearest accessible ancestor.
    ///
    /// `around` is the label of that ancestor, or `None` if it already says all the text in it.
    fn walk(&mut self, index: ArenaNode, around: Option<&str>) -> Vec<NodeId> {
        let arena = self.arena;
        let node = &arena.nodes[index];
        let Some(info) = &node.accessible else {
            if let NodeKind::Text { content, .. } = &node.kind {
                return self.text(node, content, around).into_iter().collect();
            }
            return node
                .children
                .iter()
                .flat_map(|&child| self.walk(child, around))
                .collect();
        };
        let action = node
            .on_click
            .or(node.on_drag)
            .or_else(|| super::access_tree_edit::spin_publish_action(arena, index, info.role))
            .filter(|&a| a != AUTO_ACTION);
        let id = match action {
            Some(a) => node_id(a),
            None => synthetic_id(info, self.ordinal),
        };
        self.ordinal += 1;
        if !self.seen.insert(id) {
            return Vec::new();
        }
        let clickable = node.on_click.is_some_and(|a| a != AUTO_ACTION);
        let around = holds_text(info.role).then_some(info.label.as_str());
        let children: Vec<NodeId> = node
            .children
            .iter()
            .flat_map(|&child| self.walk(child, around))
            .collect();
        let mut published = control_node(info, clickable);
        published.set_children(children);
        self.nodes.push((id, published));
        self.places.push(Place {
            rect: visible_rect(arena, node),
            layer: node.effective_z,
            clickable,
        });
        vec![id]
    }

    /// Publishes a text, unless the label `around` it has it already.
    fn text(&mut self, node: &UiNode, content: &'a str, around: Option<&str>) -> Option<NodeId> {
        if content.trim().is_empty() || around?.split(", ").any(|part| part == content) {
            return None;
        }
        let nth = self.texts.entry(content).or_default();
        *nth += 1;
        let info = Accessible::new(AccessRole::Label, content);
        let id = synthetic_id(&info, *nth);
        if !self.seen.insert(id) {
            return None;
        }
        self.nodes.push((id, control_node(&info, false)));
        self.places.push(Place {
            rect: visible_rect(self.arena, node),
            layer: node.effective_z,
            clickable: false,
        });
        Some(id)
    }

    /// Gives every visible node its place. AccessKit looks up a touched control in tree order and
    /// knows no layers, so a control under an open menu gets none, or it would be found instead.
    fn set_bounds(&mut self) {
        let tops: Vec<&Place> = self.places.iter().filter(|p| p.clickable).collect();
        for ((_, node), place) in self.nodes.iter_mut().zip(&self.places) {
            let Some(rect) = place.rect else { continue };
            let center = Point::new(
                f64::midpoint(rect.x0, rect.x1),
                f64::midpoint(rect.y0, rect.y1),
            );
            let covered = tops
                .iter()
                .any(|top| top.layer > place.layer && top.rect.is_some_and(|r| r.contains(center)));
            if !covered {
                node.set_bounds(rect);
            }
        }
    }
}

fn viewport(arena: &UiArena) -> Rect {
    Rect::new(
        0.0,
        0.0,
        f64::from(arena.viewport_width),
        f64::from(arena.viewport_height),
    )
}

/// The part of `node` the user can see, in logical pixels.
fn visible_rect(arena: &UiArena, node: &UiNode) -> Option<Rect> {
    let b = node.computed_bounds;
    let [x0, y0, x1, y1] =
        transformed_aabb([b.x, b.y, b.width, b.height], node.effective_transform, 0.0)
            .map(f64::from);
    let mut rect = Rect::new(x0, y0, x1, y1).intersect(viewport(arena));
    if let Some(c) = node.clip_rect {
        let [x, y, w, h] = [c.x, c.y, c.width, c.height].map(f64::from);
        rect = rect.intersect(Rect::new(x, y, x + w, y + h));
    }
    (rect.width() > 0.0 && rect.height() > 0.0).then_some(rect)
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
    let hash = hasher.finish() & ((1 << TAG_SHIFT) - 1);
    NodeId(SYNTHETIC_TAG << TAG_SHIFT | hash)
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
        AccessRole::TextInput if info.password => Role::PasswordInput,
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
    if role == Role::Label {
        // AccessKit takes the content of a text from its value. On Windows and Android a label is
        // ignored.
        node.set_value(info.label.as_str());
    } else if !info.label.is_empty() {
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
    if info.read_only {
        node.set_read_only();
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
    if !info.disabled && !info.read_only && !is_structural(info.role) {
        node.add_action(AkAction::Focus);
    }
    super::access_tree_edit::add_edit_actions(&mut node, info, clickable);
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

/// Roles whose label is only a name for the content. Any other label says the text inside as well.
const fn holds_text(role: AccessRole) -> bool {
    matches!(
        role,
        AccessRole::Group
            | AccessRole::Region
            | AccessRole::Dialog
            | AccessRole::AlertDialog
            | AccessRole::Menu
            | AccessRole::MenuBar
            | AccessRole::TabList
            | AccessRole::TabPanel
            | AccessRole::Tree
            | AccessRole::Navigation
            | AccessRole::Toolbar
            | AccessRole::Table
            | AccessRole::Row
            | AccessRole::Cell
            | AccessRole::List
            | AccessRole::ListItem
            | AccessRole::Article
            | AccessRole::Figure
    )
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
#[path = "access_tree_tests.rs"]
mod tests;
