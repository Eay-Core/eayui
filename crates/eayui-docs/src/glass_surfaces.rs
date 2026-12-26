//! App-wide glass mode: decides which page surfaces turn into glass.
//!
//! The rule is one sheet of glass per card. The outermost framed surface of a
//! card becomes [`LiquidGlass`]; every themed fill inside it (toolbars, code
//! blocks, preview stages, inputs, buttons) becomes a see-through tint of the
//! same sheet instead of a second sheet or an opaque block. Anything that
//! floats above its card (a dropdown, a popover) starts a sheet of its own.
//! A device mockup is solid, and so is everything on its screen.

use crate::blocks::Tune;
use eayui_components::{DeviceMockup, LiquidGlass};
use eayui_core::{EayTheme, Gradient, Rgba, UiArena, UiNode};
use std::ops::Range;

/// A clickable surface with at least this many nodes inside is a card, not a button.
const CARD_MIN_DESCENDANTS: u32 = 8;

/// What glass mode does to a node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Role {
    /// Left as built.
    Keep,
    /// Already glass (set by the page itself); only retuned.
    Tuned,
    /// Becomes a sheet of glass (`thick` for elevated surfaces).
    Sheet {
        /// Uses the thicker, blurrier material.
        thick: bool,
    },
    /// Sits on a sheet: its fill becomes a see-through tint.
    Tint,
}

/// Which theme fill a node is painted with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fill {
    Surface,
    Elevated,
    Canvas,
}

/// The theme fill `node` is painted with, if any: the nearest of surface,
/// elevated and canvas (neighbouring tokens can be a shade apart).
fn themed_fill(node: &UiNode, theme: &EayTheme) -> Option<Fill> {
    let c = &theme.colors;
    let Some(bg) = node.style.bg else {
        return soft_gradient(node, theme).then_some(Fill::Surface);
    };
    if bg.a < 0.85 {
        return None;
    }
    let far = |t: Rgba| {
        (bg.r - t.r)
            .abs()
            .max((bg.g - t.g).abs())
            .max((bg.b - t.b).abs())
    };
    [
        (Fill::Elevated, far(c.elevated)),
        (Fill::Surface, far(c.surface)),
        (Fill::Canvas, far(c.canvas)),
    ]
    .into_iter()
    .filter(|&(_, d)| d < 0.03)
    .min_by(|a, b| a.1.total_cmp(&b.1))
    .map(|(fill, _)| fill)
}

/// Whether `node` is filled with a gentle linear gradient between shades of
/// the theme's own surfaces (a card with a sheen, not a coloured banner).
fn soft_gradient(node: &UiNode, theme: &EayTheme) -> bool {
    let c = &theme.colors;
    let Some(Gradient::Linear {
        stops, stop_count, ..
    }) = node.style.gradient.as_deref()
    else {
        return false;
    };
    stops.iter().take(*stop_count as usize).all(|stop| {
        let col = stop.color;
        col.a >= 0.6
            && [c.surface, c.elevated, c.canvas].iter().any(|t| {
                (col.r - t.r).abs() < 0.08
                    && (col.g - t.g).abs() < 0.08
                    && (col.b - t.b).abs() < 0.08
            })
    })
}

