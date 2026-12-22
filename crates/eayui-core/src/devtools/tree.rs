//! Which nodes the tree viewer lists, in what order and how deep (#250).

use super::{InspectNode, InspectSnapshot};
use crate::element::NodeId;
use std::collections::HashSet;

/// One visible line of the tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Row {
    pub(super) id: NodeId,
    pub(super) depth: usize,
    /// `None` without children, else whether they are shown.
    pub(super) expanded: Option<bool>,
}

/// Collapsed nodes and the search text.
#[derive(Default)]
pub(super) struct Tree {
    pub(super) collapsed: HashSet<NodeId>,
    pub(super) query: String,
}

/// `Button`, or `Node 12` when the node was built without a name.
pub(super) fn node_name(node: &InspectNode, id: NodeId) -> String {
    node.tag
        .map_or_else(|| format!("Node {id}"), |t| t.name.to_string())
}

impl Tree {
    /// Visible rows. A search lists every match in one flat list instead.
    pub(super) fn rows(&self, frame: &InspectSnapshot) -> Vec<Row> {
        let mut rows = Vec::new();
        let query = self.query.trim().to_lowercase();
        // Depth-first without recursion: a deep tree must not overflow the stack.
        let mut stack: Vec<(NodeId, usize)> = frame.root.map(|id| (id, 0)).into_iter().collect();
        while let Some((id, depth)) = stack.pop() {
            let Some(node) = frame.nodes.get(id) else {
                continue;
            };
            let searching = !query.is_empty();
            let open = searching || !self.collapsed.contains(&id);
            if !searching {
                let expanded = (!node.children.is_empty()).then_some(open);
                rows.push(Row {
                    id,
                    depth,
                    expanded,
                });
            } else if matches(node, id, &query) {
                rows.push(Row {
                    id,
                    depth: 0,
                    expanded: None,
                });
            }
            if open {
                stack.extend(node.children.iter().rev().map(|&c| (c, depth + 1)));
            }
        }
        rows
    }

    /// Expands every ancestor of `id` and drops a search that would hide it.
    pub(super) fn reveal(&mut self, frame: &InspectSnapshot, id: NodeId) {
        if !self.rows(frame).iter().any(|r| r.id == id) {
            self.query.clear();
        }
        let mut parent = frame.nodes.get(id).and_then(|n| n.parent);
        while let Some(p) = parent {
            self.collapsed.remove(&p);
            parent = frame.nodes[p].parent;
        }
    }
}

/// Matches the name, source file, text, or exact node number. `query` is lowercase.
fn matches(node: &InspectNode, id: NodeId, query: &str) -> bool {
    let has = |text: &str| text.to_lowercase().contains(query);
    query.trim_start_matches('#').parse() == Ok(id)
        || has(&node_name(node, id))
        || node.tag.is_some_and(|t| has(t.file))
        || node.text.as_deref().is_some_and(has)
}
