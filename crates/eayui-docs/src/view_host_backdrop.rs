//! Page backdrop behind the docs views.

use super::*;
use eayui_components::{PatternBackground, PatternKind};
use eayui_core::{EayTheme, Rgba};

/// Backdrops offered in glass mode, in picker order.
pub(crate) const GLASS_BACKDROPS: [&str; 5] = ["Aurora", "Mesh", "Horizon", "Grid", "Mono"];
/// `localStorage` key holding the chosen glass backdrop index.
pub(crate) const GLASS_BACKDROP_PREF_KEY: &str = "eayui.glass.backdrop.v1";

/// One soft light: `(centre, radius, colour, strength)`, all normalised to the window.
type Light = ([f32; 2], f32, Rgba, f32);

/// The lights of glass backdrop `kind` (see [`GLASS_BACKDROPS`]) in `theme`.
/// Glass has nothing to show over a flat page, so each option gives it
/// colour to tint and gradients to bend, at a different temperature.
pub(crate) fn glass_backdrop_lights(kind: usize, theme: &EayTheme) -> Vec<Light> {
    let c = &theme.colors;
    let [blue, green, warm, violet, rose] = c.chart;
    match kind {
        // Saturated colour in every corner, blending in the middle.
        1 => vec![
            ([0.0, 0.0], 0.75, blue, 0.68),
            ([1.0, 0.0], 0.70, violet, 0.62),
            ([1.0, 1.0], 0.75, rose, 0.55),
            ([0.0, 1.0], 0.70, warm, 0.45),
            ([0.5, 0.5], 0.45, green, 0.16),
        ],
        // A glow rising from below the bottom edge, dark sky above.
        2 => vec![
            ([0.5, 1.35], 1.05, violet, 0.64),
            ([0.5, 1.22], 0.72, rose, 0.60),
            ([0.5, 1.12], 0.46, warm, 0.55),
            ([0.5, -0.35], 0.60, blue, 0.22),
        ],
        // Quiet light; the hairline grid does the work.
        3 => vec![
            ([0.15, 0.05], 0.60, blue, 0.36),
            ([0.90, 0.85], 0.60, violet, 0.30),
        ],
        // No hue at all: light and shade only.
        4 => vec![
            ([0.10, 0.0], 0.65, c.text, 0.20),
            ([0.95, 0.95], 0.70, c.text, 0.14),
            ([0.60, 0.40], 0.40, c.text, 0.07),
        ],
        // Aurora: cool violet and blue with a little warmth low on the page.
        _ => vec![
            ([0.10, 0.0], 0.62, violet, 0.50),
            ([0.95, 0.08], 0.52, blue, 0.46),
            ([0.55, 1.08], 0.62, rose, 0.32),
            ([0.82, 0.58], 0.46, green, 0.18),
            ([0.18, 0.72], 0.46, warm, 0.16),
        ],
    }
}

impl DocsApp {
    /// Soft glows so the canvas is not a flat fill; in glass mode, the backdrop
    /// picked in the Liquid Glass Studio.
    pub(super) fn render_backdrop(&self, arena: &mut UiArena) -> NodeId {
        let c = &self.theme.colors;
        let luma = (0.299 * c.canvas.r + 0.587 * c.canvas.g + 0.114 * c.canvas.b).clamp(0.0, 1.0);
        let strength = 1.0 - 0.4 * luma;
        let lights = if self.nav.glass {
            glass_backdrop_lights(self.nav.glass_backdrop, &self.theme)
        } else {
            vec![
                ([0.12, 0.0], 0.55, c.accent, 0.16),
                ([0.92, 0.08], 0.45, c.info, 0.10),
                ([0.55, 1.05], 0.6, c.accent, 0.06),
            ]
        };
        let mut layers: Vec<NodeId> = lights
            .into_iter()
            .map(|(center, radius, color, a)| {
                // Eased falloff, so a light has no visible rim.
                let fade = [1.0, 0.58, 0.22, 0.05, 0.0].map(|k| color.with_alpha(a * strength * k));
                div()
                    .absolute()
                    .inset_all(0.0)
                    .bg_gradient(Gradient::radial_stops(center, radius, &fade))
                    .build(arena)
            })
            .collect();
        if self.nav.glass && self.nav.glass_backdrop == 3 {
            let grid = PatternBackground::new(arena.viewport_width, arena.viewport_height)
                .kind(PatternKind::Grid)
                .gap(44.0)
                .size(1.0)
                .color(c.text.with_alpha(0.10))
                .fade(0.35)
                .build(arena, &self.theme);
            layers.push(grid);
        }
        div()
            .absolute()
            .inset_all(0.0)
            .clip()
            .children(layers)
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_glass_backdrop_should_have_its_own_lights_in_range() {
        let theme = EayTheme::dark();
        let all: Vec<Vec<Light>> = (0..GLASS_BACKDROPS.len())
            .map(|kind| glass_backdrop_lights(kind, &theme))
            .collect();
        for (i, lights) in all.iter().enumerate() {
            assert!(!lights.is_empty());
            assert!(
                lights
                    .iter()
                    .all(|l| l.1 > 0.0 && (0.0..=0.75).contains(&l.3))
            );
            assert!(all[..i].iter().all(|other| other != lights), "option {i}");
        }
        // Mono carries no hue: every light is the text colour.
        assert!(all[4].iter().all(|l| l.2 == theme.colors.text));
        // An unknown index falls back to the first option.
        assert_eq!(glass_backdrop_lights(99, &theme), all[0]);
    }
}