/// Decides the [`Role`] of every node in `range` (indexed from `range.start`).
pub(crate) fn plan_surfaces(nodes: &[UiNode], range: Range<usize>, theme: &EayTheme) -> Vec<Role> {
    let (start, len) = (range.start, range.len());
    let local = |id: usize| id.checked_sub(start).filter(|&i| i < len);
    // Children are built before their parent, so one forward pass counts
    // descendants and one backward pass hands state down from the parents.
    let mut parent = vec![usize::MAX; len];
    let mut inside = vec![0u32; len];
    for i in 0..len {
        for &child in &nodes[start + i].children {
            if let Some(ci) = local(child) {
                parent[ci] = i;
                inside[i] += 1 + inside[ci];
            }
        }
    }
    let mut roles = vec![Role::Keep; len];
    let mut on_sheet = vec![false; len];
    let mut in_device = vec![false; len];
    for i in (0..len).rev() {
        let node = &nodes[start + i];
        let style = &node.style;
        in_device[i] =
            DeviceMockup::is_frame(node) || parent[i] != usize::MAX && in_device[parent[i]];
        if in_device[i] {
            continue;
        }
        // A node with its own stacking order floats above its parent's sheet.
        let floats = style.z_index != 0;
        let under = !floats && parent[i] != usize::MAX && on_sheet[parent[i]];
        if style.liquid_glass.is_some() {
            roles[i] = Role::Tuned;
            on_sheet[i] = true;
            continue;
        }
        on_sheet[i] = under;
        let Some(fill) = themed_fill(node, theme) else {
            // A bare outline around themed fills (header strip + body) is the
            // card; without this its parts would each be judged on their own.
            let shell = !under
                && style.border_width > 0.0
                && style.bg.is_none()
                && style.gradient.is_none()
                && node.on_click.is_none()
                && node.children.iter().any(|&child| {
                    local(child).is_some_and(|_| themed_fill(&nodes[child], theme).is_some())
                });
            if shell {
                roles[i] = Role::Sheet { thick: false };
                on_sheet[i] = true;
            }
            continue;
        };
        if under {
            roles[i] = Role::Tint;
            continue;
        }
        let framed = style.border_width > 0.0 || style.border_sides.iter().any(|&w| w > 0.0);
        let is_card = node.on_click.is_none() || inside[i] >= CARD_MIN_DESCENDANTS;
        if framed && is_card {
            roles[i] = Role::Sheet {
                thick: fill == Fill::Elevated,
            };
            on_sheet[i] = true;
        }
    }
    roles
}

