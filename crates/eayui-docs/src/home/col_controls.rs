//! Home Bento Row 1 Right: Interactive Shader & Motion controls. Tabs swap panels with
//! an `AnimatedSwitcher`; the surface preset cross-fades via a tween; the stiffness
//! slider drives a live spring.

use crate::DocsApp;
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, BorderRadius, BorderSides, BoxDecoration, BoxShadow, Button,
    ButtonSize, ButtonVariant, Easing, Gradient, Icon, IconKind, Slider, Spinner, Spring, Switch,
    decorate_node,
};
use eayui_core::{ActionId, NodeId, Rgba, UiArena, div, text, text_mono, text_semibold};

const KEY: u64 = 0x484F_4354_0000_0000;
const SPRING_TRACK_W: f32 = 220.0;
const SPRING_PUCK: f32 = 18.0;

const PRESETS: [(&str, Rgba, Rgba); 4] = [
    ("Cobalt", Rgba::hex(0x2563EB), Rgba::hex(0x4F46E5)),
    ("Emerald", Rgba::hex(0x059669), Rgba::hex(0x0D9488)),
    ("Solar", Rgba::hex(0xEA580C), Rgba::hex(0xE11D48)),
    ("Violet", Rgba::hex(0x7C3AED), Rgba::hex(0x2563EB)),
];

/// Maps the stiffness slider (`0..=100`) to an under-damped spring so the wobble is visible.
fn slider_spring(value: f32) -> Spring {
    let stiffness = 80.0 + value.clamp(0.0, 100.0) * 4.2;
    Spring::new(stiffness, 2.0 * stiffness.sqrt() * 0.32)
}

impl DocsApp {
    pub(super) fn render_home_controls_shader_card(
        &self,
        arena: &mut UiArena,
        tint: Rgba,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let h = &self.home;

        let hdr = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([
                text_semibold(arena, "Interactive Shader & Motion", c.text, 14.0),
                text_mono(arena, "BoxDecoration", c.text_muted, 11.0),
            ])
            .build(arena);

        let segs: Vec<NodeId> = ["Design", "Shaders", "Motion"]
            .into_iter()
            .enumerate()
            .map(|(i, lbl)| {
                Button::new(lbl)
                    .variant(if h.ctrl_tab == i {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .size(ButtonSize::Xs)
                    .on_click(crate::Msg::from(
                        crate::page_msg::HomePageMsg::HomeCtrlTabBase((i as ActionId) as usize),
                    ))
                    .build(arena, t)
            })
            .collect();
        let seg_bar = div()
            .row()
            .w_full()
            .items_center()
            .gap(4.0)
            .p(3.0)
            .bg(c.canvas.with_alpha(0.65))
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children(segs)
            .build(arena);

        let banner = self.render_home_shader_banner(arena);
        let panel = match h.ctrl_tab {
            0 => self.render_home_ctrl_design(arena),
            1 => self.render_home_ctrl_shaders(arena),
            _ => self.render_home_ctrl_motion(arena, tint),
        };
        let panel = div().col().w_full().min_h(112.0).child(panel).build(arena);
        let panel = AnimatedSwitcher::new(KEY ^ 1, h.ctrl_tab as u64, panel)
            .preset(AnimatePreset::SlideUp)
            .distance(10.0)
            .duration_ms(260)
            .build(arena);

        self.studio_card(arena, tint, true, vec![hdr, seg_bar, banner, panel])
    }

    /// Gradient banner whose colours and glow tween between presets instead of snapping.
    fn render_home_shader_banner(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let h = &self.home;
        let target = (h.surface_preset % PRESETS.len()) as f32;
        let k = arena
            .animate_tween(KEY ^ 2, target, 0.45, Easing::EaseInOut)
            .clamp(0.0, (PRESETS.len() - 1) as f32);
        let lo = k.floor() as usize;
        let hi = (lo + 1).min(PRESETS.len() - 1);
        let f = k - lo as f32;
        let ga = PRESETS[lo].1.lerp(PRESETS[hi].1, f);
        let gb = PRESETS[lo].2.lerp(PRESETS[hi].2, f);
        let glow = arena.animate_tween(
            KEY ^ 3,
            if h.surface_glow { 1.0 } else { 0.0 },
            0.3,
            Easing::EaseOut,
        );
        let mut dec = BoxDecoration::new()
            .gradient(Gradient::linear(135.0, ga, gb))
            .border_radius(BorderRadius::circular(10.0))
            .border(BorderSides::all(1.0, Rgba::rgba8(255, 255, 255, 58)));
        if glow > 0.01 {
            dec = dec.shadow(BoxShadow::new(
                0.0,
                8.0,
                20.0,
                -2.0,
                ga.with_alpha(0.42 * glow),
            ));
        }

        let white = Rgba::hex(0xFFFFFF);
        let status = if h.ctrl_spinning {
            Spinner::new().size(13.0).color(white).build(arena, t)
        } else {
            Icon::new(IconKind::Check)
                .size(13.0)
                .color(white)
                .build(arena, t)
        };
        let name = PRESETS[h.surface_preset % PRESETS.len()].0;
        let raw = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(12.0)
            .py(10.0)
            .on_click(crate::Msg::from(
                crate::page_msg::HomePageMsg::HomeCtrlSpinToggle,
            ))
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(8.0)
                    .children([
                        status,
                        text_semibold(arena, format!("SDF Surface · {name}"), white, 12.5),
                    ])
                    .build(arena),
                text_mono(
                    arena,
                    if h.ctrl_spinning {
                        "60-120 Hz"
                    } else {
                        "Cached"
                    },
                    Rgba::rgba8(255, 255, 255, 215),
                    10.5,
                ),
            ])
            .build(arena);
        decorate_node(arena, raw, dec)
    }

