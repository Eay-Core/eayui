//! Floating Navbar Live Theme Studio popover for instant theme, accent,
//! radius, named recipe, and global spring motion switching across every page.

use crate::blocks::Tune;
use crate::blocks::state::ACT_BLOCKS_MOTION_MODE_BASE;
use crate::themes::state::{
    ACCENT_PRESETS, ACT_TH_ACCENT_BASE, ACT_TH_BASE_COLOR_BASE, ACT_TH_MODE_DARK,
    ACT_TH_MODE_LIGHT, ACT_TH_NAMED_BASE, ACT_TH_RADIUS_BASE, ACT_TH_RESET,
    ACT_TH_TRANSITION_BASE, RADIUS_PRESETS,
};
use crate::{ACT_NAV_THEMES, DocsApp};
use eayui_components::{Button, ButtonSize, ButtonVariant, Icon, IconKind, LiquidGlass};
use eayui_core::{
    BaseColor, CursorStyle, Easing, Gradient, NamedTheme, NodeId, UiArena, auto_toggle_action, div,
    text, text_medium, text_no_wrap, text_semibold,
};

/// Auto-state key storing whether the floating Live Theme Studio popover is open.
const THEME_POPOVER_KEY: u64 = 0x5448_504F_5001;
/// Spring animation key for the floating Live Theme Studio popover reveal.
const THEME_POPOVER_ANIM_KEY: u64 = 0x5448_504F_5002;

impl DocsApp {
    /// Renders the compact Navbar palette trigger button with an active accent color dot.
    pub(crate) fn render_theme_studio_nav_btn(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let open = arena.auto_bool(THEME_POPOVER_KEY, false);
        let accent_dot = div()
            .w(7.0)
            .h(7.0)
            .rounded(t.radius.full)
            .bg(c.accent)
            .border(1.0, c.surface)
            .build(arena);
        let icon = Icon::new(IconKind::Palette)
            .size(15.0)
            .color(if open { c.accent } else { c.text_secondary })
            .build(arena, t);
        let badge_pos = div()
            .absolute()
            .inset(Some(4.0), Some(4.0), None, None)
            .child(accent_dot)
            .build(arena);
        div()
            .row()
            .w(32.0)
            .h(32.0)
            .shrink_0()
            .items_center()
            .justify_center()
            .rounded(t.radius.md)
            .bg(if open {
                c.accent.with_alpha(0.14)
            } else {
                c.canvas.with_alpha(0.0)
            })
            .border(if open { 1.0 } else { 0.0 }, c.accent.with_alpha(0.45))
            .hover_bg(c.hover)
            .cursor(CursorStyle::Pointer)
            .on_click(auto_toggle_action(THEME_POPOVER_KEY))
            .children([icon, badge_pos])
            .build(arena)
    }

    /// Renders the spring-animated floating Live Theme Studio popover anchored below the Navbar.
    pub(crate) fn render_theme_studio_popover(
        &self,
        arena: &mut UiArena,
        tune: Tune,
    ) -> Option<NodeId> {
        let open = arena.auto_bool(THEME_POPOVER_KEY, false);
        let progress = arena.animate_spring(THEME_POPOVER_ANIM_KEY, if open { 1.0 } else { 0.0 });
        if !open && progress <= 0.01 {
            return None;
        }
        let anim_t = progress.clamp(0.0, 1.0);
        let t = &self.theme;
        let c = &t.colors;
        let ts = &self.theme_studio;
        let pop_w = (arena.viewport_width - 24.0).clamp(300.0, 368.0);

        // --- Header ---
        let title_grp = div()
            .row()
            .items_center()
            .gap(7.0)
            .children([
                Icon::new(IconKind::Palette)
                    .size(15.0)
                    .color(c.accent)
                    .build(arena, t),
                text_semibold(arena, "Live Theme Studio", c.text, 14.0),
            ])
            .build(arena);
        let reset_btn = Button::new("Reset")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Sm)
            .on_click(ACT_TH_RESET)
            .build(arena, t);
        let close_btn = div()
            .row()
            .w(26.0)
            .h(26.0)
            .items_center()
            .justify_center()
            .rounded(t.radius.sm)
            .hover_bg(c.hover)
            .cursor(CursorStyle::Pointer)
            .on_click(auto_toggle_action(THEME_POPOVER_KEY))
            .child(
                Icon::new(IconKind::Close)
                    .size(13.0)
                    .color(c.text_muted)
                    .build(arena, t),
            )
            .build(arena);
        let header_right = div()
            .row()
            .items_center()
            .gap(4.0)
            .children([reset_btn, close_btn])
            .build(arena);
        let header = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([title_grp, header_right])
            .build(arena);

