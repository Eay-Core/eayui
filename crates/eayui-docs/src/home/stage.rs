//! Atmospheric GPU studio backdrop, Hero stage, and live Accent + Proof bar
//! for the Home landing page (`/`).

use super::HERO_ACCENT_MAP;
use super::state::{ACT_HOME_HERO_ACCENT_BASE, ACT_HOME_REPLAY_MOTION};
use crate::changelog::parser::WORKSPACE_VERSION;
use crate::{ACT_CYCLE_THEME, ACT_NAV_CHANGELOG, ACT_NAV_COMPONENTS, ACT_NAV_DOCS, DocsApp};
use eayui_components::{
    Animate, AnimatePreset, Badge, BadgeTone, BorderRadius, BorderSides, BoxDecoration, BoxShadow,
    Button, ButtonSize, ButtonVariant, ControlSize, Easing, Gradient, Icon, IconKind,
    decorate_node,
};
use eayui_core::{
    ActionId, NodeId, Rgba, UiArena, div, text, text_bold, text_medium, text_mono, text_no_wrap,
};

impl DocsApp {
    /// Renders a clean, grid-free atmospheric silk gradient backdrop that responds
    /// subtly to the active theme accent without visual clutter.
    pub(super) fn render_home_backdrop(&self, arena: &mut UiArena, _vw: f32, tint: Rgba) -> NodeId {
        let is_dark = self.theme.is_dark();
        let mut layers = Vec::with_capacity(3);

        // 1. Wide, whisper-soft zenith studio glow anchored smoothly above the Hero
        let hero_core = tint.with_alpha(if is_dark { 0.15 } else { 0.085 });
        let hero_mid = tint.with_alpha(if is_dark { 0.045 } else { 0.025 });
        let hero_glow_raw = div()
            .absolute()
            .inset(Some(-80.0), Some(0.0), None, Some(0.0))
            .h(680.0)
            .build(arena);
        layers.push(decorate_node(
            arena,
            hero_glow_raw,
            BoxDecoration::new().gradient(Gradient::radial_3(
                [0.5, 0.06],
                0.86,
                hero_core,
                hero_mid,
                tint.with_alpha(0.0),
            )),
        ));

        // 2. Subtle complementary tonal wash on the upper-right for quiet depth
        let sec_base = if is_dark {
            Rgba::hex(0x818CF8)
        } else {
            Rgba::hex(0x6366F1)
        };
        let sec_col = sec_base.with_alpha(if is_dark { 0.065 } else { 0.035 });
        let sec_glow_raw = div()
            .absolute()
            .inset(Some(80.0), Some(0.0), None, Some(0.0))
            .h(620.0)
            .build(arena);
        layers.push(decorate_node(
            arena,
            sec_glow_raw,
            BoxDecoration::new().gradient(Gradient::radial_at(
                [0.82, 0.24],
                0.62,
                sec_col,
                sec_col.with_alpha(0.0),
            )),
        ));

        // 3. Soft vertical studio top-light veil dissolving into the neutral canvas
        let veil_top = if is_dark {
            Rgba::rgba8(255, 255, 255, 7)
        } else {
            Rgba::rgba8(15, 23, 42, 6)
        };
        let veil_raw = div()
            .absolute()
            .inset(Some(0.0), Some(0.0), None, Some(0.0))
            .h(220.0)
            .build(arena);
        layers.push(decorate_node(
            arena,
            veil_raw,
            BoxDecoration::new().gradient(Gradient::linear(
                180.0,
                veil_top,
                veil_top.with_alpha(0.0),
            )),
        ));

        div()
            .absolute()
            .inset(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .clip()
            .z_index(0)
            .children(layers)
            .build(arena)
    }

    pub(super) fn render_home_hero(&self, arena: &mut UiArena, vw: f32, anim_gen: u64) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let release_pill = div()
            .row()
            .wrap()
            .items_center()
            .justify_center()
            .gap(8.0)
            .px(10.0)
            .py(5.0)
            .bg(c.surface)
            .hover_bg(c.hover)
            .border(1.0, c.border_strong)
            .rounded(99.0)
            .on_click(ACT_NAV_CHANGELOG)
            .children([
                Badge::new(format!("v{WORKSPACE_VERSION}"))
                    .tone(BadgeTone::Accent)
                    .build(arena, t),
                text_medium(
                    arena,
                    "1,064+ Icons, Duotone & 5-Stop Gradients · Published on crates.io",
                    c.text_secondary,
                    12.0,
                ),
                Icon::new(IconKind::ArrowRight)
                    .size(13.0)
                    .color(c.text_muted)
                    .build(arena, t),
            ])
            .build(arena);

        let kicker = text_medium(
            arena,
            format!(
                "Pure Rust GPU UI  ·  {} Native Components  ·  Desktop & WebAssembly",
                crate::catalog::COMPONENTS.len()
            ),
            c.text_muted,
            12.0,
        );

        let h_size = if vw < 680.0 {
            28.0
        } else if vw < 1040.0 {
            36.0
        } else {
            44.0
        };
        let line1 = text_bold(arena, "Native-speed interfaces,", c.text, h_size);
        let line2 = text_bold(arena, "engineered in pure Rust.", c.text, h_size);
        let title_col = div()
            .col()
            .items_center()
            .gap(2.0)
            .children([line1, line2])
            .build(arena);

        let hero_sub = div()
            .col()
            .max_w(580.0)
            .items_center()
            .child(text(
                arena,
                "Build low-latency desktop and web interfaces from a single Rust codebase — powered by wgpu SDF rendering, taffy Flexbox, and cosmic-text shaping.",
                c.text_secondary,
                14.5,
            ))
            .build(arena);

        let cta_start = Button::new("Get Started")
            .variant(ButtonVariant::Primary)
            .size(ControlSize::Md)
            .on_click(ACT_NAV_DOCS)
            .build(arena, t);
        let cta_components = Button::new("Explore Components")
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Md)
            .on_click(ACT_NAV_COMPONENTS)
            .build(arena, t);
        let cta_row = div()
            .row()
            .wrap()
            .items_center()
            .justify_center()
            .gap(10.0)
            .children([cta_start, cta_components])
            .build(arena);

