//! Home Bento Controls: Interactive Shader & Spring Controls (Row 1 Right)
//! plus Ambient Audio Deck & Quick Navigation (Row 3 Left).

use super::state::{
    ACT_HOME_CTRL_SLIDER, ACT_HOME_CTRL_SPIN_TOGGLE, ACT_HOME_CTRL_TAB_BASE,
    ACT_HOME_PLAYER_TOGGLE, ACT_HOME_PLAYER_TRACK_BASE, ACT_HOME_PREF_TOGGLE_BASE,
    ACT_HOME_SURFACE_GLOW_TOGGLE, ACT_HOME_SURFACE_PRESET_BASE, AMBIENT_TRACKS,
};
use super::studio_card;
use crate::{ACT_NAV_BENCHMARKS, ACT_NAV_BLOCKS, ACT_NAV_CHARTS, ACT_NAV_THEMES, DocsApp};
use eayui_components::{
    BorderRadius, BorderSides, BoxDecoration, BoxShadow, Button, ButtonSize, ButtonVariant,
    Gradient, Icon, IconKind, ProgressBar, Separator, Slider, Spinner, Switch, decorate_node,
};
use eayui_core::{
    ActionId, NodeId, Rgba, UiArena, div, text, text_medium, text_mono, text_semibold,
};

impl DocsApp {
    /// Row 1 Right: Interactive Shader & Spring Controls (clean single-value slider,
    /// live BoxDecoration gradient preset strip, working toggles).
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
                    .on_click(ACT_HOME_CTRL_TAB_BASE + i as ActionId)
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

        // Live BoxDecoration gradient banner
        let presets = [
            ("Cobalt", Rgba::hex(0x2563EB), Rgba::hex(0x4F46E5)),
            ("Emerald", Rgba::hex(0x059669), Rgba::hex(0x0D9488)),
            ("Solar", Rgba::hex(0xEA580C), Rgba::hex(0xE11D48)),
            ("Violet", Rgba::hex(0x7C3AED), Rgba::hex(0x2563EB)),
        ];
        let (p_name, ga, gb) = presets[h.surface_preset % presets.len()];
        let mut p_dec = BoxDecoration::new()
            .gradient(Gradient::linear(135.0, ga, gb))
            .border_radius(BorderRadius::circular(10.0))
            .border(BorderSides::all(1.0, Rgba::rgba8(255, 255, 255, 58)));
        if h.surface_glow {
            p_dec = p_dec.shadow(BoxShadow::new(0.0, 8.0, 20.0, -2.0, ga.with_alpha(0.42)));
        }

