//! Emission of backdrop surfaces: a blur or glass command per surface, one for
//! a whole [`crate::DivBuilder::glass_group`], or opaque fills under
//! [`UiArena::reduced_transparency`].

use super::super::{BackdropBlurCmd, FrameDrawList, GlassDrop, RectInstance};
use super::{MAX_DROPS, luma, transformed_aabb, union};
use crate::element::{NodeId, Rect, UiArena};
use crate::motion::Easing;
use crate::theme::Rgba;

/// Opaque stand-in for a frosted or glass surface under
/// [`UiArena::reduced_transparency`]: the fill and a hairline edge.
pub(crate) fn solid_surface(base: Rgba, glass: Option<crate::LiquidGlass>) -> (Rgba, Rgba) {
    let luma = |c: Rgba| 0.299 * c.r + 0.587 * c.g + 0.114 * c.b;
    let mut fill = base.with_alpha(1.0);
    if let Some(g) = glass {
        // Glass forced dark over a light theme (or the reverse) keeps its side.
        if (luma(fill) < 0.5) != g.dark {
            fill = if g.dark {
                Rgba::rgba8(28, 28, 32, 255)
            } else {
                Rgba::rgba8(245, 245, 247, 255)
            };
        }
        if let Some(t) = g.tint {
            fill = fill.lerp(t.with_alpha(1.0), t.a.clamp(0.0, 1.0));
        }
    }
    let edge = if luma(fill) < 0.5 {
        Rgba::rgba8(255, 255, 255, 30)
    } else {
        Rgba::rgba8(0, 0, 0, 26)
    };
    (fill, edge)
}

/// The visible drops of glass group `node_id`, and the strongest touch light among them.
fn collect_drops(arena: &UiArena, node_id: NodeId) -> (Vec<GlassDrop>, [f32; 4]) {
    let (mut drops, mut glow) = (Vec::new(), [0.0; 4]);
    let mut stack = vec![node_id];
    while let Some(id) = stack.pop() {
        let node = &arena.nodes[id];
        stack.extend(node.children.iter().rev());
        let Some(tint) = node.style.glass_drop else {
            continue;
        };
        let b = node.computed_bounds;
        let [a, sin, ..] = node.effective_transform;
        let scale = a.hypot(sin);
        if b.width * scale <= 0.5 || b.height * scale <= 0.5 || drops.len() == MAX_DROPS {
            continue;
        }
        let [x0, y0, x1, y1] =
            transformed_aabb([b.x, b.y, b.width, b.height], node.effective_transform, 0.0);
        drops.push(GlassDrop {
            rect: [x0, y0, x1 - x0, y1 - y0],
            radius: node.style.radii.to_array()[0] * scale,
            tint: tint.to_array(),
        });
        if let Some(([x, y], strength)) = arena.press_glow(id)
            && strength > glow[2]
        {
            let (x, y) = crate::element::transform::transform_point(node.effective_transform, x, y);
            glow = [x, y, strength, 0.0];
        }
    }
    (drops, glow)
}

/// Emits the backdrop of `node_id`, if it has one: a blur / glass command, or
/// an opaque fill when the arena asks for reduced transparency.
#[allow(clippy::too_many_arguments)]
pub(in crate::renderer) fn emit_backdrop(
    arena: &UiArena,
    node_id: NodeId,
    bounds: Rect,
    radii: [f32; 4],
    rounded_clip: ([f32; 4], [f32; 4]),
    transform: [f32; 4],
    opacity: f32,
    draw_list: &mut FrameDrawList,
) {
    let node = &arena.nodes[node_id];
    if let Some(key) = node.style.backdrop_watch {
        draw_list.flush_layer();
        let c = arena.solid_surface;
        let luma = luma::backdrop_luma(draw_list, &arena.images, [c.r, c.g, c.b], bounds);
        arena.see_backdrop(key, luma);
    }
    let glass = node.style.liquid_glass.as_deref().copied();
    if (node.style.backdrop_blur <= 0.0 && glass.is_none())
        || bounds.width <= 0.5
        || bounds.height <= 0.5
    {
        return;
    }
    let press = arena.node_press_progress.get(&node_id).copied();
    let mut cmd = BackdropBlurCmd {
        clip_rect: node.clip_rect,
        rect: [bounds.x, bounds.y, bounds.width, bounds.height],
        radii,
        blur_radius: glass.map_or(node.style.backdrop_blur, |g| g.blur),
        rounded_clip_rect: rounded_clip.0,
        rounded_clip_radii: rounded_clip.1,
        transform,
        glass,
        press: press.map_or(0.0, |t| Easing::EaseOut.apply(t)),
        glow: arena
            .press_glow(node_id)
            .map_or([0.0; 4], |([x, y], strength)| [x, y, strength, 0.0]),
        drops: Vec::new(),
        fuse: 0.0,
    };
    if let Some(fuse) = node.style.glass_fuse {
        (cmd.drops, cmd.glow) = collect_drops(arena, node_id);
        let boxes = cmd.drops.iter().map(|d| {
            let [x, y, w, h] = d.rect;
            [x, y, x + w, y + h]
        });
        let Some([x0, y0, x1, y1]) = boxes.reduce(union) else {
            return;
        };
        // Drops are already in screen space.
        cmd.rect = [x0, y0, x1 - x0, y1 - y0];
        cmd.transform = crate::element::transform::TRANSFORM_IDENTITY;
        cmd.fuse = fuse;
    }
    if !arena.reduced_transparency {
        draw_list.push_backdrop_blur(cmd);
        return;
    }
    // Like the glass it replaces, the fill must cover text painted before
    // it, and a layer draws its shapes before its text.
    draw_list.flush_layer();
    let mut solid = |rect: [f32; 4], radii: [f32; 4], glass: Option<crate::LiquidGlass>| {
        let (fill, edge) = solid_surface(arena.solid_surface, glass);
        draw_list.push_rect(
            node.clip_rect,
            RectInstance {
                rect,
                fill_color: fill.with_alpha(opacity).to_array(),
                border_color: edge.with_alpha(edge.a * opacity).to_array(),
                params: [0.0; 4],
                radii,
                border_widths: [1.0; 4],
                transform: cmd.transform,
                clip_rect: rounded_clip.0,
                clip_radii: rounded_clip.1,
                grad_color1: [0.0; 4],
                grad_color2: [0.0; 4],
                grad_params: [0.0; 4],
                grad_color3: [0.0; 4],
                grad_color4: [0.0; 4],
            },
        );
    };
    if node.style.glass_fuse.is_none() {
        solid(cmd.rect, radii, glass);
    }
    for drop in &cmd.drops {
        let [r, g, b, a] = drop.tint;
        let own = glass.map(|m| {
            if a > 0.0 {
                m.tinted(Rgba { r, g, b, a })
            } else {
                m
            }
        });
        solid(drop.rect, [drop.radius; 4], own);
    }
}
