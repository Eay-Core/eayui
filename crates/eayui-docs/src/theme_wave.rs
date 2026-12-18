//! Theme-change wave overlay drawn over the whole window.

use crate::DocsApp;
use eayui_core::{Easing, Gradient, NodeId, UiArena, div};

impl DocsApp {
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