        // --- Mode (Dark / Light) ---
        let mode_row = {
            let mk = |arena: &mut UiArena, label: &str, icon: IconKind, active: bool, act| {
                let ic = Icon::new(icon)
                    .size(13.0)
                    .color(if active { c.on_accent } else { c.text_secondary })
                    .build(arena, t);
                let lbl = if active {
                    text_medium(arena, label, c.on_accent, 11.5)
                } else {
                    text(arena, label, c.text_secondary, 11.5)
                };
                div()
                    .row()
                    .grow(1.0)
                    .basis(0.0)
                    .items_center()
                    .justify_center()
                    .gap(5.0)
                    .py(5.5)
                    .rounded(t.radius.sm)
                    .bg(if active { c.accent } else { c.elevated.with_alpha(0.65) })
                    .border(1.0, if active { c.accent } else { c.border })
                    .hover_bg(if active { c.accent } else { c.hover })
                    .cursor(CursorStyle::Pointer)
                    .on_click(act)
                    .children([ic, text_no_wrap(arena, lbl)])
                    .build(arena)
            };
            let dark_btn = mk(arena, "Dark", IconKind::Moon, ts.mode.is_dark(), ACT_TH_MODE_DARK);
            let light_btn = mk(
                arena,
                "Light",
                IconKind::Sun,
                !ts.mode.is_dark(),
                ACT_TH_MODE_LIGHT,
            );
            div()
                .row()
                .w_full()
                .gap(6.0)
                .children([dark_btn, light_btn])
                .build(arena)
        };

        // --- Quick Recipes (NamedTheme::ALL) ---
        let recipe_lbl = text_medium(arena, "Presets", c.text_muted, 11.0);
        let recipe_chips: Vec<NodeId> = NamedTheme::ALL
            .iter()
            .enumerate()
            .map(|(i, &n)| {
                let active =
                    ts.base_color == n.base() && ts.adv.custom_accent == Some(n.accent());
                let dot = div()
                    .w(10.0)
                    .h(10.0)
                    .rounded(t.radius.full)
                    .bg_gradient(Gradient::linear_stops(
                        135.0,
                        &[n.accent(), n.base().swatch()],
                    ))
                    .build(arena);
                let lbl = text_medium(
                    arena,
                    n.label(),
                    if active { c.text } else { c.text_secondary },
                    11.0,
                );
                div()
                    .row()
                    .shrink_0()
                    .items_center()
                    .gap(5.0)
                    .px(8.0)
                    .py(4.0)
                    .rounded(t.radius.sm)
                    .bg(if active { c.elevated } else { c.canvas.with_alpha(0.7) })
                    .border(if active { 1.5 } else { 1.0 }, if active { c.accent } else { c.border })
                    .hover_bg(c.hover)
                    .cursor(CursorStyle::Pointer)
                    .on_click(ACT_TH_NAMED_BASE + i as u64)
                    .children([dot, text_no_wrap(arena, lbl)])
                    .build(arena)
            })
            .collect();
        let recipe_sec = div()
            .col()
            .w_full()
            .gap(5.0)
            .children([
                recipe_lbl,
                div().row().wrap().w_full().gap(5.0).children(recipe_chips).build(arena),
            ])
            .build(arena);

