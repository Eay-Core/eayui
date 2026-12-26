//! Atmospheric GPU studio backdrop and the hero (copy + accent/theme tools)
//! for the Home landing page (`/`).

use super::HERO_ACCENT_MAP;
use crate::DocsApp;
use crate::changelog::parser::WORKSPACE_VERSION;
use eayui_components::{
    Animate, AnimatePreset, Badge, BadgeTone, BoxDecoration, Button, ButtonSize, ButtonVariant,
    ControlSize, Gradient, Icon, IconKind, LiquidGlass,
};
use eayui_core::{
    ActionId, NodeId, Rgba, UiArena, div, text, text_bold, text_medium, text_no_wrap,
};

impl DocsApp {
    /// Renders a unified, viewport-fixed atmospheric backdrop shared by both
    /// Normal and Liquid Glass modes: soft accent-reactive studio orbs and a
    /// large ASCII brand mark that assembles itself, with scroll parallax.
    pub(super) fn render_home_backdrop(
        &self,
        arena: &mut UiArena,
        vw: f32,
        vh: f32,
        tint: Rgba,
        scroll_y: f32,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let is_dark = t.is_dark();

        let orb_shift = (scroll_y * 0.05).min(140.0);
        let pattern_shift = scroll_y * 0.11;

        let mut layers = Vec::with_capacity(7);

        // 1. Soft studio ambient orbs (gentle scroll parallax for layered depth).
        let g = self.nav.glass;
        let glow_a = tint.with_alpha(match (is_dark, g) {
            (true, true) => 0.24,
            (true, false) => 0.16,
            (false, true) => 0.16,
            (false, false) => 0.095,
        });
        let glow_b = if is_dark {
            Rgba::hex(0x818CF8).with_alpha(if g { 0.16 } else { 0.085 })
        } else {
            Rgba::hex(0x6366F1).with_alpha(if g { 0.11 } else { 0.055 })
        };
        layers.push(
            div()
                .absolute()
                .inset(Some(-60.0 - orb_shift * 0.5), Some(0.0), None, Some(0.0))
                .h(640.0)
                .bg_gradient(Gradient::radial_3(
                    [0.50, 0.08],
                    0.84,
                    glow_a,
                    tint.with_alpha(if is_dark { 0.065 } else { 0.04 }),
                    tint.with_alpha(0.0),
                ))
                .build(arena),
        );
        layers.push(
            div()
                .absolute()
                .inset(Some(vh * 0.34 - orb_shift), Some(0.0), None, Some(0.0))
                .h(620.0)
                .bg_gradient(Gradient::radial_at(
                    [0.16, 0.45],
                    0.56,
                    glow_b,
                    glow_b.with_alpha(0.0),
                ))
                .build(arena),
        );
        layers.push(
            div()
                .absolute()
                .inset(
                    Some(vh * 0.52 + orb_shift * 0.4),
                    Some(0.0),
                    None,
                    Some(0.0),
                )
                .h(620.0)
                .bg_gradient(Gradient::radial_at(
                    [0.84, 0.48],
                    0.56,
                    tint.with_alpha(match (is_dark, g) {
                        (true, true) => 0.18,
                        (true, false) => 0.11,
                        (false, true) => 0.12,
                        (false, false) => 0.065,
                    }),
                    tint.with_alpha(0.0),
                ))
                .build(arena),
        );

        // 2. One large ASCII brand mark beside the hero: assembles on first
        //    render, shimmers when idle, drifts with scroll.
        layers.push(super::ascii_logo::ascii_logo_field(
            arena,
            t,
            vw,
            tint,
            pattern_shift,
            self.home.anim_generation,
        ));

        // 3. Soft top & bottom canvas veils so the matrix dissolves cleanly at edges.
        layers.push(
            div()
                .absolute()
                .inset(Some(0.0), Some(0.0), None, Some(0.0))
                .h(110.0)
                .bg_gradient(Gradient::linear(
                    180.0,
                    c.canvas.with_alpha(0.68),
                    c.canvas.with_alpha(0.0),
                ))
                .build(arena),
        );
        layers.push(
            div()
                .absolute()
                .inset(None, Some(0.0), Some(0.0), Some(0.0))
                .h(96.0)
                .bg_gradient(Gradient::linear(
                    0.0,
                    c.canvas.with_alpha(0.62),
                    c.canvas.with_alpha(0.0),
                ))
                .build(arena),
        );

        div()
            .absolute()
            .inset_all(0.0)
            .clip()
            .z_index(0)
            .children(layers)
            .build(arena)
    }

    /// Left-aligned hero: release pill, headline, one-line pitch and CTAs, with
    /// the accent / theme / glass controls docked on the right (below on narrow).
    pub(super) fn render_home_hero(&self, arena: &mut UiArena, vw: f32, anim_gen: u64) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let wide = vw >= 920.0;

        let glass = LiquidGlass::REGULAR.dark(t.is_dark()).tinted(
            t.colors
                .accent
                .with_alpha(if t.is_dark() { 0.08 } else { 0.05 }),
        );
        let release_pill = div()
            .row()
            .items_center()
            .gap(8.0)
            .px(6.0)
            .pr(10.0)
            .py(4.0)
            .rounded(99.0);
        let release_pill = if self.nav.glass {
            release_pill.liquid_glass(glass)
        } else {
            release_pill
                .bg(c.surface)
                .hover_bg(c.hover)
                .border(1.0, c.border)
        };
        let release_pill = release_pill
            .on_click(crate::Msg::Nav(crate::Nav::Changelog))
            .children([
                Badge::new(format!("v{WORKSPACE_VERSION}"))
                    .tone(BadgeTone::Accent)
                    .build(arena, t),
                text_medium(arena, "Now on crates.io", c.text_secondary, 12.0),
                Icon::new(IconKind::ArrowRight)
                    .size(12.0)
                    .color(c.text_muted)
                    .build(arena, t),
            ])
            .build(arena);

