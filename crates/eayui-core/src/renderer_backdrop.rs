//! Backdrop surfaces (frosted blur and [`crate::LiquidGlass`]): emission and
//! the per-frame plan that decides which surfaces can share one snapshot of
//! the scene behind them.

use super::{BackdropBlurCmd, DrawCmd, FrameDrawList, RectInstance};
use crate::element::{NodeId, Rect, UiArena};
use crate::motion::Easing;
use crate::theme::Rgba;

/// Gaussian sigma per unit of blur radius, matching the softness of the
/// nine-tap kernel this replaced.
pub(crate) const BLUR_SIGMA_PER_RADIUS: f32 = 0.63;
/// Largest accepted blur radius in logical pixels.
pub(crate) const MAX_BLUR_RADIUS: f32 = 48.0;
/// Below this sigma (physical px) a blur is invisible and is skipped.
pub(crate) const MIN_SIGMA: f32 = 0.25;
/// A group stops accepting members once this many painted boxes sit between
/// its snapshot and the candidate; testing more costs more than it saves.
const MAX_DIRTY: usize = 2048;

/// Axis-aligned box as `[x0, y0, x1, y1]` in logical pixels.
pub(crate) type Aabb = [f32; 4];

/// Surfaces that read the same snapshot of the scene.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct BackdropGroup {
    /// Index of the command before which the snapshot is taken.
    pub start: usize,
    /// Box covering every member, lens padding included.
    pub region: Aabb,
    /// Blur radius shared by the members (logical px).
    pub blur_radius: f32,
}

/// Which backdrop commands draw this frame, and from which snapshot.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct BackdropPlan {
    /// Snapshots in command order.
    pub groups: Vec<BackdropGroup>,
    /// Group of each command (`None`: not a backdrop command, or off screen).
    pub group_of: Vec<Option<u32>>,
}

/// Gaussian sigma in physical pixels of a blur `radius` in logical pixels.
pub(crate) fn blur_sigma(radius: f32, scale: f32) -> f32 {
    radius.clamp(0.0, MAX_BLUR_RADIUS) * BLUR_SIGMA_PER_RADIUS * scale
}

/// Box of `rect` (`[x, y, w, h]`) grown by `pad`, after `transform`
/// (`[a, b, tx, ty]`).
pub(crate) fn transformed_aabb(rect: [f32; 4], transform: [f32; 4], pad: f32) -> Aabb {
    let (x0, y0) = (rect[0] - pad, rect[1] - pad);
    let (x1, y1) = (rect[0] + rect[2] + pad, rect[1] + rect[3] + pad);
    let [a, b, tx, ty] = transform;
    if (a - 1.0).abs() < 1e-4 && b.abs() < 1e-4 && tx.abs() < 1e-4 && ty.abs() < 1e-4 {
        return [x0, y0, x1, y1];
    }
    let mut out = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    for (x, y) in [(x0, y0), (x1, y0), (x0, y1), (x1, y1)] {
        let (px, py) = crate::element::transform::transform_point(transform, x, y);
        out = [
            out[0].min(px),
            out[1].min(py),
            out[2].max(px),
            out[3].max(py),
        ];
    }
    out
}

fn clip_to(b: Aabb, clip: Option<Rect>) -> Aabb {
    match clip {
        Some(c) => [
            b[0].max(c.x),
            b[1].max(c.y),
            b[2].min(c.x + c.width),
            b[3].min(c.y + c.height),
        ],
        None => b,
    }
}

fn is_empty(b: Aabb) -> bool {
    b[2] <= b[0] || b[3] <= b[1]
}

fn intersects(a: Aabb, b: Aabb) -> bool {
    a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
}

fn union(a: Aabb, b: Aabb) -> Aabb {
    [
        a[0].min(b[0]),
        a[1].min(b[1]),
        a[2].max(b[2]),
        a[3].max(b[3]),
    ]
}

fn area(b: Aabb) -> f32 {
    (b[2] - b[0]).max(0.0) * (b[3] - b[1]).max(0.0)
}

/// How far outside its outline a surface reads the backdrop.
fn lens_pad(cmd: &BackdropBlurCmd) -> f32 {
    cmd.glass
        .map_or(2.0, |g| g.outer_refraction + g.outer_depth + 8.0)
}

/// The group being filled, with everything painted since its snapshot.
struct Open {
    group: usize,
    /// Commands before this index are already in `dirty`.
    scanned: usize,
    dirty: Vec<Aabb>,
    /// Sum of the members' own areas (keeps far-apart surfaces separate).
    member_area: f32,
}

