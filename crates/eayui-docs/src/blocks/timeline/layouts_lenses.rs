//! Subgroups 2 & 3: Layouts and spines (`114..=121`) + Time lenses (`122..=128`).

use crate::DocsApp;
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, Badge, BadgeTone, Button, ButtonVariant, ControlSize,
    ProgressBar,
};
use eayui_core::{
    CursorStyle, EayTheme, Gradient, NodeId, UiArena, auto_set_action, div, text, text_mono,
    text_semibold,
};

#[derive(Clone, Copy)]
struct SpineItem {
    when: &'static str,
    title: &'static str,
    body: &'static str,
    tag: &'static str,
    tone: BadgeTone,
    pct: f32,
}

const SPINE_DATA: [SpineItem; 4] = [
    SpineItem {
        when: "Q1 · 2025",
        title: "Core SDF GPU Engine",
        body: "Unified wgpu instance renderer with zero HTML/CSS overhead.",
        tag: "Shipped",
        tone: BadgeTone::Success,
        pct: 1.0,
    },
    SpineItem {
        when: "Q2 · 2025",
        title: "Interactive Motion & Springs",
        body: "Spring-damped drawers, FLIP tabs, and reduced-motion parity.",
        tag: "Shipped",
        tone: BadgeTone::Accent,
        pct: 1.0,
    },
    SpineItem {
        when: "Q3 · 2025",
        title: "3D Hardware & Liquid Glass",
        body: "Optical refraction shaders plus 3D interactive device mockups.",
        tag: "Active",
        tone: BadgeTone::Info,
        pct: 0.78,
    },
    SpineItem {
        when: "Q4 · 2025",
        title: "Multi-Window Desktop Pro",
        body: "Dockable native workspaces with hardware-accelerated charts.",
        tag: "Planned",
        tone: BadgeTone::Warning,
        pct: 0.35,
    },
];

/// Renders Layouts & Spines (`114..=121`) and Time Lenses (`122..=128`).
pub(super) fn render_layout_or_lens(
    app: &DocsApp,
    arena: &mut UiArena,
    index: usize,
    max_w: f32,
    order: usize,
) -> NodeId {
    let entry = super::find_entry(index);
    let body = if index <= 121 {
        render_layout_body(arena, &app.theme, index)
    } else {
        render_lens_body(arena, &app.theme, index)
    };
    app.block_card(
        arena,
        index,
        entry.slug,
        entry.title,
        entry.summary,
        body,
        max_w,
        order,
    )
}

