use crate::element::{NodeId, UiArena};
use crate::error::Result;
use taffy::prelude::TaffyTree;

/// Computes vertical and horizontal scroll offsets & max extents for `node_id`.
pub(crate) fn compute_scroll_extents(
    arena: &mut UiArena,
    taffy: &TaffyTree<Option<NodeId>>,
    taffy_nodes: &[taffy::NodeId],
    node_id: NodeId,
    children: &[NodeId],
    layout: &taffy::Layout,
) -> Result<(f32, f32, f32, f32)> {
    let mut scroll_offset_y = 0.0_f32;
    let mut max_scroll_y = 0.0_f32;
    let mut scroll_offset_x = 0.0_f32;
    let mut max_scroll_x = 0.0_f32;

    if let Some(scroll_id) = arena.nodes[node_id].style.scroll_id {
        let content_overflow = (layout.content_size.height - layout.size.height).max(0.0);
        let padding_bottom = arena.nodes[node_id].style.padding.bottom;
        let mut max_child_bottom = 0.0_f32;
        for &child_id in children {
            let cl = taffy.layout(taffy_nodes[child_id])?;
            max_child_bottom = max_child_bottom.max(cl.location.y + cl.size.height);
        }
        let raw =
            content_overflow.max((max_child_bottom + padding_bottom - layout.size.height).max(0.0));
        max_scroll_y = if raw.is_finite() && raw > 0.0 {
            raw
        } else {
            0.0
        };
        let raw_off = arena.scroll_offset(scroll_id);
        let clamped = raw_off.clamp(0.0, max_scroll_y);
        if (clamped - raw_off).abs() > f32::EPSILON {
            arena.set_scroll_offset(scroll_id, clamped);
        }
        scroll_offset_y = arena
            .visual_scroll_offset(scroll_id)
            .clamp(0.0, max_scroll_y);
    }

    if let Some(scroll_x_id) = arena.nodes[node_id].style.scroll_x_id {
        let content_overflow = (layout.content_size.width - layout.size.width).max(0.0);
        let padding_right = arena.nodes[node_id].style.padding.right;
        let mut max_child_right = 0.0_f32;
        for &child_id in children {
            let cl = taffy.layout(taffy_nodes[child_id])?;
            max_child_right = max_child_right.max(cl.location.x + cl.size.width);
        }
        let raw =
            content_overflow.max((max_child_right + padding_right - layout.size.width).max(0.0));
        max_scroll_x = if raw.is_finite() && raw > 0.0 {
            raw
        } else {
            0.0
        };
        let raw_off = arena.scroll_offset_x(scroll_x_id);
        let clamped = raw_off.clamp(0.0, max_scroll_x);
        if (clamped - raw_off).abs() > f32::EPSILON {
            arena.set_scroll_offset_x(scroll_x_id, clamped);
        }
        scroll_offset_x = arena
            .visual_scroll_offset_x(scroll_x_id)
            .clamp(0.0, max_scroll_x);
    }

    Ok((scroll_offset_y, max_scroll_y, scroll_offset_x, max_scroll_x))
}
