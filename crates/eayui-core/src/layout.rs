#[cfg(test)]
#[path = "layout_grid_tests.rs"]
mod grid_tests;
#[path = "layout_scroll.rs"]
mod scroll;

use crate::element::{BorderRadius, NodeId, NodeKind, Rect, UiArena};
use crate::error::{EayError, Result};
use crate::layout_retain::RetainedLayout;
use crate::layout_style::{
    implicit_col_stretch_children, node_style, non_shrinking_children, root_available,
};
use crate::text::{FitSpec, TextEngine, slice_rich_spans};
use taffy::prelude::{AvailableSpace, Size, TaffyTree};

/// Computes Flexbox layout for `root` inside `(viewport_width, viewport_height)`
/// and populates `computed_bounds`, `clip_rect`, `effective_z`, and `paint_order`.
///
/// The Taffy tree is kept on the arena between frames (see `layout_retain`), so
/// subtrees whose style, children and text did not change reuse Taffy's cache.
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
    arena.viewport_width = viewport_width;
    arena.viewport_height = viewport_height;

    let non_shrinking = non_shrinking_children(arena);
    // Taken out so the retained tree can be borrowed alongside the arena; put back
    // on every path so a failed pass does not discard it.
    let mut retained = std::mem::take(&mut arena.retained_layout);
    let result = layout_pass(
        arena,
        &mut retained,
        &non_shrinking,
        root,
        viewport_width,
        viewport_height,
        text_engine,
    );
    arena.retained_layout = retained;
    result?;

    arena.check_watched_sizes();
    arena.layout_anims_end();
    rebuild_paint_order(arena, root);
    Ok(())
}

/// Re-applies bounds, transforms, opacity, scroll offsets, and FLIP layout
/// animations onto the retained arena without rebuilding `view()` or re-running
/// Taffy's layout solver (#119).
///
/// # Errors
/// Returns [`EayError::InvalidRootNode`] if `root` is out of bounds or
/// [`EayError::Layout`] if `taffy` fails.
pub fn reemit_retained_layout(arena: &mut UiArena, root: NodeId) -> Result<()> {
    if arena.nodes.is_empty() {
        return Ok(());
    }
    if root >= arena.nodes.len() {
        return Err(EayError::InvalidRootNode(root));
    }
    arena.apply_retained_animations();

    let retained = std::mem::take(&mut arena.retained_layout);
    let taffy_nodes = retained.node_ids();
    let result = if taffy_nodes.len() == arena.nodes.len() {
        arena.pointer.tracked_rects.clear();
        arena.layout_anims_begin();
        apply_bounds(
            arena,
            &retained.taffy,
            &taffy_nodes,
            root,
            ApplyCtx {
                parent_x: 0.0,
                parent_y: 0.0,
                active_clip: None,
                active_rounded_clip: None,
                clip_turn: 0.0,
                inherited_transform: crate::element::transform::TRANSFORM_IDENTITY,
                inherited_z: 0,
                inherited_opacity: 1.0,
                scroll_origin_y: None,
            },
        )
    } else {
        Err(EayError::InvalidRootNode(root))
    };
    arena.retained_layout = retained;
    result?;

    arena.layout_anims_end();
    rebuild_paint_order(arena, root);
    Ok(())
}

