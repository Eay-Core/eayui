//! Home Bento Row 3 Left: Ambient Audio Deck (spinning conic disc, live equalizer,
//! switcher-animated track title, tweened progress) + Quick Navigation links.

use super::state::AMBIENT_TRACKS;
use crate::DocsApp;
use eayui_components::{
    AnimateLoop, AnimatePreset, AnimatedSwitcher, BorderRadius, BorderSides, BoxDecoration,
    BoxShadow, Button, ButtonSize, ButtonVariant, Easing, Gradient, Icon, IconKind, LoopPreset,
    ProgressBar, Separator, decorate_node,
};
use eayui_core::{
    ActionId, NodeId, Rgba, UiArena, div, text, text_medium, text_mono, text_semibold,
};

const KEY: u64 = 0x484F_4D45_0000_0000;

/// Equalizer bar heights in px; flat while paused.
fn eq_heights(phase: f32, playing: bool) -> [f32; 4] {
    let mut out = [3.0; 4];
    if playing {
        for (i, h) in out.iter_mut().enumerate() {
            let w = (phase * (2.0 + i as f32) + i as f32 * 0.37) * std::f32::consts::TAU;
            *h = 3.0 + 11.0 * (0.5 + 0.5 * w.sin());
        }
    }
    out
}

impl DocsApp {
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
        let disc = decorate_node(arena, disc_raw, disc_dec);
        let cover = AnimateLoop::new(disc)
            .preset(LoopPreset::Spin)
            .period_ms(4000)
            .paused(!h.player_playing)
            .build(arena);

        let play_btn = Button::new(if h.player_playing { "Pause" } else { "Play" })
            .variant(if h.player_playing {
                ButtonVariant::Outline
            } else {
                ButtonVariant::Primary
            })
            .size(ButtonSize::Xs)
            .on_click(crate::Msg::from(
                crate::page_msg::HomePageMsg::HomePlayerToggle,
            ))
            .build(arena, t);

        let meta = div()
            .col()
            .min_w(0.0)
            .gap(2.0)
            .children([
                text_semibold(arena, title, c.text, 13.5),
                text(arena, artist, c.text_muted, 11.5),
            ])
            .build(arena);
        let meta = AnimatedSwitcher::new(KEY ^ 1, h.player_track as u64, meta)
            .preset(AnimatePreset::SlideLeft)
            .distance(12.0)
            .duration_ms(260)
            .w_full(false)
            .build(arena);

        let phase = if h.player_playing {
            arena.loop_phase(1.2)
        } else {
            0.0
        };
        let bars: Vec<NodeId> = eq_heights(phase, h.player_playing)
            .into_iter()
            .map(|bh| div().w(3.0).h(bh).rounded(1.5).bg(tint).build(arena))
            .collect();
        let eq = div()
            .row()
            .h(14.0)
            .items_end()
            .gap(2.0)
            .children(bars)
            .build(arena);

        let right = div()
            .row()
            .items_center()
            .gap(10.0)
            .children([eq, play_btn])
            .build(arena);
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
                    .children([cover, meta])
                    .build(arena),
                right,
            ])
            .build(arena);

        let bar_w = if arena.viewport_width < 720.0 {
            240.0
        } else {
            340.0
        };
        let shown = arena.animate_tween(KEY ^ 2, progress, 0.5, Easing::EaseInOut);
        let prog = div()
            .col()
            .w_full()
            .gap(4.0)
            .children([
                ProgressBar::new(bar_w, shown).build(arena, t),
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
                    .on_click(crate::Msg::from(
                        crate::page_msg::HomePageMsg::HomePlayerTrackBase((i as ActionId) as usize),
                    ))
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
                crate::Msg::Nav(crate::Nav::Blocks),
            ),
            (
                IconKind::Sparkles,
                "Charts Library",
                "10 native GPU charts",
                crate::Msg::Nav(crate::Nav::Charts),
            ),
            (
                IconKind::Settings,
                "Theme Studio",
                "7 palettes & live tokens",
                crate::Msg::Nav(crate::Nav::Themes),
            ),
            (
                IconKind::Command,
                "Benchmarks",
                "10k virtual rows @ 120 FPS",
                crate::Msg::Nav(crate::Nav::Benchmarks),
            ),
        ];
        let mut nav_rows = Vec::with_capacity(nav_items.len());
        for (ic, label, meta, act) in nav_items {
            let icon = Icon::new(ic).size(13.0).color(tint).build(arena, t);
            let txt = text_medium(arena, label, c.text, 12.5);
            let right = text_mono(arena, meta, c.text_muted, 10.5);
            let chevron = Icon::new(IconKind::ChevronRight)
                .size(11.0)
                .color(c.text_muted)
                .build(arena, t);
            nav_rows.push(
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(8.0)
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
                        div()
                            .row()
                            .items_center()
                            .gap(6.0)
                            .children([right, chevron])
                            .build(arena),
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

        self.studio_card(arena, tint, false, vec![top, prog, mood_row, sep, nav_col])
    }
}

#[cfg(test)]
mod tests {
    use super::eq_heights;

    #[test]
    fn eq_heights_should_be_flat_when_paused_and_bounded_when_playing() {
        assert_eq!(eq_heights(0.3, false), [3.0; 4]);
        for p in [0.0, 0.25, 0.6, 0.99] {
            assert!(eq_heights(p, true).iter().all(|h| (3.0..=14.0).contains(h)));
        }
    }
}
