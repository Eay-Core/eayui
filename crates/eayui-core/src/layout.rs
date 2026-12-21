#[cfg(test)]
#[path = "layout_grid_tests.rs"]
mod grid_tests;
#[path = "layout_scroll.rs"]
mod scroll;

use crate::element::{
    Align, BorderRadius, FlexDir, GridPlacement, GridTrack, Justify, NodeId, NodeKind, Rect,
    UiArena,
};
use crate::error::{EayError, Result};
use crate::text::TextEngine;
use taffy::Overflow;
use taffy::prelude::{
    AlignItems, AvailableSpace, Display, FlexDirection, FlexWrap, JustifyContent, Position, Size,
    Style, TaffyTree, TrackSizingFunction, auto, fr, length, line, percent, span,
};

fn to_taffy_track(track: GridTrack) -> TrackSizingFunction {
    match track {
        GridTrack::Px(px) => length(px),
        GridTrack::Fr(weight) => fr(weight),
        GridTrack::Auto => auto(),
    }
}

fn to_taffy_placement(p: GridPlacement) -> taffy::Line<taffy::GridPlacement> {
    match (p.start, p.span) {
        (Some(s), Some(n)) => taffy::Line {
            start: line(s),
            end: span(n),
        },
        (Some(s), None) => taffy::Line {
            start: line(s),
            end: auto(),
        },
        (None, Some(n)) => taffy::Line {
            start: span(n),
            end: auto(),
        },
        (None, None) => taffy::Line {
            start: auto(),
            end: auto(),
        },
    }
}