fn layout_pass(
    arena: &mut UiArena,
    retained: &mut RetainedLayout,
    non_shrinking: &[bool],
    root: NodeId,
    viewport_width: f32,
    viewport_height: f32,
    text_engine: &mut TextEngine,
) -> Result<()> {
    let implicit_col_stretch = implicit_col_stretch_children(arena);
    retained.sync(arena, text_engine.layout_epoch(), |idx| {
        node_style(
            &arena.nodes[idx],
            idx,
            root,
            viewport_width,
            viewport_height,
            non_shrinking[idx],
            implicit_col_stretch[idx],
        )
    })?;
    let taffy_nodes = retained.node_ids();

    let nodes_ref = &arena.nodes;
    retained.taffy.compute_layout_with_measure(
        taffy_nodes[root],
        root_available(viewport_width, viewport_height),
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
            let text_layout = nodes_ref[*node_idx].style.text_layout;
            let (tw, th) = if let Some(spans) = &nodes_ref[*node_idx].style.rich_spans {
                let width_constraint = if no_wrap {
                    None
                } else {
                    known_dimensions.width.or(match available_space.width {
                        AvailableSpace::Definite(w) => Some(w),
                        AvailableSpace::MinContent | AvailableSpace::MaxContent => None,
                    })
                };
                let min_content = known_dimensions.width.is_none()
                    && matches!(available_space.width, AvailableSpace::MinContent);
                match (width_constraint, text_layout.max_lines) {
                    (None, Some(1)) if !no_wrap && min_content => {
                        let dots = slice_rich_spans(spans, 0, true);
                        let (dots, _) =
                            text_engine.measure_rich_text(&dots, *font_size, None, text_layout);
                        let (whole, height) =
                            text_engine.measure_rich_text(spans, *font_size, None, text_layout);
                        (dots.min(whole), height)
                    }
                    (Some(width), Some(lines)) => {
                        let cut = text_engine.fit_rich_to_lines(
                            spans,
                            *font_size,
                            width,
                            lines,
                            text_layout,
                        );
                        text_engine.measure_rich_text(&cut, *font_size, Some(width), text_layout)
                    }
                    _ => text_engine.measure_rich_text(
                        spans,
                        *font_size,
                        width_constraint,
                        text_layout,
                    ),
                }
            } else if no_wrap {
                text_engine.measure_text_with_style(
                    content,
                    *font_size,
                    *weight,
                    *family,
                    None,
                    text_layout.italic,
                    text_layout.letter_spacing,
                )
            } else if known_dimensions.width.is_none()
                && matches!(available_space.width, AvailableSpace::MinContent)
            {
                if text_layout.max_lines == Some(1) {
                    // One-line text can be cut down to `…`, unless it is shorter than that.
                    let (dots, height) =
                        text_engine.measure_min_content_styled("…", *font_size, *weight, *family);
                    let (whole, _) = text_engine.measure_text_with_style(
                        content,
                        *font_size,
                        *weight,
                        *family,
                        None,
                        text_layout.italic,
                        text_layout.letter_spacing,
                    );
                    (dots.min(whole), height)
                } else {
                    text_engine.measure_min_content_styled(content, *font_size, *weight, *family)
                }
            } else {
                let width_constraint = known_dimensions.width.or(match available_space.width {
                    AvailableSpace::Definite(w) => Some(w),
                    AvailableSpace::MinContent | AvailableSpace::MaxContent => None,
                });
                // A `max_lines` limit measures the cut text, so the height matches what paints.
                match width_constraint {
                    Some(width) if text_layout.max_lines.is_some() => {
                        let spec = FitSpec {
                            size: *font_size,
                            weight: *weight,
                            family: *family,
                            width,
                            layout: text_layout,
                        };
                        let shown = text_engine.fit_text(content, spec);
                        text_engine.measure_text_with_style(
                            &shown,
                            *font_size,
                            *weight,
                            *family,
                            // One line is painted without wrapping.
                            (text_layout.max_lines != Some(1)).then_some(width),
                            text_layout.italic,
                            text_layout.letter_spacing,
                        )
                    }
                    _ => text_engine.measure_text_with_style(
                        content,
                        *font_size,
                        *weight,
                        *family,
                        width_constraint,
                        text_layout.italic,
                        text_layout.letter_spacing,
                    ),
                }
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
        &retained.taffy,
        &taffy_nodes,
        root,
        ApplyCtx {
            parent_x: 0.0,
            parent_y: 0.0,
            active_clip: None,
            active_rounded_clip: None,
            clip_turn: 0.0,
            inherited_transform: crate::element::transform::TRANSFORM_IDENTITY,
            inherited_z: 0,
            inherited_opacity: 1.0,
            scroll_origin_y: None,
        },
    )
}

#[derive(Clone, Copy)]
struct ApplyCtx {
    parent_x: f32,
    parent_y: f32,
    active_clip: Option<Rect>,
    active_rounded_clip: Option<(Rect, BorderRadius)>,
    clip_turn: f32,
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

    let own_z = arena.nodes[node_id].style.z_index;
    let effective_z = if ctx.inherited_z > 0 {
        ctx.inherited_z.saturating_add(own_z.max(0))
    } else {
        ctx.inherited_z.saturating_add(own_z)
    };
    let effective_opacity =
        (ctx.inherited_opacity * arena.nodes[node_id].style.opacity).clamp(0.0, 1.0);

    let bounds = Rect {
        x: abs_x,
        y: abs_y,
        width: layout.size.width,
        height: layout.size.height,
    };
    let rest = bounds;
    let (bounds, content_scale) = arena.press_shape(node_id, rest);
    let own_scale = arena.micro_scale(node_id);
    let own_rot_rad = arena.nodes[node_id].style.rotate_deg.to_radians();
    let has_own_xform = (own_scale - 1.0).abs() > 1e-4 || own_rot_rad.abs() > 1e-4;
    let effective_transform = if has_own_xform {
        let cx = bounds.x + bounds.width * 0.5;
        let cy = bounds.y + bounds.height * 0.5;
        let local =
            crate::element::transform::transform_around_pivot(cx, cy, own_scale, own_rot_rad);
        crate::element::transform::compose_transform(ctx.inherited_transform, local)
    } else {
        ctx.inherited_transform
    };

    arena.nodes[node_id].computed_bounds = bounds;
    let escape = arena.nodes[node_id].style.escape_clip;
    let ctx = if escape {
        ApplyCtx {
            active_clip: None,
            active_rounded_clip: None,
            clip_turn: 0.0,
            ..ctx
        }
    } else {
        ctx
    };
    arena.nodes[node_id].clip_rect = ctx.active_clip;
    arena.nodes[node_id].rounded_clip = ctx.active_rounded_clip;
    arena.nodes[node_id].clip_turn = ctx.clip_turn;
    arena.nodes[node_id].effective_transform = effective_transform;
    arena.nodes[node_id].effective_z = effective_z;
    arena.nodes[node_id].effective_opacity = effective_opacity;
    if let Some(track_key) = arena.nodes[node_id].style.track_bounds_key {
        arena
            .pointer
            .tracked_rects
            .insert(track_key, (rest, ctx.active_clip));
    }

    let (mut child_clip, mut child_rounded_clip) = (ctx.active_clip, ctx.active_rounded_clip);
    let mut child_turn = ctx.clip_turn;
    if arena.nodes[node_id].style.clip {
        // Clips are cut on the screen, so they go where the node is painted.
        let (painted, scale) =
            crate::element::transform::transform_rect(effective_transform, bounds);
        child_clip = Some(child_clip.map_or(painted, |prev| prev.intersect(&painted)));
        let radii = arena.nodes[node_id].style.radii;
        if radii.is_rounded() {
            let [tl, tr, br, bl] = radii.to_array().map(|r| r * scale);
            // The rounded clip keeps its size and turns with the node; `child_clip` is the box around.
            let (width, height) = (bounds.width * scale, bounds.height * scale);
            let unturned = Rect {
                x: painted.x + (painted.width - width) * 0.5,
                y: painted.y + (painted.height - height) * 0.5,
                width,
                height,
            };
            child_rounded_clip = Some((unturned, BorderRadius::only(tl, tr, br, bl)));
            child_turn = effective_transform[1].atan2(effective_transform[0]);
        }
    }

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
        arena.touch_state(measure_key);
    }

    if let Some(anchor_key) = arena.nodes[node_id].style.anchor_key {
        let rel_y = match ctx.scroll_origin_y {
            Some(origin_y) => (abs_y - origin_y).max(0.0),
            None => abs_y.max(0.0),
        };
        arena.anchor_positions.insert(anchor_key, rel_y);
        arena.touch_state(anchor_key);
    }

    arena.nodes[node_id].scroll_offset_y = scroll_offset_y;
    arena.nodes[node_id].max_scroll_y = max_scroll_y;
    arena.nodes[node_id].scroll_offset_x = scroll_offset_x;
    arena.nodes[node_id].max_scroll_x = max_scroll_x;

    // The content of a pressed surface moves and grows with it.
    let shift_x = bounds.x - rest.x + (bounds.width - rest.width) * 0.5;
    let shift_y = bounds.y - rest.y + (bounds.height - rest.height) * 0.5;
    let child_transform = if content_scale == 1.0 {
        effective_transform
    } else {
        let grown = crate::element::transform::transform_around_pivot(
            bounds.x + bounds.width * 0.5,
            bounds.y + bounds.height * 0.5,
            content_scale,
            0.0,
        );
        crate::element::transform::compose_transform(effective_transform, grown)
    };
    let child_origin_x = abs_x + shift_x - scroll_offset_x;
    let child_origin_y = abs_y + shift_y - scroll_offset_y;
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
        clip_turn: child_turn,
        inherited_transform: child_transform,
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
