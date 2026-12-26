//! Conservative visibility culling for draw-list emission (#186).
//!
//! Skips emitting geometry and shaping text for nodes whose full painted footprint
//! (including outer shadows, outlines, backdrop surfaces, and 2D transforms) lies
//! completely outside the intersection of their clip rect and the viewport.

use super::backdrop::{Aabb, transformed_aabb};
use crate::element::{NodeId, NodeKind, Rect, UiArena};

fn intersects(a: Aabb, b: Aabb) -> bool {
    a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
}

fn intersect_aabb(a: Aabb, b: Aabb) -> Aabb {
    [
        a[0].max(b[0]),
        a[1].max(b[1]),
        a[2].min(b[2]),
        a[3].min(b[3]),
    ]
}

fn rect_aabb(r: Rect) -> Aabb {
    [r.x, r.y, r.x + r.width, r.y + r.height]
}

fn viewport_aabb(arena: &UiArena) -> Option<Aabb> {
    (arena.viewport_width > 0.0 && arena.viewport_height > 0.0).then_some([
        0.0,
        0.0,
        arena.viewport_width,
        arena.viewport_height,
    ])
}

fn effective_cull_rect(
    arena: &UiArena,
    clip_rect: Option<Rect>,
    rounded_clip: Option<Rect>,
) -> Option<Aabb> {
    let mut cull = viewport_aabb(arena);
    if let Some(c) = clip_rect {
        let ca = rect_aabb(c);
        cull = Some(match cull {
            Some(prev) => intersect_aabb(prev, ca),
            None => ca,
        });
    }
    if let Some(rc) = rounded_clip {
        let rca = rect_aabb(rc);
        cull = Some(match cull {
            Some(prev) => intersect_aabb(prev, rca),
            None => rca,
        });
    }
    cull
}

/// Returns `true` if `rect` clipped by `clip` intersects the visible viewport.
pub(super) fn rect_is_visible(arena: &UiArena, rect: Rect, clip: Option<Rect>) -> bool {
    let Some(cull) = effective_cull_rect(arena, clip, None) else {
        return true;
    };
    if cull[2] <= cull[0] || cull[3] <= cull[1] {
        return false;
    }
    intersects(rect_aabb(rect), cull)
}

/// Returns `true` when `node_id`'s conservative painted footprint (including drop shadows,
/// outlines, backdrop blur/glass, text overhang, and transforms) intersects its clip rect
/// and the viewport (#186).
pub(super) fn node_is_visible(arena: &UiArena, node_id: NodeId) -> bool {
    let node = &arena.nodes[node_id];
    let Some(cull) = effective_cull_rect(
        arena,
        node.clip_rect,
        node.rounded_clip
            .filter(|_| node.clip_turn == 0.0)
            .map(|(r, _)| r),
    ) else {
        return true;
    };
    if cull[2] <= cull[0] || cull[3] <= cull[1] {
        return false;
    }

    let b = node.computed_bounds;
    let mut vx0 = b.x;
    let mut vy0 = b.y;
    let mut vx1 = b.x + b.width;
    let mut vy1 = b.y + b.height;

    if node.style.shadow_color.is_some() && node.style.shadow_blur > 0.0 {
        let blur = node.style.shadow_blur.max(0.5);
        vx0 = vx0.min(b.x - blur);
        vy0 = vy0.min(b.y + node.style.shadow_offset_y - blur);
        vx1 = vx1.max(b.x + b.width + blur);
        vy1 = vy1.max(b.y + b.height + node.style.shadow_offset_y + blur);
    }

    for &sh in &node.style.shadows {
        if !sh.inset {
            let blur = sh.blur.max(0.5);
            let spread = sh.spread;
            let sx = b.x - spread + sh.offset_x;
            let sy = b.y - spread + sh.offset_y;
            let sw = (b.width + spread * 2.0).max(1.0);
            let sh_h = (b.height + spread * 2.0).max(1.0);
            vx0 = vx0.min(sx - blur);
            vy0 = vy0.min(sy - blur);
            vx1 = vx1.max(sx + sw + blur);
            vy1 = vy1.max(sy + sh_h + blur);
        }
    }

    if let Some(outline) = node.style.outline
        && outline.width > 0.0
    {
        let expand = outline.offset + outline.width;
        vx0 = vx0.min(b.x - expand);
        vy0 = vy0.min(b.y - expand);
        vx1 = vx1.max(b.x + b.width + expand);
        vy1 = vy1.max(b.y + b.height + expand);
    }

    if node.style.backdrop_blur > 0.0 || node.style.liquid_glass.is_some() {
        let pad = 2.0
            + node
                .style
                .liquid_glass
                .as_ref()
                .map_or(0.0, |g| g.shadow_reach());
        vx0 = vx0.min(b.x - pad);
        vy0 = vy0.min(b.y - pad);
        vx1 = vx1.max(b.x + b.width + pad);
        vy1 = vy1.max(b.y + b.height + pad);
    }

    if let NodeKind::Text {
        content, font_size, ..
    } = &node.kind
    {
        let pad = (*font_size * 0.5).max(4.0);
        vx0 = vx0.min(b.x - pad);
        vy0 = vy0.min(b.y - pad);
        let text_right = if node.style.no_wrap {
            let conservative_w = b.width.max(content.len() as f32 * font_size.max(1.0) * 1.5);
            b.x + conservative_w + pad
        } else {
            b.x + b.width + pad
        };
        vx1 = vx1.max(text_right);
        vy1 = vy1.max(b.y + b.height.max(*font_size * 1.5) + pad);
    }

    let visual = transformed_aabb(
        [vx0, vy0, (vx1 - vx0).max(0.0), (vy1 - vy0).max(0.0)],
        node.effective_transform,
        0.0,
    );
    intersects(visual, cull)
}

