//! Interactive, GPU-lit Home Landing Page (`/`) with atmospheric studio backdrop
//! and asymmetric 3-row architectural bento showcase.

mod ascii_logo;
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

use crate::blocks::Tune;
use crate::{DocsApp, SCROLL_HOME};
use eayui_components::{
    Animate, AnimatePreset, BorderRadius, BorderSides, BoxDecoration, BoxShadow, Button,
    ButtonSize, ButtonVariant, Gradient, IconKind, LiquidGlass, MasonryGrid, MasonryItem,
    Separator, decorate_node,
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

impl DocsApp {
    /// Sculpted GPU studio card shell. In Glass mode (`self.nav.glass`), transforms
    /// every overview widget card into refracting Liquid Glass over the retro ASCII
    /// backdrop; otherwise renders the standard directional-gradient studio card.
    pub(super) fn studio_card(
        &self,
        arena: &mut UiArena,
        accent_tint: Rgba,
        highlight_top: bool,
        children: Vec<NodeId>,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let is_dark = t.is_dark();
        let drop_col = if is_dark {
            Rgba::rgba8(0, 0, 0, 112)
        } else {
            Rgba::rgba8(15, 23, 42, 24)
        };

        let dec = if self.nav.glass {
            let mut glass = LiquidGlass::REGULAR;
            glass.refraction = 18.0;
            glass.depth = 16.0;
            glass.outer_refraction = 3.0;
            glass.outer_depth = 4.5;
            glass.dispersion = 0.10;
            glass.blur = if highlight_top { 7.0 } else { 6.0 };
            glass.saturation = 1.48;
            glass.light_range = (0.64, 1.0);
            glass.dark_range = (0.06, 0.46);
            glass.rim = if highlight_top { 0.92 } else { 0.82 };
            glass.rim_width = 0.9;
            glass.rim_base = 0.36;
            glass.dark_edge = 0.22;
            glass.inner_glow = if highlight_top { 0.18 } else { 0.14 };
            glass.inner_shadow = 0.06;
            glass.tint = Some(if is_dark {
                accent_tint.with_alpha(if highlight_top { 0.09 } else { 0.045 })
            } else {
                accent_tint.with_alpha(if highlight_top { 0.06 } else { 0.03 })
            });
            glass.dark = is_dark;
            BoxDecoration::new()
                .border_radius(BorderRadius::circular(t.radius.lg.max(16.0)))
                .shadow(BoxShadow::new(0.0, 16.0, 36.0, -8.0, drop_col))
                .liquid_glass(glass)
        } else {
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
            let sheen_alpha = if is_dark {
                if highlight_top { 0.085 } else { 0.03 }
            } else if highlight_top {
                0.045
            } else {
                0.015
            };
            let mut d = BoxDecoration::new()
                .gradient(Gradient::linear(180.0, top_bg, bot_bg))
                .border_radius(BorderRadius::circular(t.radius.lg.max(12.0)))
                .border(BorderSides::all(1.0, c.border))
                .shadow(BoxShadow::new(0.0, 14.0, 32.0, -6.0, drop_col))
                .shadow(BoxShadow::inset(0.0, 1.0, 0.0, 0.0, rim));
            if sheen_alpha > 0.0 {
                d = d.shadow(BoxShadow::inset(
                    0.0,
                    24.0,
                    40.0,
                    -22.0,
                    accent_tint.with_alpha(sheen_alpha),
                ));
            }
            d
        };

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

    /// Renders the atmospheric GPU Home Landing Page (`/`) with a viewport-fixed,
    /// scroll-parallax & ASCII brand-mark backdrop, hero stage, and asymmetric bento.
    pub(crate) fn render_home_landing(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let vw = arena.viewport_width;
        let body_h = (arena.viewport_height - self.chrome_h()).max(120.0);
        let scroll_y = arena.scroll_offset(SCROLL_HOME);
        let anim_gen = self.home.anim_generation;
        let tint = active_ambient_tint(t, self.theme_studio.accent_idx);

        let backdrop = self.render_home_backdrop(arena, vw, body_h, tint, scroll_y);
        // Glass mode: every glass surface below follows the tuning card.
        let tune = self.nav.glass.then(|| Tune::read(arena));
        let first_glass = arena.nodes.len();
        let hero = self.render_home_hero(arena, vw, anim_gen);

        let content_w = (vw - if arena.is_compact() { 32.0 } else { 80.0 }).clamp(300.0, 1280.0);
        let bento = self.render_home_bento_rows(arena, content_w, anim_gen, tint, tune);
        let footer = self.render_home_footer(arena);
        if let Some(tune) = tune {
            let range = first_glass..arena.nodes.len();
            glassify_overview_surfaces(arena, range.clone(), t);
            tune.apply(arena, range, false);
        }

        let page_px = if arena.is_compact() { 16.0 } else { 40.0 };
        let foreground = div()
            .col()
            .w_full()
            .max_w(1360.0)
            .min_w(0.0)
            .gap(20.0)
            .px(page_px)
            .py(18.0)
            .children([hero, bento, footer])
            .build(arena);

        let scroll_view = div()
            .col()
            .w_full()
            .h(body_h)
            .min_h(0.0)
            .z_index(2)
            .items_center()
            .pt(self.glass_top())
            .scroll_y(SCROLL_HOME)
            .child(foreground)
            .build(arena);

        div()
            .col()
            .w_full()
            .h(body_h)
            .min_h(0.0)
            .clip()
            .children([backdrop, scroll_view])
            .build(arena)
    }

    /// A balanced masonry of showcase cards (shadcn-style: columns pack tightly,
    /// no row gaps), then the full-width "Write it. See it." card and the Charts carousel.
    fn render_home_bento_rows(
        &self,
        arena: &mut UiArena,
        content_w: f32,
        anim_gen: u64,
        tint: Rgba,
        tune: Option<Tune>,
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

        let hero = self.render_home_code_preview_card(arena, tint, !arena.is_compact());
        let hero = anim(arena, 1, 520, hero);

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
        // Glass mode leads with the glass tuning card (its own tracking key).
        let tuner = tune.map(|tune| {
            let body = crate::blocks::tuning_card_body(arena, &self.theme, tune, col_w - 44.0);
            let card = self.studio_card(arena, tint, true, body);
            let key = 0xEA_0A4F;
            let h = arena.tracked_bounds(key).map_or(400.0, |r| r.height);
            let card = anim(arena, 0x7E, 80, card);
            let card = div().w_full().track_bounds(key).child(card).build(arena);
            MasonryItem::new(card, h)
        });
        let items: Vec<MasonryItem> = tuner
            .into_iter()
            .chain(cards.into_iter().enumerate().map(|(i, (node, h))| {
                // Pack by last frame's measured height (falls back to the estimate on frame 1).
                let key = 0xEA_0A50 + i as u64;
                let h = arena.tracked_bounds(key).map_or(h, |r| r.height);
                let node = anim(arena, 2 + i as u64, 100 + 30 * i as u32, node);
                let node = div().w_full().track_bounds(key).child(node).build(arena);
                MasonryItem::new(node, h)
            }))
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
            .children([masonry, hero, charts])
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
                    .on_click(crate::Msg::Nav(crate::Nav::Docs))
                    .build(arena, t),
                Button::new("Components")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .on_click(crate::Msg::Nav(crate::Nav::Components))
                    .build(arena, t),
                Button::new("Themes")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .on_click(crate::Msg::Nav(crate::Nav::Themes))
                    .build(arena, t),
                Button::new("Skills")
                    .leading_icon(IconKind::Sparkles)
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .on_click(crate::Msg::Nav(crate::Nav::Skills))
                    .build(arena, t),
                Button::new("Changelog")
                    .leading_icon(IconKind::History)
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .on_click(crate::Msg::Nav(crate::Nav::Changelog))
                    .build(arena, t),
                Button::new("crates.io")
                    .leading_icon(IconKind::Package)
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .on_click(crate::Msg::from(crate::page_msg::MiscPageMsg::OpenCratesIo))
                    .build(arena, t),
                Button::new("GitHub")
                    .leading_icon(IconKind::GitHub)
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .on_click(crate::Msg::OpenGithub)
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

fn close_rgb(a: Rgba, b: Rgba) -> bool {
    (a.r - b.r).abs() < 0.045 && (a.g - b.g).abs() < 0.045 && (a.b - b.b).abs() < 0.045
}

/// Softens opaque neutral widget surfaces (`canvas`/`surface`/`elevated`) inside
/// Glass-mode Overview cards so inner components (AudioPlayer, Spreadsheet,
/// CodeEditor, Card, ChatMessage, inputs) let the GPU-refracted Liquid Glass
/// shine through uniformly instead of painting solid slabs over the glass.
fn glassify_overview_surfaces(
    arena: &mut UiArena,
    nodes: std::ops::Range<usize>,
    theme: &EayTheme,
) {
    let c = &theme.colors;
    let is_dark = theme.is_dark();
    let surface_alpha = if is_dark { 0.22 } else { 0.30 };
    let elevated_alpha = if is_dark { 0.30 } else { 0.38 };
    for n in &mut arena.nodes[nodes] {
        if n.style.liquid_glass.is_some()
            || n.style.gradient.is_some()
            || n.style.gpu_shape.is_some()
        {
            continue;
        }
        if let Some(bg) = n.style.bg
            && bg.a > 0.34
        {
            // Keep pure-white QR quiet zones and tiny circular switch thumbs solid.
            let is_pill_thumb = n.style.radius >= 90.0;
            let is_pure_white = bg.r > 0.99 && bg.g > 0.99 && bg.b > 0.99;
            if !is_pill_thumb && !(is_pure_white && is_dark) {
                if close_rgb(bg, c.canvas) || close_rgb(bg, c.surface) {
                    n.style.bg = Some(bg.with_alpha(bg.a.min(surface_alpha)));
                } else if close_rgb(bg, c.elevated) {
                    n.style.bg = Some(bg.with_alpha(bg.a.min(elevated_alpha)));
                }
            }
        }
        if let Some(bc) = n.style.border_color
            && close_rgb(bc, c.border)
            && bc.a > 0.6
        {
            n.style.border_color = Some(bc.with_alpha(0.52));
        }
    }
}
