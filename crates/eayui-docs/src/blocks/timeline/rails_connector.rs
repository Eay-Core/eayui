//! Connector segment drawn between timeline rail markers.

use super::*;
use eayui_components::ui;

pub(super) fn build_connector(
    arena: &mut UiArena,
    t: &EayTheme,
    variant: usize,
    rail_col: Rgba,
    is_done: bool,
) -> NodeId {
    let c = &t.colors;
    match variant {
        // Dashed Line (102): vertical dash segments
        102 => ui!(arena, t =>
            Column(
                grow: 1.0,
                items_center,
                justify_center,
                gap: 4.0,
                py: 4.0,
                children: [
                    for _ in 0..5 {
                        Container(w: 2.0, h: 5.0, rounded: 1.0, bg: rail_col)
                    }
                ],
            )
        ),
        // Dotted Path (103) & Vertical Dots (113)
        103 | 113 => {
            let count = if variant == 113 { 4 } else { 6 };
            let sz = if variant == 113 { 4.5 } else { 3.0 };
            ui!(arena, t =>
                Column(
                    grow: 1.0,
                    items_center,
                    justify_center,
                    gap: if variant == 113 { 6.0 } else { 4.0 },
                    py: 4.0,
                    children: [
                        for _ in 0..count {
                            Container(w: sz, h: sz, rounded: 99.0, bg: rail_col.with_alpha(0.85))
                        }
                    ],
                )
            )
        }
        // Double Line (104): twin parallel tracks
        104 => ui!(arena, t =>
            Row(
                grow: 1.0,
                min_h: 26.0,
                gap: 3.0,
                py: 3.0,
                children: [
                    Container(w: 1.5, h_full, bg: rail_col),
                    Container(w: 1.5, h_full, bg: rail_col.with_alpha(0.45)),
                ],
            )
        ),
        // Gradient Connector (105)
        105 => ui!(arena, t =>
            Container(
                w: 3.0,
                grow: 1.0,
                min_h: 28.0,
                rounded: 99.0,
                bg_gradient: Gradient::linear_stops(180.0, &[c.accent, c.info, c.success]),
            )
        ),
        // Minimal Line (108): 1px hairline
        108 => ui!(arena, t =>
            Container(
                w: 1.0,
                grow: 1.0,
                min_h: 24.0,
                bg: if is_done { c.text_muted.with_alpha(0.5) } else { c.border },
            )
        ),
        // Thick Rail (112): bold 5px spine
        112 => ui!(arena, t =>
            Container(
                w: 5.0,
                grow: 1.0,
                min_h: 28.0,
                rounded: 99.0,
                bg: if is_done { c.accent } else { c.border },
            )
        ),
        // Standard crisp 2px rail
        _ => ui!(arena, t =>
            Container(
                w: 2.0,
                grow: 1.0,
                min_h: 24.0,
                bg: rail_col.with_alpha(if is_done { 0.85 } else { 0.45 }),
            )
        ),
    }
}