        // --- Accent Color Swatches ---
        let accent_lbl = text_medium(arena, "Accent Color", c.text_muted, 11.0);
        let accent_dots: Vec<NodeId> = ACCENT_PRESETS
            .iter()
            .enumerate()
            .map(|(i, preset)| {
                let active = ts.adv.custom_accent.is_none() && ts.accent_idx == i;
                let fill = if i == 0 {
                    ts.base_color.colors(ts.mode).accent
                } else {
                    preset.swatch
                };
                let mut dot = div()
                    .row()
                    .w(26.0)
                    .h(26.0)
                    .shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded(t.radius.full)
                    .bg(fill)
                    .border(
                        if active { 2.0 } else { 1.0 },
                        if active { c.text } else { c.border_strong.with_alpha(0.7) },
                    )
                    .cursor(CursorStyle::Pointer)
                    .on_click(ACT_TH_ACCENT_BASE + i as u64);
                if active {
                    dot = dot.child(
                        Icon::new(IconKind::Check)
                            .size(12.0)
                            .color(c.on_accent)
                            .build(arena, t),
                    );
                }
                dot.build(arena)
            })
            .collect();
        let accent_sec = div()
            .col()
            .w_full()
            .gap(6.0)
            .children([
                accent_lbl,
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .items_center()
                    .gap(7.0)
                    .children(accent_dots)
                    .build(arena),
            ])
            .build(arena);

        // --- Base Surface ---
        let base_lbl = text_medium(arena, "Base Surface", c.text_muted, 11.0);
        let base_chips: Vec<NodeId> = BaseColor::ALL
            .iter()
            .enumerate()
            .map(|(i, &bc)| {
                let active = ts.base_color == bc;
                let dot = div()
                    .w(8.0)
                    .h(8.0)
                    .rounded(t.radius.full)
                    .bg(bc.swatch())
                    .build(arena);
                let lbl = text_medium(
                    arena,
                    bc.label(),
                    if active { c.text } else { c.text_secondary },
                    10.5,
                );
                div()
                    .row()
                    .shrink_0()
                    .items_center()
                    .gap(4.5)
                    .px(7.5)
                    .py(3.5)
                    .rounded(t.radius.sm)
                    .bg(if active { c.elevated } else { c.canvas.with_alpha(0.65) })
                    .border(if active { 1.5 } else { 1.0 }, if active { c.accent } else { c.border })
                    .hover_bg(c.hover)
                    .cursor(CursorStyle::Pointer)
                    .on_click(ACT_TH_BASE_COLOR_BASE + i as u64)
                    .children([dot, text_no_wrap(arena, lbl)])
                    .build(arena)
            })
            .collect();
        let base_sec = div()
            .col()
            .w_full()
            .gap(5.0)
            .children([
                base_lbl,
                div().row().wrap().w_full().gap(4.5).children(base_chips).build(arena),
            ])
            .build(arena);

        // --- Radius Presets ---
        let rad_lbl = text_medium(arena, "Radius Scale", c.text_muted, 11.0);
        let rad_btns: Vec<NodeId> = RADIUS_PRESETS
            .iter()
            .enumerate()
            .map(|(i, rp)| {
                let active = ts.radius_idx == i;
                let lbl = if active {
                    text_medium(arena, rp.label, c.on_accent, 11.0)
                } else {
                    text(arena, rp.label, c.text_secondary, 11.0)
                };
                div()
                    .row()
                    .grow(1.0)
                    .basis(0.0)
                    .justify_center()
                    .py(4.5)
                    .rounded(t.radius.sm)
                    .bg(if active { c.accent } else { c.elevated.with_alpha(0.6) })
                    .border(1.0, if active { c.accent } else { c.border })
                    .hover_bg(if active { c.accent } else { c.hover })
                    .cursor(CursorStyle::Pointer)
                    .on_click(ACT_TH_RADIUS_BASE + i as u64)
                    .child(text_no_wrap(arena, lbl))
                    .build(arena)
            })
            .collect();
        let rad_sec = div()
            .col()
            .w_full()
            .gap(5.0)
            .children([
                rad_lbl,
                div().row().w_full().gap(4.0).children(rad_btns).build(arena),
            ])
            .build(arena);

