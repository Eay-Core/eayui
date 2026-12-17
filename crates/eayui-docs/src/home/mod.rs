//! Interactive, GPU-lit Home Landing Page (`/`) with atmospheric studio backdrop
//! and asymmetric 3-row architectural bento showcase.

mod col_charts;
mod col_controls;
mod col_live;
mod col_media;
mod col_motion;
mod col_new;
mod col_spotlight;
mod col_studio;
mod stage;
pub(crate) mod state;

pub(crate) use state::{ACT_HOME_GOAL_CREATE, HomeState};

use crate::{
    ACT_NAV_CHANGELOG, ACT_NAV_COMPONENTS, ACT_NAV_DOCS, ACT_NAV_THEMES, ACT_OPEN_CRATES_IO,
    ACT_OPEN_GITHUB, DocsApp, SCROLL_HOME,
};
use eayui_components::{
    Animate, AnimatePreset, BorderRadius, BorderSides, BoxDecoration, BoxShadow, Button,
    ButtonSize, ButtonVariant, Gradient, IconKind, MasonryGrid, MasonryItem, Separator,
    decorate_node,
};
use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div, text};

/// Accent presets mapped to `themes::ACCENT_PRESETS` indices `[0, 1, 2, 3, 4, 5, 7]`.
/// Number of slides in the Home chart-variants carousel.
pub(super) const CHART_SLIDES: usize = 6;

pub(super) const HERO_ACCENT_MAP: [(&str, usize, Rgba); 7] = [
    ("Mono", 0, Rgba::hex(0x3B82F6)),
    ("Blue", 1, Rgba::hex(0x3B82F6)),
    ("Violet", 2, Rgba::hex(0x8B5CF6)),
    ("Emerald", 3, Rgba::hex(0x10B981)),
    ("Rose", 4, Rgba::hex(0xF43F5E)),
    ("Amber", 5, Rgba::hex(0xF59E0B)),
    ("Cyan", 7, Rgba::hex(0x06B6D4)),
];

/// Returns the ambient spotlight tint colour derived from the active theme accent.
pub(super) fn active_ambient_tint(theme: &EayTheme, accent_idx: usize) -> Rgba {
    if accent_idx == 0 {
        Rgba::hex(0x3B66F6)
    } else {
        theme.colors.accent
    }
}

/// Sculpted GPU studio card shell with subtle directional gradient, top-edge specular rim,
/// soft elevation shadow, and subtle accent-reactive ambient sheen (zero flat boxes).
pub(super) fn studio_card(
    arena: &mut UiArena,
    t: &EayTheme,
    accent_tint: Rgba,
    highlight_top: bool,
    children: Vec<NodeId>,
) -> NodeId {
    let c = &t.colors;
    let is_dark = t.is_dark();
    let top_bg = if is_dark {
        c.elevated.with_alpha(0.92)
    } else {
        c.surface
    };
    let bot_bg = if is_dark {
        c.surface.with_alpha(0.96)
    } else {
        c.canvas
    };
    let rim = if is_dark {
        Rgba::rgba8(255, 255, 255, if highlight_top { 36 } else { 22 })
    } else {
        Rgba::rgba8(255, 255, 255, 210)
    };
    let drop_col = if is_dark {
        Rgba::rgba8(0, 0, 0, 108)
    } else {
        Rgba::rgba8(15, 23, 42, 22)
    };
    let sheen_alpha = if is_dark {
        if highlight_top { 0.085 } else { 0.03 }
    } else if highlight_top {
        0.045
    } else {
        0.015
    };

    let mut dec = BoxDecoration::new()
        .gradient(Gradient::linear(180.0, top_bg, bot_bg))
        .border_radius(BorderRadius::circular(t.radius.lg.max(12.0)))
        .border(BorderSides::all(1.0, c.border))
        .shadow(BoxShadow::new(0.0, 14.0, 32.0, -6.0, drop_col))
        .shadow(BoxShadow::inset(0.0, 1.0, 0.0, 0.0, rim));

    if sheen_alpha > 0.0 {
        dec = dec.shadow(BoxShadow::inset(
            0.0,
            24.0,
            40.0,
            -22.0,
            accent_tint.with_alpha(sheen_alpha),
        ));
    }

    let raw = div()
        .col()
        .w_full()
        .min_w(0.0)
        .clip()
        .gap(12.0)
        .p(18.0)
        .children(children)
        .build(arena);
    decorate_node(arena, raw, dec)
}