/// Applies glass mode to the page nodes in `range`.
pub(crate) fn glassify_page_surfaces(
    arena: &mut UiArena,
    range: Range<usize>,
    theme: &EayTheme,
    tune: Tune,
) {
    let dark = theme.is_dark();
    let regular = tune.tuned(LiquidGlass::REGULAR.dark(dark), false);
    let thick = tune.tuned(LiquidGlass::THICK.dark(dark), false);
    let roles = plan_surfaces(&arena.nodes, range.clone(), theme);
    for (node, role) in arena.nodes[range].iter_mut().zip(roles) {
        let style = &mut node.style;
        let fade = |style: &mut eayui_core::BoxStyle, alpha: f32| {
            let fill = style.bg.unwrap_or(theme.colors.surface);
            style.bg = Some(fill.with_alpha(alpha));
            style.gradient = None;
            // An opaque hover fill would paint the glass over.
            style.hover_bg = style.hover_bg.map(|h| h.with_alpha(h.a.min(0.35)));
            style.border_color = style.border_color.map(|b| b.with_alpha(b.a.min(0.55)));
        };
        match role {
            Role::Keep => {}
            Role::Tuned => {
                if let Some(glass) = style.liquid_glass.as_deref_mut() {
                    *glass = tune.tuned(*glass, false);
                }
            }
            Role::Sheet { thick: is_thick } => {
                style.liquid_glass = Some(Box::new(if is_thick { thick } else { regular }));
                fade(style, if dark { 0.22 } else { 0.34 });
            }
            Role::Tint => fade(style, if dark { 0.30 } else { 0.42 }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eayui_components::DeviceKind;
    use eayui_core::{NodeId, div};

    fn roles_of(arena: &UiArena, theme: &EayTheme, ids: &[NodeId]) -> Vec<Role> {
        let roles = plan_surfaces(&arena.nodes, 0..arena.nodes.len(), theme);
        ids.iter().map(|&id| roles[id]).collect()
    }

    #[test]
    fn a_card_should_be_one_sheet_with_its_inner_fills_tinted() {
        let t = EayTheme::dark();
        let c = &t.colors;
        let mut arena = UiArena::default();
        // A preview card: framed shell, toolbar strip, borderless stage, code block.
        let toolbar = div().bg(c.elevated).border(1.0, c.border).build(&mut arena);
        let stage = div().bg(c.canvas).build(&mut arena);
        let code = div().bg(c.canvas).border(1.0, c.border).build(&mut arena);
        let card = div()
            .bg(c.canvas)
            .border(1.0, c.border)
            .children([toolbar, stage, code])
            .build(&mut arena);
        assert_eq!(
            roles_of(&arena, &t, &[card, toolbar, stage, code]),
            vec![
                Role::Sheet { thick: false },
                Role::Tint,
                Role::Tint,
                Role::Tint
            ]
        );
    }

    #[test]
    fn an_outline_around_themed_parts_should_be_the_sheet() {
        let t = EayTheme::dark();
        let c = &t.colors;
        let mut arena = UiArena::default();
        let header = div().bg(c.surface).build(&mut arena);
        let body = div().bg(c.canvas).build(&mut arena);
        let shell = div()
            .border(1.0, c.border)
            .children([header, body])
            .build(&mut arena);
        // An outline around plain content is not a card.
        let label = div().build(&mut arena);
        let outline = div().border(1.0, c.border).child(label).build(&mut arena);
        assert_eq!(
            roles_of(&arena, &t, &[shell, header, body, outline]),
            vec![
                Role::Sheet { thick: false },
                Role::Tint,
                Role::Tint,
                Role::Keep
            ]
        );
    }

    #[test]
    fn buttons_stay_crisp_on_the_page_but_clickable_cards_turn_to_glass() {
        let t = EayTheme::dark();
        let c = &t.colors;
        let mut arena = UiArena::default();
        let label = div().build(&mut arena);
        let button = div()
            .bg(c.elevated)
            .border(1.0, c.border)
            .on_click(eayui_core::Action::from_id(1))
            .child(label)
            .build(&mut arena);
        let parts: Vec<NodeId> = (0..9).map(|_| div().build(&mut arena)).collect();
        let link_card = div()
            .bg(c.surface)
            .border(1.0, c.border)
            .on_click(eayui_core::Action::from_id(2))
            .children(parts)
            .build(&mut arena);
        // A card with a sheen between two surface shades is still a card.
        let parts: Vec<NodeId> = (0..9).map(|_| div().build(&mut arena)).collect();
        let sheen_card = div()
            .bg_linear(155.0, c.elevated, c.surface)
            .border(1.0, c.border)
            .on_click(eayui_core::Action::from_id(3))
            .children(parts)
            .build(&mut arena);
        assert_eq!(
            roles_of(&arena, &t, &[sheen_card]),
            vec![Role::Sheet { thick: false }]
        );
        // Unframed and off-theme fills are not surfaces.
        let plain = div().bg(c.surface).build(&mut arena);
        let accent = div().bg(c.accent).border(1.0, c.border).build(&mut arena);
        assert_eq!(
            roles_of(&arena, &t, &[button, link_card, plain, accent]),
            vec![
                Role::Keep,
                Role::Sheet { thick: false },
                Role::Keep,
                Role::Keep
            ]
        );
    }

    #[test]
    fn a_device_and_its_screen_stay_solid() {
        let t = EayTheme::dark();
        for kind in DeviceKind::ALL {
            let mut arena = UiArena::default();
            let card = div().bg(t.colors.surface).border(1.0, t.colors.border);
            let card = card.build(&mut arena);
            let device = DeviceMockup::new(kind, card).build(&mut arena, &t);
            let nodes = arena.nodes.len();
            div()
                .bg(t.colors.surface)
                .border(1.0, t.colors.border)
                .child(device)
                .build(&mut arena);
            let roles = plan_surfaces(&arena.nodes, 0..nodes + 1, &t);
            assert_eq!(roles[nodes], Role::Sheet { thick: false });
            assert!(roles[..nodes].iter().all(|r| *r == Role::Keep), "{kind:?}");
        }
    }

    #[test]
    fn a_floating_menu_should_get_its_own_sheet_and_explicit_glass_is_kept() {
        let t = EayTheme::dark();
        let c = &t.colors;
        let mut arena = UiArena::default();
        let item = div().bg(c.surface).build(&mut arena);
        let menu = div()
            .bg(c.elevated)
            .border(1.0, c.border)
            .z_index(60)
            .child(item)
            .build(&mut arena);
        let row = div().bg(c.surface).build(&mut arena);
        let panel = div()
            .liquid_glass(LiquidGlass::REGULAR)
            .children([menu, row])
            .build(&mut arena);
        assert_eq!(
            roles_of(&arena, &t, &[panel, row, menu, item]),
            vec![
                Role::Tuned,
                Role::Tint,
                Role::Sheet { thick: true },
                Role::Tint
            ]
        );
    }
}