impl Open {
    /// Adds a painted box, folding it into the previous one when they touch
    /// (a label into its button, a glyph into its line).
    fn paint(&mut self, b: Aabb) {
        if is_empty(b) {
            return;
        }
        if let Some(last) = self.dirty.last_mut()
            && intersects(
                [last[0] - 1.0, last[1] - 1.0, last[2] + 1.0, last[3] + 1.0],
                b,
            )
        {
            *last = union(*last, b);
        } else {
            self.dirty.push(b);
        }
    }

    fn absorb(&mut self, list: &FrameDrawList, until: usize, scale: f32, view: Aabb) {
        for cmd in &list.commands[self.scanned..until] {
            if self.dirty.len() > MAX_DIRTY {
                break;
            }
            let on_screen = |b: Aabb, clip| {
                let b = clip_to(b, clip);
                [
                    b[0].max(view[0]),
                    b[1].max(view[1]),
                    b[2].min(view[2]),
                    b[3].min(view[3]),
                ]
            };
            match cmd {
                DrawCmd::Rects(batch) => {
                    for r in &list.rects[batch.range.start as usize..batch.range.end as usize] {
                        self.paint(on_screen(
                            transformed_aabb(r.rect, r.transform, 0.5),
                            batch.clip_rect,
                        ));
                    }
                }
                DrawCmd::Glyphs(batch) => {
                    for g in &list.glyphs[batch.range.start as usize..batch.range.end as usize] {
                        let rect = g.rect.map(|v| v / scale);
                        self.paint(on_screen(
                            transformed_aabb(rect, g.transform, 0.5),
                            batch.clip_rect,
                        ));
                    }
                }
                DrawCmd::Image(idx) => {
                    let item = &list.images[*idx as usize];
                    self.paint(on_screen(
                        transformed_aabb(item.instance.rect, item.instance.transform, 0.5),
                        item.clip_rect,
                    ));
                }
                // Members add their own face in `plan_backdrops`.
                DrawCmd::BackdropBlur(_) => {}
            }
        }
        self.scanned = until;
    }
}

/// Plans this frame's backdrop snapshots.
///
/// A surface joins the previous snapshot when it wants the same blur and
/// nothing painted since that snapshot lies under it; otherwise it starts a
/// new one. A row of glass buttons therefore costs one snapshot, while glass
/// stacked on glass still sees the glass beneath. Surfaces outside the
/// viewport or their clip are dropped.
pub(crate) fn plan_backdrops(
    list: &FrameDrawList,
    scale: f32,
    viewport_w: f32,
    viewport_h: f32,
) -> BackdropPlan {
    let view = [0.0, 0.0, viewport_w, viewport_h];
    let mut plan = BackdropPlan {
        groups: Vec::new(),
        group_of: vec![None; list.commands.len()],
    };
    let mut open: Option<Open> = None;
    for (idx, cmd) in list.commands.iter().enumerate() {
        let DrawCmd::BackdropBlur(b) = cmd else {
            continue;
        };
        let face = clip_to(
            clip_to(transformed_aabb(b.rect, b.transform, 0.0), b.clip_rect),
            Some(Rect {
                x: 0.0,
                y: 0.0,
                width: viewport_w,
                height: viewport_h,
            }),
        );
        let sharp = blur_sigma(b.blur_radius, scale) < MIN_SIGMA;
        if is_empty(face) || (sharp && b.glass.is_none()) {
            continue;
        }
        let padded = clip_to(
            transformed_aabb(b.rect, b.transform, lens_pad(b)),
            Some(Rect {
                x: 0.0,
                y: 0.0,
                width: viewport_w,
                height: viewport_h,
            }),
        );
        let joined = open.as_mut().is_some_and(|o| {
            o.absorb(list, idx, scale, view);
            let g = &plan.groups[o.group];
            let same_blur = if sharp {
                blur_sigma(g.blur_radius, scale) < MIN_SIGMA
            } else {
                (g.blur_radius - b.blur_radius).abs() < 0.01
            };
            let probe = [face[0] - 1.0, face[1] - 1.0, face[2] + 1.0, face[3] + 1.0];
            same_blur
                && o.dirty.len() <= MAX_DIRTY
                && !o.dirty.iter().any(|d| intersects(*d, probe))
                && area(union(g.region, padded)) <= 2.0 * (o.member_area + area(padded))
        });
        if let (true, Some(o)) = (joined, open.as_mut()) {
            let g = &mut plan.groups[o.group];
            g.region = union(g.region, padded);
            o.member_area += area(padded);
            o.dirty.push(face);
        } else {
            plan.groups.push(BackdropGroup {
                start: idx,
                region: padded,
                blur_radius: b.blur_radius.clamp(0.0, MAX_BLUR_RADIUS),
            });
            open = Some(Open {
                group: plan.groups.len() - 1,
                scanned: idx + 1,
                dirty: vec![face],
                member_area: area(padded),
            });
        }
        if let Some(o) = open.as_mut() {
            o.scanned = idx + 1;
            plan.group_of[idx] = Some(o.group as u32);
        }
    }
    plan
}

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