        let h_size = if vw < 680.0 {
            30.0
        } else if vw < 1040.0 {
            40.0
        } else {
            52.0
        };
        let line1 = text_bold(arena, "Native-speed interfaces,", c.text, h_size);
        let line2 = text_bold(arena, "engineered in pure Rust.", c.text_muted, h_size);
        if vw >= 680.0 {
            // Large type needs less air between the letters. Not where the lines may have to
            // wrap: wrapping does not count the spacing.
            for line in [line1, line2] {
                text_no_wrap(arena, line);
                arena.nodes[line].style.text_layout.letter_spacing = h_size * -0.03;
            }
        }
        let title_col = div().col().children([line1, line2]).build(arena);

        let hero_sub = div()
            .col()
            .max_w(500.0)
            .child(text(
                arena,
                "One Rust codebase for desktop and the web. GPU-rendered with wgpu, laid out with taffy.",
                c.text_secondary,
                15.0,
            ))
            .build(arena);

        let cta_start = Button::new("Get Started")
            .variant(ButtonVariant::Primary)
            .size(ControlSize::Md)
            .on_click(crate::Msg::Nav(crate::Nav::Docs))
            .build(arena, t);
        let mut cta_components = Button::new("Components")
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Md)
            .on_click(crate::Msg::Nav(crate::Nav::Components));
        if self.nav.glass {
            cta_components = cta_components.decoration(BoxDecoration::new().liquid_glass(glass));
        }
        let cta_components = cta_components.build(arena, t);
        let cta_row = div()
            .row()
            .wrap()
            .items_center()
            .gap(10.0)
            .pt(6.0)
            .children([cta_start, cta_components])
            .build(arena);

        let copy = div()
            .col()
            .items_start()
            .gap(16.0)
            .children([release_pill, title_col, hero_sub, cta_row])
            .build(arena);
        let tools = self.render_home_hero_tools(arena, wide);

        let inner = if wide {
            div().row().justify_between().items_end().gap(32.0)
        } else {
            div().col().items_start().gap(24.0)
        }
        .w_full()
        .pt(if wide { 72.0 } else { 36.0 })
        .pb(if wide { 40.0 } else { 20.0 })
        .children([copy, tools])
        .build(arena);

        Animate::new(0x484F_4D45_0001 ^ (anim_gen << 16), inner)
            .preset(AnimatePreset::SlideUp)
            .duration_ms(320)
            .distance(12.0)
            .w_full(true)
            .build(arena)
    }

    /// Accent swatches plus theme / glass / replay toggles, without a card.
    fn render_home_hero_tools(&self, arena: &mut UiArena, wide: bool) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let is_dark = t.is_dark();

        let mut sw_nodes = Vec::with_capacity(HERO_ACCENT_MAP.len());
        for (slot, &(_name, preset_idx, col)) in HERO_ACCENT_MAP.iter().enumerate() {
            let act = crate::Msg::Page(crate::PageMsg::Home(
                crate::page_msg::HomePageMsg::HomeHeroAccentBase((slot as ActionId) as usize),
            ));
            let active = self.theme_studio.accent_idx == preset_idx;
            let hover = arena.hover_factor(act);
            let fill = match (slot, is_dark) {
                (0, true) => Rgba::hex(0x18181B),
                (0, false) => Rgba::hex(0xE4E4E7),
                _ => col,
            };
            sw_nodes.push(
                div()
                    .w(20.0)
                    .h(20.0)
                    .bg(fill)
                    .border(
                        if active { 2.0 } else { 1.0 },
                        if active { c.text } else { c.border_strong },
                    )
                    .rounded(99.0)
                    .translate(0.0, -1.5 * hover)
                    .on_click(act)
                    .build(arena),
            );
        }
        let swatch_row = div()
            .row()
            .items_center()
            .gap(6.0)
            .children(sw_nodes)
            .build(arena);

        let buttons = div()
            .row()
            .items_center()
            .gap(6.0)
            .children([
                Button::new(self.preset.label())
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .on_click(crate::Msg::CycleTheme)
                    .build(arena, t),
                Button::new("Glass")
                    .leading_icon(IconKind::Droplet)
                    .variant(if self.nav.glass {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .size(ButtonSize::Xs)
                    .on_click(crate::Msg::ToggleGlass)
                    .build(arena, t),
                Button::new("Shuffle")
                    .leading_icon(IconKind::Shuffle)
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .on_click(crate::Msg::from(
                        crate::page_msg::HomePageMsg::HomeReplayMotion,
                    ))
                    .build(arena, t),
            ])
            .build(arena);

        let col = div().col().gap(10.0);
        let col = if wide {
            col.items_end()
        } else {
            col.items_start()
        };
        let col = if self.nav.glass {
            let glass = LiquidGlass::REGULAR
                .dark(is_dark)
                .tinted(c.accent.with_alpha(if is_dark { 0.07 } else { 0.04 }));
            col.px(14.0).py(10.0).rounded(16.0).liquid_glass(glass)
        } else if wide {
            // It stands on the logo, whose letters would run through the labels.
            col.px(14.0)
                .py(10.0)
                .rounded(16.0)
                .bg(c.surface)
                .border(1.0, c.border)
        } else {
            col
        };
        col.shrink_0().children([swatch_row, buttons]).build(arena)
    }
}
