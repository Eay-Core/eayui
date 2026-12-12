//! Interactive, GPU-animated Home Landing Page (`/`) with a 5-column bento showcase.

mod col_comms;
mod col_controls;
mod col_finance;
mod col_forms;
mod col_metrics;
mod state;

pub(crate) use state::{ACT_HOME_GOAL_CREATE, HomeState};

use self::state::{ACT_HOME_HERO_ACCENT_BASE, ACT_HOME_REPLAY_MOTION};
use crate::{
    ACT_CYCLE_THEME, ACT_NAV_BENCHMARKS, ACT_NAV_BLOCKS, ACT_NAV_CHARTS, ACT_NAV_COMPONENTS,
    ACT_NAV_DOCS, ACT_NAV_THEMES, DocsApp, SCROLL_HOME,
};
use eayui_components::{
    Animate, AnimatePreset, Button, ButtonSize, ButtonVariant, ControlSize, IconKind, Separator,
};
use eayui_core::{ActionId, EayTheme, NodeId, Rgba, UiArena, div, text, text_bold, text_medium};

const ACCENT_SWATCHES: [(&str, Rgba); 6] = [
    ("Mono", Rgba::hex(0xFAFAFA)),
    ("Blue", Rgba::hex(0x3B82F6)),
    ("Violet", Rgba::hex(0x8B5CF6)),
    ("Emerald", Rgba::hex(0x10B981)),
    ("Rose", Rgba::hex(0xF43F5E)),
    ("Amber", Rgba::hex(0xF59E0B)),
];

/// Shared surface shell for bento cards on the Home showcase.
pub(super) fn card_shell(arena: &mut UiArena, t: &EayTheme, children: Vec<NodeId>) -> NodeId {
    let c = &t.colors;
    div()
        .col()
        .w_full()
        .gap(t.space.sm)
        .p(t.space.lg)
        .bg(c.surface)
        .border(1.0, c.border)
        .rounded(t.radius.lg)
        .children(children)
        .build(arena)
}

impl DocsApp {
    /// Renders the centered Hero header and animated multi-column interactive bento showcase.
    pub(crate) fn render_home_landing(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let vw = arena.viewport_width;
        let anim_gen = self.home.anim_generation;

        // --- Centered Hero Header (with staggered GPU entrance) ---
        let kicker = Button::new("105 Pure Rust GPU Components")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Xs)
            .trailing_icon(IconKind::ArrowRight)
            .on_click(ACT_NAV_COMPONENTS)
            .build(arena, t);

        let headline_size = if vw < 720.0 { 28.0 } else { 40.0 };
        let hero_title = text_bold(
            arena,
            "The Foundation for your Design System",
            c.text,
            headline_size,
        );
        let hero_sub = div()
            .col()
            .max_w(620.0)
            .items_center()
            .child(text(
                arena,
                "Composable, accessible Rust GPU components with thoughtful defaults. Powered by wgpu, taffy Flexbox, and cosmic-text on native & WebAssembly.",
                c.text_muted,
                t.type_scale.label,
            ))
            .build(arena);

        let cta_start = Button::new("Get Started")
            .variant(ButtonVariant::Primary)
            .size(ControlSize::Sm)
            .on_click(ACT_NAV_DOCS)
            .build(arena, t);
        let cta_components = Button::new("View Components")
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(ACT_NAV_COMPONENTS)
            .build(arena, t);
        let cta_row = div()
            .row()
            .items_center()
            .justify_center()
            .gap(t.space.sm)
            .children([cta_start, cta_components])
            .build(arena);

        let hero_inner = div()
            .col()
            .w_full()
            .items_center()
            .py(t.space.xl)
            .gap(t.space.md)
            .children([kicker, hero_title, hero_sub, cta_row])
            .build(arena);
        let hero = Animate::new(0x484F_4D45_0001 ^ (anim_gen << 16), hero_inner)
            .preset(AnimatePreset::SlideUp)
            .duration_ms(340)
            .distance(14.0)
            .w_full(true)
            .build(arena);

        // --- Live Interactive Accent & Motion Strip ---
        let toolbar = self.render_home_live_toolbar(arena, vw);

        // --- Build all 5 bento columns with staggered card entrance ---
        let raw_cols: [Vec<NodeId>; 5] = [
            self.render_home_col_controls(arena),
            self.render_home_col_finance(arena),
            self.render_home_col_forms(arena),
            self.render_home_col_comms(arena),
            self.render_home_col_metrics(arena),
        ];

        let mut anim_cols = Vec::with_capacity(5);
        for (col_idx, cards) in raw_cols.into_iter().enumerate() {
            let mut wrapped = Vec::with_capacity(cards.len());
            for (row_idx, card) in cards.into_iter().enumerate() {
                let slot_id =
                    0x484F_4245_0000 ^ (anim_gen << 16) ^ ((col_idx as u64) << 4) ^ row_idx as u64;
                let delay = 70 + (col_idx as u32) * 55 + (row_idx as u32) * 75;
                wrapped.push(
                    Animate::new(slot_id, card)
                        .preset(AnimatePreset::SlideUp)
                        .delay_ms(delay)
                        .duration_ms(360)
                        .distance(18.0)
                        .w_full(true)
                        .build(arena),
                );
            }
            anim_cols.push(
                div()
                    .col()
                    .grow(1.0)
                    .basis_0()
                    .min_w(0.0)
                    .gap(t.space.md)
                    .children(wrapped)
                    .build(arena),
            );
        }

        let [c0, c1, c2, c3, c4]: [NodeId; 5] =
            anim_cols.try_into().unwrap_or_else(|_| unreachable!());