fn render_layout_body(arena: &mut UiArena, t: &EayTheme, index: usize) -> NodeId {
    let c = &t.colors;
    let sel_key = 0x711E_0200u64 + index as u64;
    let active = arena.auto_int(sel_key, 1, 0, 3) as usize;

    match index {
        // 114 Alternating Split / 115 Centered Spine / 120 Editorial Zig-Zag
        114 | 115 | 120 => {
            let rows: Vec<NodeId> = SPINE_DATA
                .iter()
                .enumerate()
                .map(|(i, item)| {
                    let is_cur = i == active;
                    let card = spine_card(arena, t, *item, is_cur, index == 120, sel_key, i);
                    let badge = div()
                        .row()
                        .grow(1.0)
                        .basis_0()
                        .items_center()
                        .justify_center()
                        .child(
                            div()
                                .px(10.0)
                                .py(4.0)
                                .rounded(99.0)
                                .bg(if is_cur {
                                    c.accent.with_alpha(0.18)
                                } else {
                                    c.elevated
                                })
                                .border(1.0, if is_cur { c.accent } else { c.border })
                                .child(text_mono(
                                    arena,
                                    item.when,
                                    if is_cur { c.accent } else { c.text_muted },
                                    11.0,
                                ))
                                .build(arena),
                        )
                        .build(arena);
                    let dot = div()
                        .w(12.0)
                        .h(12.0)
                        .rounded(99.0)
                        .bg(if is_cur { c.accent } else { c.surface })
                        .border(
                            2.0,
                            if i <= active {
                                c.accent
                            } else {
                                c.border_strong
                            },
                        )
                        .build(arena);
                    let rail = div()
                        .col()
                        .w(24.0)
                        .items_center()
                        .shrink_0()
                        .children([
                            dot,
                            div()
                                .w(2.0)
                                .grow(1.0)
                                .min_h(36.0)
                                .bg(if i < active { c.accent } else { c.border })
                                .build(arena),
                        ])
                        .build(arena);

                    let left_card = i % 2 == 0 || index == 115;
                    let (left, right) = if left_card {
                        (card, badge)
                    } else {
                        (badge, card)
                    };
                    div()
                        .row()
                        .w_full()
                        .items_stretch()
                        .gap(10.0)
                        .children([left, rail, right])
                        .build(arena)
                })
                .collect();
            div().col().w_full().p(16.0).children(rows).build(arena)
        }
        // 116 Right Aligned
        116 => {
            let rows: Vec<NodeId> = SPINE_DATA
                .iter()
                .enumerate()
                .map(|(i, item)| {
                    let is_cur = i == active;
                    let card = spine_card(arena, t, *item, is_cur, false, sel_key, i);
                    let rail = div()
                        .col()
                        .w(22.0)
                        .items_center()
                        .shrink_0()
                        .children([
                            div()
                                .w(11.0)
                                .h(11.0)
                                .mt(10.0)
                                .rounded(99.0)
                                .bg(if is_cur { c.accent } else { c.border_strong })
                                .build(arena),
                            div().w(2.0).grow(1.0).min_h(30.0).bg(c.border).build(arena),
                        ])
                        .build(arena);
                    div()
                        .row()
                        .w_full()
                        .items_stretch()
                        .gap(10.0)
                        .children([card, rail])
                        .build(arena)
                })
                .collect();
            div()
                .col()
                .w_full()
                .gap(6.0)
                .p(16.0)
                .children(rows)
                .build(arena)
        }
        // 118 Sticky Year Spine
        118 => {
            let years = ["2023", "2024", "2025", "2026"];
            let tabs: Vec<NodeId> = years
                .iter()
                .enumerate()
                .map(|(i, yr)| {
                    Button::new(*yr)
                        .size(ControlSize::Sm)
                        .variant(if i == active {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .on_click(eayui_core::Action::from_id(auto_set_action(
                            sel_key, i as u16,
                        )))
                        .build(arena, t)
                })
                .collect();
            let item = SPINE_DATA[active];
            let card = div()
                .row()
                .w_full()
                .gap(16.0)
                .p(16.0)
                .rounded(t.radius.lg)
                .bg(c.surface)
                .border(1.0, c.border)
                .children([
                    div()
                        .col()
                        .w(78.0)
                        .shrink_0()
                        .children([
                            text_semibold(arena, years[active], c.accent, 24.0),
                            text(arena, "Cohort", c.text_muted, 11.0),
                        ])
                        .build(arena),
                    div()
                        .w(2.0)
                        .h_full()
                        .bg(c.accent.with_alpha(0.5))
                        .build(arena),
                    div()
                        .col()
                        .grow(1.0)
                        .gap(8.0)
                        .children([
                            div()
                                .row()
                                .items_center()
                                .justify_between()
                                .children([
                                    text_semibold(arena, item.title, c.text, 15.0),
                                    Badge::new(item.tag).tone(item.tone).build(arena, t),
                                ])
                                .build(arena),
                            text(arena, item.body, c.text_muted, 12.5),
                            ProgressBar::new(220.0, item.pct).build(arena, t),
                        ])
                        .build(arena),
                ])
                .build(arena);
            let switched = AnimatedSwitcher::new(sel_key ^ 0x517C, active as u64 + 1, card)
                .preset(AnimatePreset::SlideUp)
                .distance(8.0)
                .motion(t.motion)
                .build(arena);
            div()
                .col()
                .w_full()
                .gap(12.0)
                .p(16.0)
                .children([div().row().gap(6.0).children(tabs).build(arena), switched])
                .build(arena)
        }
        // 119 Two-Column Compare (Planned vs Actual)
        119 => {
            let rows: Vec<NodeId> = SPINE_DATA
                .iter()
                .enumerate()
                .map(|(i, item)| {
                    let is_cur = i == active;
                    let planned = div()
                        .col()
                        .grow(1.0)
                        .basis_0()
                        .p(10.0)
                        .gap(4.0)
                        .rounded(t.radius.md)
                        .bg(c.elevated)
                        .border(1.0, c.border)
                        .children([
                            text(arena, "Planned", c.text_muted, 10.5),
                            text_semibold(arena, item.title, c.text, 12.5),
                        ])
                        .build(arena);
                    let actual = div()
                        .col()
                        .grow(1.0)
                        .basis_0()
                        .p(10.0)
                        .gap(4.0)
                        .rounded(t.radius.md)
                        .bg(if is_cur {
                            c.accent.with_alpha(0.12)
                        } else {
                            c.surface
                        })
                        .border(1.0, if is_cur { c.accent } else { c.border })
                        .cursor(CursorStyle::Pointer)
                        .on_click(eayui_core::Action::from_id(auto_set_action(
                            sel_key, i as u16,
                        )))
                        .children([
                            div()
                                .row()
                                .items_center()
                                .justify_between()
                                .children([
                                    text(arena, "Actual", c.text_muted, 10.5),
                                    Badge::new(item.tag).tone(item.tone).build(arena, t),
                                ])
                                .build(arena),
                            text(arena, item.body, c.text_secondary, 11.5),
                        ])
                        .build(arena);
                    div()
                        .row()
                        .w_full()
                        .items_center()
                        .gap(10.0)
                        .children([
                            planned,
                            div()
                                .w(10.0)
                                .h(10.0)
                                .rounded(99.0)
                                .bg(if is_cur { c.accent } else { c.border_strong })
                                .build(arena),
                            actual,
                        ])
                        .build(arena)
                })
                .collect();
            div()
                .col()
                .w_full()
                .gap(10.0)
                .p(16.0)
                .children(rows)
                .build(arena)
        }
        // 117 Card Spine / 121 Milestone Pillars
        _ => {
            let cards: Vec<NodeId> = SPINE_DATA
                .iter()
                .enumerate()
                .map(|(i, item)| {
                    let is_cur = i == active;
                    div()
                        .col()
                        .grow(1.0)
                        .min_w(160.0)
                        .p(14.0)
                        .gap(8.0)
                        .rounded(t.radius.lg)
                        .bg(if is_cur { c.elevated } else { c.surface })
                        .border(1.0, if is_cur { c.accent } else { c.border })
                        .cursor(CursorStyle::Pointer)
                        .on_click(eayui_core::Action::from_id(auto_set_action(
                            sel_key, i as u16,
                        )))
                        .children([
                            div()
                                .row()
                                .w_full()
                                .items_center()
                                .justify_between()
                                .children([
                                    text_mono(arena, item.when, c.accent, 11.0),
                                    Badge::new(item.tag).tone(item.tone).build(arena, t),
                                ])
                                .build(arena),
                            text_semibold(arena, item.title, c.text, 13.5),
                            text(arena, item.body, c.text_muted, 11.5),
                            ProgressBar::new(140.0, item.pct).build(arena, t),
                        ])
                        .build(arena)
                })
                .collect();
            div()
                .row()
                .wrap()
                .w_full()
                .gap(12.0)
                .p(16.0)
                .children(cards)
                .build(arena)
        }
    }
}

fn spine_card(
    arena: &mut UiArena,
    t: &EayTheme,
    item: SpineItem,
    is_cur: bool,
    gradient_bar: bool,
    sel_key: u64,
    idx: usize,
) -> NodeId {
    let c = &t.colors;
    let mut kids = Vec::with_capacity(4);
    if gradient_bar {
        kids.push(
            div()
                .w_full()
                .h(4.0)
                .rounded(99.0)
                .bg_gradient(Gradient::linear_stops(90.0, &[c.accent, c.info]))
                .build(arena),
        );
    }
    kids.push(
        div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(6.0)
            .children([
                text_semibold(arena, item.title, c.text, 13.0),
                Badge::new(item.tag).tone(item.tone).build(arena, t),
            ])
            .build(arena),
    );
    kids.push(text(arena, item.body, c.text_muted, 11.5));

    div()
        .col()
        .grow(1.0)
        .basis_0()
        .p(12.0)
        .mb(10.0)
        .gap(6.0)
        .rounded(t.radius.md)
        .bg(if is_cur { c.elevated } else { c.surface })
        .border(1.0, if is_cur { c.accent } else { c.border })
        .hover_bg(c.elevated)
        .cursor(CursorStyle::Pointer)
        .on_click(eayui_core::Action::from_id(auto_set_action(
            sel_key, idx as u16,
        )))
        .children(kids)
        .build(arena)
}

fn render_lens_body(arena: &mut UiArena, t: &EayTheme, index: usize) -> NodeId {
    let c = &t.colors;
    let lens_key = 0x711E_0300u64 + index as u64;
    let buckets: &[&str] = match index {
        122 => &["09:00", "11:00", "14:00", "16:30"],
        123 => &["Mon", "Tue", "Wed", "Thu", "Fri"],
        124 => &["Jan", "Feb", "Mar", "Apr"],
        125 => &["Q1", "Q2", "Q3", "Q4"],
        126 => &["2022", "2023", "2024", "2025"],
        127 => &["Just now", "15m ago", "2h ago", "Yesterday"],
        _ => &["T-14d", "T-7d", "T-2d", "Launch"],
    };
    let active = arena.auto_int(lens_key, 1, 0, (buckets.len() - 1) as i64) as usize;

    let pills: Vec<NodeId> = buckets
        .iter()
        .enumerate()
        .map(|(i, lbl)| {
            Button::new(*lbl)
                .size(ControlSize::Sm)
                .variant(if i == active {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Ghost
                })
                .on_click(eayui_core::Action::from_id(auto_set_action(
                    lens_key, i as u16,
                )))
                .build(arena, t)
        })
        .collect();

    let rows: Vec<NodeId> = SPINE_DATA
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let is_cur = i == (active % SPINE_DATA.len());
            let time_lbl = buckets[i % buckets.len()];
            div()
                .row()
                .w_full()
                .items_center()
                .gap(12.0)
                .p(12.0)
                .rounded(t.radius.md)
                .bg(if is_cur { c.elevated } else { c.surface })
                .border(1.0, if is_cur { c.accent } else { c.border })
                .cursor(CursorStyle::Pointer)
                .on_click(eayui_core::Action::from_id(auto_set_action(
                    lens_key,
                    (i % buckets.len()) as u16,
                )))
                .children([
                    div()
                        .w(76.0)
                        .shrink_0()
                        .child(text_mono(
                            arena,
                            time_lbl,
                            if is_cur { c.accent } else { c.text_muted },
                            11.5,
                        ))
                        .build(arena),
                    div()
                        .w(3.0)
                        .h(32.0)
                        .rounded(99.0)
                        .bg(if is_cur { c.accent } else { c.border_strong })
                        .build(arena),
                    div()
                        .col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(3.0)
                        .children([
                            div()
                                .row()
                                .w_full()
                                .items_center()
                                .justify_between()
                                .children([
                                    text_semibold(arena, item.title, c.text, 13.0),
                                    Badge::new(item.tag).tone(item.tone).build(arena, t),
                                ])
                                .build(arena),
                            text(arena, item.body, c.text_muted, 11.5),
                        ])
                        .build(arena),
                ])
                .build(arena)
        })
        .collect();

    let list = div().col().w_full().gap(8.0).children(rows).build(arena);
    let animated = AnimatedSwitcher::new(lens_key ^ 0x4C45, active as u64 + 1, list)
        .preset(AnimatePreset::Fade)
        .motion(t.motion)
        .build(arena);

    div()
        .col()
        .w_full()
        .gap(12.0)
        .p(16.0)
        .children([
            div()
                .row()
                .wrap()
                .gap(4.0)
                .p(3.0)
                .rounded(t.radius.md)
                .bg(c.elevated)
                .border(1.0, c.border)
                .children(pills)
                .build(arena),
            animated,
        ])
        .build(arena)
}
