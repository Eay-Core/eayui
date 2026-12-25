//! Estimates how bright the page behind a node is, from the draw list instead
//! of the GPU, so glass and its labels can switch between light and dark
//! ([`crate::DivBuilder::watch_backdrop`]).

use super::super::{DrawCmd, FrameDrawList, ImageDrawItem, RectInstance};
use crate::element::transform::inverse_transform_point;
use crate::element::{ImageRegistry, Rect};

/// Sample points along the width and the height.
const GRID: (usize, usize) = (8, 3);

fn over(under: &mut [f32; 3], color: [f32; 3], alpha: f32) {
    for (u, c) in under.iter_mut().zip(color) {
        *u += (c - *u) * alpha.clamp(0.0, 1.0);
    }
}

/// Position of the screen point in `rect` after `transform`, as 0..1 of its size.
fn uv_in(rect: [f32; 4], transform: [f32; 4], x: f32, y: f32) -> Option<[f32; 2]> {
    let (x, y) = inverse_transform_point(transform, x, y)?;
    let uv = [
        (x - rect[0]) / rect[2].max(0.01),
        (y - rect[1]) / rect[3].max(0.01),
    ];
    uv.iter().all(|v| (0.0..=1.0).contains(v)).then_some(uv)
}

/// Colour of a filled rect at `uv`, following `gradient_color` in `shader.wgsl`.
fn fill_at(r: &RectInstance, uv: [f32; 2]) -> [f32; 4] {
    let [kind, a, b, c] = r.grad_params;
    if kind < 0.5 {
        return r.fill_color;
    }
    let tier = (kind / 10.0).floor();
    let stops = [
        r.fill_color,
        r.grad_color1,
        r.grad_color2,
        r.grad_color3,
        r.grad_color4,
    ];
    let t = match kind - tier * 10.0 {
        k if k < 1.5 => {
            let (sin, cos) = a.sin_cos();
            let along = (uv[0] - 0.5) * sin - (uv[1] - 0.5) * cos;
            along / (sin.abs() + cos.abs()).max(1e-4) + 0.5
        }
        k if k < 2.5 => (uv[0] - a).hypot(uv[1] - b) / c.max(1e-4),
        _ => (((uv[0] - a).atan2(b - uv[1]) - c) / std::f32::consts::TAU).rem_euclid(1.0),
    };
    let last = (tier + 1.0).clamp(1.0, 4.0);
    let at = t.clamp(0.0, 1.0) * last;
    let i = (at as usize).min(last as usize - 1);
    std::array::from_fn(|n| stops[i][n] + (stops[i + 1][n] - stops[i][n]) * (at - i as f32))
}

fn texel(images: &ImageRegistry, item: &ImageDrawItem, uv: [f32; 2]) -> Option<[f32; 4]> {
    let data = images.get(item.image_id)?;
    let [u0, v0, u1, v1] = item.instance.uv_rect;
    let at = |lo: f32, hi: f32, t: f32, size: u32| {
        ((lo + (hi - lo) * t) * size as f32).clamp(0.0, size as f32 - 1.0) as usize
    };
    let (x, y) = (
        at(u0, u1, uv[0], data.width),
        at(v0, v1, uv[1], data.height),
    );
    let i = (y * data.width as usize + x) * 4;
    let px = data.pixels.get(i..i + 4)?;
    let tint = item.instance.tint;
    Some(std::array::from_fn(|n| f32::from(px[n]) / 255.0 * tint[n]))
}