impl DocsApp {
    /// Renders the atmospheric GPU Home Landing Page (`/`) with radial lighting,
    /// architectural drafting grid, hero stage, live accent + proof strip, and asymmetric bento.
    pub(crate) fn render_home_landing(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let vw = arena.viewport_width;
        let anim_gen = self.home.anim_generation;
        let tint = active_ambient_tint(t, self.theme_studio.accent_idx);

        let backdrop = self.render_home_backdrop(arena, vw, tint);
        let hero = self.render_home_hero(arena, vw, anim_gen);
        let proof_bar = self.render_home_accent_proof_bar(arena, vw, tint);

        let content_w = (vw - if vw < 760.0 { 32.0 } else { 80.0 }).clamp(300.0, 1280.0);
        let bento = self.render_home_bento_rows(arena, vw, content_w, anim_gen, tint);
        let footer = self.render_home_footer(arena);

        let page_px = if vw < 760.0 { 16.0 } else { 40.0 };
        let foreground = div()
            .col()
            .w_full()
            .max_w(1360.0)
            .min_w(0.0)
            .z_index(2)
            .gap(20.0)
            .px(page_px)
            .py(18.0)
            .children([hero, proof_bar, bento, footer])
            .build(arena);

        let stage = div()
            .col()
            .w_full()
            .items_center()
            .children([backdrop, foreground])
            .build(arena);

        let body_h = (arena.viewport_height - 56.0).max(120.0);
        div()
            .col()
            .w_full()
            .h(body_h)
            .min_h(0.0)
            .items_center()
            .scroll_y(SCROLL_HOME)
            .child(stage)
            .build(arena)
    }

    /// Full-width "Write it. See it." hero card, a balanced masonry of showcase cards
    /// (shadcn-style: columns pack tightly, no row gaps), then the Charts carousel.
    fn render_home_bento_rows(
        &self,
        arena: &mut UiArena,
        vw: f32,
        content_w: f32,
        anim_gen: u64,
        tint: Rgba,
    ) -> NodeId {
        const GAP: f32 = 16.0;
        let cols: usize = match content_w {
            w if w >= 1180.0 => 4,
            w if w >= 880.0 => 3,
            w if w >= 580.0 => 2,
            _ => 1,
        };
        let col_w = (content_w - GAP * (cols as f32 - 1.0)) / cols as f32;

        let anim = |arena: &mut UiArena, slot: u64, delay: u32, node: NodeId| {
            Animate::new(0x484F_4245_0000 ^ (anim_gen << 16) ^ slot, node)
                .preset(AnimatePreset::SlideUp)
                .delay_ms(delay)
                .duration_ms(340)
                .distance(14.0)
                .w_full(true)
                .build(arena)
        };

        let hero = self.render_home_code_preview_card(arena, tint, vw >= 760.0);
        let hero = anim(arena, 1, 60, hero);

        // shortcut: heights are hand estimates for column balancing; re-tune when cards change.
        let cards: [(NodeId, f32); 14] = [
            (self.render_home_controls_shader_card(arena, tint), 330.0),
            (self.render_home_signup_card(arena, tint), 560.0),
            (self.render_home_agent_card(arena, tint), 300.0),
            (self.render_home_chat_card(arena, tint), 460.0),
            (self.render_home_qr_card(arena, tint, col_w), 300.0),
            (self.render_home_object_orders_card(arena, tint), 380.0),
            (self.render_home_audio_card(arena, tint, col_w), 210.0),
            (
                self.render_home_focus_tasks_card(arena, tint, col_w - 44.0),
                420.0,
            ),
            (
                self.render_home_builds_guide_card(arena, tint, col_w - 44.0),
                440.0,
            ),
            (self.render_home_notifications_card(arena, tint), 330.0),
            (self.render_home_sheet_card(arena, tint, col_w), 330.0),
            (self.render_home_media_nav_card(arena, tint), 420.0),
            (self.render_home_motion_lab_card(arena, tint), 340.0),
            (self.render_home_pricing_card(arena, tint), 400.0),
        ];
        let items: Vec<MasonryItem> = cards
            .into_iter()
            .enumerate()
            .map(|(i, (node, h))| {
                // Pack by last frame's measured height (falls back to the estimate on frame 1).
                let key = 0xEA_0A50 + i as u64;
                let h = arena.tracked_bounds(key).map_or(h, |r| r.height);
                let node = anim(arena, 2 + i as u64, 100 + 30 * i as u32, node);
                let node = div().w_full().track_bounds(key).child(node).build(arena);
                MasonryItem::new(node, h)
            })
            .collect();
        let masonry = MasonryGrid::new(cols, items)
            .spacing(GAP)
            .width(content_w)
            .build(arena, &self.theme);

        let wide = cols >= 3;
        let charts = self.render_home_chart_section(arena, content_w, wide, tint);

        div()
            .col()
            .w_full()
            .gap(GAP)
            .children([hero, masonry, charts])
            .build(arena)
    }

    fn render_home_footer(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let left = text(
            arena,
            "eayui · Pure Rust GPU UI framework — crafted by nannndev",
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
                Button::new("Changelog")
                    .leading_icon(IconKind::History)
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .on_click(ACT_NAV_CHANGELOG)
                    .build(arena, t),
                Button::new("crates.io")
                    .leading_icon(IconKind::Package)
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .on_click(ACT_OPEN_CRATES_IO)
                    .build(arena, t),
                Button::new("GitHub")
                    .leading_icon(IconKind::GitHub)
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .on_click(ACT_OPEN_GITHUB)
                    .build(arena, t),
            ])
            .build(arena);
        div()
            .col()
            .w_full()
            .gap(t.space.md)
            .pt(12.0)
            .pb(20.0)
            .children([
                Separator::horizontal().build(arena, t),
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(8.0)
                    .children([left, links])
                    .build(arena),
            ])
            .build(arena)
    }
}