        let spin_node = if h.ctrl_spinning {
            Spinner::new()
                .size(13.0)
                .color(Rgba::hex(0xFFFFFF))
                .build(arena, t)
        } else {
            Icon::new(IconKind::Check)
                .size(13.0)
                .color(Rgba::hex(0xFFFFFF))
                .build(arena, t)
        };
        let banner_raw = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(12.0)
            .py(10.0)
            .on_click(ACT_HOME_CTRL_SPIN_TOGGLE)
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(8.0)
                    .children([
                        spin_node,
                        text_semibold(
                            arena,
                            format!("SDF Surface · {p_name}"),
                            Rgba::hex(0xFFFFFF),
                            12.5,
                        ),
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
        let banner = decorate_node(arena, banner_raw, p_dec);

        let preset_btns: Vec<NodeId> = presets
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
                    .on_click(ACT_HOME_SURFACE_PRESET_BASE + i as ActionId)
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

        // Single-readout Slider (show_value(false) eliminates duplicate floating number)
        let slider_hdr = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([
                text(arena, "Spring Stiffness", c.text_secondary, 12.0),
                text_mono(
                    arena,
                    format!("{}%", h.ctrl_slider.round() as i32),
                    c.text,
                    12.0,
                ),
            ])
            .build(arena);
        let slider = Slider::new(h.ctrl_slider, 0.0, 100.0)
            .show_value(false)
            .on_click(ACT_HOME_CTRL_SLIDER)
            .build(arena, t);
        let slider_block = div()
            .col()
            .w_full()
            .gap(4.0)
            .children([slider_hdr, slider])
            .build(arena);

        let sw_glow = Switch::new("Ambient Glow Shadow", h.surface_glow)
            .on_click(ACT_HOME_SURFACE_GLOW_TOGGLE)
            .build(arena, t);
        let sw_aa = Switch::new("Hardware 4x SDF Antialiasing", h.prefs[0])
            .on_click(ACT_HOME_PREF_TOGGLE_BASE)
            .build(arena, t);
        let switches = div()
            .col()
            .w_full()
            .gap(8.0)
            .children([sw_glow, sw_aa])
            .build(arena);

        studio_card(
            arena,
            t,
            tint,
            true,
            vec![hdr, seg_bar, banner, preset_row, slider_block, switches],
        )
    }

    /// Row 3 Left: Ambient Audio Deck with conic GPU disc artwork + Quick Navigation links.
    pub(super) fn render_home_media_nav_card(&self, arena: &mut UiArena, tint: Rgba) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let h = &self.home;
        let (title, artist, clock, progress) = AMBIENT_TRACKS[h.player_track];

        let (g_a, g_b, g_c) = match h.player_track {
            1 => (
                Rgba::hex(0xD97706),
                Rgba::hex(0x9A3412),
                Rgba::hex(0xF59E0B),
            ),
            2 => (
                Rgba::hex(0x4F46E5),
                Rgba::hex(0x1E1B4B),
                Rgba::hex(0x38BDF8),
            ),
            _ => (
                Rgba::hex(0x0D9488),
                Rgba::hex(0x0F172A),
                Rgba::hex(0x38BDF8),
            ),
        };
        let disc_dec = BoxDecoration::new()
            .gradient(Gradient::conic_3(25.0, g_a, g_b, g_c))
            .border_radius(BorderRadius::circular(999.0))
            .border(BorderSides::all(1.5, Rgba::rgba8(255, 255, 255, 75)))
            .shadow(BoxShadow::new(0.0, 6.0, 16.0, 0.0, g_a.with_alpha(0.35)));
        let spindle = div()
            .w(12.0)
            .h(12.0)
            .bg(c.surface)
            .border(1.5, Rgba::rgba8(255, 255, 255, 180))
            .rounded(t.radius.full)
            .build(arena);
        let disc_raw = div()
            .row()
            .w(44.0)
            .h(44.0)
            .shrink_0()
            .items_center()
            .justify_center()
            .child(spindle)
            .build(arena);
        let cover = decorate_node(arena, disc_raw, disc_dec);

        let play_btn = Button::new(if h.player_playing { "Pause" } else { "Play" })
            .variant(if h.player_playing {
                ButtonVariant::Outline
            } else {
                ButtonVariant::Primary
            })
            .size(ButtonSize::Xs)
            .on_click(ACT_HOME_PLAYER_TOGGLE)
            .build(arena, t);

        let top = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(10.0)
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(10.0)
                    .min_w(0.0)
                    .children([
                        cover,
                        div()
                            .col()
                            .min_w(0.0)
                            .gap(2.0)
                            .children([
                                text_semibold(arena, title, c.text, 13.5),
                                text(arena, artist, c.text_muted, 11.5),
                            ])
                            .build(arena),
                    ])
                    .build(arena),
                play_btn,
            ])
            .build(arena);

        let bar_w = if arena.viewport_width < 720.0 {
            240.0
        } else {
            340.0
        };
        let prog = div()
            .col()
            .w_full()
            .gap(4.0)
            .children([
                ProgressBar::new(bar_w, progress).build(arena, t),
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .children([
                        text(
                            arena,
                            if h.player_playing {
                                "Audio Deck · Playing"
                            } else {
                                "Audio Deck · Paused"
                            },
                            c.text_muted,
                            11.0,
                        ),
                        text_mono(arena, clock, c.text_muted, 11.0),
                    ])
                    .build(arena),
            ])
            .build(arena);

        let moods: Vec<NodeId> = ["Rain", "Espresso", "Synth"]
            .into_iter()
            .enumerate()
            .map(|(i, lbl)| {
                Button::new(lbl)
                    .variant(if h.player_track == i {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .size(ButtonSize::Xs)
                    .on_click(ACT_HOME_PLAYER_TRACK_BASE + i as ActionId)
                    .build(arena, t)
            })
            .collect();
        let mood_row = div()
            .row()
            .items_center()
            .gap(4.0)
            .children(moods)
            .build(arena);

        let sep = Separator::horizontal().build(arena, t);

        let nav_items = [
            (
                IconKind::Grid,
                "UI Blocks",
                "13 interactive screens",
                ACT_NAV_BLOCKS,
            ),
            (
                IconKind::Sparkles,
                "Charts Library",
                "10 native GPU charts",
                ACT_NAV_CHARTS,
            ),
            (
                IconKind::Settings,
                "Theme Studio",
                "7 palettes & live tokens",
                ACT_NAV_THEMES,
            ),
            (
                IconKind::Command,
                "Benchmarks",
                "10k virtual rows @ 120 FPS",
                ACT_NAV_BENCHMARKS,
            ),
        ];
        let mut nav_rows = Vec::with_capacity(nav_items.len());
        for (ic, label, meta, act) in nav_items {
            let icon = Icon::new(ic).size(13.0).color(tint).build(arena, t);
            let txt = text_medium(arena, label, c.text, 12.5);
            let right = text_mono(arena, meta, c.text_muted, 10.5);
            nav_rows.push(
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .px(8.0)
                    .py(6.0)
                    .rounded(t.radius.sm)
                    .hover_bg(c.hover)
                    .on_click(act)
                    .children([
                        div()
                            .row()
                            .items_center()
                            .gap(8.0)
                            .children([icon, txt])
                            .build(arena),
                        right,
                    ])
                    .build(arena),
            );
        }
        let nav_col = div()
            .col()
            .w_full()
            .gap(2.0)
            .children(nav_rows)
            .build(arena);

        studio_card(
            arena,
            t,
            tint,
            false,
            vec![top, prog, mood_row, sep, nav_col],
        )
    }
}