#[cfg(test)]
mod tests {
    use crate::UiArena;
    use crate::element::{BoxShadow, Outline, div, text};
    use crate::layout::compute_layout;
    use crate::renderer::{FrameDrawList, collect_instances};
    use crate::text::TextEngine;
    use crate::theme::Rgba;

    #[test]
    fn long_scroll_list_skips_offscreen_nodes_and_text_shaping() {
        let mut arena = UiArena::default();
        let mut engine = TextEngine::new();
        let mut draw_list = FrameDrawList::default();
        let fg = Rgba::rgba8(240, 240, 240, 255);
        let bg = Rgba::rgba8(30, 30, 36, 255);

        let mut rows = Vec::with_capacity(2_000);
        for i in 0..2_000 {
            let label = text(&mut arena, format!("Row item #{i}"), fg, 14.0);
            let row = div().w(360.0).h(30.0).bg(bg).child(label).build(&mut arena);
            rows.push(row);
        }
        let scroller = div()
            .w(400.0)
            .h(300.0)
            .scroll_y(1)
            .children(rows)
            .build(&mut arena);

        compute_layout(&mut arena, scroller, 400.0, 300.0, &mut engine).unwrap();
        // Reset atlas after layout measurement so we can verify off-screen text isn't rasterized.
        engine.atlas.clear();
        collect_instances(&arena, scroller, 1.0, &mut engine, &mut draw_list);

        // Only ~10 rows + scroller/scrollbar should emit, nowhere near 2,000 rects / 12k glyphs.
        assert!(
            draw_list.rects.len() < 25,
            "expected < 25 rects for 300px scroll view, got {}",
            draw_list.rects.len()
        );
        assert!(
            draw_list.glyphs.len() < 200,
            "expected < 200 glyphs for 300px scroll view, got {}",
            draw_list.glyphs.len()
        );
    }

    #[test]
    fn shadows_outlines_and_transforms_reaching_into_view_are_still_drawn() {
        let mut arena = UiArena::default();
        let mut engine = TextEngine::new();
        let mut draw_list = FrameDrawList::default();
        let red = Rgba::rgba8(220, 40, 40, 255);

        // Box sits 10 px below the 300 px viewport, but its shadow/outline reaches upward into view.
        let shadow_box = div()
            .absolute()
            .inset(Some(310.0), None, None, Some(20.0))
            .w(80.0)
            .h(40.0)
            .bg(red)
            .box_shadow(BoxShadow::drop(0.0, -5.0, 20.0, red))
            .build(&mut arena);

        let outline_box = div()
            .absolute()
            .inset(Some(305.0), None, None, Some(120.0))
            .w(80.0)
            .h(40.0)
            .outline(Outline {
                width: 8.0,
                offset: 4.0,
                color: red,
            })
            .build(&mut arena);

        // Box sits off the right edge at x=410, but scale 2.0 about its center brings it into 400px view.
        let scaled_box = div()
            .absolute()
            .inset(Some(40.0), None, None, Some(405.0))
            .w(60.0)
            .h(40.0)
            .bg(red)
            .scale(2.0)
            .build(&mut arena);

        // Box way off-screen with nothing reaching in must emit nothing.
        let far_box = div()
            .absolute()
            .inset(Some(900.0), None, None, Some(20.0))
            .w(80.0)
            .h(40.0)
            .bg(red)
            .build(&mut arena);

        let root = div()
            .w(400.0)
            .h(300.0)
            .children([shadow_box, outline_box, scaled_box, far_box])
            .build(&mut arena);

        compute_layout(&mut arena, root, 400.0, 300.0, &mut engine).unwrap();
        collect_instances(&arena, root, 1.0, &mut engine, &mut draw_list);

        // shadow_box (shadow + fill = 2) + outline_box (1) + scaled_box (1) = 4 rects; far_box = 0.
        assert_eq!(draw_list.rects.len(), 4);
    }

    #[test]
    fn offscreen_text_is_not_shaped_into_atlas() {
        let mut arena = UiArena::default();
        let mut engine = TextEngine::new();
        let mut draw_list = FrameDrawList::default();
        let fg = Rgba::rgba8(255, 255, 255, 255);

        let visible = text(&mut arena, "A", fg, 14.0);
        let hidden = div()
            .absolute()
            .inset(Some(1000.0), None, None, Some(0.0))
            .child(text(&mut arena, "ZZZQQQ", fg, 14.0))
            .build(&mut arena);
        let root = div()
            .w(300.0)
            .h(200.0)
            .children([visible, hidden])
            .build(&mut arena);

        compute_layout(&mut arena, root, 300.0, 200.0, &mut engine).unwrap();
        engine.atlas.clear();
        collect_instances(&arena, root, 1.0, &mut engine, &mut draw_list);

        assert_eq!(draw_list.glyphs.len(), 1, "only visible 'A' should emit");
        // Only glyph 'A' should have been rasterized into the cleared atlas.
        assert_eq!(engine.atlas.entry_count(), 1);
    }
}