        // --- Global Motion Speed ---
        let mot_lbl = text_medium(arena, "Spring Motion", c.text_muted, 11.0);
        let mot_modes = [("2x Fast", 3u8), ("1x", 0u8), ("0.25x", 1u8), ("Off", 2u8)];
        let mot_btns: Vec<NodeId> = mot_modes
            .iter()
            .map(|&(name, idx)| {
                let active = self.blocks.motion_mode == idx;
                let lbl = if active {
                    text_medium(arena, name, c.on_accent, 11.0)
                } else {
                    text(arena, name, c.text_secondary, 11.0)
                };
                div()
                    .row()
                    .grow(1.0)
                    .basis(0.0)
                    .justify_center()
                    .py(4.5)
                    .rounded(t.radius.sm)
                    .bg(if active { c.accent } else { c.elevated.with_alpha(0.6) })
                    .border(1.0, if active { c.accent } else { c.border })
                    .hover_bg(if active { c.accent } else { c.hover })
                    .cursor(CursorStyle::Pointer)
                    .on_click(ACT_BLOCKS_MOTION_MODE_BASE + idx as u64)
                    .child(text_no_wrap(arena, lbl))
                    .build(arena)
            })
            .collect();
        let mot_sec = div()
            .col()
            .w_full()
            .gap(5.0)
            .children([
                mot_lbl,
                div().row().w_full().gap(4.0).children(mot_btns).build(arena),
            ])
            .build(arena);

        // --- Theme Switch Transition Style ---
        let tr_lbl = text_medium(arena, "Theme Transition", c.text_muted, 11.0);
        let tr_styles = ["Fade", "Radial", "Curtain", "Iris", "Instant"];
        let tr_btns: Vec<NodeId> = tr_styles
            .iter()
            .enumerate()
            .map(|(i, &name)| {
                let active = ts.transition_style == i as u8;
                let lbl = if active {
                    text_medium(arena, name, c.on_accent, 10.5)
                } else {
                    text(arena, name, c.text_secondary, 10.5)
                };
                div()
                    .row()
                    .grow(1.0)
                    .basis(0.0)
                    .justify_center()
                    .py(4.5)
                    .rounded(t.radius.sm)
                    .bg(if active { c.accent } else { c.elevated.with_alpha(0.6) })
                    .border(1.0, if active { c.accent } else { c.border })
                    .hover_bg(if active { c.accent } else { c.hover })
                    .cursor(CursorStyle::Pointer)
                    .on_click(ACT_TH_TRANSITION_BASE + i as u64)
                    .child(text_no_wrap(arena, lbl))
                    .build(arena)
            })
            .collect();
        let tr_sec = div()
            .col()
            .w_full()
            .gap(5.0)
            .children([
                tr_lbl,
                div().row().w_full().gap(4.0).children(tr_btns).build(arena),
            ])
            .build(arena);

