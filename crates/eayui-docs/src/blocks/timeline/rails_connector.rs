//! Connector segment drawn between timeline rail markers.

use super::*;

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
        102 => {
            let segs: Vec<NodeId> = (0..5)
                .map(|_| div().w(2.0).h(5.0).rounded(1.0).bg(rail_col).build(arena))
                .collect();
            div()
                .col()
                .grow(1.0)
                .items_center()
                .justify_center()
                .gap(4.0)
                .py(4.0)
                .children(segs)
                .build(arena)
        }
        // Dotted Path (103) & Vertical Dots (113)
        103 | 113 => {
            let count = if variant == 113 { 4 } else { 6 };
            let sz = if variant == 113 { 4.5 } else { 3.0 };
            let dots: Vec<NodeId> = (0..count)
                .map(|_| {
                    div()
                        .w(sz)
                        .h(sz)
                        .rounded(99.0)
                        .bg(rail_col.with_alpha(0.85))
                        .build(arena)
                })
                .collect();
            div()
                .col()
                .grow(1.0)
                .items_center()
                .justify_center()
                .gap(if variant == 113 { 6.0 } else { 4.0 })
                .py(4.0)
                .children(dots)
                .build(arena)
        }
        // Double Line (104): twin parallel tracks
        104 => div()
            .row()
            .grow(1.0)
            .min_h(26.0)
            .gap(3.0)
            .py(3.0)
            .children([
                div().w(1.5).h_full().bg(rail_col).build(arena),
                div()
                    .w(1.5)
                    .h_full()
                    .bg(rail_col.with_alpha(0.45))
                    .build(arena),
            ])
            .build(arena),
        // Gradient Connector (105)
        105 => div()
            .w(3.0)
            .grow(1.0)
            .min_h(28.0)
            .rounded(99.0)
            .bg_gradient(Gradient::linear_stops(
                180.0,
                &[c.accent, c.info, c.success],
            ))
            .build(arena),
        // Minimal Line (108): 1px hairline
        108 => div()
            .w(1.0)
            .grow(1.0)
            .min_h(24.0)
            .bg(if is_done {
                c.text_muted.with_alpha(0.5)
            } else {
                c.border
            })
            .build(arena),
        // Thick Rail (112): bold 5px spine
        112 => div()
            .w(5.0)
            .grow(1.0)
            .min_h(28.0)
            .rounded(99.0)
            .bg(if is_done { c.accent } else { c.border })
            .build(arena),
        // Standard crisp 2px rail
        _ => div()
            .w(2.0)
            .grow(1.0)
            .min_h(24.0)
            .bg(rail_col.with_alpha(if is_done { 0.85 } else { 0.45 }))
            .build(arena),
    }
}
