use crate::element::{FlexDir, NodeId, NodeKind, Rect, UiArena};
use crate::error::{EayError, Result};
use crate::text::TextEngine;
use taffy::prelude::{auto, length, AvailableSpace, FlexDirection, Size, Style, TaffyTree};

pub fn compute_layout(
    arena: &mut UiArena,
    root: NodeId,
    viewport_width: f32,
    viewport_height: f32,
    text_engine: &mut TextEngine,
) -> Result<()> {
    if arena.nodes.is_empty() {
        return Ok(());
    }
    if root >= arena.nodes.len() {
        return Err(EayError::InvalidRootNode(root));
    }

    let mut taffy: TaffyTree<()> = TaffyTree::new();
    let mut taffy_nodes = Vec::with_capacity(arena.nodes.len());

    for node in &arena.nodes {
        let (width, height) = match &node.kind {
            NodeKind::Text {
                content, font_size, ..
            } => {
                let (tw, th) = text_engine.measure_single_line(content, *font_size);
                (
                    length(node.style.width.unwrap_or(tw)),
                    length(node.style.height.unwrap_or(th)),
                )
            }
            NodeKind::Container => (
                node.style.width.map(length).unwrap_or(auto()),
                node.style.height.map(length).unwrap_or(auto()),
            ),
        };
        let style = Style {
            flex_direction: match node.style.direction {
                FlexDir::Row => FlexDirection::Row,
                FlexDir::Column => FlexDirection::Column,
            },
            gap: Size {
                width: length(node.style.gap),
                height: length(node.style.gap),
            },
            padding: taffy::Rect {
                left: length(node.style.padding_x),
                right: length(node.style.padding_x),
                top: length(node.style.padding_y),
                bottom: length(node.style.padding_y),
            },
            size: Size { width, height },
            flex_grow: node.style.flex_grow,
            ..Default::default()
        };
        let t_id = taffy.new_leaf(style)?;
        taffy_nodes.push(t_id);
    }

    for (idx, node) in arena.nodes.iter().enumerate() {
        if !node.children.is_empty() {
            let child_t_ids: Vec<_> = node.children.iter().map(|&c| taffy_nodes[c]).collect();
            taffy.set_children(taffy_nodes[idx], &child_t_ids)?;
        }
    }

    let available = Size {
        width: AvailableSpace::Definite(viewport_width),
        height: AvailableSpace::Definite(viewport_height),
    };
    taffy.compute_layout(taffy_nodes[root], available)?;

    apply_bounds(arena, &taffy, &taffy_nodes, root, 0.0, 0.0)
}

fn apply_bounds(
    arena: &mut UiArena,
    taffy: &TaffyTree<()>,
    taffy_nodes: &[taffy::NodeId],
    node_id: NodeId,
    parent_x: f32,
    parent_y: f32,
) -> Result<()> {
    let layout = taffy.layout(taffy_nodes[node_id])?;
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
        apply_bounds(arena, taffy, taffy_nodes, child_id, abs_x, abs_y)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::element::div;

    #[test]
    fn compute_layout_should_return_ok_for_empty_arena() {
        let mut arena = UiArena::default();
        let mut engine = TextEngine::new();
        let res = compute_layout(&mut arena, 0, 800.0, 600.0, &mut engine);
        assert!(res.is_ok());
    }

    #[test]
    fn compute_layout_should_return_error_for_invalid_root() {
        let mut arena = UiArena::default();
        let mut engine = TextEngine::new();
        let _node = div().w(100.0).h(50.0).build(&mut arena);
        let res = compute_layout(&mut arena, 99, 800.0, 600.0, &mut engine);
        assert!(matches!(res, Err(EayError::InvalidRootNode(99))));
    }

    #[test]
    fn compute_layout_should_position_row_children_with_gap_and_padding() {
        let mut arena = UiArena::default();
        let mut engine = TextEngine::new();
        let child_a = div().w(100.0).h(40.0).build(&mut arena);
        let child_b = div().w(120.0).h(40.0).build(&mut arena);
        let root = div()
            .row()
            .p(10.0)
            .gap(8.0)
            .children([child_a, child_b])
            .build(&mut arena);

        compute_layout(&mut arena, root, 400.0, 200.0, &mut engine).expect("layout should succeed");

        let bounds_a = arena.nodes[child_a].computed_bounds;
        let bounds_b = arena.nodes[child_b].computed_bounds;

        assert_eq!(bounds_a.x, 10.0);
        assert_eq!(bounds_a.y, 10.0);
        assert_eq!(bounds_a.width, 100.0);
        assert_eq!(bounds_b.x, 118.0);
        assert_eq!(bounds_b.y, 10.0);
        assert_eq!(bounds_b.width, 120.0);
    }
}