        // --- Footer CTA ---
        let full_btn = Button::new("Open Full Theme Studio")
            .leading_icon(IconKind::Sparkles)
            .trailing_icon(IconKind::ArrowRight)
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Sm)
            .full_width(true)
            .on_click(ACT_NAV_THEMES)
            .build(arena, t);

        let mut panel = div()
            .col()
            .w(pop_w)
            .p(15.0)
            .gap(9.5)
            .rounded(t.radius.lg)
            .border(1.0, c.border_strong.with_alpha(0.75))
            .box_shadow(t.shadow.lg)
            .opacity(anim_t)
            .scale(0.95 + 0.05 * progress.clamp(0.0, 1.03))
            .translate(0.0, -8.0 * (1.0 - anim_t))
            .blocks_pointer()
            .children([
                header, mode_row, recipe_sec, accent_sec, base_sec, rad_sec, mot_sec, tr_sec,
                full_btn,
            ]);

        panel = if self.nav.glass {
            let g = tune.tuned(LiquidGlass::THICK.dark(t.is_dark()), false);
            panel
                .bg(c.surface.with_alpha(if t.is_dark() { 0.30 } else { 0.48 }))
                .liquid_glass(g)
        } else {
            panel.bg(c.surface)
        };
        let panel = panel.build(arena);

        let mut scrim = div().absolute().inset_all(0.0);
        if open {
            scrim = scrim.on_click(auto_toggle_action(THEME_POPOVER_KEY));
        }
        let scrim = scrim.build(arena);

        let positioned = div()
            .absolute()
            .inset(Some(self.overlay_h() + 8.0), Some(16.0), None, None)
            .child(panel)
            .build(arena);

        Some(
            div()
                .absolute()
                .inset_all(0.0)
                .z_index(192)
                .children([scrim, positioned])
                .build(arena),
        )
    }

    /// Emits the selected GPU theme-switch overlay effect (`Radial`, `Curtain`, or `Iris`).
    pub(crate) fn render_theme_wave(&self, arena: &mut UiArena) -> Option<NodeId> {
        let style = self.theme_studio.transition_style;
        if self.theme_pulse_gen == 0 || style == 0 || style == 4 {
            return None;
        }
        let dur = if style == 2 { 0.30 } else { 0.34 };
        let p = arena.animate_tween_from(
            0x7468_7761_7665 ^ self.theme_pulse_gen,
            0.0,
            1.0,
            dur,
            Easing::EaseOut,
        );
        if p >= 0.995 {
            return None;
        }
        let env = (p * std::f32::consts::PI).sin();
        let tc = &self.target_theme.colors;
        let ring_a = (0.22 * env).clamp(0.0, 0.26);
        let wash_a = (0.10 * env).clamp(0.0, 0.14);
        match style {
            2 => {
                // Curtain: luminous top-to-bottom gradient sweep.
                let vh = arena.viewport_height.max(600.0);
                let band_h = (vh * 0.42).clamp(180.0, 380.0);
                let y = -band_h + (vh + band_h * 1.15) * p;
                Some(
                    div()
                        .absolute()
                        .inset(Some(0.0), Some(0.0), None, Some(0.0))
                        .h(band_h)
                        .z_index(280)
                        .translate(0.0, y)
                        .bg_gradient(Gradient::linear_stops(
                            180.0,
                            &[
                                tc.accent.with_alpha(0.0),
                                tc.accent.with_alpha(ring_a),
                                tc.canvas.with_alpha(wash_a),
                                tc.accent.with_alpha(0.0),
                            ],
                        ))
                        .build(arena),
                )
            }
            3 => {
                // Iris: circular spotlight pulse expanding from viewport center.
                let radius = 0.05 + 1.15 * p;
                Some(
                    div()
                        .absolute()
                        .inset_all(0.0)
                        .z_index(280)
                        .bg_gradient(Gradient::radial_stops(
                            [0.5, 0.5],
                            radius,
                            &[
                                tc.canvas.with_alpha(wash_a * 0.5),
                                tc.accent.with_alpha(ring_a),
                                tc.accent.with_alpha(0.0),
                            ],
                        ))
                        .build(arena),
                )
            }
            _ => {
                // Radial: expanding wave sweeping from the top-right Navbar theme button.
                let radius = 0.08 + 1.42 * p;
                Some(
                    div()
                        .absolute()
                        .inset_all(0.0)
                        .z_index(280)
                        .bg_gradient(Gradient::radial_stops(
                            [0.91, 0.04],
                            radius,
                            &[
                                tc.canvas.with_alpha(wash_a * 0.4),
                                tc.accent.with_alpha(ring_a),
                                tc.accent.with_alpha(0.0),
                            ],
                        ))
                        .build(arena),
                )
            }
        }
    }
}