/// Computes Flexbox layout for `root` inside `(viewport_width, viewport_height)`
/// and populates `computed_bounds`, `clip_rect`, `effective_z`, and `paint_order`.
///
/// # Errors
/// Returns [`EayError::InvalidRootNode`] if `root` is out of bounds or
/// [`EayError::Layout`] if `taffy` fails.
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
    arena.root_node = Some(root);

    let mut is_non_shrinking_child = vec![false; arena.nodes.len()];
    for node in &arena.nodes {
        if node.style.scroll_id.is_some()
            || node.style.scroll_x_id.is_some()
            || node.style.measure_key.is_some()
        {
            for &child in &node.children {
                if child < is_non_shrinking_child.len() {
                    is_non_shrinking_child[child] = true;
                }
            }
        }
    }

    let mut taffy: TaffyTree<Option<NodeId>> = TaffyTree::new();
    // Sub-pixel layout: taffy's integer rounding makes spring-animated sizes and
    // their siblings hop by 1px. Text is snapped to device pixels at draw time
    // and rects are SDF anti-aliased, so nothing loses crispness.
    taffy.disable_rounding();
    let mut taffy_nodes = Vec::with_capacity(arena.nodes.len());

    for (idx, node) in arena.nodes.iter().enumerate() {
        let size = if idx == root {
            Size {
                width: node
                    .style
                    .width
                    .map(length)
                    .unwrap_or_else(|| length(viewport_width)),
                height: node
                    .style
                    .height
                    .map(length)
                    .unwrap_or_else(|| length(viewport_height)),
            }
        } else {
            Size {
                width: if let Some(w) = node.style.width {
                    length(w)
                } else if node.style.width_full {
                    percent(1.0_f32)
                } else {
                    auto()
                },
                height: if let Some(h) = node.style.height {
                    length(h)
                } else if node.style.height_full {
                    percent(1.0_f32)
                } else {
                    auto()
                },
            }
        };
        let max_size = Size {
            width: node.style.max_width.map(length).unwrap_or(auto()),
            height: node.style.max_height.map(length).unwrap_or(auto()),
        };
        let min_size = Size {
            width: if let Some(mw) = node.style.min_width {
                length(mw)
            } else if node.style.flex_grow > 0.0
                && (node.style.clip
                    || node.style.scroll_id.is_some()
                    || node.style.scroll_x_id.is_some())
            {
                length(0.0_f32)
            } else {
                auto()
            },
            height: if let Some(mh) = node.style.min_height {
                length(mh)
            } else if node.style.clip || node.style.scroll_id.is_some() {
                length(0.0_f32)
            } else {
                auto()
            },
        };
        let align_items = node.style.align_items.map(|a| match a {
            Align::Start => AlignItems::FlexStart,
            Align::Center => AlignItems::Center,
            Align::End => AlignItems::FlexEnd,
            Align::Stretch => AlignItems::Stretch,
        });
        let justify_content = node.style.justify_content.map(|j| match j {
            Justify::Start => JustifyContent::FlexStart,
            Justify::Center => JustifyContent::Center,
            Justify::End => JustifyContent::FlexEnd,
            Justify::SpaceBetween => JustifyContent::SpaceBetween,
        });
        let flex_basis = if let Some(b) = node.style.flex_basis {
            length(b)
        } else if node.style.scroll_id.is_some()
            && node.style.flex_grow > 0.0
            && node.style.height.is_none()
            && !node.style.height_full
        {
            length(0.0_f32)
        } else {
            auto()
        };
        let is_grid = !node.style.grid_template_columns.is_empty()
            || !node.style.grid_template_rows.is_empty();
        let style = Style {
            display: if is_grid {
                Display::Grid
            } else {
                Display::Flex
            },
            position: if node.style.position_absolute {
                Position::Absolute
            } else {
                Position::Relative
            },
            inset: taffy::Rect {
                top: node.style.inset[0].map(length).unwrap_or(auto()),
                right: node.style.inset[1].map(length).unwrap_or(auto()),
                bottom: node.style.inset[2].map(length).unwrap_or(auto()),
                left: node.style.inset[3].map(length).unwrap_or(auto()),
            },
            flex_direction: match node.style.direction {
                FlexDir::Row => FlexDirection::Row,
                FlexDir::Column => FlexDirection::Column,
            },
            flex_wrap: if node.style.flex_wrap {
                FlexWrap::Wrap
            } else {
                FlexWrap::NoWrap
            },
            align_items,
            justify_content,
            gap: Size {
                width: length(node.style.grid_column_gap.unwrap_or(node.style.gap)),
                height: length(node.style.grid_row_gap.unwrap_or(node.style.gap)),
            },
            grid_template_columns: node
                .style
                .grid_template_columns
                .iter()
                .copied()
                .map(to_taffy_track)
                .collect(),
            grid_template_rows: node
                .style
                .grid_template_rows
                .iter()
                .copied()
                .map(to_taffy_track)
                .collect(),
            grid_column: to_taffy_placement(node.style.grid_column),
            grid_row: to_taffy_placement(node.style.grid_row),
            padding: taffy::Rect {
                left: length(node.style.padding.left),
                right: length(node.style.padding.right),
                top: length(node.style.padding.top),
                bottom: length(node.style.padding.bottom),
            },
            margin: taffy::Rect {
                left: length(node.style.margin.left),
                right: length(node.style.margin.right),
                top: length(node.style.margin.top),
                bottom: length(node.style.margin.bottom),
            },
            size,
            min_size,
            max_size,
            flex_grow: node.style.flex_grow,
            flex_shrink: node
                .style
                .flex_shrink
                .unwrap_or(if is_non_shrinking_child[idx] {
                    0.0
                } else {
                    1.0
                }),
            flex_basis,
            overflow: taffy::Point {
                x: if node.style.scroll_x_id.is_some() {
                    Overflow::Scroll
                } else if node.style.clip || node.style.scroll_id.is_some() {
                    Overflow::Hidden
                } else {
                    Overflow::Visible
                },
                y: if node.style.scroll_id.is_some() {
                    Overflow::Scroll
                } else if node.style.clip || node.style.scroll_x_id.is_some() {
                    Overflow::Hidden
                } else {
                    Overflow::Visible
                },
            },
            ..Default::default()
        };
        let context = match node.kind {
            NodeKind::Text { .. } => Some(idx),
            NodeKind::Container => None,
        };
        let t_id = taffy.new_leaf_with_context(style, context)?;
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
    let nodes_ref = &arena.nodes;
    taffy.compute_layout_with_measure(
        taffy_nodes[root],
        available,
        |known_dimensions, available_space, _taffy_node, node_context, _style| {
            let Some(Some(node_idx)) = node_context else {
                return Size::ZERO;
            };
            let NodeKind::Text {
                content,
                font_size,
                weight,
                family,
                ..
            } = &nodes_ref[*node_idx].kind
            else {
                return Size::ZERO;
            };

            let no_wrap = nodes_ref[*node_idx].style.no_wrap;
            let (tw, th) = if no_wrap {
                text_engine.measure_text_styled(content, *font_size, *weight, *family, None)
            } else if known_dimensions.width.is_none()
                && matches!(available_space.width, AvailableSpace::MinContent)
            {
                text_engine.measure_min_content_styled(content, *font_size, *weight, *family)
            } else {
                let width_constraint = known_dimensions.width.or(match available_space.width {
                    AvailableSpace::Definite(w) => Some(w),
                    AvailableSpace::MinContent | AvailableSpace::MaxContent => None,
                });
                text_engine.measure_text_styled(
                    content,
                    *font_size,
                    *weight,
                    *family,
                    width_constraint,
                )
            };
            Size {
                width: known_dimensions.width.unwrap_or(tw),
                height: known_dimensions.height.unwrap_or(th),
            }
        },
    )?;

    arena.pointer.tracked_rects.clear();
    arena.layout_anims_begin();
    apply_bounds(
        arena,
        &taffy,
        &taffy_nodes,
        root,
        ApplyCtx {
            parent_x: 0.0,
            parent_y: 0.0,
            active_clip: None,
            active_rounded_clip: None,
            inherited_transform: [0.0, 0.0, 1.0, 0.0],
            inherited_z: 0,
            inherited_opacity: 1.0,
            scroll_origin_y: None,
        },
    )?;
    arena.layout_anims_end();
    rebuild_paint_order(arena, root);
    Ok(())
}