/// Mean brightness (0..1) of what `list` has painted under `rect` so far, on a
/// page of colour `canvas`.
///
/// shortcut: text, rounded corners and glass below are ignored; read the
/// snapshot back from the GPU if a surface ever needs an exact value.
pub(super) fn backdrop_luma(
    list: &FrameDrawList,
    images: &ImageRegistry,
    canvas: [f32; 3],
    rect: Rect,
) -> f32 {
    let (nx, ny) = GRID;
    let points: Vec<(f32, f32)> = (0..nx * ny)
        .map(|i| {
            (
                rect.x + rect.width * ((i % nx) as f32 + 0.5) / nx as f32,
                rect.y + rect.height * ((i / nx) as f32 + 0.5) / ny as f32,
            )
        })
        .collect();
    let mut colors = vec![canvas; points.len()];
    let inside = |clip: Option<Rect>, x: f32, y: f32| clip.is_none_or(|c| c.contains(x, y));
    for cmd in &list.commands {
        match cmd {
            DrawCmd::Rects(batch) => {
                for r in &list.rects[batch.range.start as usize..batch.range.end as usize] {
                    // Shapes (params.w) and soft shadows (params.x) cover little.
                    if r.params[0] != 0.0 || r.params[3] != 0.0 {
                        continue;
                    }
                    for (&(x, y), under) in points.iter().zip(&mut colors) {
                        if inside(batch.clip_rect, x, y)
                            && let Some(uv) = uv_in(r.rect, r.transform, x, y)
                        {
                            let [cr, cg, cb, a] = fill_at(r, uv);
                            over(under, [cr, cg, cb], a);
                        }
                    }
                }
            }
            DrawCmd::Image(idx) => {
                let item = &list.images[*idx as usize];
                for (&(x, y), under) in points.iter().zip(&mut colors) {
                    if inside(item.clip_rect, x, y)
                        && let Some(uv) = uv_in(item.instance.rect, item.instance.transform, x, y)
                        && let Some([cr, cg, cb, a]) = texel(images, item, uv)
                    {
                        over(under, [cr, cg, cb], a);
                    }
                }
            }
            DrawCmd::Glyphs(_) | DrawCmd::BackdropBlur(_) => {}
        }
    }
    let sum: f32 = colors
        .iter()
        .map(|c| 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2])
        .sum();
    sum / colors.len() as f32
}

#[cfg(test)]
mod tests {
    use crate::layout::compute_layout;
    use crate::renderer::{FrameDrawList, collect_instances};
    use crate::text::TextEngine;
    use crate::{Gradient, Rgba, UiArena, div};

    /// One frame of a watched bar over `page`; the darkness the next frame would use.
    fn frame(arena: &mut UiArena, page: crate::DivBuilder) -> f32 {
        arena.clear();
        let t = arena.backdrop_darkness(4, false);
        let bar = div()
            .absolute()
            .inset(Some(60.0), None, None, Some(0.0))
            .w(100.0)
            .h(30.0)
            .watch_backdrop(4);
        let bar = bar.build(arena);
        let page = page.absolute().inset_all(0.0).build(arena);
        let root = div().w(100.0).h(100.0).children([page, bar]).build(arena);
        let mut engine = TextEngine::new();
        compute_layout(arena, root, 100.0, 100.0, &mut engine).expect("layout");
        let mut list = FrameDrawList::default();
        collect_instances(arena, root, 1.0, &mut engine, &mut list);
        t
    }

    #[test]
    fn a_dark_page_turns_the_glass_dark_and_asks_for_the_frame_that_shows_it() {
        let gray = |v: u8| div().bg(Rgba::rgba8(v, v, v, 255));
        let mut arena = UiArena::default();
        assert_eq!(frame(&mut arena, gray(20)), 0.0);
        assert!(arena.has_pending_motion() && !arena.can_skip_view(true, false));
        frame(&mut arena, gray(20));
        for _ in 0..120 {
            arena.step_animations(1.0 / 60.0);
        }
        assert_eq!(frame(&mut arena, gray(20)), 1.0);
        assert!(!arena.has_pending_motion());
        // Mid gray is no reason to change sides, white is.
        frame(&mut arena, gray(128));
        assert!(!arena.has_pending_motion());
        frame(&mut arena, gray(250));
        assert!(arena.has_pending_motion());
    }

    #[test]
    fn a_gradient_counts_where_the_bar_is() {
        let (black, white) = (Rgba::rgba8(0, 0, 0, 255), Rgba::rgba8(255, 255, 255, 255));
        let mut arena = UiArena::default();
        frame(
            &mut arena,
            div().bg_gradient(Gradient::linear(180.0, white, black)),
        );
        assert!(arena.has_pending_motion(), "dark at the bottom");
        let mut arena = UiArena::default();
        frame(
            &mut arena,
            div().bg_gradient(Gradient::linear(180.0, black, white)),
        );
        assert!(!arena.has_pending_motion(), "light at the bottom");
    }
}