        let bento_grid = if vw >= 1260.0 {
            div()
                .row()
                .w_full()
                .items_start()
                .gap(t.space.md)
                .children([c0, c1, c2, c3, c4])
                .build(arena)
        } else if vw >= 920.0 {
            let row1 = div()
                .row()
                .w_full()
                .items_start()
                .gap(t.space.md)
                .children([c0, c1, c2])
                .build(arena);
            let row2 = div()
                .row()
                .w_full()
                .items_start()
                .gap(t.space.md)
                .children([c3, c4])
                .build(arena);
            div()
                .col()
                .w_full()
                .gap(t.space.md)
                .children([row1, row2])
                .build(arena)
        } else if vw >= 620.0 {
            let row1 = div()
                .row()
                .w_full()
                .items_start()
                .gap(t.space.md)
                .children([c0, c1])
                .build(arena);
            let row2 = div()
                .row()
                .w_full()
                .items_start()
                .gap(t.space.md)
                .children([c2, c3])
                .build(arena);
            div()
                .col()
                .w_full()
                .gap(t.space.md)
                .children([row1, row2, c4])
                .build(arena)
        } else {
            div()
                .col()
                .w_full()
                .gap(t.space.md)
                .children([c0, c1, c2, c3, c4])
                .build(arena)
        };

        // --- Quiet Footer ---
        let footer = self.render_home_footer(arena);

        let page_px = if vw < 760.0 { t.space.md } else { t.space.xl };
        let container = div()
            .col()
            .w_full()
            .max_w(1420.0)
            .gap(t.space.lg)
            .px(page_px)
            .py(t.space.lg)
            .children([hero, toolbar, bento_grid, footer])
            .build(arena);

        let body_h = (arena.viewport_height - 56.0).max(120.0);
        div()
            .col()
            .w_full()
            .h(body_h)
            .min_h(0.0)
            .items_center()
            .scroll_y(SCROLL_HOME)
            .child(container)
            .build(arena)
    }

    fn render_home_live_toolbar(&self, arena: &mut UiArena, vw: f32) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let mut swatch_nodes = Vec::with_capacity(ACCENT_SWATCHES.len() + 1);
        swatch_nodes.push(text_medium(
            arena,
            "Accent",
            c.text_muted,
            t.type_scale.caption,
        ));
        for (idx, &(_name, col)) in ACCENT_SWATCHES.iter().enumerate() {
            let act = ACT_HOME_HERO_ACCENT_BASE + idx as ActionId;
            let active = self.accent_idx == idx;
            let hover = arena.hover_factor(act);
            let dot = div()
                .w(12.0)
                .h(12.0)
                .bg(col)
                .rounded(t.radius.full)
                .build(arena);
            let ring = div()
                .row()
                .w(22.0)
                .h(22.0)
                .items_center()
                .justify_center()
                .rounded(t.radius.full)
                .border(
                    if active { 1.5 } else { 1.0 },
                    if active { c.text } else { c.border },
                )
                .hover_bg(c.hover)
                .translate(0.0, -1.5 * hover)
                .on_click(act)
                .child(dot)
                .build(arena);
            swatch_nodes.push(ring);
        }
        let swatches = div()
            .row()
            .items_center()
            .gap(6.0)
            .children(swatch_nodes)
            .build(arena);

        let replay_btn = Button::new("Replay Motion")
            .leading_icon(IconKind::Sparkles)
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Xs)
            .on_click(ACT_HOME_REPLAY_MOTION)
            .build(arena, t);
        let theme_btn = Button::new(format!("Mode: {}", self.preset.label()))
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Xs)
            .on_click(ACT_CYCLE_THEME)
            .build(arena, t);

        let right_actions = div()
            .row()
            .items_center()
            .gap(6.0)
            .children([theme_btn, replay_btn])
            .build(arena);

        let quick_links = div()
            .row()
            .items_center()
            .gap(4.0)
            .children([
                Button::new("Blocks")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .on_click(ACT_NAV_BLOCKS)
                    .build(arena, t),
                Button::new("Charts")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .on_click(ACT_NAV_CHARTS)
                    .build(arena, t),
                Button::new("Themes")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .on_click(ACT_NAV_THEMES)
                    .build(arena, t),
                Button::new("Benchmarks")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .on_click(ACT_NAV_BENCHMARKS)
                    .build(arena, t),
            ])
            .build(arena);

        if vw < 760.0 {
            div()
                .col()
                .w_full()
                .gap(8.0)
                .px(12.0)
                .py(10.0)
                .bg(c.surface)
                .border(1.0, c.border)
                .rounded(t.radius.lg)
                .children([swatches, right_actions])
                .build(arena)
        } else {
            div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .px(14.0)
                .py(8.0)
                .bg(c.surface)
                .border(1.0, c.border)
                .rounded(t.radius.lg)
                .children([swatches, quick_links, right_actions])
                .build(arena)
        }
    }

    fn render_home_footer(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let left = text(
            arena,
            "eayui · Pure Rust GPU UI built with wgpu, taffy & cosmic-text",
            c.text_muted,
            t.type_scale.caption,
        );
        let links = div()
            .row()
            .items_center()
            .gap(6.0)
            .children([
                Button::new("Docs")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .on_click(ACT_NAV_DOCS)
                    .build(arena, t),
                Button::new("Components")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .on_click(ACT_NAV_COMPONENTS)
                    .build(arena, t),
                Button::new("Themes")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .on_click(ACT_NAV_THEMES)
                    .build(arena, t),
            ])
            .build(arena);
        div()
            .col()
            .w_full()
            .gap(t.space.md)
            .py(t.space.lg)
            .children([
                Separator::horizontal().build(arena, t),
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .children([left, links])
                    .build(arena),
            ])
            .build(arena)
    }
}