#[derive(Clone, Copy)]
struct ApplyCtx {
    parent_x: f32,
    parent_y: f32,
    active_clip: Option<Rect>,
    active_rounded_clip: Option<(Rect, BorderRadius)>,
    inherited_transform: [f32; 4],
    inherited_z: i32,
    inherited_opacity: f32,
    scroll_origin_y: Option<f32>,
}

fn apply_bounds(
    arena: &mut UiArena,
    taffy: &TaffyTree<Option<NodeId>>,
    taffy_nodes: &[taffy::NodeId],
    node_id: NodeId,
    ctx: ApplyCtx,
) -> Result<()> {
    let layout = taffy.layout(taffy_nodes[node_id])?;
    let abs_x = ctx.parent_x + layout.location.x + arena.nodes[node_id].style.translate_x;
    let abs_y = ctx.parent_y + layout.location.y + arena.nodes[node_id].style.translate_y;
    let (abs_x, abs_y) = arena.flip(node_id, abs_x, abs_y, ctx.scroll_origin_y);
    let abs_y = abs_y + arena.micro_lift(node_id);

    let effective_z = if arena.nodes[node_id].style.z_index != 0 {
        arena.nodes[node_id].style.z_index
    } else {
        ctx.inherited_z
    };
    let effective_opacity =
        (ctx.inherited_opacity * arena.nodes[node_id].style.opacity).clamp(0.0, 1.0);

    let bounds = Rect {
        x: abs_x,
        y: abs_y,
        width: layout.size.width,
        height: layout.size.height,
    };
    let own_scale = arena.micro_scale(node_id);
    let own_rot_rad = arena.nodes[node_id].style.rotate_deg.to_radians();
    let has_own_xform = (own_scale - 1.0).abs() > 1e-4 || own_rot_rad.abs() > 1e-4;
    let effective_transform = if has_own_xform {
        let cx = bounds.x + bounds.width * 0.5;
        let cy = bounds.y + bounds.height * 0.5;
        [
            cx,
            cy,
            ctx.inherited_transform[2] * own_scale,
            ctx.inherited_transform[3] + own_rot_rad,
        ]
    } else {
        ctx.inherited_transform
    };

    arena.nodes[node_id].computed_bounds = bounds;
    let escape = arena.nodes[node_id].style.escape_clip;
    let ctx = if escape {
        ApplyCtx {
            active_clip: None,
            active_rounded_clip: None,
            ..ctx
        }
    } else {
        ctx
    };
    arena.nodes[node_id].clip_rect = ctx.active_clip;
    arena.nodes[node_id].rounded_clip = ctx.active_rounded_clip;
    arena.nodes[node_id].effective_transform = effective_transform;
    arena.nodes[node_id].effective_z = effective_z;
    arena.nodes[node_id].effective_opacity = effective_opacity;
    if let Some(track_key) = arena.nodes[node_id].style.track_bounds_key {
        arena
            .pointer
            .tracked_rects
            .insert(track_key, (bounds, ctx.active_clip));
    }

    let child_clip = if arena.nodes[node_id].style.clip {
        Some(match ctx.active_clip {
            Some(prev) => prev.intersect(&bounds),
            None => bounds,
        })
    } else {
        ctx.active_clip
    };
    let child_rounded_clip =
        if arena.nodes[node_id].style.clip && arena.nodes[node_id].style.radii.is_rounded() {
            Some((bounds, arena.nodes[node_id].style.radii))
        } else {
            ctx.active_rounded_clip
        };

    let children = arena.nodes[node_id].children.clone();
    let (scroll_offset_y, max_scroll_y, scroll_offset_x, max_scroll_x) =
        scroll::compute_scroll_extents(arena, taffy, taffy_nodes, node_id, &children, layout)?;

    if let Some(measure_key) = arena.nodes[node_id].style.measure_key {
        let padding_bottom = arena.nodes[node_id].style.padding.bottom;
        let mut max_child_bottom = 0.0_f32;
        for &child_id in &children {
            let child_layout = taffy.layout(taffy_nodes[child_id])?;
            max_child_bottom =
                max_child_bottom.max(child_layout.location.y + child_layout.size.height);
        }
        let natural_h = (max_child_bottom + padding_bottom)
            .max(layout.content_size.height)
            .max(1.0);
        arena.measured_heights.insert(measure_key, natural_h);
    }

    if let Some(anchor_key) = arena.nodes[node_id].style.anchor_key {
        let rel_y = match ctx.scroll_origin_y {
            Some(origin_y) => (abs_y - origin_y).max(0.0),
            None => abs_y.max(0.0),
        };
        arena.anchor_positions.insert(anchor_key, rel_y);
    }

    arena.nodes[node_id].scroll_offset_y = scroll_offset_y;
    arena.nodes[node_id].max_scroll_y = max_scroll_y;
    arena.nodes[node_id].scroll_offset_x = scroll_offset_x;
    arena.nodes[node_id].max_scroll_x = max_scroll_x;

    let child_origin_x = abs_x - scroll_offset_x;
    let child_origin_y = abs_y - scroll_offset_y;
    let next_scroll_origin = if arena.nodes[node_id].style.scroll_id.is_some() {
        Some(child_origin_y)
    } else {
        ctx.scroll_origin_y
    };
    let child_ctx = ApplyCtx {
        parent_x: child_origin_x,
        parent_y: child_origin_y,
        active_clip: child_clip,
        active_rounded_clip: child_rounded_clip,
        inherited_transform: effective_transform,
        inherited_z: effective_z,
        inherited_opacity: effective_opacity,
        scroll_origin_y: next_scroll_origin,
    };
    for child_id in children {
        apply_bounds(arena, taffy, taffy_nodes, child_id, child_ctx)?;
    }
    Ok(())
}

fn rebuild_paint_order(arena: &mut UiArena, root: NodeId) {
    arena.paint_order.clear();
    let mut tree_order = Vec::with_capacity(arena.nodes.len());
    collect_preorder(arena, root, &mut tree_order);
    tree_order.sort_by_key(|&id| arena.nodes[id].effective_z);
    arena.paint_order = tree_order;
}

fn collect_preorder(arena: &UiArena, node_id: NodeId, out: &mut Vec<NodeId>) {
    out.push(node_id);
    for &child in &arena.nodes[node_id].children {
        collect_preorder(arena, child, out);
    }
}

#[cfg(test)]
#[path = "layout_tests.rs"]
mod tests;