    fn render_home_ctrl_design(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let h = &self.home;
        let preset_btns: Vec<NodeId> = PRESETS
            .iter()
            .enumerate()
            .map(|(i, (lbl, _, _))| {
                Button::new(*lbl)
                    .variant(if h.surface_preset == i {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .size(ButtonSize::Xs)
                    .on_click(crate::Msg::from(
                        crate::page_msg::HomePageMsg::HomeSurfacePresetBase(
                            (i as ActionId) as usize,
                        ),
                    ))
                    .build(arena, t)
            })
            .collect();
        let preset_row = div()
            .row()
            .wrap()
            .items_center()
            .gap(4.0)
            .children(preset_btns)
            .build(arena);
        let sw_glow = Switch::new("Ambient Glow Shadow", h.surface_glow)
            .on_click(crate::Msg::from(
                crate::page_msg::HomePageMsg::HomeSurfaceGlowToggle,
            ))
            .build(arena, t);
        div()
            .col()
            .w_full()
            .gap(10.0)
            .children([preset_row, sw_glow])
            .build(arena)
    }

    fn render_home_ctrl_shaders(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let h = &self.home;
        let sw_spin = Switch::new("Animated Pipeline Spinner", h.ctrl_spinning)
            .on_click(crate::Msg::from(
                crate::page_msg::HomePageMsg::HomeCtrlSpinToggle,
            ))
            .build(arena, t);
        let sw_aa = Switch::new("Hardware 4x SDF Antialiasing", h.prefs[0])
            .on_click(crate::Msg::from(
                crate::page_msg::HomePageMsg::HomePrefToggleBase(0),
            ))
            .build(arena, t);
        let modes = text_mono(
            arena,
            "rect · border · gradient · shadow · blur · image",
            c.text_muted,
            10.5,
        );
        div()
            .col()
            .w_full()
            .gap(10.0)
            .children([sw_spin, sw_aa, modes])
            .build(arena)
    }

    /// Spring puck that flips sides every 1.8 s; the slider sets its stiffness live.
    fn render_home_ctrl_motion(&self, arena: &mut UiArena, tint: Rgba) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let h = &self.home;
        let spring = slider_spring(h.ctrl_slider);
        let slider_hdr = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([
                text(arena, "Spring Stiffness", c.text_secondary, 12.0),
                text_mono(
                    arena,
                    format!("k {:.0} · d {:.1}", spring.stiffness, spring.damping),
                    c.text,
                    11.5,
                ),
            ])
            .build(arena);
        let slider = Slider::new(h.ctrl_slider, 0.0, 100.0)
            .show_value(false)
            .on_click(crate::Msg::from(
                crate::page_msg::HomePageMsg::HomeCtrlSlider,
            ))
            .build(arena, t);

        let target = if arena.loop_phase(3.6) < 0.5 {
            0.0
        } else {
            1.0
        };
        let p = arena.animate_spring_with(KEY ^ 4, target, spring);
        let rail = div()
            .absolute()
            .inset(Some(SPRING_PUCK * 0.5 - 1.0), None, None, Some(0.0))
            .w(SPRING_TRACK_W)
            .h(2.0)
            .rounded(1.0)
            .bg(c.border)
            .build(arena);
        let puck = div()
            .absolute()
            .inset(
                Some(0.0),
                None,
                None,
                Some(p * (SPRING_TRACK_W - SPRING_PUCK)),
            )
            .w(SPRING_PUCK)
            .h(SPRING_PUCK)
            .rounded(SPRING_PUCK * 0.5)
            .bg(tint)
            .border(2.0, Rgba::rgba8(255, 255, 255, 200))
            .build(arena);
        let track = div()
            .w(SPRING_TRACK_W)
            .h(SPRING_PUCK)
            .children([rail, puck])
            .build(arena);
        div()
            .col()
            .w_full()
            .gap(10.0)
            .children([slider_hdr, slider, track])
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::slider_spring;

    #[test]
    fn slider_spring_should_stay_underdamped_and_stiffen_with_value() {
        let soft = slider_spring(0.0);
        let stiff = slider_spring(100.0);
        assert!(stiff.stiffness > soft.stiffness);
        for s in [soft, stiff] {
            assert!(s.damping < 2.0 * s.stiffness.sqrt());
        }
    }
}
