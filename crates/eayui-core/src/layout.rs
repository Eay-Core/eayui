use crate::element::{FlexDir, NodeId, Rect, UiArena};
use taffy::prelude::*;

pub fn compute_layout(arena: &mut UiArena, root: NodeId, viewport_width: f32, viewport_height: f32) {
    if arena.nodes.is_empty() {
        return;
    }

    let mut taffy: TaffyTree<()> = TaffyTree::new();
    let mut taffy_nodes = Vec::with_capacity(arena.nodes.len());

    for node in &arena.nodes {
        let style = Style {
            flex_direction: match node.style.direction {
                FlexDir::Row => FlexDirection::Row,
                FlexDir::Column => FlexDirection::Column,
            },
            gap: Size {
                width: length(node.style.gap),
                height: length(node.style.gap),
            },
            padding: Rect {
                left: length(node.style.padding_x),
                right: length(node.style.padding_x),
                top: length(node.style.padding_y),
                bottom: length(node.style.padding_y),
            },
            size: Size {
                width: node.style.width.map(length).unwrap_or(auto()),
                height: node.style.height.map(length).unwrap_or(auto()),
            },
            flex_grow: node.style.flex_grow,
            ..Default::default()
        };
        let t_id = taffy.new_leaf(style).expect("failed to allocate taffy node");
        taffy_nodes.push(t_id);
    }

    for (idx, node) in arena.nodes.iter().enumerate() {
        if !node.children.is_empty() {
            let child_t_ids: Vec<_> = node.children.iter().map(|&c| taffy_nodes[c]).collect();
            taffy
                .set_children(taffy_nodes[idx], &child_t_ids)
                .expect("failed to set taffy children");
        }
    }

    let available = Size {
        width: AvailableSpace::Definite(viewport_width),
        height: AvailableSpace::Definite(viewport_height),
    };
    taffy
        .compute_layout(taffy_nodes[root], available)
        .expect("failed to compute layout");

    apply_bounds(arena, &taffy, &taffy_nodes, root, 0.0, 0.0);
}

fn apply_bounds(
    arena: &mut UiArena,
    taffy: &TaffyTree<()>,
    taffy_nodes: &[taffy::NodeId],
    node_id: NodeId,
    parent_x: f32,
    parent_y: f32,
) {
    let layout = taffy
        .layout(taffy_nodes[node_id])
        .expect("missing computed layout");
    let abs_x = parent_x + layout.location.x;
    let abs_y = parent_y + layout.location.y;

    arena.nodes[node_id].computed_bounds = Rect {
        x: abs_x,
        y: abs_y,
        width: layout.size.width,
        height: layout.size.height,
    };

    let children = arena.nodes[node_id].children.clone();
    for child_id in children {
        apply_bounds(arena, taffy, taffy_nodes, child_id, abs_x, abs_y);
    }
}
