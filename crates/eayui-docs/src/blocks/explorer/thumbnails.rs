//! Live-themed GPU miniature preview thumbnails for the `/blocks` "All Blocks" & category gallery cards.

use crate::blocks::catalog::{BlockCategory, BlockEntry};
use eayui_core::{BorderSides, EayTheme, Gradient, NodeId, Rgba, UiArena, div};

/// Renders an 86px-tall live-themed schematic preview thumbnail tailored to `entry`'s category.
pub(super) fn render_block_thumbnail(
    arena: &mut UiArena,
    t: &EayTheme,
    entry: &BlockEntry,
) -> NodeId {
    let c = &t.colors;
    let bar = |arena: &mut UiArena, w: f32, h: f32, col: Rgba| -> NodeId {
        div().w(w).h(h).rounded(3.0).bg(col).build(arena)
    };

    let content = match entry.category {
        BlockCategory::Sidebar => {
            let right_side = entry.slug.contains("right");
            let rail_w = if entry.slug.contains("icon")
                || entry.slug.contains("tooltip")
                || entry.slug.contains("peek")
                || entry.slug == "sidebar-07"
            {
                24.0
            } else {
                58.0
            };
            let rail = div()
                .col()
                .w(rail_w)
                .h_full()
                .p(6.0)
                .gap(4.0)
                .bg(c.surface)
                .border_sides(if right_side {
                    BorderSides::only(0.0, 0.0, 0.0, 1.0, c.border)
                } else {
                    BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border)
                })
                .children([
                    bar(arena, (rail_w - 14.0).max(10.0), 6.0, c.accent),
                    bar(arena, (rail_w - 16.0).max(10.0), 4.0, c.border_strong),
                    bar(arena, (rail_w - 20.0).max(10.0), 4.0, c.border),
                    bar(arena, (rail_w - 14.0).max(10.0), 4.0, c.border),
                ])
                .build(arena);
            let main = div()
                .col()
                .grow(1.0)
                .h_full()
                .p(8.0)
                .gap(5.0)
                .children([
                    bar(arena, 56.0, 6.0, c.text_muted),
                    div()
                        .row()
                        .w_full()
                        .grow(1.0)
                        .gap(5.0)
                        .children([
                            div()
                                .grow(1.0)
                                .h_full()
                                .rounded(4.0)
                                .bg(c.surface)
                                .border(1.0, c.border)
                                .build(arena),
                            div()
                                .grow(1.0)
                                .h_full()
                                .rounded(4.0)
                                .bg(c.surface)
                                .border(1.0, c.border)
                                .build(arena),
                        ])
                        .build(arena),
                ])
                .build(arena);
            let kids = if right_side {
                [main, rail]
            } else {
                [rail, main]
            };
            div().row().w_full().h_full().children(kids).build(arena)
        }
        BlockCategory::Dashboard | BlockCategory::Stats | BlockCategory::Billing => {
            let heights = [16.0_f32, 26.0, 20.0, 34.0, 28.0, 38.0];
            let bars: Vec<NodeId> = heights
                .iter()
                .enumerate()
                .map(|(i, &h)| {
                    div()
                        .grow(1.0)
                        .h(h)
                        .rounded(2.5)
                        .bg(if i == 5 { c.accent } else { c.border_strong })
                        .build(arena)
                })
                .collect();
            div()
                .col()
                .w_full()
                .h_full()
                .p(8.0)
                .gap(6.0)
                .children([
                    div()
                        .row()
                        .w_full()
                        .gap(5.0)
                        .children([
                            div()
                                .grow(1.0)
                                .h(14.0)
                                .rounded(4.0)
                                .bg(c.surface)
                                .border(1.0, c.border)
                                .build(arena),
                            div()
                                .grow(1.0)
                                .h(14.0)
                                .rounded(4.0)
                                .bg(c.surface)
                                .border(1.0, c.border)
                                .build(arena),
                            div()
                                .grow(1.0)
                                .h(14.0)
                                .rounded(4.0)
                                .bg(c.surface)
                                .border(1.0, c.border)
                                .build(arena),
                        ])
                        .build(arena),
                    div()
                        .row()
                        .w_full()
                        .grow(1.0)
                        .items_end()
                        .gap(4.0)
                        .px(6.0)
                        .py(4.0)
                        .rounded(4.0)
                        .bg(c.surface)
                        .border(1.0, c.border)
                        .children(bars)
                        .build(arena),
                ])
                .build(arena)
        }
        BlockCategory::Timeline => div()
            .row()
            .w_full()
            .h_full()
            .items_stretch()
            .p(10.0)
            .gap(10.0)
            .children([
                div()
                    .col()
                    .w(14.0)
                    .items_center()
                    .children([
                        div().w(8.0).h(8.0).rounded(99.0).bg(c.accent).build(arena),
                        div()
                            .w(2.0)
                            .grow(1.0)
                            .bg(c.accent.with_alpha(0.55))
                            .build(arena),
                        div()
                            .w(7.0)
                            .h(7.0)
                            .rounded(99.0)
                            .bg(c.border_strong)
                            .build(arena),
                        div().w(2.0).grow(1.0).bg(c.border).build(arena),
                        div()
                            .w(7.0)
                            .h(7.0)
                            .rounded(99.0)
                            .bg(c.border_strong)
                            .build(arena),
                    ])
                    .build(arena),
                div()
                    .col()
                    .grow(1.0)
                    .justify_between()
                    .gap(5.0)
                    .children([
                        div()
                            .col()
                            .w_full()
                            .p(5.0)
                            .gap(3.0)
                            .rounded(4.0)
                            .bg(c.surface)
                            .border(1.0, c.accent.with_alpha(0.6))
                            .children([
                                bar(arena, 62.0, 4.5, c.accent),
                                bar(arena, 96.0, 3.5, c.border_strong),
                            ])
                            .build(arena),
                        div()
                            .col()
                            .w_full()
                            .p(5.0)
                            .gap(3.0)
                            .rounded(4.0)
                            .bg(c.surface)
                            .border(1.0, c.border)
                            .children([
                                bar(arena, 54.0, 4.5, c.text_muted),
                                bar(arena, 82.0, 3.5, c.border),
                            ])
                            .build(arena),
                    ])
                    .build(arena),
            ])
            .build(arena),
        BlockCategory::DeviceMockups => div()
            .row()
            .w_full()
            .h_full()
            .items_end()
            .justify_center()
            .gap(10.0)
            .p(10.0)
            .bg_gradient(Gradient::radial_stops(
                [0.5, 0.35],
                0.85,
                &[c.accent.with_alpha(0.22), c.canvas],
            ))
            .children([
                // Mini 3D laptop silhouette
                div()
                    .col()
                    .items_center()
                    .rotate(2.0)
                    .children([
                        div()
                            .w(66.0)
                            .h(42.0)
                            .p(3.0)
                            .rounded_t(5.0)
                            .bg(c.border_strong)
                            .child(
                                div()
                                    .w_full()
                                    .h_full()
                                    .rounded(3.0)
                                    .bg(c.surface)
                                    .p(4.0)
                                    .gap(3.0)
                                    .col()
                                    .children([
                                        bar(arena, 26.0, 4.0, c.accent),
                                        bar(arena, 44.0, 4.0, c.border_strong),
                                        bar(arena, 34.0, 4.0, c.border),
                                    ])
                                    .build(arena),
                            )
                            .build(arena),
                        div()
                            .w(80.0)
                            .h(6.0)
                            .rounded_b(5.0)
                            .bg(c.text_muted.with_alpha(0.65))
                            .build(arena),
                    ])
                    .build(arena),
                // Mini 3D phone silhouette
                div()
                    .col()
                    .w(26.0)
                    .h(52.0)
                    .p(2.5)
                    .rounded(7.0)
                    .bg(c.border_strong)
                    .rotate(-3.0)
                    .child(
                        div()
                            .col()
                            .items_center()
                            .w_full()
                            .h_full()
                            .p(3.0)
                            .gap(3.0)
                            .rounded(5.0)
                            .bg(c.surface)
                            .children([
                                bar(arena, 10.0, 2.5, c.canvas),
                                bar(arena, 14.0, 4.0, c.accent),
                                bar(arena, 14.0, 12.0, c.elevated),
                            ])
                            .build(arena),
                    )
                    .build(arena),
            ])
            .build(arena),
        BlockCategory::LiquidGlass => div()
            .row()
            .w_full()
            .h_full()
            .items_center()
            .justify_center()
            .gap(8.0)
            .p(10.0)
            .bg_gradient(Gradient::linear_stops(
                135.0,
                &[
                    Rgba::hex(0x1E293B),
                    Rgba::hex(0x4F46E5),
                    Rgba::hex(0xC084FC),
                ],
            ))
            .children([
                div()
                    .w(68.0)
                    .h(46.0)
                    .rounded(12.0)
                    .bg(Rgba::hex(0xFFFFFF).with_alpha(0.22))
                    .border(1.0, Rgba::hex(0xFFFFFF).with_alpha(0.45))
                    .build(arena),
                div()
                    .w(46.0)
                    .h(46.0)
                    .rounded(12.0)
                    .bg(Rgba::hex(0xFFFFFF).with_alpha(0.16))
                    .border(1.0, Rgba::hex(0xFFFFFF).with_alpha(0.38))
                    .build(arena),
            ])
            .build(arena),
        BlockCategory::Hero | BlockCategory::About | BlockCategory::Cta => div()
            .col()
            .w_full()
            .h_full()
            .items_center()
            .justify_center()
            .gap(6.0)
            .p(10.0)
            .children([
                bar(arena, 42.0, 5.0, c.accent.with_alpha(0.45)),
                bar(arena, 118.0, 8.0, c.text_secondary),
                bar(arena, 86.0, 5.0, c.border_strong),
                div()
                    .row()
                    .gap(6.0)
                    .pt(2.0)
                    .children([
                        bar(arena, 38.0, 11.0, c.accent),
                        bar(arena, 34.0, 11.0, c.elevated),
                    ])
                    .build(arena),
            ])
            .build(arena),
        BlockCategory::Kanban
        | BlockCategory::Features
        | BlockCategory::Pricing
        | BlockCategory::Testimonials => div()
            .row()
            .w_full()
            .h_full()
            .p(8.0)
            .gap(6.0)
            .children([0, 1, 2].map(|i| {
                div()
                    .col()
                    .grow(1.0)
                    .h_full()
                    .p(6.0)
                    .gap(4.0)
                    .rounded(5.0)
                    .bg(c.surface)
                    .border(1.0, if i == 1 { c.accent } else { c.border })
                    .children([
                        bar(
                            arena,
                            28.0,
                            5.0,
                            if i == 1 { c.accent } else { c.text_muted },
                        ),
                        bar(arena, 40.0, 4.0, c.border_strong),
                        bar(arena, 32.0, 4.0, c.border),
                    ])
                    .build(arena)
            }))
            .build(arena),
        BlockCategory::Navbar | BlockCategory::Banner | BlockCategory::Footer => div()
            .col()
            .w_full()
            .h_full()
            .justify_between()
            .p(8.0)
            .children([
                div()
                    .row()
                    .w_full()
                    .h(20.0)
                    .items_center()
                    .justify_between()
                    .px(8.0)
                    .rounded(5.0)
                    .bg(c.surface)
                    .border(1.0, c.border_strong)
                    .children([
                        bar(arena, 26.0, 5.0, c.accent),
                        div()
                            .row()
                            .gap(5.0)
                            .children([
                                bar(arena, 18.0, 4.0, c.border_strong),
                                bar(arena, 18.0, 4.0, c.border_strong),
                                bar(arena, 20.0, 7.0, c.accent),
                            ])
                            .build(arena),
                    ])
                    .build(arena),
                div()
                    .row()
                    .w_full()
                    .h(36.0)
                    .rounded(5.0)
                    .bg(c.elevated.with_alpha(0.5))
                    .border(1.0, c.border)
                    .build(arena),
            ])
            .build(arena),
        BlockCategory::CommandMenu | BlockCategory::Authentication | BlockCategory::EmptyState => {
            div()
                .col()
                .w_full()
                .h_full()
                .items_center()
                .justify_center()
                .p(8.0)
                .child(
                    div()
                        .col()
                        .w(124.0)
                        .p(8.0)
                        .gap(5.0)
                        .rounded(6.0)
                        .bg(c.surface)
                        .border(1.0, c.border_strong)
                        .children([
                            bar(arena, 82.0, 6.0, c.accent),
                            bar(arena, 102.0, 4.5, c.border_strong),
                            bar(arena, 92.0, 4.5, c.border),
                            bar(arena, 68.0, 4.5, c.border),
                        ])
                        .build(arena),
                )
                .build(arena)
        }
        _ => div()
            .row()
            .w_full()
            .h_full()
            .p(8.0)
            .gap(6.0)
            .children([
                div()
                    .col()
                    .grow(1.0)
                    .h_full()
                    .p(7.0)
                    .gap(5.0)
                    .rounded(5.0)
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .children([
                        bar(arena, 44.0, 5.0, c.accent),
                        bar(arena, 58.0, 4.0, c.border_strong),
                        bar(arena, 48.0, 4.0, c.border),
                    ])
                    .build(arena),
                div()
                    .col()
                    .grow(1.3)
                    .h_full()
                    .p(7.0)
                    .gap(5.0)
                    .rounded(5.0)
                    .bg(c.surface)
                    .border(1.0, c.border_strong)
                    .children([
                        bar(arena, 64.0, 6.0, c.text_muted),
                        bar(arena, 84.0, 4.0, c.border_strong),
                        bar(arena, 72.0, 4.0, c.border),
                    ])
                    .build(arena),
            ])
            .build(arena),
    };

    div()
        .row()
        .w_full()
        .h(86.0)
        .rounded(t.radius.md)
        .bg(c.canvas)
        .border(1.0, c.border)
        .clip()
        .child(content)
        .build(arena)
}
