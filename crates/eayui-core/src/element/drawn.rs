//! Where something is painted, for windows that let clicks through elsewhere (#275).

use super::super::transform::inverse_transform_point;
use super::super::{BorderRadius, NodeKind, Rect, UiNode};
use super::UiArena;

impl UiArena {
    /// Whether a window that lets clicks through where it is empty must keep one at `(x, y)`:
    /// something takes the click there, or something is painted there. Outer shadows and outlines
    /// do not count.
    // shortcut: text, images and vector shapes count with their whole box, use their coverage if
    // an app needs exact pixels.
    pub(crate) fn drawn_at(&self, x: f32, y: f32) -> bool {
        self.hit_test_scrollbar(x, y).is_some()
            || self.hit_test_node(x, y).is_some()
            || self
                .paint_order
                .iter()
                .any(|&id| paints_at(&self.nodes[id], x, y))
    }

    /// Whether a logical position is inside the window.
    pub(crate) fn in_viewport(&self, (x, y): (f32, f32)) -> bool {
        (0.0..self.viewport_width).contains(&x) && (0.0..self.viewport_height).contains(&y)
    }
}

fn paints_at(node: &UiNode, x: f32, y: f32) -> bool {
    let style = &node.style;
    let clipped = node.clip_rect.is_some_and(|clip| !clip.contains(x, y))
        || node
            .rounded_clip
            .is_some_and(|(clip, radii)| !in_rounded(clip, radii, x, y));
    if clipped || node.effective_opacity <= 0.001 || !node.contains_point(x, y) {
        return false;
    }
    if style.blocks_pointer
        || matches!(&node.kind, NodeKind::Text { content, .. } if !content.is_empty())
    {
        return true;
    }
    let Some((x, y)) = inverse_transform_point(node.effective_transform, x, y) else {
        return false;
    };
    let bounds = node.computed_bounds;
    if !in_rounded(bounds, style.radii, x, y) {
        return false;
    }
    let filled = style.bg.is_some_and(|bg| bg.a > 0.0)
        || style.gradient.is_some()
        || style.bg_image.is_some()
        || style.backdrop_blur > 0.0
        || style.liquid_glass.is_some()
        || style.shadows.iter().any(|s| s.inset && s.color.a > 0.0);
    filled || (style.border_color.is_some_and(|c| c.a > 0.0) && on_border(node, x, y))
}

/// Whether a point inside `node` is on its border and not in the middle of the frame.
fn on_border(node: &UiNode, x: f32, y: f32) -> bool {
    let [top, right, bottom, left] = node.style.border_sides;
    let outer = node.computed_bounds;
    let inner = Rect {
        x: outer.x + left,
        y: outer.y + top,
        width: outer.width - left - right,
        height: outer.height - top - bottom,
    };
    let widest = top.max(right).max(bottom).max(left);
    let [tl, tr, br, bl] = node
        .style
        .radii
        .to_array()
        .map(|radius| (radius - widest).max(0.0));
    !in_rounded(inner, BorderRadius::only(tl, tr, br, bl), x, y)
}

/// Whether a rectangle with rounded corners contains a point.
fn in_rounded(rect: Rect, radii: BorderRadius, x: f32, y: f32) -> bool {
    let (from_left, from_top) = (x - rect.x, y - rect.y);
    let (from_right, from_bottom) = (rect.width - from_left, rect.height - from_top);
    let radius = match (from_left < from_right, from_top < from_bottom) {
        (true, true) => radii.top_left,
        (false, true) => radii.top_right,
        (false, false) => radii.bottom_right,
        (true, false) => radii.bottom_left,
    };
    let radius = radius.min(rect.width * 0.5).min(rect.height * 0.5);
    let dx = (radius - from_left.min(from_right)).max(0.0);
    let dy = (radius - from_top.min(from_bottom)).max(0.0);
    rect.contains(x, y) && dx * dx + dy * dy <= radius * radius
}

#[cfg(test)]
mod tests {
    use crate::element::{BoxShadow, DivBuilder, NodeId, UiArena, div, text};
    use crate::layout::compute_layout;
    use crate::text::TextEngine;
    use crate::theme::Rgba;

    const RED: Rgba = Rgba::rgba8(255, 0, 0, 255);

    /// A 200 × 200 window with a 100 × 40 box at the top left.
    fn window(child: impl FnOnce(&mut UiArena, DivBuilder) -> NodeId) -> UiArena {
        let mut arena = UiArena {
            viewport_width: 200.0,
            viewport_height: 200.0,
            ..UiArena::default()
        };
        let child = child(&mut arena, div().w(100.0).h(40.0));
        let root = div().w(200.0).h(200.0).child(child).build(&mut arena);
        compute_layout(&mut arena, root, 200.0, 200.0, &mut TextEngine::new()).unwrap();
        arena
    }

    #[test]
    fn only_painted_places_count() {
        let arena = window(|a, b| b.bg(RED).build(a));
        assert!(arena.drawn_at(50.0, 20.0));
        assert!(!arena.drawn_at(150.0, 20.0));
        let arena = window(|a, b| b.build(a));
        assert!(!arena.drawn_at(50.0, 20.0));
        let arena = window(|a, b| b.bg(RED.with_alpha(0.0)).build(a));
        assert!(!arena.drawn_at(50.0, 20.0));
        let arena = window(|a, b| b.bg(RED).opacity(0.0).build(a));
        assert!(!arena.drawn_at(50.0, 20.0));
        let arena = window(|a, _| text(a, "Hello", RED, 14.0));
        assert!(arena.drawn_at(5.0, 8.0));
    }

    #[test]
    fn rounded_corners_and_the_middle_of_a_frame_are_empty() {
        let arena = window(|a, b| b.bg(RED).rounded(20.0).build(a));
        assert!(!arena.drawn_at(1.0, 1.0));
        assert!(!arena.drawn_at(99.0, 39.0));
        assert!(arena.drawn_at(50.0, 1.0) && arena.drawn_at(1.0, 20.0));
        let arena = window(|a, b| b.border(2.0, RED).rounded(10.0).build(a));
        assert!(!arena.drawn_at(50.0, 20.0));
        assert!(arena.drawn_at(50.0, 1.0) && arena.drawn_at(99.0, 20.0));
        assert!(arena.drawn_at(3.5, 3.5), "on the curve of the corner");
        assert!(!arena.drawn_at(0.5, 0.5));
    }

    #[test]
    fn controls_and_inner_shadows_count_without_a_background() {
        let arena = window(|a, b| b.on_click(()).build(a));
        assert!(arena.drawn_at(50.0, 20.0));
        let shadow = BoxShadow::new(0.0, 2.0, 4.0, 0.0, RED);
        let arena = window(|a, b| b.box_shadow(shadow).build(a));
        assert!(!arena.drawn_at(50.0, 20.0));
        let inset = BoxShadow {
            inset: true,
            ..shadow
        };
        let arena = window(|a, b| b.box_shadow(inset).build(a));
        assert!(arena.drawn_at(50.0, 20.0));
    }

    #[test]
    fn clips_and_transforms_are_respected() {
        let arena = window(|a, b| {
            let wide = div().w(180.0).h(40.0).shrink_0().bg(RED).build(a);
            b.clip().child(wide).build(a)
        });
        assert!(arena.drawn_at(50.0, 20.0) && !arena.drawn_at(150.0, 20.0));
        let arena = window(|a, b| b.bg(RED).scale(0.5).build(a));
        assert!(arena.drawn_at(50.0, 20.0) && !arena.drawn_at(5.0, 5.0));
    }
}
