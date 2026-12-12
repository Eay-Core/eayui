//! Atmospheric GPU studio backdrop, Hero stage, and live Accent + Proof bar
//! for the Home landing page (`/`).

use super::state::{ACT_HOME_HERO_ACCENT_BASE, ACT_HOME_REPLAY_MOTION};
use super::HERO_ACCENT_MAP;
use crate::{ACT_CYCLE_THEME, ACT_NAV_COMPONENTS, ACT_NAV_DOCS, DocsApp};
use eayui_components::{
    Animate, AnimatePreset, BorderRadius, BorderSides, BoxDecoration, BoxShadow, Button,
    ButtonSize, ButtonVariant, ControlSize, Gradient, IconKind, decorate_node,
};
use eayui_core::{
    ActionId, NodeId, Rgba, UiArena, div, text, text_bold, text_medium, text_mono, text_no_wrap,
};

impl DocsApp {
    /// Renders the non-interactive GPU atmospheric backdrop: architectural drafting grid
    /// plus dual sculpted radial studio spotlights that react live to the active accent.
    pub(super) fn render_home_backdrop(&self, arena: &mut UiArena, vw: f32, tint: Rgba) -> NodeId {
        let is_dark = self.theme.is_dark();
        let grid_col = if is_dark {
            Rgba::rgba8(255, 255, 255, 11)
        } else {
            Rgba::rgba8(15, 23, 42, 13)
        };
        let grid_w = vw.clamp(320.0, 1680.0);
        let grid_h = 620.0;
        let step = 64.0;
        let cols = ((grid_w / step).ceil() as usize).min(28);
        let rows = ((grid_h / step).ceil() as usize).min(11);

        let mut layers = Vec::with_capacity(cols + rows + 4);

        // 1. Primary Hero Radial Studio Spotlight (soft cobalt or active accent)
        let hero_core = tint.with_alpha(if is_dark { 0.28 } else { 0.14 });
        let hero_mid = tint.with_alpha(if is_dark { 0.10 } else { 0.05 });
        let hero_glow_raw = div()
            .absolute()
            .inset(Some(-40.0), Some(0.0), None, Some(0.0))
            .h(560.0)
            .build(arena);
        layers.push(decorate_node(
            arena,
            hero_glow_raw,
            BoxDecoration::new().gradient(Gradient::radial_3(
                [0.5, 0.24],
                0.68,
                hero_core,
                hero_mid,
                tint.with_alpha(0.0),
            )),
        ));

        // 2. Secondary Atmospheric Counter-Bloom behind lower bento
        let sec_col = if is_dark {
            Rgba::hex(0x6366F1).with_alpha(0.09)
        } else {
            Rgba::hex(0x6366F1).with_alpha(0.05)
        };
        let sec_glow_raw = div()
            .absolute()
            .inset(Some(420.0), Some(0.0), None, Some(0.0))
            .h(520.0)
            .build(arena);
        layers.push(decorate_node(
            arena,
            sec_glow_raw,
            BoxDecoration::new().gradient(Gradient::radial_at(
                [0.78, 0.42],
                0.56,
                sec_col,
                sec_col.with_alpha(0.0),
            )),
        ));

        // 3. Architectural Drafting Hairlines (vertical + horizontal)
        for i in 1..cols {
            let x = i as f32 * step;
            layers.push(
                div()
                    .absolute()
                    .inset(Some(0.0), None, None, Some(x))
                    .w(1.0)
                    .h(grid_h)
                    .bg(grid_col)
                    .build(arena),
            );
        }
        for j in 1..rows {
            let y = j as f32 * step;
            layers.push(
                div()
                    .absolute()
                    .inset(Some(y), Some(0.0), None, Some(0.0))
                    .h(1.0)
                    .bg(grid_col)
                    .build(arena),
            );
        }

        // 4. Bottom fade mask so drafting grid dissolves seamlessly into canvas
        let fade_raw = div()
            .absolute()
            .inset(Some(360.0), Some(0.0), None, Some(0.0))
            .h(265.0)
            .build(arena);
        let canvas = self.theme.colors.canvas;
        layers.push(decorate_node(
            arena,
            fade_raw,
            BoxDecoration::new().gradient(Gradient::linear(
                180.0,
                canvas.with_alpha(0.0),
                canvas,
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

        let kicker = text_medium(
            arena,
            "Pure Rust GPU UI  ·  106 Native Components  ·  Desktop & WebAssembly",
            c.text_secondary,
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
            .pt(30.0)
            .pb(18.0)
            .gap(14.0)
            .children([kicker, title_col, hero_sub, cta_row])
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
            ("120", "FPS"),
            ("106", "Widgets"),
            ("0", "DOM Nodes"),
            ("6", "SDF Modes"),
        ];
        let mut metric_nodes = Vec::with_capacity(metrics.len() * 2);
        for (idx, (val, lbl)) in metrics.into_iter().enumerate() {
            if idx > 0 {
                metric_nodes.push(div().w(1.0).h(14.0).bg(c.border).build(arena));
            }
            let raw_v = text_mono(arena, val, c.text, 12.5);
            let v_node = text_no_wrap(arena, raw_v);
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