        let inner = div()
            .col()
            .w_full()
            .items_center()
            .pt(26.0)
            .pb(18.0)
            .gap(13.0)
            .children([release_pill, kicker, title_col, hero_sub, cta_row])
            .build(arena);

        Animate::new(0x484F_4D45_0001 ^ (anim_gen << 16), inner)
            .preset(AnimatePreset::SlideUp)
            .duration_ms(320)
            .distance(12.0)
            .w_full(true)
            .build(arena)
    }

    pub(super) fn render_home_accent_proof_bar(
        &self,
        arena: &mut UiArena,
        vw: f32,
        tint: Rgba,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let is_dark = t.is_dark();

        let mut sw_nodes = Vec::with_capacity(HERO_ACCENT_MAP.len());
        for (slot, &(_name, preset_idx, col)) in HERO_ACCENT_MAP.iter().enumerate() {
            let act = ACT_HOME_HERO_ACCENT_BASE + slot as ActionId;
            let active = self.theme_studio.accent_idx == preset_idx;
            let hover = arena.hover_factor(act);
            let fill = if slot == 0 {
                if is_dark {
                    Rgba::hex(0x18181B)
                } else {
                    Rgba::hex(0xE4E4E7)
                }
            } else {
                col
            };
            let box_dot = div()
                .w(18.0)
                .h(18.0)
                .bg(fill)
                .border(
                    if active { 2.0 } else { 1.0 },
                    if active { c.text } else { c.border_strong },
                )
                .rounded(5.0)
                .translate(0.0, -1.5 * hover)
                .on_click(act)
                .build(arena);
            sw_nodes.push(box_dot);
        }
        let swatch_row = div()
            .row()
            .items_center()
            .gap(6.0)
            .children(sw_nodes)
            .build(arena);

        let metrics = [
            (120.0, "FPS"),
            (crate::catalog::COMPONENTS.len() as f32, "Widgets"),
            (0.0, "DOM Nodes"),
            (6.0, "SDF Modes"),
        ];
        let count_key = 0x484F_5052_0000_0000 ^ (self.home.anim_generation << 8);
        let mut metric_nodes = Vec::with_capacity(metrics.len() * 2);
        for (idx, (val, lbl)) in metrics.into_iter().enumerate() {
            if idx > 0 {
                metric_nodes.push(div().w(1.0).h(14.0).bg(c.border).build(arena));
            }
            let shown =
                arena.animate_tween_from(count_key ^ idx as u64, 0.0, val, 0.9, Easing::EaseOut);
            let raw_v = text_mono(arena, format!("{shown:.0}"), c.text, 12.5);
            let v_node = text_no_wrap(arena, raw_v);
            let v_node = div()
                .row()
                .min_w(24.0)
                .justify_end()
                .child(v_node)
                .build(arena);
            let raw_l = text(arena, lbl, c.text_muted, 12.0);
            let l_node = text_no_wrap(arena, raw_l);
            metric_nodes.push(
                div()
                    .row()
                    .shrink_0()
                    .items_center()
                    .gap(5.0)
                    .children([v_node, l_node])
                    .build(arena),
            );
        }
        let metrics_row = div()
            .row()
            .wrap()
            .items_center()
            .gap(14.0)
            .children(metric_nodes)
            .build(arena);

        let right_tools = div()
            .row()
            .shrink_0()
            .items_center()
            .gap(6.0)
            .children([
                Button::new(self.preset.label())
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .on_click(ACT_CYCLE_THEME)
                    .build(arena, t),
                Button::new("Replay")
                    .leading_icon(IconKind::Sparkles)
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Xs)
                    .on_click(ACT_HOME_REPLAY_MOTION)
                    .build(arena, t),
            ])
            .build(arena);

        let bar_raw = if vw < 920.0 {
            div()
                .col()
                .w_full()
                .gap(10.0)
                .px(14.0)
                .py(10.0)
                .children([
                    div()
                        .row()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .children([swatch_row, right_tools])
                        .build(arena),
                    metrics_row,
                ])
                .build(arena)
        } else {
            div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(16.0)
                .px(16.0)
                .py(10.0)
                .children([swatch_row, metrics_row, right_tools])
                .build(arena)
        };

        let bar_dec = BoxDecoration::new()
            .gradient(Gradient::linear(
                180.0,
                if is_dark {
                    c.elevated.with_alpha(0.86)
                } else {
                    c.surface
                },
                c.surface.with_alpha(0.92),
            ))
            .border_radius(BorderRadius::circular(t.radius.lg.max(12.0)))
            .border(BorderSides::all(1.0, c.border))
            .shadow(BoxShadow::inset(
                0.0,
                1.0,
                0.0,
                0.0,
                if is_dark {
                    Rgba::rgba8(255, 255, 255, 26)
                } else {
                    Rgba::rgba8(255, 255, 255, 210)
                },
            ))
            .shadow(BoxShadow::new(
                0.0,
                10.0,
                24.0,
                -6.0,
                tint.with_alpha(if is_dark { 0.14 } else { 0.08 }),
            ));
        decorate_node(arena, bar_raw, bar_dec)
    }
}
