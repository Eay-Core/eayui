//! Page backdrop behind the docs views.

use super::*;

impl DocsApp {
    /// Soft accent glows + a faint top wash so the canvas is not a flat fill.
    pub(super) fn render_backdrop(&self, arena: &mut UiArena) -> NodeId {
        let c = &self.theme.colors;
        let luma = (0.299 * c.canvas.r + 0.587 * c.canvas.g + 0.114 * c.canvas.b).clamp(0.0, 1.0);
        let strength = 1.0 - 0.4 * luma;
        let glow = |center: [f32; 2], radius: f32, color: eayui_core::Rgba, a: f32| {
            div()
                .absolute()
                .inset_all(0.0)
                .bg_gradient(Gradient::radial_stops(
                    center,
                    radius,
                    &[color.with_alpha(a * strength), color.with_alpha(0.0)],
                ))
        };
        let mut layers = vec![
            glow(
                [0.12, 0.0],
                0.55,
                c.accent,
                if self.nav.glass { 0.24 } else { 0.16 },
            )
            .build(arena),
            glow(
                [0.92, 0.08],
                0.45,
                c.info,
                if self.nav.glass { 0.18 } else { 0.10 },
            )
            .build(arena),
            glow(
                [0.55, 1.05],
                0.6,
                c.accent,
                if self.nav.glass { 0.14 } else { 0.06 },
            )
            .build(arena),
        ];
        if self.nav.glass {
            layers.push(glow([0.78, 0.56], 0.5, c.success, 0.12).build(arena));
            layers.push(glow([0.22, 0.68], 0.48, c.warning, 0.10).build(arena));
        }
        div()
            .absolute()
            .inset_all(0.0)
            .clip()
            .children(layers)
            .build(arena)
    }
}