/// Emits the backdrop of `node_id`, if it has one: a blur / glass command, or
/// an opaque fill when the arena asks for reduced transparency.
#[allow(clippy::too_many_arguments)]
pub(super) fn emit_backdrop(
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
    let glass = node.style.liquid_glass;
    if (node.style.backdrop_blur <= 0.0 && glass.is_none())
        || bounds.width <= 0.5
        || bounds.height <= 0.5
    {
        return;
    }
    let rect = [bounds.x, bounds.y, bounds.width, bounds.height];
    if arena.reduced_transparency {
        let (fill, edge) = solid_surface(arena.solid_surface, glass);
        // Like the glass it replaces, the fill must cover text painted before
        // it, and a layer draws its shapes before its text.
        draw_list.flush_layer();
        draw_list.push_rect(
            node.clip_rect,
            RectInstance {
                rect,
                fill_color: fill.with_alpha(opacity).to_array(),
                border_color: edge.with_alpha(edge.a * opacity).to_array(),
                params: [0.0; 4],
                radii,
                border_widths: [1.0; 4],
                transform,
                clip_rect: rounded_clip.0,
                clip_radii: rounded_clip.1,
                grad_color1: [0.0; 4],
                grad_color2: [0.0; 4],
                grad_params: [0.0; 4],
                grad_color3: [0.0; 4],
                grad_color4: [0.0; 4],
            },
        );
        return;
    }
    let press = arena.node_press_progress.get(&node_id).copied();
    draw_list.push_backdrop_blur(BackdropBlurCmd {
        clip_rect: node.clip_rect,
        rect,
        radii,
        blur_radius: glass.map_or(node.style.backdrop_blur, |g| g.blur),
        rounded_clip_rect: rounded_clip.0,
        rounded_clip_radii: rounded_clip.1,
        transform,
        glass,
        press: press.map_or(0.0, |t| Easing::EaseOut.apply(t)),
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::element::div;
    use crate::layout::compute_layout;
    use crate::renderer::collect_instances;
    use crate::text::TextEngine;
    use crate::{DivBuilder, LiquidGlass};

    /// Lays `root` out in an 800x600 window and plans its backdrops at 2x.
    fn plan_of(arena: &mut UiArena, root: DivBuilder) -> (FrameDrawList, BackdropPlan) {
        let mut engine = TextEngine::new();
        let mut list = FrameDrawList::default();
        let root = root.w(800.0).h(600.0).build(arena);
        compute_layout(arena, root, 800.0, 600.0, &mut engine).expect("layout succeeds");
        collect_instances(arena, root, 2.0, &mut engine, &mut list);
        let plan = plan_backdrops(&list, 2.0, 800.0, 600.0);
        (list, plan)
    }

    fn glass_button(arena: &mut UiArena) -> NodeId {
        let label = div().w(30.0).h(10.0).bg(Rgba::rgba8(255, 255, 255, 255));
        let label = label.build(arena);
        div()
            .w(60.0)
            .h(32.0)
            .p(8.0)
            .liquid_glass(LiquidGlass::REGULAR)
            .child(label)
            .build(arena)
    }

    #[test]
    fn neighbouring_glass_should_share_one_snapshot() {
        let mut arena = UiArena::default();
        let buttons: Vec<NodeId> = (0..10).map(|_| glass_button(&mut arena)).collect();
        let (list, plan) = plan_of(&mut arena, div().row().gap(8.0).children(buttons));
        let members = plan.group_of.iter().flatten().count();
        assert_eq!((plan.groups.len(), members), (1, 10));
        // The snapshot is taken before the first surface and covers all of them.
        assert!(matches!(
            list.commands[plan.groups[0].start],
            DrawCmd::BackdropBlur(_)
        ));
        let region = plan.groups[0].region;
        assert!(region[0] <= 0.0 && region[2] >= 10.0 * 60.0 + 9.0 * 8.0);
    }

    #[test]
    fn glass_on_glass_should_see_the_glass_beneath_it() {
        let mut arena = UiArena::default();
        let button = glass_button(&mut arena);
        let panel = div()
            .p(20.0)
            .liquid_glass(LiquidGlass::REGULAR)
            .child(button)
            .build(&mut arena);
        let (_, plan) = plan_of(&mut arena, div().child(panel));
        assert_eq!(plan.groups.len(), 2);
    }

    #[test]
    fn a_different_blur_should_take_its_own_snapshot() {
        let mut arena = UiArena::default();
        let a = div().w(60.0).h(32.0).backdrop_blur(14.0).build(&mut arena);
        let b = div().w(60.0).h(32.0).backdrop_blur(14.0).build(&mut arena);
        let c = div().w(60.0).h(32.0).backdrop_blur(6.0).build(&mut arena);
        let (_, plan) = plan_of(&mut arena, div().row().gap(8.0).children([a, b, c]));
        let radii: Vec<f32> = plan.groups.iter().map(|g| g.blur_radius).collect();
        assert_eq!(radii, vec![14.0, 6.0]);
    }

    #[test]
    fn surfaces_far_apart_should_not_share_a_screen_sized_snapshot() {
        let mut arena = UiArena::default();
        let a = glass_button(&mut arena);
        let b = glass_button(&mut arena);
        let root = div().row().justify_between().items_end().children([a, b]);
        let (_, plan) = plan_of(&mut arena, root);
        assert_eq!(plan.groups.len(), 2);
    }

    #[test]
    fn off_screen_and_invisible_surfaces_should_be_dropped() {
        let mut arena = UiArena::default();
        let off = div()
            .absolute()
            .inset(Some(900.0), None, None, Some(0.0))
            .w(60.0)
            .h(32.0)
            .liquid_glass(LiquidGlass::REGULAR)
            .build(&mut arena);
        // Too faint to see, and no glass to draw either.
        let faint = div().w(60.0).h(32.0).backdrop_blur(0.1).build(&mut arena);
        let (list, plan) = plan_of(&mut arena, div().children([off, faint]));
        assert!(list.has_backdrop_blur);
        assert!(plan.groups.is_empty() && plan.group_of.iter().all(Option::is_none));
    }

    #[test]
    fn reduced_transparency_should_paint_opaque_fills_instead() {
        let mut arena = UiArena {
            reduced_transparency: true,
            solid_surface: Rgba::rgba8(240, 240, 240, 255),
            ..Default::default()
        };
        let light = div().w(60.0).h(32.0).backdrop_blur(14.0).build(&mut arena);
        let dark = div()
            .w(60.0)
            .h(32.0)
            .liquid_glass(LiquidGlass::REGULAR.dark(true))
            .build(&mut arena);
        let (list, _) = plan_of(&mut arena, div().children([light, dark]));
        assert!(!list.has_backdrop_blur);
        let fills: Vec<[f32; 4]> = list.rects.iter().map(|r| r.fill_color).collect();
        assert_eq!(fills.len(), 2);
        assert!(fills.iter().all(|f| f[3] == 1.0));
        // The frosted surface takes the theme fill; forced-dark glass stays dark.
        assert!(fills[0][0] > 0.9 && fills[1][0] < 0.2);
    }

    #[test]
    fn reduced_transparency_fill_should_cover_text_painted_before_it() {
        let mut arena = UiArena {
            reduced_transparency: true,
            ..Default::default()
        };
        let white = Rgba::rgba8(255, 255, 255, 255);
        let behind = crate::element::text(&mut arena, "behind", white, 16.0);
        let surface = div()
            .absolute()
            .inset_all(0.0)
            .liquid_glass(LiquidGlass::REGULAR)
            .build(&mut arena);
        let (list, _) = plan_of(&mut arena, div().children([behind, surface]));
        let order: Vec<bool> = list
            .commands
            .iter()
            .map(|c| matches!(c, DrawCmd::Glyphs(_)))
            .collect();
        assert_eq!(
            order,
            vec![true, false],
            "text first, then the fill over it"
        );
    }

    #[test]
    fn transformed_aabb_should_follow_scale_and_rotation() {
        let rect = [10.0, 20.0, 40.0, 20.0];
        assert_eq!(
            transformed_aabb(rect, crate::element::transform::TRANSFORM_IDENTITY, 2.0),
            [8.0, 18.0, 52.0, 42.0]
        );
        // A quarter turn about the centre swaps width and height.
        let turned = transformed_aabb(
            rect,
            crate::element::transform::transform_around_pivot(
                30.0,
                30.0,
                1.0,
                std::f32::consts::FRAC_PI_2,
            ),
            0.0,
        );
        let want = [20.0, 10.0, 40.0, 50.0];
        assert!(turned.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-3));
        let doubled = transformed_aabb(
            rect,
            crate::element::transform::transform_around_pivot(30.0, 30.0, 2.0, 0.0),
            0.0,
        );
        assert_eq!(doubled, [-10.0, 10.0, 70.0, 50.0]);
    }
}
